[KOVAN](../README.md) / [Documentation](../README.md#documentation)

# Architecture and data handling

KOVAN builds a Rust client and a tmux C executable. The client resolves the core relative to its own executable. A system tmux server can own existing sessions when its protocol is compatible. KOVAN-managed sessions use a separate named socket by default.

```text
Terminal keyboard and mouse
  ├─ Home → preview or desk → attached tmux client → source pane
  └─ Sidebar → select a pane in the source session

tmux inventory → pane reports and screen classification → list / sidebar / board
                                                          └─ inbox → fleet
Operator proposal → local journal → explicit acceptance → pane task title
```

## Who owns what

| Component | Responsibility |
| --- | --- |
| [Core](../vendor/tmux) | PTYs, processes, sessions, windows and attached clients |
| [Transport](../src/mux.rs) | Inventory, exact targets, bounded client queries and command dispatch |
| [Desk](../src/mux/home/desk.rs) and [rail](../src/rail.rs) | A separate display keeps navigation visible while switching the attached client |
| [Event watcher](../src/watch.rs) and [cache](../src/mux/cache.rs) | Refresh on title changes and reuse recent classifications when identity and screen generation still match |
| [Detector](../src/detect) | Agent recognition and status rules adapted from Herdr |
| [Journal](../src/mux/journal.rs) | Local metadata and acknowledgement of explicit handoffs |
| [Flow](flow.md) | One per-user coordinator, read-only interactive desk and a bounded inventory worker |
| [Wait](../src/mux/wait.rs) | Observe one pane until a named state matches or the time budget ends |
| [Inbox](../src/mux/inbox.rs) and [fleet](../src/mux/fleet.rs) | Read attention, then combine snapshots from files |

## Reading a status

A retained dead pane reports down. Otherwise a valid pane report takes precedence for 30 seconds. Without a fresh report, copy mode suppresses screen classification. For recognized agents KOVAN reads visible pane output and applies the [local manifests](../src/detect/manifests). Unrecognized or unreadable input can result in unknown. A quiet shell is not proof of completion.

The classification cache stores the result and lookup metadata rather than screen text. The sidebar tracks unread transitions within that view. A new inbox command observes the current state and open requests. Its results can differ from a sidebar's unread list. A board lane is independent of both.

## What persists

| Data | Location and lifetime |
| --- | --- |
| Pane labels, manual lane and task title | tmux options on the source pane |
| Report | Pane option with a 30-second validity window |
| Unread indicator | Memory of one sidebar instance |
| Handoffs | User state directory, independent of tmux server lifetime |
| Project tasks, evidence references, messages, cursors, workers and quiet hours | Private user state directory, `flow-v1.json` |
| Grouping | The TOML file supplied to Home or desk |
| Snapshot and HTML | Files created by the operator through shell redirection |

The journal lives at `$XDG_STATE_HOME/kovan/handoffs.json` when XDG_STATE_HOME is absolute, otherwise under `$HOME/.local/state/kovan`. The directory is private (0700) and the journal is plain text (0600). KOVAN serializes changes on a directory lock and replaces the journal through a temporary file. The file and tmux are separate systems. A durable assigning phase allows a retry when assignment was interrupted.

A pending record binds the server PID and start time, session, window, destination pane and process ID. The client rechecks membership and uses a no-overwrite option before recording success. A restored title gets a new record with a parent ID. A restored pane never inherits another agent's conversation.

## Sharing and connectivity

An interactive terminal accepts the operator's typing. Preview, wait and inbox do not submit prompts. Handoff writes task metadata after approval. The demo uses offline examples. Optional GitHub review, SSH and opening websites can make network requests. KOVAN does not require API keys for its core.

Screen text may be visible in previews. Journal notes and task titles can also appear in shell history. Fleet excludes notes and pane transcripts, but host labels, task titles and session names may be sensitive. Inspect any file before sharing it. For private reporting follow [SECURITY.md](../SECURITY.md). For upstream origins see [THIRD_PARTY.md](../THIRD_PARTY.md).
