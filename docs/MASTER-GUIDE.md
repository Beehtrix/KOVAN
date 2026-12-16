[KOVAN](../README.md) / [Roadmap](ROADMAP.md) / [Backlog](BACKLOG.md) / [Machines](machines.md) / [Evidence](comparison.md)

# KOVAN master guide

**Product decision.** Keep a live terminal within reach of the operator, show which agent needs a decision, and move work without silently submitting a prompt. A useful first run requires no provider, cloud account or global hook.

## Personal desktop scope

Use the [machine desk](machines.md) for a live terminal and [Flow](flow.md) to coordinate tasks. They operate independently of a paid service, enterprise registry or phone. An optional integration must preserve that separation. See [desktop evidence](competition.md) for the measured limits.

## The operator loop

```text
             Local server ──────┐
             SSH endpoint ──────┼──→ Inventory per machine ──→ Left rail
             Optional roster ───┘          read only              │
                                                        explicit selection
                                                                 ↓
Operator keyboard ──→ Right PTY ──→ KOVAN attachment ──→ Source tmux session

Legacy title handoff → pending record → human acceptance → title
Flow → waiting → recorded → seen → accepted → started → question or result → review
```

The roster cannot be used as a terminal address. A machine can be unavailable without invalidating the others. On a switch, only the disposable display client changes. The source server owns the processes. The operator remains responsible for reviewing prompts and deciding whether an agent should act.

## What to learn from each project

| Project | Strength worth preserving | KOVAN decision | How to check it |
| --- | --- | --- | --- |
| tmux | Long-lived PTYs, splits, scripting | Build the pinned C core. Keep application policy in Rust | Disconnect, reconnect and confirm the source survives |
| Herdr | Compact attention, saved machines, prompt awareness | Adapt the existing detector. Keep each machine independent in the rail | Take one server offline and keep using another |
| cmux | Fast navigation, notifications, embedded review | Keep focus visible, separate current state from unread history, provide keyboard navigation | Focus two different panes with the same local ID |
| Orca | Work organization, review flow, host continuity | Pair a board with an explicit handoff journal and retain context after server exit | Restore a title and trace its parent, without claiming a full agent resume |
| T3 Code | Linked environments, delegated work and actionable threads | Route explicit task metadata between endpoints with a destination receipt | Retry one request, reject conflicting reuse and require operator acceptance |

The [evidence matrix](comparison.md) links to the original sources. This table records design choices. The [source inventory](../THIRD_PARTY.md) records actual upstream code. No new upstream code was imported for the 0.8 workflow. Evaluate future reuse at the specific file and revision, record modifications, check transitive dependencies and carry the applicable license and notices. A repository label alone is insufficient.

## What an agent terminal must get right

1. **Identity.** Never choose a target by label alone. Machine, server lifetime, session, window, pane and process identify the selection.
2. **Input ownership.** Only the operator types into the attached terminal. Preview, inventory and transfer have no authority to type into a pane.
3. **Evidence.** Working, blocked, done, idle, down and unknown are different states. A roster's ready flag is a different signal. No badge proves that a task passed.
4. **Recovery.** Reconnect an existing process where possible. Otherwise make the loss explicit and allow an operator to recover a title or a note.
5. **Independent failure.** Keep healthy endpoints visible while an unavailable one retries. Avoid automatic failover of keyboard input.
6. **Interoperability.** Keep protocol versioning, bounded waits, explicit JSON and a working local mode. No proprietary component is necessary to install KOVAN.
7. **Usability.** Test first-run installation, keyboard, mouse, readable text, compact layouts and actual input on disposable terminals.

## Evidence discipline

Use [the validation checklist](testing.md) before changing a claim. Keep repository evidence, local reproduction, a network test and independent human feedback separate. Measure attention latency, false signals, wrong-target input, disconnect recovery and installation success alongside the 20 coverage checks. Record sample count and environment before comparing performance. Update the [roadmap](ROADMAP.md) whenever a check moves from planned to verified.
