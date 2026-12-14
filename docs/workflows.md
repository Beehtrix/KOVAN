[KOVAN](../README.md) / [Documentation](../README.md#documentation)

# Run a review across different agents

The roles below are an example. KOVAN moves explicit task metadata. You choose the tools running in each pane, enter any prompts yourself and decide when the work is complete.

| Stage | Responsible party | Useful output |
| --- | --- | --- |
| `discover` | Researcher | Reproduction, constraints and open questions |
| `build` | Implementer | Change, tests and known risks |
| `verify` | Independent reviewer | A repeated check on the same change |
| `decide` | Operator | Accept, ask for changes or stop |

## Identify the right panes

In a new terminal run `kovan start studio`. Create another shell window with **Ctrl-b c**. In a separate regular shell use the same socket and session throughout the exercise.

```sh
studio() { kovan -L kovan -t studio "$@"; }
studio list
studio board --print
```

Replace `%2` and `%5` below with the actual, distinct pane IDs in the list. Both must be live and outside copy mode. The destination must have no task title. A board card may show a fallback name even when its task field is empty.

## Propose the review

```sh
studio task %2 "Verify checkout rounding"
studio lane %2 review
studio handoff %2 %5 --note "Compare the cart and receipt totals" --stage verify --json
studio inbox
```

Copy the returned ID. The source keeps its task, and the destination is unchanged until acceptance. The note is visible in history. Keep private data out of notes and command arguments.

```sh
studio history ID
studio accept ID
studio board --print
```

Replace `ID` with the value you received. To decline a pending request, use `studio cancel ID` instead of accepting. After acceptance, select the destination, supply the relevant input and review its output. Acceptance does not send a message or certify completion.

## Wait for a decision

```sh
studio wait %5 --until blocked,done --timeout-ms 30000 --json
```

A blocked result means the operator should inspect the pane. Done is a signal to review the evidence. An ordinary shell may report unknown and time out. To exercise explicit reporting with a real integration, run `kovan report codex working` from its own pane. Refresh the signal within 30 seconds or clear it with `kovan report clear`. Never report a state on behalf of a pane you have not inspected.

## Reconnect or recover

If the original session is still running, `kovan start studio` reconnects. If the server exited, inspect `kovan history ID`, create a fresh session, identify an empty pane and use `studio restore ID %7` with that new ID. The new record links to the old one. KOVAN restores the task title only. Reopen the project and resume your provider separately.

## Review and share the result

Run `kovan review` from the project directory, or `kovan review --staged` for staged changes. Use `kovan review --prs --repo OWNER/REPO` for the optional GitHub view. After review, use `studio lane %5 done` or `studio lane %5 auto`. Lanes do not change the agent's actual state.

For a read-only summary of several machines, [export a snapshot](cli.md#offline-snapshots) on each host. For live access use `kovan remote --print build-box studio` to inspect the proposed SSH command, then `kovan remote build-box studio` to run it. The remote host needs a working KOVAN installation.
