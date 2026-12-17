//! Private layout checkpoints. Restore directories and metadata, never commands or transcripts.
use super::{journal, session_name, valid_id, Mux};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    index: u32,
    name: String,
    layout: String,
    current: bool,
    sidebar: bool,
    panes: Vec<Pane>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pane {
    dir: String,
    task: String,
    lane: String,
    label: String,
    active: bool,
}

fn require(ok: bool, reason: &str) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::other(reason))
    }
}

fn path(mux: &Mux, name: &str) -> io::Result<PathBuf> {
    session_name(name)?;
    require(!mux.socket.is_empty(), "specify -L SERVER or -S SOCKET")?;
    let dir = journal::directory()?;
    DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    let meta = fs::symlink_metadata(&dir)?;
    require(
        meta.is_dir() && meta.permissions().mode() & 0o077 == 0,
        "expected private state directory",
    )?;
    Ok(dir.join(format!("workspace-v1-{name}.json")))
}

fn field(s: &str) -> bool {
    s.is_empty() || (journal::printable(s, 256) && !s.ends_with(';'))
}

fn validate(windows: &[Window]) -> io::Result<()> {
    require(
        (1..=64).contains(&windows.len())
            && windows.iter().filter(|w| w.current).count() == 1
            && windows.windows(2).all(|pair| pair[0].index < pair[1].index),
        "invalid window inventory",
    )?;
    for w in windows {
        require(
            (1..=32).contains(&w.panes.len())
                && field(&w.name)
                && !w.name.is_empty()
                && w.panes.iter().filter(|p| p.active).count() <= 1,
            "invalid window or pane count",
        )?;
        let layout: serde_json::Value = serde_json::from_str(&w.layout)?;
        require(
            layout["V"] == 2
                && layout["L"].is_object()
                && w.layout.len() <= 32768
                && !w.layout.chars().any(char::is_control),
            "expected tmux 3.8a layout",
        )?;
        for p in &w.panes {
            require(
                Path::new(&p.dir).is_absolute()
                    && Path::new(&p.dir).is_dir()
                    && !p.dir.chars().any(char::is_control)
                    && !p.dir.ends_with(';'),
                "a working directory is missing or invalid",
            )?;
            require(
                field(&p.task)
                    && field(&p.label)
                    && matches!(p.lane.as_str(), "" | "todo" | "doing" | "review" | "done"),
                "invalid task, lane or label",
            )?;
        }
    }
    Ok(())
}

pub(super) fn save(mux: &Mux, name: &str) -> io::Result<()> {
    let file = path(mux, name)?;
    let target = mux
        .anchor
        .as_deref()
        .filter(|t| t.starts_with('$'))
        .ok_or_else(|| io::Error::other("use -t SESSION"))?;
    let format = concat!("#{window_index}\x1f#{window_active}\x1f#{window_name}\x1f#{window_layout}\x1f",
        "#{?@kovan-sidebar,1,0}\x1f#{pane_current_path}\x1f#{@kovan-task}\x1f#{@kovan-lane}\x1f#{@kovan-name}\x1f#{pane_active}");
    let raw = mux.query(&["-N", "list-panes", "-s", "-t", target, "-F", format])?;
    let mut windows: Vec<Window> = vec![];
    for row in raw.lines() {
        let cols: Vec<_> = row.split('\x1f').collect();
        let [idx, current, title, layout, side, dir, task, lane, label, active] = cols.as_slice()
        else {
            return Err(io::Error::other("unsupported pane metadata"));
        };
        let index = idx
            .parse::<u32>()
            .map_err(|_| io::Error::other("invalid window index"))?;
        if windows.last().is_none_or(|w| w.index != index) {
            windows.push(Window {
                index,
                name: title.to_string(),
                layout: layout.to_string(),
                current: *current == "1",
                sidebar: false,
                panes: vec![],
            });
        }
        let w = windows.last_mut().unwrap();
        if *side == "1" {
            require(
                !w.sidebar && w.panes.is_empty(),
                "expected one leftmost sidebar",
            )?;
            w.sidebar = true;
        } else {
            w.panes.push(Pane {
                dir: dir.to_string(),
                task: task.to_string(),
                lane: lane.to_string(),
                label: label.to_string(),
                active: *active == "1",
            });
        }
    }
    validate(&windows)?;
    let data = serde_json::to_vec(&windows)?;
    require(data.len() <= 4 * 1024 * 1024, "checkpoint exceeds 4 MiB")?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&file)?;
    output.write_all(&data)?;
    output.sync_all()?;
    File::open(file.parent().unwrap())?.sync_all()?;
    println!("Saved {} windows to {}", windows.len(), file.display());
    Ok(())
}

