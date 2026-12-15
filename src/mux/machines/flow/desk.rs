//! Read-only task monitor. Opening a thread never advances an inbox cursor.
use super::super::clean;
use crate::rail::fit;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode::*, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{Color::AnsiValue, Print, ResetColor, Stylize},
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use serde_json::Value;
use std::io::{self, Write};
use std::time::{Duration, Instant};
use unicode_width::UnicodeWidthChar;

const GOLD: u8 = 222;
const MUTED: u8 = 248;
const INK: u8 = 253;

struct Screen;
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), ResetColor, Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

fn field(row: &Value, key: &str) -> String {
    clean(row[key].as_str().unwrap_or_default())
}

fn rows<'a>(data: &'a Value, key: &str) -> io::Result<&'a [Value]> {
    data[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| io::Error::other("invalid desk response"))
}

// Each segment is confined to its column even for wide characters.
fn cell(buf: &mut Vec<u8>, text: &str, w: usize, color: u8, selected: bool) -> io::Result<()> {
    let line = fit(text, w);
    let bg = if selected { 238 } else { 234 };
    queue!(buf, Print(line.with(AnsiValue(color)).on(AnsiValue(bg))))
}

fn thread(job: &Value, width: usize) -> io::Result<Vec<String>> {
    let mut lines = Vec::new();
    let mut push = |text: String| {
        let mut line = String::new();
        let mut n = 0;
        for c in text.chars() {
            let size = c.width().unwrap_or_default();
            if n + size > width && n > 0 {
                lines.push(std::mem::take(&mut line));
                n = 0;
            }
            line.push(c);
            n += size;
        }
        lines.push(line);
    };
    let info = |key| field(job, key);
    let state = info("state").replace('_', " ").to_uppercase();
    push(format!("{state}   {}", info("title")));
    let (origin, worker) = (info("origin"), info("worker"));
    let attempt = job["attempt"].as_u64().unwrap_or_default();
    push(format!("From {origin}   To {worker}   Attempt {attempt}"));
    for (i, e) in rows(job, "events")?.iter().enumerate() {
        super::check(e["seq"] == i + 1, "thread sequence gap")?;
        let sec = e["at_ms"].as_u64().unwrap_or_default() / 1000;
        let (hour, min, seq) = (sec / 3600 % 24, sec / 60 % 60, i + 1);
        let actor = field(e, "actor");
        let kind = field(e, "kind");
        push(format!("{seq}  {hour:02}:{min:02}Z  {actor} · {kind}"));
        if let Some(body) = e["body"].as_str().filter(|s| !s.is_empty()) {
            push(format!("   {}", clean(body)));
        }
    }
    if let Some(outcome) = job["outcome"].as_str().filter(|s| !s.is_empty()) {
        push(format!("{} · {}", clean(outcome), field(job, "evidence")));
    }
    Ok(lines)
}

fn item(row: &Value, worker: bool) -> (String, u8) {
    let state = if row["stale"] == true {
        "stale".into()
    } else if row["enabled"] == false {
        "paused".into()
    } else if row["overdue"] == true {
        "overdue".into()
    } else {
        field(row, "state")
    };
    let color = match state.as_str() {
        "stale" | "overdue" | "uncertain" | "needs_input" | "blocked" => 210,
        "verified" | "idle" if !worker || row["eligible"] == true => 114,
        "running" | "working" => 110,
        _ => INK,
    };
    let label = state.replace('_', " ").to_uppercase();
    let label = if worker {
        let mail = row["unread"].as_u64().unwrap_or_default();
        let mark = if row["eligible"] == true { "+" } else { " " };
        let name = field(row, "name");
        let skill = field(row, "skill");
        format!("{mark}{mail:>2} {label:<8} {name} · {skill}")
    } else {
        let id = field(row, "id");
        let owner = field(row, "worker");
        let title = field(row, "title");
        format!("{label:<11} {id}  {owner}  {title}")
    };
    (label, color)
}

