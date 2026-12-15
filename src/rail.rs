//! Persistent pane switcher. Opaque keys travel only to the activation callback.
use crate::zoom;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
    },
    execute, queue,
    style::{Color, Print, ResetColor, Stylize},
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use unicode_width::UnicodeWidthChar;

const NIGHT: u8 = 234;
const SLATE: u8 = 235;
const HOT: u8 = 236;
const INK: u8 = 252;
const MUTED: u8 = 247;
const HONEY: u8 = 222;
const CORAL: u8 = 210;

pub struct Item {
    pub key: String,
    pub group: String,
    pub label: String,
    pub state: String,
    pub active: bool,
}

fn tint(state: &str) -> u8 {
    match state {
        "idle" => 114,
        "working" => 110,
        "blocked" | "waiting" => HONEY,
        "down" | "error" => CORAL,
        "done" | "unread" => 146,
        _ => MUTED,
    }
}

// Pad in terminal cells. Do not replay escapes, directional controls or pasted newlines.
pub(crate) fn fit(text: &str, mut left: usize) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if left == 0 {
            break;
        }
        let c = if c.is_control() || c.is_whitespace() {
            ' '
        } else {
            c
        };
        let n = c.width().unwrap_or(0);
        if n == 0 || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}') {
            continue;
        }
        if n > left {
            break;
        }
        out.push(c);
        left -= n;
    }
    out.push_str(&" ".repeat(left));
    out
}

#[derive(Clone, Copy)]
struct Layout {
    width: usize,
    first: usize,
    page: usize,
    height: usize,
    zoom_at: Option<usize>,
}
impl Layout {
    fn new(cols: u16, rows: u16, zoomable: bool) -> Self {
        let width = usize::from(cols);
        let height = usize::from(rows);
        let first = usize::from(height >= 2);
        let page = height - first - usize::from(height >= 3);
        let zoom_at =
            (zoomable && first > 0 && width >= zoom::WIDTH + 9).then(|| width - zoom::WIDTH);
        Self {
            width,
            height,
            first,
            page,
            zoom_at,
        }
    }
}

#[derive(Clone, Copy)]
enum Line {
    Team(usize),   // Index of the first matching item in this group
    Member(usize), // Index into visible
}

#[derive(Default)]
struct Rail {
    items: Vec<Item>,
    visible: Vec<usize>,
    lines: Vec<Line>,
    selected: usize,
    top: usize,
    query: String,
    editing: bool,
    resume: Option<String>,
    error: Option<String>,
    zoom_hint: bool,
}

enum Action {
    Redraw,
    Open,
    Refresh,
    Quit,
}

impl Rail {
    fn current(&self) -> Option<&Item> {
        self.visible.get(self.selected).map(|&i| &self.items[i])
    }

    fn remember(&mut self) {
        if let Some(item) = self.current() {
            self.resume = Some(item.key.clone());
        }
    }

    fn replace(&mut self, snapshot: io::Result<Vec<Item>>) {
        self.remember();
        self.items = match snapshot {
            Ok(items) => {
                self.error = None;
                items
            }
            Err(e) => {
                self.error = Some(format!("Read: {e}"));
                Vec::new()
            }
        };
        self.rebuild();
    }

    fn rebuild(&mut self) {
        let needle = self.query.to_lowercase();
        self.visible.clear();
        self.lines.clear();
        // Group in first-seen order. Duplicate labels and pane ids across
        // sockets must never be used as activation targets.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut positions = std::collections::HashMap::new();
        for (i, item) in self.items.iter().enumerate() {
            if !needle.is_empty()
                && ![&item.group, &item.label, &item.state]
                    .iter()
                    .any(|s| s.to_lowercase().contains(&needle))
            {
                continue;
            }
            let group = positions.entry(&item.group).or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
            groups[*group].push(i);
        }
        for group in groups {
            self.lines.push(Line::Team(group[0]));
            for i in group {
                self.lines.push(Line::Member(self.visible.len()));
                self.visible.push(i);
            }
        }
        self.selected = self
            .resume
            .as_ref()
            .and_then(|key| self.visible.iter().position(|&i| self.items[i].key == *key))
            .or_else(|| self.visible.iter().position(|&i| self.items[i].active))
            .unwrap_or(0);
        if !self.visible.is_empty() {
            self.resume = None;
        }
    }

