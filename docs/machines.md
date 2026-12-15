[Master guide](MASTER-GUIDE.md) / [Roadmap](ROADMAP.md) / [CLI](cli.md)

# Live machine desk · 0.9 candidate

Keep the left rail visible while opening a real interactive terminal on the right. A configuration lists the only endpoints KOVAN should query. Polling starts when you explicitly open the desk or run a machine inventory. No model API, always-on KOVAN service or account is required.

## Install

Use the [build prerequisites](getting-started.md#build-a-matching-pair) in a checkout containing the 0.9 candidate. Run from a regular shell outside tmux.

```sh
cargo fetch --locked
make install
export PATH="$HOME/.local/bin:$PATH"
kovan --version
```

The default user prefix is `~/.local`. To install alongside another version, run `make install PREFIX="$HOME/.local/kovan-09"` and put that prefix's bin directory on PATH. Keep the executable in `bin/kovan` and the matching tmux binary in `lib/kovan/tmux`. The installer refuses an unrelated or different file and accepts an identical pair. No shell startup file is changed.

## Start locally

Run the following once in a new test environment. Reserve these two server names for this exercise. Save the example configuration as `machines.toml` in a private directory.

```sh
kovan -L desk-a start --detach studio
kovan -L desk-b start --detach studio
```

```toml
[[machine]]
name = "east"
server = "desk-a"

[[machine]]
name = "west"
server = "desk-b"
```

```sh
kovan machines machines.toml
kovan machines machines.toml --json
kovan desk --machines machines.toml
```

Start with at least 60 columns. **F9** focuses the rail. Search for a label or machine with **/** and press **Enter**. **F10** returns to the right side. Use **q** in the rail to exit. A switched attachment leaves the source session running. Pressing a key inside the attached terminal sends normal input to that terminal. Use a disposable shell to check your selection before running a command.

An unavailable endpoint stays listed. The desk refreshes endpoints independently. After a disconnect, select an available row explicitly. It never routes keystrokes to the next host by itself. Reopen the desk to read a changed configuration.

## Connect an SSH host

Install the same candidate on the remote machine. Make `kovan` available on its non-interactive PATH and start the intended workspace there. Use an existing trusted SSH alias with non-interactive login already configured. The optional environment variable `KOVAN_SSH_CONFIG` selects a trusted, absolute SSH configuration path. Do not point it at a configuration supplied by someone else.

```toml
[[machine]]
name = "build"
ssh = "build-box"
server = "kovan"
```

Add this stanza to your configuration only when the host is ready. A server name defaults to `kovan`. For a local Unix socket use `socket = "/absolute/path/to/socket"` instead of server or ssh. Use 1–16 named endpoints, with unique names and routes. Labels use up to 48 ASCII letters, digits, underscores and hyphens and cannot start with a hyphen.

SSH commands use batch mode. There is no interactive password prompt in the rail. Inventory and task proposals use a non-interactive stream. The selected attachment gets a PTY. Check network access and the remote installation with the host operator before enabling it. Two local source servers exercise the same routing logic, but do not test a real network or remote OS.

## Propose a task across endpoints

Use the two local example servers above. Read the actual pane IDs from `kovan -L desk-a -t studio list` and `kovan -L desk-b -t studio list`. The following example assumes the source pane is %0. Replace it if different.

```sh
kovan -L desk-a -t studio task %0 "Check checkout rounding"
kovan machines machines.toml
kovan transfer machines.toml FROM TO --id review-01 --note "Compare cart and receipt" --stage verify
```

Replace FROM and TO with **the full first-column targets** printed by machines, for example `east/123.1700000000.0.0.0.456`. Each target binds the chosen host label to server PID, server start time, session, window, pane and process. Re-list after any move or restart. The source must have a task and the destination must be empty. The note travels in the JSON request body. Keep sensitive data out of arguments, notes and titles.

The receipt contains a destination journal ID. On the destination, check the request and decide whether to accept. For the local example use

```sh
kovan -L desk-b -t studio inbox
kovan history ID
kovan -L desk-b -t studio accept ID
```

A pending receipt means the proposal was stored. Acknowledgement does not run an agent. Acceptance writes a title only. To decline, use `cancel ID` in the same destination context. A repeated request with identical content and the same origin and request ID returns the recorded state. Reusing that identity with different content fails. Use a new ID for each new task. If acknowledgement is lost, inspect destination history before retrying. Machine names describe operator configuration and do not authenticate a sender.

## Optional roster

With an existing local `mesh-list` CLI on PATH, run `kovan roster --json` or `kovan desk --machines machines.toml --mesh`. The adapter reads only the roster command's JSON output. It retains name, role, terminal backend, liveness and readiness. A roster row is read-only. Ready does not imply idle, and a label cannot be used as an attachment or transfer target. No controller, private bridge or tunnel code ships with KOVAN.

## Failure semantics

- `machines --json` with a file argument reports one result per configured name. Check `complete` and each `online` flag. A partial result exits nonzero.
- Inventory reads have a time budget. A failed route can mean network loss, unsupported protocol, missing binary or absent server. Treat it as unavailable, not as a dead agent.
- `fleet` combines saved inbox files. It never updates them. The live command is `machines FILE`.
- Existing attached clients can see window selection changes on a shared source session. Review [data handling](architecture.md) before sharing a workstation or exporting results.

## Remote installation paths

When the SSH login does not have the user prefix on PATH, set `program = "/opt/tools/bin/kovan"` in that machine's trusted configuration. This optional field is restricted to an absolute path ending in `/kovan`, with ASCII letters, digits, underscores, hyphens, periods and slashes. Dot path components are refused. Keep the matching tmux binary under the same prefix. User task content is carried on standard input.

[Network validation](network-test.md) · [Remote project coordination](flow.md#one-coordinator-from-another-desktop)