pub(super) fn run(
    project: &str,
    mut request: impl FnMut(&[&str]) -> io::Result<Value>,
) -> io::Result<()> {
    super::session_name(project)?;
    terminal::enable_raw_mode()?;
    let _screen = Screen;
    let mut out = io::stdout().lock();
    execute!(out, EnterAlternateScreen, Hide)?;
    let mut data = Value::Null;
    let mut next = Instant::now();
    let mut job: Option<String> = None;
    let mut column = 1;
    let mut cursor = [0_usize; 3];
    let mut last = Vec::new();
    loop {
        if Instant::now() >= next {
            data = if let Some(id) = &job {
                let reply = request(&["show", id])?;
                super::check(reply["id"] == *id, "thread identity changed")?;
                reply
            } else {
                request(&["status"])?
            };
            super::check(data["project"] == project, "project changed")?;
            next = Instant::now() + Duration::from_secs(2);
        }
        let (cols, h) = terminal::size()?;
        let width = usize::from(cols.saturating_sub(1)).max(1);
        let height = usize::from(h.max(1));
        let page = height.saturating_sub(2);
        let mut frame = Vec::new();
        let mut jobs: &[Value] = &[];
        let limit;
        let mut heading = format!(" KOVAN / {project}");
        let detail = job.is_some();
        let focus = if detail { 2 } else { column };
        let mut pos = cursor[focus];
        if let Some(id) = &job {
            let lines = thread(&data, width)?;
            limit = lines.len().saturating_sub(page.max(1));
            pos = pos.min(limit);
            heading = format!(" {id}  /  {project}    THREAD");
            for i in 0..page {
                queue!(frame, MoveTo(0, (i + 1) as u16))?;
                let line = lines.get(pos + i).map_or("", String::as_str);
                cell(&mut frame, line, width, INK, false)?;
            }
        } else {
            let workers = rows(&data, "workers")?;
            jobs = rows(&data, "jobs")?;
            let lists = [workers, jobs];
            limit = lists[column].len().saturating_sub(1);
            pos = pos.min(limit);
            let unread: u64 = workers
                .iter()
                .map(|w| w["unread"].as_u64().unwrap_or_default())
                .fold(0, u64::saturating_add);
            heading.push_str(&format!("    {unread} UNREAD"));
            let left = match (width, column) {
                (75.., _) => (width / 3).clamp(32, 45),
                (_, 0) => width,
                _ => 0,
            };
            for i in 0..page {
                queue!(frame, MoveTo(0, (i + 1) as u16))?;
                for (c, w) in [left, width - left].into_iter().enumerate() {
                    if w == 0 {
                        continue;
                    }
                    let list = lists[c];
                    if i == 0 {
                        let name = if c == 0 { "WORKERS" } else { "TASKS" };
                        let suffix = if c == 0 { "   MAIL" } else { "" };
                        let text = format!(" {name}  {}{suffix}", list.len());
                        let color = if c == column { GOLD } else { MUTED };
                        cell(&mut frame, &text, w, color, true)?;
                        continue;
                    }
                    let selected = cursor[c].min(list.len().saturating_sub(1));
                    let index = selected.saturating_add(2).saturating_sub(page) + i - 1;
                    let picked = index == selected && c == column && !list.is_empty();
                    let (text, color) = match list.get(index) {
                        Some(row) => item(row, c == 0),
                        None if list.is_empty() && i == 1 => ("Nothing here yet".into(), MUTED),
                        _ => (String::new(), MUTED),
                    };
                    let mark = if picked { "▌" } else { " " };
                    cell(&mut frame, &format!("{mark}{text}"), w, color, picked)?;
                }
            }
        }
        queue!(frame, MoveTo(0, 0))?;
        cell(&mut frame, &heading, width, GOLD, false)?;
        if height > 1 {
            let keys = match focus {
                0 => " Tab Tasks   q Quit   ↑↓ Select   + Ready",
                1 => " Enter Open  Tab Crew  q Quit   ↑↓ Select",
                _ => " Esc Back   q Quit   ↑↓ Scroll   Home/End",
            };
            queue!(frame, MoveTo(0, (height - 1) as u16))?;
            cell(&mut frame, keys, width, MUTED, false)?;
        }
        if frame != last {
            out.write_all(&frame)?;
            out.flush()?;
            last = frame;
        }
        cursor[focus] = pos;
        if !event::poll(next.saturating_duration_since(Instant::now()))? {
            continue;
        }
        match event::read()? {
            Event::Resize(..) => last.clear(),
            Event::Key(k) if k.kind != KeyEventKind::Release => match k.code {
                Char('q') => return Ok(()),
                Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => return Ok(()),
                Up | Char('k') => cursor[focus] = pos.saturating_sub(1),
                Down | Char('j') => cursor[focus] = (pos + 1).min(limit),
                PageUp => cursor[focus] = pos.saturating_sub(page.saturating_sub(1).max(1)),
                PageDown => cursor[focus] = (pos + page.saturating_sub(1).max(1)).min(limit),
                Home => cursor[focus] = 0,
                End => cursor[focus] = limit,
                Tab if !detail && k.kind == KeyEventKind::Press => column = 1 - column,
                Enter if focus == 1 && page > 1 && !jobs.is_empty() => {
                    let id = field(&jobs[pos], "id");
                    super::session_name(&id)?;
                    job = Some(id);
                    cursor[2] = 0;
                    next = Instant::now();
                }
                Esc if detail => {
                    job = None;
                    next = Instant::now();
                }
                Char('r') => next = Instant::now(),
                _ => {}
            },
            _ => {}
        }
    }
}