    fn scroll_to_selected(&mut self, page: usize) {
        let pos = self
            .lines
            .iter()
            .position(|line| matches!(line,Line::Member(i) if *i==self.selected))
            .unwrap_or(0);
        let before = if page > 1 && pos > 0 && matches!(self.lines[pos - 1], Line::Team(_)) {
            pos - 1
        } else {
            pos
        };
        self.top = self
            .top
            .min(before)
            .max((pos + 1).saturating_sub(page))
            .min(self.lines.len().saturating_sub(page));
    }

    fn click(&mut self, y: usize, l: Layout) -> Action {
        if (l.first..l.first + l.page).contains(&y) {
            if let Some(&Line::Member(i)) = self.lines.get(self.top + y - l.first) {
                self.selected = i;
                return Action::Open;
            }
        }
        Action::Redraw
    }

    fn edit(&mut self, text: &str) {
        self.remember();
        for c in text.chars().filter(|c| !c.is_control()) {
            if self.query.len() >= 128 {
                break;
            }
            self.query.push(c);
        }
        self.rebuild();
    }

    fn key(&mut self, k: KeyEvent, page: usize) -> Action {
        use KeyCode::*;
        if k.kind == KeyEventKind::Release
            || (k.kind == KeyEventKind::Repeat && matches!(k.code, Enter | Esc | Char('q')))
        {
            return Action::Redraw;
        }
        if k.code == Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
            return Action::Quit;
        }
        let last = self.visible.len().saturating_sub(1);
        match k.code {
            Esc => {
                self.editing = false;
                self.query.clear();
                self.edit("");
            }
            Enter => return Action::Open,
            Backspace if self.editing => {
                self.query.pop();
                self.edit("");
            }
            Char(c) if self.editing => self.edit(&c.to_string()),
            Char('q') => return Action::Quit,
            Char('r') => return Action::Refresh,
            Char('/') => self.editing = true,
            Char('j') | Down => self.selected = (self.selected + 1).min(last),
            Char('k') | Up => self.selected = self.selected.saturating_sub(1),
            PageUp => self.selected = self.selected.saturating_sub(page.max(1) / 2 + 1),
            PageDown => self.selected = (self.selected + page.max(1) / 2 + 1).min(last),
            Home => self.selected = 0,
            End => self.selected = last,
            _ => {}
        }
        Action::Redraw
    }

    fn draw(&mut self, out: &mut Vec<u8>, l: Layout) -> io::Result<()> {
        self.scroll_to_selected(l.page);
        let w = l.width;
        for y in 0..l.height {
            queue!(out, MoveTo(0, y as u16))?;
            let mut left = w;
            let mut put = |text: &str, n: usize, fg: u8, bg: u8, bold: bool| -> io::Result<()> {
                let n = n.min(left);
                if n == 0 {
                    return Ok(());
                }
                left -= n;
                let part = fit(text, n)
                    .with(Color::AnsiValue(fg))
                    .on(Color::AnsiValue(bg));
                queue!(out, Print(if bold { part.bold() } else { part }))
            };
            if y < l.first {
                put(" ⬢ KOVAN", l.zoom_at.unwrap_or(w), HONEY, SLATE, true)?;
                if l.zoom_at.is_some() {
                    put(zoom::BUTTONS, w, HONEY, HOT, true)?;
                }
            } else if y >= l.first + l.page {
                if let Some(error) = &self.error {
                    put(error, w, CORAL, SLATE, false)?;
                } else if self.zoom_hint {
                    put(zoom::HINT, w, HONEY, SLATE, false)?;
                } else if self.editing || !self.query.is_empty() {
                    let mut start = self.query.len();
                    let mut used = 0;
                    for (i, c) in self.query.char_indices().rev() {
                        used += c.width().unwrap_or(0);
                        if used > w.saturating_sub(4) {
                            break;
                        }
                        start = i;
                    }
                    let cursor = if self.editing { "▏" } else { "" };
                    put(
                        &format!(" / {}{cursor}", &self.query[start..]),
                        w,
                        HONEY,
                        SLATE,
                        true,
                    )?;
                } else {
                    let hint = if w >= 27 {
                        " / Find   ↵ Open   q Home"
                    } else {
                        " / Find   q Home"
                    };
                    put(hint, w, MUTED, SLATE, false)?;
                }
            } else {
                match self.lines.get(self.top + y - l.first) {
                    Some(&Line::Team(i)) => {
                        let group = &self.items[i].group;
                        let label = if group.is_empty() { "Local" } else { group };
                        put(&format!(" {label}"), w, 249, SLATE, true)?;
                    }
                    Some(&Line::Member(pos)) => {
                        let item = &self.items[self.visible[pos]];
                        let selected = pos == self.selected;
                        let bg = if selected { HOT } else { NIGHT };
                        let label = item.state.to_uppercase();
                        put(if selected { "▌" } else { " " }, 1, HONEY, bg, true)?;
                        put(if item.active { "▸ " } else { "  " }, 2, 110, bg, true)?;
                        let n = if w >= 15 {
                            9
                        } else if w >= 11 {
                            4
                        } else {
                            0
                        };
                        put(
                            &item.label,
                            w.saturating_sub(3 + n),
                            if selected { HONEY } else { INK },
                            bg,
                            selected,
                        )?;
                        if n == 9 {
                            put(&format!(" {label:>7} "), n, tint(&item.state), bg, false)?;
                        }
                        if n == 4 {
                            put(&format!(" {label}"), n, tint(&item.state), bg, false)?;
                        }
                    }
                    None if y == l.first => {
                        let msg = if self.error.is_some() {
                            " Unavailable"
                        } else if self.query.is_empty() {
                            " No terminals"
                        } else {
                            " No matches"
                        };
                        put(msg, w, MUTED, NIGHT, false)?;
                    }
                    None => put("", w, MUTED, NIGHT, false)?,
                }
            }
        }
        Ok(())
    }
}

