[KOVAN](../README.md) / [Documentation](../README.md#documentation) / [Getting started](getting-started.md)

# The desk

> [!IMPORTANT]
> **Shared tmux server?** Use `kovan -S /absolute/socket desk --groups teams.toml --monitor` with your own socket path and groups file. This mode never attaches. In alpha.2 an attached read-only desk can interrupt input from other tools. See [issue #17](https://github.com/umitkacar/KOVAN/issues/17). The offline demo uses a private server.

The desk is KOVAN's desktop view: a narrow **rail** on the left that lists every pane on a tmux server, and a **live tmux client** on the right. Select a pane in the rail and the right side switches to it. The rail never moves, so you always see which agents are working, waiting or finished.

**The desk is read-only by default.** The right side shows the selected pane live, ignores typing and requests the tmux `ignore-size` flag. Add `--interactive` to type there, on a server that only you use.

```text
┌─────────────────────────────┬────────────────────────────────────────┐
│ ⬢ KOVAN   4 panes           │                                        │
│▍ Frontend                 2 │                                        │
│▌▶ design       ●   BLOCKED  │  the selected pane, live               │
│   docs         ●      DONE  │  (read-only unless --interactive)      │
│▍ Backend                  2 │                                        │
│   api-tests 1 JOB ● WORKING │                                        │
│   shell 4      ●     SHELL  │                                        │
│ Read only · F9 Menu · / Find│                                        │
└─────────────────────────────┴────────────────────────────────────────┘
```

**▌** marks the rail selection. **▶** marks the pane shown on the right. A group heading shows its pane count. A **JOB** badge counts background jobs reported by an [activity feed](cli.md#activity-and-the-read-only-desk).

## Which desk do I want?

| You want | Command | Notes |
| --- | --- | --- |
| One rail across the sessions of one tmux server, read-only | `kovan desk` | Uses the `default` tmux server unless you pass `-L` or `-S` |
| The same, and type on the right | `kovan desk --interactive` | Only on a personal server. Refused on a socket managed by an activity feed |
| The same, for a named server | `kovan -L kovan desk` | `kovan` is the server used by `kovan start` |
| Start on a particular session | `kovan -L kovan -t studio desk` | The rail still lists every session on that server |
| The rail ordered and labelled by team | `kovan desk --groups teams.toml` | See [Groups file](#groups-file) |
| One rail across several machines | `kovan desk --machines machines.toml` | See [Machine desk](#machine-desk) |
| Watch without a terminal on the right | `kovan -S SOCKET desk --groups FILE --monitor` | See [Read-only monitor](#read-only-monitor) |

`kovan home` also uses the desk: when you open a pane from Home in a window at least 60 columns wide, Home starts a read-only desk for it. Panes on the `kovan` and `kovan-demo` servers, and any pane opened from a narrower window, attach directly instead, for typing, unless an activity feed manages that socket.

## Start a desk

Requirements:

- A regular terminal, **outside tmux**. Desk refuses to nest inside another tmux client.
- At least **60 columns**. The rail takes one third of the width, between 21 and 38 columns, and follows the window when you resize or maximize it.
- At least one live pane on the server. The desk opens on the active pane, or the first live pane.
- No other desk of yours on the same tmux server. A second one fails with `A KOVAN desk is already open for this server`.

```sh
kovan desk
kovan -L kovan desk --groups teams.toml
kovan -S /path/to/socket desk
kovan -L kovan desk --interactive --groups teams.toml   # options in this order
```

The desk runs in its own private, short-lived tmux server. The right side is a tmux client attached to your source server with `ignore-size`, so the agent keeps its own PTY and your window sizes stay as they are. No pane is moved, restarted or reparented, and no keys are replayed. Closing the desk leaves every source session running.

| Mode | Right side | Typing on the right |
| --- | --- | --- |
| `kovan desk` and another ordinary client is attached to the server | Read-only client (`attach-session -r`) | Ignored |
| `kovan desk` and nobody else is attached | Nothing. Only the rail is shown, like the [monitor](#read-only-monitor), so a detached session is never resized | — |
| `kovan desk --interactive` | Normal client | Goes to the pane |

`--interactive` is refused with `Managed desks are read-only. Use the authorized input client.` when an [activity feed](cli.md#activity-and-the-read-only-desk) manages the source socket.

## Use the desk

| Key | Where | Action |
| --- | --- | --- |
| **F9** | Anywhere | Focus the rail |
| **F10** | Anywhere | Focus the terminal on the right |
| **↑ ↓** or **j k**, mouse wheel | Rail | Move the selection |
| **Enter** or click a row | Rail | Show that pane on the right and focus it |
| **/** | Rail | Search group names, labels and states. **Esc** clears |
| **r** | Rail | Refresh now |
| **q** or **Ctrl-c** | Rail | Close the desk. When you came from Home, you return to Home |

The full list, including paging and text size, is in [Keyboard reference](keyboard.md#desk-rail).

The rail refreshes every two seconds. With `--interactive`, typing on the right goes to the attached terminal exactly as in any tmux client, and the source server's own prefix key (usually **Ctrl-b**) still works there. In the read-only desk the right side ignores typing. The desk's private server has no prefix of its own.

Things to know:

- Switching panes changes the window selection of the source session. Other clients attached to the same session see that change.
- A pane in copy mode cannot be opened. Leave copy mode in its own window first.
- If the right-hand client goes away (for example, its session is closed), the local desk closes. The machine desk keeps its rail instead, and you choose another row explicitly. Neither desk moves your keystrokes to a different pane by itself.
- The groups file is read once when the desk starts. Reopen the desk after editing it.

## States

Every rail row ends with a state. Sidebar and Home use the same states, with the same meaning.

| State | Meaning | What to do |
| --- | --- | --- |
| **WORKING** | The agent reported activity, or its screen matches an activity rule | Leave it alone |
| **IDLE** | A ready signal matched: the agent is waiting for a new prompt | Give it work |
| **DONE** | The agent reported completion, or the screen shows an explicit completion marker | Review the result |
| **BLOCKED** | A prompt, approval or question is waiting for input | Open it and answer |
| **UNKNOWN** | A recognized agent, but its state could not be established: copy mode, an unreadable screen or no matching rule | Open it and look |
| **SHELL** | No known agent was identified in the pane | Nothing, or [label the pane](#label-a-pane) if an agent runs behind a wrapper |
| **DOWN** | tmux kept the pane after its process exited | Restart or close it |

How a state is chosen, in order:

1. A pane whose process exited and that tmux retained is **DOWN**.
2. A fresh report from `kovan report AGENT STATE`, run inside that pane, wins for 30 seconds.
3. Without a fresh report, a pane in copy mode is **UNKNOWN** (or **SHELL** if no agent is known).
4. Otherwise KOVAN reads the visible screen of a recognized agent and applies its detection rules.
5. If an [activity feed](cli.md#activity-and-the-read-only-desk) is configured, background jobs for the pane's window turn any state except **BLOCKED** and **DOWN** into **WORKING**, and an **IDLE** pane without a fresh entry in the feed becomes **UNKNOWN**.

Markers in the rail, for a recognized agent: `◇` before the name means the feed has no entry for its window, `?` before the name means the feed is unavailable or stale, and `?` after the name means an idle title without a confirmed empty composer. The bottom line explains the selected marker.

A state is a navigation hint. It does not prove that work succeeded, and a quiet shell is not proof of completion. The machine desk adds two rail states of its own: **OFFLINE** (the machine could not be reached) and **EMPTY** (reached, but no panes).

### Label a pane

If an agent runs under a wrapper that hides its process name, set the provider and a label on the pane before launching it:

```sh
tmux set-option -p @kovan-agent codex
tmux set-option -p @kovan-name reviewer
```

Remove them when you switch tools: `tmux set-option -pu @kovan-agent` and `tmux set-option -pu @kovan-name`.

## Groups file

A groups file arranges the rail into named teams without renaming, moving or restarting anything. It is TOML with one `[[group]]` table per group.

| Key | Required | Meaning |
| --- | --- | --- |
| `name` | Yes | Heading shown in the rail. Must be non-empty, unique in the file and free of control characters |
| `session` | Yes | Exact tmux session name to take panes from |
| `windows` | No | Exact tmux window names, in display order. Omit to take every remaining pane of the session |

Any other key is rejected. The file must be at most 256 KiB.

### Full example

```toml
# teams.toml: keep it outside the project if names are private.

# Two windows of the "studio" session, design first.
[[group]]
name = "Frontend"
session = "studio"
windows = ["design", "accessibility"]

# Named windows of the same session.
[[group]]
name = "Backend"
session = "studio"
windows = ["api", "tests"]

# Everything left in "studio": shells, scratch windows.
[[group]]
name = "Studio, other"
session = "studio"

# A whole second session under one heading.
[[group]]
name = "Release"
session = "release"
```

```sh
kovan -L kovan desk --groups teams.toml
kovan -L kovan home --groups teams.toml --json   # check the grouping once, as JSON
```

Matching rules:

- Groups are applied in file order. Each pane appears once, in the first group that matches it.
- `windows` matches the window **name**, not its index. Panes are ordered as the names are listed.
- A group with no `windows` takes all panes of its session that earlier groups did not take.
- A group that matches no pane is hidden.
- Panes that no group matches are still listed, under their session name.

If the file is invalid, the desk does not start and prints one of the errors in [Troubleshooting](troubleshooting.md#groups-file-errors).

## Machine desk

`kovan desk --machines FILE` shows one rail across several endpoints: local tmux servers, Unix sockets and SSH hosts listed in a machines file. The rail groups rows as `machine · session`. An unreachable machine stays listed as **OFFLINE**. Add `--mesh` to append a read-only roster from an installed `mesh-list` command. Roster rows cannot be opened.

```sh
kovan desk --machines machines.toml
kovan desk --machines machines.toml --mesh
```

Keys are the same as the local desk. A machine pane opens for typing, unless an activity feed manages that endpoint's socket, in which case it attaches read-only. The machines file format, SSH setup and cross-machine task proposals are in [Machine desk](machines.md).

## Read-only monitor

```sh
kovan -S /path/to/socket desk --groups teams.toml --monitor
```

The monitor shows the grouped rail for one server without attaching a terminal on the right, for example on a wall display that should never accept typing. It needs `-S` with a socket path and a groups file, in this order. It does not need 60 columns and takes no desk lock. Selecting a row does not open it. Search, scrolling, **r** and **q** work as usual, and the bottom line reads *Read only*.

The plain `kovan desk` falls back to the same rail-only view when nobody else is attached to the source server.

## Related

- [Keyboard reference](keyboard.md) for every key on every screen
- [Workflows](workflows.md) for running tasks across the panes you see in the rail
- [Troubleshooting](troubleshooting.md#the-desk-does-not-start) when the desk refuses to open
