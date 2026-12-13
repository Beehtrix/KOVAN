//! A private tmux layout keeps the rail stationary. The real source client
//! owns its own PTY. No agent is reparented and no keys are replayed.
use super::{pretty, read, valid_id, Groups, Mux};
use crate::rail::{self, Item};
use std::{
    env,
    io::{self, IsTerminal},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn path(mux: &Mux, sid: &str, id: &str) -> io::Result<String> {
    let raw = mux.session_rows()?;
    let p = super::super::parse_inventory(&raw)?
        .into_iter()
        .find(|p| p.session == sid && p.id == id)
        .ok_or_else(|| io::Error::other("Pane moved or closed"))?;
    if p.dead {
        return Err(io::Error::other("Process exited"));
    }
    if p.in_mode {
        return Err(io::Error::other("Exit copy mode first"));
    }
    Ok(format!("{}:{}.{}", p.session, p.window, p.id))
}

pub(crate) fn open(mux: Mux, groups: Option<&str>) -> io::Result<()> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() || env::var_os("TMUX").is_some() {
        return Err(io::Error::other(
            "Run desk from a regular terminal outside tmux",
        ));
    }
    let target = if mux.socket.is_empty() {
        Mux {
            socket: vec!["-L".into(), "default".into()],
            anchor: mux.anchor,
        }
    } else {
        mux
    };
    let raw = target.session_rows()?;
    let entries = super::super::parse_inventory(&raw)?;
    let selected = entries
        .iter()
        .find(|p| p.active && !p.dead)
        .or_else(|| entries.iter().find(|p| !p.dead))
        .ok_or_else(|| io::Error::other("No live pane. Start a shell first."))?;
    launch(&target, selected.session, selected.id, groups)
}