struct Screen;
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            DisableBracketedPaste,
            DisableMouseCapture,
            ResetColor,
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

pub fn run(
    mut snapshot: impl FnMut() -> io::Result<Vec<Item>> + Send + 'static,
    mut activate: impl FnMut(&str) -> io::Result<()>,
) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let _screen = Screen;
    let mut out = io::stdout();
    execute!(
        out,
        EnterAlternateScreen,
        Hide,
        EnableMouseCapture,
        EnableBracketedPaste
    )?;
    let (tx, rx) = mpsc::sync_channel(1);
    let (wake, requests) = mpsc::sync_channel(1);
    std::thread::spawn(move || loop {
        let started = Instant::now();
        if tx.send((started, snapshot())).is_err() {
            break;
        }
        if matches!(
            requests.recv_timeout(Duration::from_secs(2)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ) {
            break;
        }
    });
    let mut rail = Rail::default();
    let mut frame = Vec::new();
    let mut last = Vec::new();
    let mut dirty = true;
    let mut activated = None;
    let (cols, rows) = terminal::size()?;
    let mut layout = Layout::new(cols, rows, zoom::available());
    loop {
        match rx.try_recv() {
            Ok((started, items)) if activated.is_none_or(|when| started >= when) => {
                match items {
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(()),
                    result => rail.replace(result),
                }
                dirty = true;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                return Err(io::Error::other("Snapshot worker stopped"))
            }
            _ => {}
        }
        if dirty {
            frame.clear();
            rail.draw(&mut frame, layout)?;
            if frame != last {
                out.write_all(&frame)?;
                out.flush()?;
                std::mem::swap(&mut frame, &mut last);
            }
            dirty = false;
        }
        if !event::poll(Duration::from_millis(30))? {
            continue;
        }
        let event = event::read()?;
        dirty = true;
        if matches!(
            event,
            Event::Key(_)
                | Event::Mouse(event::MouseEvent {
                    kind: MouseEventKind::Down(_),
                    ..
                })
        ) {
            rail.zoom_hint = false;
        }
        if !rail.editing {
            let change = match event {
                Event::Mouse(m)
                    if m.kind == MouseEventKind::Down(MouseButton::Left) && m.row == 0 =>
                {
                    layout
                        .zoom_at
                        .and_then(|x| usize::from(m.column).checked_sub(x))
                        .and_then(zoom::button)
                }
                Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                    KeyCode::Char(c) => zoom::shortcut(c),
                    _ => None,
                },
                _ => None,
            };
            if let Some(change) = change {
                rail.zoom_hint = zoom::apply(change).is_err();
                continue;
            }
        }
        let action = match event {
            Event::Resize(w, h) => {
                layout = Layout::new(w, h, zoom::available());
                last.clear();
                Action::Redraw
            }
            Event::Key(k) => rail.key(k, layout.page),
            Event::Paste(text) if rail.editing => {
                rail.edit(&text);
                Action::Redraw
            }
            Event::Mouse(m) => match m.kind {
                MouseEventKind::Down(MouseButton::Left) => rail.click(m.row.into(), layout),
                MouseEventKind::ScrollUp => rail.key(KeyEvent::from(KeyCode::Up), layout.page),
                MouseEventKind::ScrollDown => rail.key(KeyEvent::from(KeyCode::Down), layout.page),
                _ => {
                    dirty = false;
                    continue;
                }
            },
            _ => continue,
        };
        match action {
            Action::Quit => return Ok(()),
            Action::Refresh => {
                let _ = wake.try_send(());
            }
            Action::Open if layout.page > 0 && layout.width >= 4 => {
                if let Some(item) = rail.current() {
                    let key = item.key.clone();
                    match activate(&key) {
                        Ok(()) => {
                            activated = Some(Instant::now());
                            for item in &mut rail.items {
                                item.active = item.key == key;
                            }
                            rail.editing = false;
                            rail.query.clear();
                            rail.resume = Some(key);
                            rail.rebuild();
                            rail.error = None;
                            let _ = wake.try_send(());
                        }
                        Err(e) => rail.error = Some(format!("Open: {e}")),
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(group: &str, key: &str, active: bool) -> Item {
        Item {
            group: group.into(),
            key: key.into(),
            active,
            label: "queen".into(),
            state: "working".into(),
        }
    }
    fn key(r: &mut Rail, c: KeyCode) -> Action {
        r.key(KeyEvent::from(c), 10)
    }

    #[test]
    fn clicks_skip_headings_and_target_opaque_keys_after_grouping() {
        let mut r = Rail::default();
        r.replace(Ok(vec![
            item("A", "one", true),
            item("B", "two", false),
            item("A", "three", false),
        ]));
        let l = Layout::new(30, 10, true);
        let mut buf = Vec::new();
        r.draw(&mut buf, l).unwrap();
        assert!(String::from_utf8_lossy(&buf).contains("WORKING"));
        assert!(matches!(r.click(1, l), Action::Redraw));
        assert!(matches!(r.click(3, l), Action::Open));
        assert_eq!(r.current().unwrap().key, "three");
        assert!(matches!(r.click(4, l), Action::Redraw));
        assert!(matches!(r.click(5, l), Action::Open));
        assert_eq!(r.current().unwrap().key, "two");
        assert!(matches!(r.click(9, l), Action::Redraw));
    }

    #[test]
    fn typing_q_in_search_is_literal_and_stale_items_cannot_open() {
        let mut r = Rail::default();
        r.replace(Ok(vec![item("A", "one", true), item("B", "two", false)]));
        key(&mut r, KeyCode::Down);
        key(&mut r, KeyCode::Char('/'));
        assert!(matches!(key(&mut r, KeyCode::Char('q')), Action::Redraw));
        assert_eq!(r.query, "q");
        assert_eq!(r.current().unwrap().key, "two");
        r.replace(Err(io::Error::other("offline")));
        assert!(r.current().is_none());
        r.replace(Ok(vec![item("B", "two", false), item("A", "one", true)]));
        key(&mut r, KeyCode::Esc);
        assert_eq!(r.current().unwrap().key, "two");
        assert!(matches!(key(&mut r, KeyCode::Char('q')), Action::Quit));
    }

    #[test]
    fn compact_viewport_keeps_selected_pane_clickable() {
        let mut r = Rail::default();
        r.replace(Ok(vec![item("A", "one", false), item("B", "two", true)]));
        let l = Layout::new(12, 3, true);
        r.draw(&mut Vec::new(), l).unwrap();
        assert_eq!(l.zoom_at, None);
        assert!(matches!(r.click(1, l), Action::Open));
        assert_eq!(r.current().unwrap().key, "two");
        assert_eq!(fit("北\x1b\u{202e}z", 4), "北 z");
        assert_eq!(Layout::new(30, 8, true).zoom_at, Some(14));
    }
}
