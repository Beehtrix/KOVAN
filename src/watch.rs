//! Best-effort refresh hints for a sidebar running inside tmux 3.8a.
//! Snapshots remain authoritative. Polling covers rearm gaps, pane moves,
//! unsupported servers and output-only changes without watching every write.
use std::{
    io::Read,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use wait_timeout::ChildExt;

const CANCEL_CHECK: Duration = Duration::from_millis(75);
const COALESCE: Duration = Duration::from_millis(18);

pub struct Watch {
    cancel: mpsc::Sender<()>,
    worker: Option<JoinHandle<()>>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.cancel.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

// Only ever owns a command-line client started by this worker.
struct Client(Child);

#[derive(Debug, PartialEq, Eq)]
enum Wait {
    Completed,
    TimedOut,
    Cancelled,
    Failed,
}

impl Drop for Client {
    fn drop(&mut self) {
        // std::process remembers reaped children and never kills a reused PID.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Client {
    fn wait(&mut self, stop: &Receiver<()>, deadline: Option<Instant>) -> Wait {
        // Cancellation wins even if the renewal deadline just elapsed.
        // Once try_recv consumes it, the caller must never retry this wait.
        while matches!(stop.try_recv(), Err(TryRecvError::Empty)) {
            if deadline.is_some_and(|end| Instant::now() >= end) {
                return Wait::TimedOut;
            }
            match self.0.wait_timeout(CANCEL_CHECK) {
                Ok(Some(status)) if status.success() => return Wait::Completed,
                Ok(None) => continue,
                Ok(Some(_)) | Err(_) => return Wait::Failed,
            }
        }
        Wait::Cancelled
    }
}

fn tmux() -> Command {
    let mut cmd = Command::new(crate::core_path());
    cmd.arg("-N")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

fn numeric_id(id: &str, prefix: char) -> bool {
    id.strip_prefix(prefix).is_some_and(|n| {
        !n.is_empty()
            && (n == "0" || !n.starts_with('0'))
            && n.bytes().all(|b| b.is_ascii_digit())
            && n.parse::<u32>().is_ok()
    })
}

fn title_filter(anchor: &str, windows: &str) -> Option<String> {
    if !numeric_id(anchor, '%') {
        return None;
    }
    let ids: std::collections::BTreeSet<_> = windows.lines().collect();
    if ids.is_empty() || ids.iter().any(|w| !numeric_id(w, '@')) {
        return None;
    }
    let match_window = if ids.len() == 1 {
        format!("#{{==:#{{window}},{}}}", ids.first()?)
    } else {
        let group = ids.into_iter().collect::<Vec<_>>().join("|");
        format!("#{{m/r:^({group})$,#{{window}}}}")
    };
    Some(format!("#{{&&:{match_window},#{{!=:#{{pane}},{anchor}}}}}"))
}

fn resolve_filter(anchor: &str, stop: &Receiver<()>) -> Option<String> {
    let mut query = Client(
        tmux()
            .args(["list-panes", "-s", "-t", anchor, "-F", "#{window_id}"])
            .stdout(Stdio::piped())
            .spawn()
            .ok()?,
    );
    if query.wait(stop, Some(Instant::now() + Duration::from_secs(2))) != Wait::Completed {
        return None;
    }
    let mut window = String::new();
    query
        .0
        .stdout
        .take()?
        .take(4096)
        .read_to_string(&mut window)
        .ok()?;
    title_filter(anchor, window.trim_end_matches('\n'))
}

fn listen(anchor: &str, wake: SyncSender<()>, stop: Receiver<()>) {
    let mut filter = String::new();
    let mut renew = Instant::now();
    loop {
        // Resolve a new set of window IDs periodically, including after a join or move.
        if Instant::now() >= renew {
            let Some(updated) = resolve_filter(anchor, &stop) else {
                return;
            };
            filter = updated;
            renew = Instant::now() + Duration::from_secs(3);
        }
        let Ok(child) = tmux()
            .args(["wait-for", "-E", "-F", &filter, "pane-title-changed"])
            .spawn()
        else {
            return;
        };
        match Client(child).wait(&stop, Some(renew)) {
            Wait::TimedOut => continue,
            Wait::Cancelled | Wait::Failed => return,
            Wait::Completed => {}
        }
        if let Err(TrySendError::Disconnected(_)) = wake.try_send(()) {
            return;
        }
        // Animations can update the title every frame. A full wake channel
        // already has a refresh queued, and a burst needs only one hint.
        if !matches!(
            stop.recv_timeout(COALESCE),
            Err(mpsc::RecvTimeoutError::Timeout)
        ) {
            return;
        }
    }
}

pub fn start(anchor: &str, wake: SyncSender<()>) -> Watch {
    let (cancel, stop) = mpsc::channel();
    let worker = if numeric_id(anchor, '%') && std::env::var_os("TMUX").is_some() {
        let anchor = anchor.to_owned();
        thread::Builder::new()
            .name("kovan-titles".into())
            .spawn(move || listen(&anchor, wake, stop))
            .ok()
    } else {
        None
    };
    Watch { cancel, worker }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_is_local_and_excludes_the_sidebar() {
        assert_eq!(
            title_filter("%0", "@42").as_deref(),
            Some("#{&&:#{==:#{window},@42},#{!=:#{pane},%0}}")
        );
        for (pane, window) in [
            ("%0", "@"),
            ("%01", "@1"),
            ("@1", "%0"),
            ("%1}", "@1"),
            ("%1", "@4,#{pane}"),
            ("%1\n%2", "@1"),
        ] {
            assert!(title_filter(pane, window).is_none());
        }
    }

    #[test]
    fn matches_only_the_session_windows() {
        assert_eq!(
            title_filter("%3", "@0\n@2\n@2").unwrap(),
            "#{&&:#{m/r:^(@0|@2)$,#{window}},#{!=:#{pane},%3}}"
        );
    }

    #[test]
    fn invalid_anchor_disables_listener() {
        let (wake, _) = mpsc::sync_channel(1);
        assert!(start("bad", wake).worker.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn cancellation_at_the_renewal_boundary_is_terminal() {
        let (cancel, stop) = mpsc::channel();
        let mut client = Client(Command::new("/bin/sleep").arg("5").spawn().unwrap());
        let expired = Some(Instant::now());
        assert_eq!(client.wait(&stop, expired), Wait::TimedOut);

        // Match Watch::drop: one cancellation is queued and the sender stays
        // connected while the worker makes its decision about renewal.
        cancel.send(()).unwrap();
        assert_eq!(client.wait(&stop, expired), Wait::Cancelled);
        assert_eq!(stop.try_recv(), Err(TryRecvError::Empty));
        drop(cancel);
        assert_eq!(client.wait(&stop, expired), Wait::Cancelled);
    }

    #[cfg(unix)]
    #[test]
    fn dropping_watch_interrupts_and_reaps_an_idle_client() {
        let (cancel, stop) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let (finish, result) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut client = Client(Command::new("/bin/sleep").arg("5").spawn().unwrap());
            ready.send(client.0.id()).unwrap();
            finish.send(client.wait(&stop, None)).unwrap();
        });
        let watch = Watch {
            cancel,
            worker: Some(worker),
        };
        let pid = started.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_ne!(pid, 0);
        let before = Instant::now();
        drop(watch);
        assert!(before.elapsed() < Duration::from_secs(2));
        assert_eq!(result.try_recv().unwrap(), Wait::Cancelled);
        #[cfg(target_os = "linux")]
        assert!(!std::path::Path::new(&format!("/proc/{pid}")).exists());
    }
}
