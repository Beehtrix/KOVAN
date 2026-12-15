[KOVAN](../README.md) / [Documentation](../README.md#documentation)

# Troubleshooting

Before changing a running session, check `kovan --version`, the socket, the exact session name and the pane ID. From a second shell, use `kovan -L kovan -t studio list` for a managed session named studio. Use `-L default` for an ordinary default server. Keep the output private if it contains real project names.

## I can see a terminal but cannot type

1. If the view says preview, **Enter** or **o** opens the interactive client. Preview intentionally ignores ordinary typing.
2. In desk, **F10** returns to the right terminal. **F9** focuses the rail. In the sidebar, **▌** marks the selection and **▸** marks the active terminal. The arrow disappears when the sidebar has focus. Press **Enter** once to open a selected result, **Tab** to return to the previous terminal or **Esc** to dismiss search or help. If the previous terminal disappeared, choose another explicitly.
3. If the source pane is in tmux copy mode, leave that mode using your configured binding. A retained pane marked down has no running process to receive input.
4. A demo example responds to its own keys. Use an ordinary shell to test text entry. Do not type a diagnostic command into a real agent prompt.

## The sidebar disappears

Home uses an attached client directly when the terminal is too narrow for desk. Widen to at least 60 columns and run `kovan -L default -t studio desk` for a matching source. A window sidebar opened by `kovan open` belongs to that window. Use desk when you want one rail across source windows. In a demo, **Tab** can reopen its sidebar.

## Text is too small

Use the terminal's native text zoom first. In GNOME Terminal try **Ctrl + plus**, **Ctrl + minus** and **Ctrl + 0**. Optional on-screen controls require a compatible local X11 window and enough columns. Keyboard bindings and display scaling vary by desktop. The center **Reset** button restores the normal font size. An inherited SSH connection can hide these controls even on a local display. Press **+**, **-** or **=** in the sidebar or desk rail outside search to show the native shortcuts when window controls are unavailable.

## An active agent looks idle or unknown

Check for copy mode, a wrapper process or a stale report. A fresh report overrides screen detection for 30 seconds. Use `kovan report clear` inside the reporting pane to remove it. Reproduce with a small redacted screen and `kovan classify --agent codex` on stdin. If needed, set an [explicit label](../README.md#start-with-the-terminal-you-know) and remove it when switching tools.

## Wait or inbox returned an error

Exit 124 from wait means a timeout. Check for a valid state and increase the budget only if the target is still correct. A vanished pane is an error, while a dead pane retained by tmux can match down. If a pane moved, list it again. Avoid retrying against a recycled ID. For inbox inspect `complete` and `errors` before acting on a partial result.

## Interrupted handoff

Read `kovan history ID` first. If the record says assigning, inspect the bound destination. Retry `kovan accept ID` on the original session only when the destination and title agree with the proposal or the destination is empty. A successful acceptance cannot be repeated. A different task blocks the update. Keep it in place until the operator resolves the conflict.

If the server disappeared, use bare `kovan cancel ID` to close an obsolete open request. Use `kovan restore ID %7` on a new, unassigned target to restore a recorded title. Cancellation never removes an already-written task. History filters by the recorded session name, including after a rename.

For a permissions or malformed JSON error, preserve the original journal and stop writing until it can be recovered. Inspect the [state location and expected modes](architecture.md#what-persists). Do not post the file in a public issue.

## Build, browser or remote problems

| Symptom | First check |
| --- | --- |
| Missing KOVAN tmux core | Run `make core` and verify the relative [binary layout](getting-started.md#build-a-matching-pair) |
| Offline dependency failure | Populate the Cargo cache once with `cargo fetch --locked` |
| Server protocol error | Check the target server version and socket. Leave active sessions intact |
| No sessions visible | Verify the server name and any custom `TMUX_TMPDIR` used at launch |
| Browser cannot open | Check the Linux display, GTK and WebKit packages in the [browser guide](../README.md#preview-a-local-app) |
| SSH fails | Inspect `kovan remote --print HOST` and confirm the remote KOVAN pair is on the remote PATH |
| Snapshot rejected | Check file size, JSON completeness, unique labels and the originating KOVAN version |

[Report a reproducible issue](https://github.com/umitkacar/KOVAN/issues) with a disposable example, or follow the [private reporting instructions](../SECURITY.md).