pub(super) fn launch(mux: &Mux, sid: &str, id: &str, groups: Option<&str>) -> io::Result<()> {
    let dest = path(mux, sid, id)?;
    let core = crate::core_path();
    let core = core
        .to_str()
        .ok_or_else(|| io::Error::other("invalid core path"))?;
    let file = groups.unwrap_or("-");
    if file != "-" {
        Groups::load(file)?;
    }
    let source = mux.query(&["display-message", "-p", "-t", &dest, "#{socket_path}"])?;
    if !source.starts_with('/') || source.contains(';') || source.chars().any(char::is_control) {
        return Err(io::Error::other("Invalid source socket"));
    }
    let exe = env::current_exe()?;
    let bin = exe
        .to_str()
        .ok_or_else(|| io::Error::other("Invalid path"))?;
    let outer = format!(
        "kovan-desk-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let (w, _) = crossterm::terminal::size()?;
    if w < 60 {
        return Err(io::Error::other("Widen terminal to 60 columns for desk"));
    }
    let width = usize::from(w / 3).clamp(21, 31).to_string();
    // The first command attaches the only UI client. All options below
    // belong to its disposable server. The source server receives no options.
    let result = Command::new(crate::core_path())
        .env_remove("TMUX")
        .env_remove("TMUX_PANE")
        .args([
            "-L",
            &outer,
            "-f",
            "/dev/null",
            "new-session",
            "-s",
            "desk",
            "-n",
            "KOVAN",
            "/usr/bin/env",
            "-u",
            "TMUX",
            "-u",
            "TMUX_PANE",
            core,
            "-N",
            "-S",
            &source,
            "attach-session",
            "-E",
            "-t",
            &dest,
            ";",
            "set-option",
            "-s",
            "exit-unattached",
            "on",
            ";",
            "set-option",
            "status",
            "off",
            ";",
            "set-option",
            "prefix",
            "None",
            ";",
            "set-option",
            "prefix2",
            "None",
            ";",
            "set-option",
            "mouse",
            "on",
            ";",
            "set-option",
            "-w",
            "pane-border-style",
            "fg=colour238,bg=colour234",
            ";",
            "set-option",
            "-w",
            "pane-active-border-style",
            "fg=colour239,bg=colour234",
            ";",
            "split-window",
            "-bhd",
            "-l",
            &width,
            bin,
            "internal-rail",
            &source,
            file,
            ";",
            "bind-key",
            "-n",
            "F9",
            "select-pane",
            "-L",
            ";",
            "bind-key",
            "-n",
            "F10",
            "select-pane",
            "-R",
        ])
        .status()?;
    if !result.success() {
        return Err(io::Error::other("KOVAN desk closed unexpectedly"));
    }
    Ok(())
}

#[derive(Clone)]
struct Connection {
    inside: Mux,
    outside: Mux,
    right: String,
    tty: String,
    pid: String,
}
impl Connection {
    fn check(&self) -> io::Result<(String, String)> {
        let state =
            self.outside
                .query(&["list-panes", "-F", "#{pane_id} #{pane_tty} #{pane_pid}"])?;
        if !state
            .lines()
            .any(|row| row == format!("{} {} {}", self.right, self.tty, self.pid))
        {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let clients = self.inside.query(&[
            "-N",
            "list-clients",
            "-F",
            "#{client_tty} #{client_pid} #{session_id} #{pane_id}",
        ])?;
        let mut matches = clients.lines().filter_map(|l| {
            let fields: Vec<_> = l.split_whitespace().collect();
            match fields.as_slice() {
                [tty, pid, sid, pane]
                    if *tty == self.tty
                        && *pid == self.pid
                        && valid_id(sid, '$')
                        && valid_id(pane, '%') =>
                {
                    Some((sid.to_string(), pane.to_string()))
                }
                _ => None,
            }
        });
        let active = matches
            .next()
            .ok_or_else(|| io::Error::other("Waiting for terminal"))?;
        if matches.next().is_some() {
            return Err(io::Error::other("Ambiguous client"));
        }
        Ok(active)
    }
    fn activate(&self, key: &str) -> io::Result<()> {
        let (sid, pane) = key
            .split_once('/')
            .ok_or_else(|| io::Error::other("Pane unavailable"))?;
        if !valid_id(sid, '$') || !valid_id(pane, '%') {
            return Err(io::Error::other("Invalid pane"));
        }
        let mut session = self.inside.clone();
        session.anchor = Some(format!("{sid}:"));
        let dest = path(&session, sid, pane)?;
        self.check()?;
        self.inside
            .query(&["-N", "switch-client", "-E", "-c", &self.tty, "-t", &dest])?;
        self.outside.query(&["select-pane", "-t", &self.right])?;
        Ok(())
    }
    fn snapshot(&self, groups: &Groups) -> io::Result<Vec<Item>> {
        let (sid, pane) = self.check()?;
        let mut out = Vec::new();
        for s in groups.arrange(read(&self.inside.socket)?) {
            for p in s.panes {
                let label = pretty(&p);
                let active = s.sid == sid && p.id == pane;
                let state = if p.agent.is_none() && p.state == "unknown" {
                    "shell".into()
                } else {
                    p.state
                };
                out.push(Item {
                    label,
                    active,
                    state,
                    key: format!("{}/{}", s.sid, p.id),
                    group: s.name.clone(),
                });
            }
        }
        Ok(out)
    }
}
pub(crate) fn rail(mux: Mux, source: &str, file: &str) -> io::Result<()> {
    let anchor = mux
        .anchor
        .as_deref()
        .ok_or_else(|| io::Error::other("Run kovan desk"))?;
    let me = mux.query(&[
        "display-message",
        "-p",
        "-t",
        anchor,
        "#{socket_path} #{pane_pid}",
    ])?;
    if !me.contains("/kovan-desk-") || !me.ends_with(&format!(" {}", std::process::id())) {
        return Err(io::Error::other("Run kovan desk"));
    }
    let config = if file == "-" {
        Groups::default()
    } else {
        Groups::load(file)?
    };
    let inventory = mux.query(&["list-panes", "-F", "#{pane_id} #{pane_tty} #{pane_pid}"])?;
    let right = inventory
        .lines()
        .filter(|s| s.split_whitespace().next() != Some(anchor))
        .collect::<Vec<_>>();
    if right.is_empty() {
        return Ok(());
    }
    if right.len() != 1 {
        return Err(io::Error::other("Unexpected desk layout"));
    }
    let fields = right[0].split_whitespace().collect::<Vec<_>>();
    if fields.len() != 3
        || !valid_id(fields[0], '%')
        || !fields[1].starts_with("/dev/")
        || fields[2].parse::<u32>().is_err()
    {
        return Err(io::Error::other("Invalid terminal"));
    }
    let conn = Connection {
        inside: Mux {
            socket: vec!["-S".into(), source.to_owned()],
            anchor: None,
        },
        outside: mux,
        right: fields[0].into(),
        tty: fields[1].into(),
        pid: fields[2].into(),
    };
    let worker = conn.clone();
    let result = rail::run(move || worker.snapshot(&config), |key| conn.activate(key));
    if conn.check().is_ok() {
        let _ = conn.outside.query(&["detach-client", "-s", "desk"]);
    }
    result
}
