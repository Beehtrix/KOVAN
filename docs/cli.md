[KOVAN](../README.md) / [Documentation](../README.md#documentation)

# CLI and JSON reference

Run `kovan --help` for the installed command set and `kovan --version` for the executable version. See [machine commands](machines.md) and [Flow](flow.md) for the 0.9 desktop candidate. Brackets indicate optional arguments. Use a real value wherever an example shows an uppercase placeholder.

## Address a server and session

```text
kovan [-L NAME | -S SOCKET] [-t SESSION] COMMAND
```

Put the socket before the session and both before the command. Use `-L` for a named server or `-S` for a socket path. Use the exact session name with `-t`. Session names accepted by KOVAN have 1–48 ASCII letters, digits, underscores or hyphens and cannot start with a hyphen. Pane IDs such as `%5` are scoped to one server. Always look them up again after restarting.

| Context | Example |
| --- | --- |
| Current tmux session | `kovan list` |
| Managed workspace from a second shell | `kovan -L kovan -t studio list` |
| Demo | `kovan -L kovan-demo -t demo inbox` |
| All sessions on one server | `kovan -L default inbox --all --json` |

Use `-t` with list, open, next, desk, board, task, lane, wait, inbox, handoff, accept, cancel, restore or history. History filters by the stored name. Use the session argument of start or remote for those commands.

## Sessions and navigation

| Command | Behavior |
| --- | --- |
| `kovan` | Open Home outside tmux or a sidebar inside it |
| `home [--groups FILE]` | Browse available workspaces and preview their panes |
| `home --groups FILE --json` | Print the grouped inventory once |
| `desk [--groups FILE]` | Read-only desktop. Use `desk --interactive` only on a personal unmanaged server. |
| `start [--detach] [NAME]` | Start or resume a session, default name main |
| `demo [--detach]` | Start local examples on a dedicated server |
| `open` | Add a sidebar to the targeted window if needed |
| `next` | Focus another blocked pane, falling back to a finished pane |
| `list` | Return non-sidebar panes as an array |
| `inbox [--all] [--json]` | Return attention items and counts. Choose either `--all` or `-t SESSION` |

List rows contain `id`, `name`, `window`, `agent`, `state`, `detail`, `active`, `task` and `lane`. The agent can be null. Detail explains a classification. Do not parse its wording as a stable state. The stored lane can be empty when the board is computing placement.

Inbox JSON contains `captured_ms` (Unix milliseconds), `scope`, `sessions`, `items`, `errors`, `complete`, `working`, `idle` and `unknown`. Pane items have a window, name and active flag. Handoff items have from, to and stage fields. Check the item kind before using an ID. Errors can coexist with useful rows. Incomplete reads return nonzero.

## Wait and report

```sh
kovan -L kovan -t studio wait %5 --until blocked,done --timeout-ms 30000 --json
```

Valid wait states are `working`, `blocked`, `idle`, `done`, `unknown` and `down`. Supply a comma-separated list without duplicates. The default budget is 30 seconds. A zero budget expires immediately. A retained exit can match down. A vanished pane is an error. An explicit wait for unknown can match a live pane whose state cannot be confirmed. Never interpret that match as permission to dispatch. The command observes a current state and can miss short-lived transitions between polls.

| Exit | Interpretation |
| ---: | --- |
| 0 | A requested state matched |
| 124 | Deadline expired or a tmux client timed out |
| 1 | Invalid input, missing target, identity change or another command error |

On a match or timeout, JSON includes `id`, `state`, `matched`, `timed_out` and `elapsed_ms`. Errors may have only stderr. Read the exit status before consuming the payload.

```sh
kovan report codex working
kovan report codex blocked
kovan report clear
printf 'Allow command?\n' | kovan classify --agent codex
```

Report from the calling pane. Valid signals are working, blocked, idle and done. They expire after 30 seconds. Classify accepts a UTF-8 screen of at most 1 MiB on stdin and an optional `--title TITLE` after `--agent NAME`. It prints a JSON object with state and detail.

## Tasks and journal

| Command | Effect |
| --- | --- |
| `board [--print]` | Interactive board or text summary |
| `task %ID TITLE` / `task --clear %ID` | Set a printable title of 1–120 characters or remove it |
| `lane %ID LANE` | Choose todo, doing, review, done or auto |
| `handoff %FROM %TO --note TEXT [--stage STAGE]` | Create a pending transfer with a printable note of 1–1000 characters |
| `accept ID` | Apply the title to the bound, unassigned destination |
| `cancel ID` | Close an open request without clearing any pane |
| `history [ID]` | Read recorded handoffs, even offline |
| `restore ID %TO` | Create a new linked record and apply a saved title to an empty pane |

Append `--json` last to journal commands. Mutations print one record. History prints an array, even with an ID. Stages are discover, build (default), verify and decide. A proposed source task cannot end in a semicolon. The journal contains notes. Avoid publishing its output. See [recovery](troubleshooting.md#interrupted-handoff).

## Machine endpoints

| Command | Effect |
| --- | --- |
| `machines FILE [--json]` | Read configured endpoints concurrently. JSON includes a complete flag, machine status and full target keys |
| `desk --machines FILE [--mesh]` | Keep a single rail across endpoints. Opt into an additional read-only roster with --mesh |
| `roster [--json]` | Read an installed mesh-list without selecting a pane |
| `transfer FILE FROM TO --id REQUEST --note TEXT [--stage STAGE]` | Propose a title and note across endpoints. Confirm delivery through the destination receipt |

[Configuration, target syntax and recovery](machines.md)

## Offline snapshots

```sh
umask 077
kovan -L kovan inbox --all --json > studio.json
kovan -L default inbox --all --json > lab.json
kovan fleet studio=studio.json lab=lab.json
kovan fleet studio=studio.json lab=lab.json --html > overview.html
```

This example assumes both named servers exist. Alternatively, export on separate hosts and transfer the snapshots yourself. Inspect each export's exit status before combining. Use 1–64 distinct host labels following the session naming rules and regular files of at most 4 MiB each. Fleet cannot check the identity of the source. Age uses the exporting and reading clocks. Regenerate the HTML to refresh it. An incomplete snapshot makes the combined command return nonzero.

## Optional tools

- `review` shows the tracked working diff. Use `review --staged` for the index. With a configured GitHub CLI use `review --prs` or `review --pr N`, optionally followed by `--repo OWNER/REPO`.
- `browse [URL]` launches the optional Linux GTK and WebKit companion. The navigation policy accepts HTTPS and loopback HTTP.
- `remote [--print] HOST [NAME]` uses SSH and the remote KOVAN executable. The print option only displays the proposed command.

See [data handling](architecture.md) before sharing JSON, screenshots or exports.

## Activity and the read-only desk

The single-server desk uses one lock per user runtime directory and tmux server. A live preview attaches read-only with ignore-size. With no ordinary sizing client, KOVAN lists terminals without attaching. This avoids resizing detached sessions on launch. Recheck dimensions if the last ordinary client leaves during a preview. Run `kovan -S PATH desk --groups FILE --monitor` for a rail that never attaches. Keep one managed preview per server. Machines configured for individual use still have their own interactive SSH path.

To report a background workload, publish one private JSON object at an absolute path supplied in `KOVAN_ACTIVITY_FILE`. An installed build can instead read `lib/kovan/activity.toml` under its installation prefix, with two absolute string fields, `socket` and `file`. Its policy applies only to the matching socket. A fresh observation uses a Unix timestamp in seconds, the exact socket, and a list of unique session/window pairs with nonnegative job counts up to 40. For example, the following snapshot is intentionally expired.

```json
{"observed_at":1,"socket":"/example/server.sock","seats":[{"session":"studio","window":"review","jobs":1}]}
```

- `state` combines evidence for list, board, inbox, wait and the rail. Any active background work overrides an otherwise idle or done pane. Blocked and down retain priority. `pane_state` preserves the terminal reading. Check `state_source`, `state_reason`, `activity_observed_at`, `job_count` and `activity_status` for the reason. Missing counts are distinct from zero.
- An explicitly configured observation must match the socket and be at most 30 seconds old. A missing worker or unavailable feed vetoes an idle assignment. A title without a matching ready prompt is inconclusive. Scroll indicators require returning to the bottom before considering the pane ready. A missing or stale feed cannot authorize work.
- `roster --local --json` additionally reports unregistered local windows named with a T, number, hyphen and codename. They have `registered=false` and `agent_ready=false`. The optional `codename` in list is a display label. It grants no rights.
- `list` and `inbox` use the current session unless selected explicitly. `inbox --all --stale` shows pending handoffs at least four hours old. The age in milliseconds and `needs_review` flag are advisory. KOVAN never silently deletes or accepts an old request.