pub(super) fn recover(mux: &Mux, name: &str, session: &str) -> io::Result<()> {
    session_name(session)?;
    let file = path(mux, name)?;
    let meta = fs::symlink_metadata(&file)?;
    require(
        meta.is_file() && meta.len() <= 4 * 1024 * 1024 && meta.permissions().mode() & 0o077 == 0,
        "expected private checkpoint",
    )?;
    let windows: Vec<Window> = serde_json::from_reader(File::open(file)?)?;
    validate(&windows)?;
    let _lock = Mux::launch_lock()?;
    super::launch::check_server(mux)?;
    let first = &windows[0];
    let layout: serde_json::Value = serde_json::from_str(&first.layout)?;
    let size = |key: &str| {
        layout["L"][key]
            .as_u64()
            .unwrap_or(80)
            .clamp(10, 4096)
            .to_string()
    };
    let shell_dir = |p: &Pane| p.dir.replace('#', "##");
    let initial = mux.query(&[
        "-f",
        "/dev/null",
        "new-session",
        "-d",
        "-s",
        session,
        "-n",
        &first.name.replace('#', "##"),
        "-c",
        &shell_dir(&first.panes[0]),
        "-x",
        &size("w"),
        "-y",
        &size("h"),
        "-P",
        "-F",
        "#{session_id} #{window_id}",
        "/bin/sh",
        "-i",
    ])?;
    let (sid, first_id) = initial
        .split_once(' ')
        .ok_or_else(|| io::Error::other("missing session identity"))?;
    require(
        valid_id(sid, '$') && valid_id(first_id, '@'),
        "invalid session identity",
    )?;
    restore_windows(mux, &windows, sid, first_id, &shell_dir).map_err(|e| {
        io::Error::other(format!(
            "Partial recovery in {session}. Inspect it before retrying. {e}"
        ))
    })?;
    println!(
        "Restored {} windows in {session}. Shells only. Reopen agents manually.",
        windows.len()
    );
    Ok(())
}

fn restore_windows(
    mux: &Mux,
    windows: &[Window],
    sid: &str,
    first_id: &str,
    dir: &impl Fn(&Pane) -> String,
) -> io::Result<()> {
    let mut chosen = String::new();
    for (n, w) in windows.iter().enumerate() {
        let dest = format!("{sid}:{}", w.index);
        let win = if n == 0 {
            let first = format!("{sid}:{first_id}");
            if mux.query(&["display-message", "-p", "-t", &first, "#{window_index}"])?
                != w.index.to_string()
            {
                mux.query(&["move-window", "-s", &first, "-t", &dest])?;
            }
            first
        } else {
            let id = mux.query(&[
                "new-window",
                "-d",
                "-t",
                &dest,
                "-n",
                &w.name.replace('#', "##"),
                "-c",
                &dir(&w.panes[0]),
                "-P",
                "-F",
                "#{window_id}",
                "/bin/sh",
                "-i",
            ])?;
            require(valid_id(&id, '@'), "missing window identity")?;
            format!("{sid}:{id}")
        };
        if w.current {
            chosen = win.clone();
        }
        let mut pane = mux.query(&["display-message", "-p", "-t", &win, "#{pane_id}"])?;
        let mut focus = None;
        for (i, p) in w.panes.iter().enumerate() {
            if i != 0 {
                pane = mux.query(&[
                    "split-window",
                    "-d",
                    "-t",
                    &format!("{win}.{pane}"),
                    "-c",
                    &dir(p),
                    "-P",
                    "-F",
                    "#{pane_id}",
                    "/bin/sh",
                    "-i",
                ])?;
                mux.query(&["select-layout", "-t", &win, "tiled"])?;
            }
            require(valid_id(&pane, '%'), "missing pane identity")?;
            let addr = format!("{win}.{pane}");
            if p.active {
                focus = Some(addr.clone());
            }
            for (key, value) in [
                ("@kovan-task", &p.task),
                ("@kovan-lane", &p.lane),
                ("@kovan-name", &p.label),
            ] {
                if !value.is_empty() {
                    mux.query(&["set-option", "-pt", &addr, "--", key, value])?;
                }
            }
        }
        if w.sidebar {
            let mut local = mux.clone();
            local.anchor = Some(win.clone());
            local.open_locked()?;
        }
        mux.query(&["select-layout", "-t", &win, &w.layout])?;
        if let Some(target) = focus {
            mux.query(&["select-pane", "-t", &target])?;
        }
    }
    mux.query(&["select-window", "-t", &chosen])?;
    mux.query(&["set-option", "-t", sid, "@kovan-session", "1"])?;
    mux.query(&["set-option", "-t", sid, "mouse", "on"])?;
    Ok(())
}
