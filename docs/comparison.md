[KOVAN](../README.md) / [Documentation](../README.md#documentation)

# Which workspace fits your workflow?

**[Current desktop comparison · 15 December 2026](competition.md)** · [KOVAN 0.9 two-computer trial](competition.md#two-computer-trial) · [Performance test plan](competition.md#how-to-measure-a-lead)

**Historical snapshot · 14 December 2026** · [Summary](../README.md#compare-workspaces) · [Offline comparison](compare.html)

Start with the task you care about. A developer already running tools inside tmux may prioritize direct typing and shell automation. Someone reviewing changes from a phone may prioritize a mobile client and remote management. A point in one category cannot compensate for a required feature in another.

## Method

These checks were defined before the 0.7 workflow changes. Each row has two equally weighted checks. **AB** earns two points. **A** or **B** earns one. **—** earns none because we did not establish either check from the selected evidence. A blank in the evidence can mean a documentation gap. The count covers first-party surfaces, including optional features and disclosed betas. Arbitrary third-party plugins and hypothetical scripts do not qualify.

| Category | Check A | Check B |
| --- | --- | --- |
| Terminal | Split an interactive terminal | Keep a persistent navigator visible while typing |
| Activity | Distinguish working from ready | Show that a person needs to answer or approve |
| Attention | Signal completion or a notification | Filter, acknowledge or focus outstanding items |
| Organization | Associate named work with a pane or agent | Organize work manually into groups or projects |
| Handoff | Explicitly pass a task between agents or their panes | Retain useful task context after the process exits |
| Review | Inspect local code changes | Review or create a pull request |
| Automation | Read structured status from a CLI or API | Wait for a named state with an explicit timeout |
| Remote | Attach to work on a remote host | Manage multiple connected machines together |
| Continuity | Return to retained work after disconnecting | Recover stored work after a server restart |
| Interfaces | Use a web UI or integrated browser companion | Interact with an agent through a mobile client |

## Evidence matrix

This table preserves the original 20 checks and their scores, including mobile. The [desktop review](competition.md) updates the evidence for KOVAN live machine management, tmux notifications, cmux messaging and T3 Code waits. Use the **Archive** control in the offline comparison to reproduce this table.

| Category | KOVAN 0.7 | tmux | Herdr | Orca | cmux | T3 Code |
| --- | --- | --- | --- | --- | --- | --- |
| Terminal | AB | A | AB | AB | AB | AB |
| Activity | AB | — | AB | AB | AB | AB |
| Attention | AB | — | AB | AB | AB | AB |
| Organization | AB | AB | AB | AB | AB | AB |
| Handoff | AB | — | AB | AB | B | AB |
| Review | AB | — | — | AB | A | AB |
| Automation | AB | A | AB | AB | AB | A |
| Remote | A | A | AB | AB | AB | AB |
| Continuity | AB | A | AB | AB | AB | AB |
| Interfaces | A | — | B | AB | AB | AB |
| **Total** | **18** | **6** | **17** | **20** | **18** | **19** |

A saved note and a resumed agent conversation both qualify as retained context. They deliver different amounts of information. A text diff and a full editing surface also have different capabilities. The table deliberately makes no claim about response speed or detection accuracy.

## Sources and scope

### KOVAN · 18

The [0.7 candidate](https://github.com/umitkacar/KOVAN/tree/805ff94b24e031951c8f044e561b84165115845d) is a Rust application using the bundled tmux 3.8a release and detector code adapted from Herdr. The [desk](../tests/desk.sh), [workflow](../tests/workflow.sh) and [review](../tests/review.rs) scenarios cover distinct behaviors. The local operator selects a task, proposes a title and note, then explicitly accepts the transfer. The destination keeps its own process. [Fleet](cli.md#offline-snapshots) reads saved files. It earns no live host-management point. The optional Linux browser qualifies for A only. There is no mobile controller.

The [0.6 baseline](https://github.com/umitkacar/KOVAN/tree/21417ea32f573d47c376f588ef8e2b7b4cd5b1a9) earned 14 under the same checks. The four added checks are handoff A and B, automation B and continuity B. Two of those use the same journal. Handoff retains a record, while continuity requires a successful restore after restarting the server.

### tmux · 6

The [manual](https://github.com/tmux/tmux/blob/264e7494e6f23d155054c492d4eb662b1cee8988/tmux.1) documents splits, persistent sessions, named windows, formats and attachment. Sessions on a host reached through SSH qualify for remote access. Formats provide structured fields. We did not award a typed agent wait for a generic synchronization primitive. This is a multiplexer baseline and a component of KOVAN. The manual snapshot may contain changes after the 3.8a release bundled here.

### Herdr · 17

[Workspaces and machines](https://github.com/herdrdev/herdr/blob/fc0f99a5c54e40e60270c4f91c20ebaef03bb924/README.md), [status and rollups](https://github.com/herdrdev/herdr/blob/fc0f99a5c54e40e60270c4f91c20ebaef03bb924/docs/next/website/src/content/docs/agents.mdx), [prompts, notifications and timed waits](https://github.com/herdrdev/herdr/blob/fc0f99a5c54e40e60270c4f91c20ebaef03bb924/docs/next/website/src/content/docs/cli-reference.mdx) and [restart behavior](https://github.com/herdrdev/herdr/blob/fc0f99a5c54e40e60270c4f91c20ebaef03bb924/docs/next/website/src/content/docs/session-state.mdx) support the terminal, handoff and continuity checks. A prompt can be delivered directly to another agent. Resume depends on the integration. The [Herdr app](https://herdr.dev/) also documents phone input. That earns B for interfaces across the product family. It was not tested on the TUI release. The selected evidence does not establish the review checks or interface A.

### Orca · 20

[Product surfaces](https://github.com/stablyai/orca/blob/c27a3a90d3d3fbb09eb4e81da0b15974b8a5bf29/README.md) include splits, source review, browser tools, mobile and remote work. [Agent sessions](https://github.com/stablyai/orca/blob/c27a3a90d3d3fbb09eb4e81da0b15974b8a5bf29/docs/site/content/docs/model/agents-sessions.mdx) document distinct states and process restart. [Orchestration](https://github.com/stablyai/orca/blob/c27a3a90d3d3fbb09eb4e81da0b15974b8a5bf29/docs/site/content/docs/cli/orchestration.mdx) covers dispatch, results and bounded conditions. The [restore guide](https://github.com/stablyai/orca/blob/c27a3a90d3d3fbb09eb4e81da0b15974b8a5bf29/docs/site/content/docs/model/session-restore.mdx) confirms persisted layout and scrollback after host restart, even when the original processes are gone. The score does not require enabling an experimental board.

### cmux · 18

The [desktop project](https://github.com/manaflow-ai/cmux/blob/3d53e67c614f38d6ef05c85fd2538ce1c2912b3c/README.md) covers notifications, saved sessions, browser tabs and an iPhone beta. The separate TUI documents [named terminals, states and waits](https://github.com/manaflow-ai/cmux/blob/3d53e67c614f38d6ef05c85fd2538ce1c2912b3c/cmux-tui/spec/cli.md), [agent hooks](https://github.com/manaflow-ai/cmux/blob/3d53e67c614f38d6ef05c85fd2538ce1c2912b3c/cmux-tui/docs/agent-hooks.md) and [machines](https://github.com/manaflow-ai/cmux/blob/3d53e67c614f38d6ef05c85fd2538ce1c2912b3c/cmux-tui/docs/machines.md). The column combines those surfaces. The [desktop diff viewer](https://github.com/manaflow-ai/cmux/blob/3d53e67c614f38d6ef05c85fd2538ce1c2912b3c/CLI/CMUXCLI+TypedDiffViewer.swift#L118-L121) explicitly handles staged and unstaged changes. A [linked PR status](https://github.com/manaflow-ai/cmux/blob/3d53e67c614f38d6ef05c85fd2538ce1c2912b3c/CLI/CMUXCLI+PullRequest.swift) alone does not establish PR review or creation. We credited retained context without assuming a dedicated task-transfer workflow.

### T3 Code · 19

[Thread organization](https://github.com/pingdotgg/t3code/blob/349fb6fb16e912613cc789b375b16a283e10d3db/docs/user/thread-sidebar.md), [delegation](https://github.com/pingdotgg/t3code/blob/349fb6fb16e912613cc789b375b16a283e10d3db/docs/user/subagents.md), [source control](https://github.com/pingdotgg/t3code/blob/349fb6fb16e912613cc789b375b16a283e10d3db/docs/user/source-control.md) and [remote access](https://github.com/pingdotgg/t3code/blob/349fb6fb16e912613cc789b375b16a283e10d3db/docs/user/remote-access.md) cover coordinated work across linked environments and mobile clients. Thread groups are opt-in. The [terminal guide](https://github.com/pingdotgg/t3code/blob/349fb6fb16e912613cc789b375b16a283e10d3db/docs/user/terminal.md) establishes reconnectable integrated terminals. The [web terminal drawer](https://github.com/pingdotgg/t3code/blob/349fb6fb16e912613cc789b375b16a283e10d3db/apps/web/src/components/ThreadTerminalDrawer.tsx#L2065-L2078) provides separate split controls. The [CLI](https://github.com/pingdotgg/t3code/blob/349fb6fb16e912613cc789b375b16a283e10d3db/docs/user/cli.md) offers structured thread operations. The reviewed [thread send command](https://github.com/pingdotgg/t3code/blob/349fb6fb16e912613cc789b375b16a283e10d3db/apps/server/src/cli/thread.ts#L708-L764) uses internal time slices. Its interface did not establish a user-selected typed condition with an explicit overall deadline.

## Verification boundaries

We ran KOVAN on Linux with a GNOME Terminal demo and private tmux sessions. In separate checks we exercised Herdr 0.9.5 offline screen classification, cmux TUI notification creation and retrieval, Orca 1.4.309 CLI schema discovery and T3 Code 0.1.16 CLI discovery. The T3 server could not finish setup in our link-restricted test environment. We did not test a physical phone, external SSH host or macOS desktop, or run other projects' full test suites. Documentation snapshots can be newer than tested binaries.

For corrections, open an issue with the product, version, check letter, a first-party reference and the shortest reproduction. Keep comparisons independent of the [source inventory](../THIRD_PARTY.md).

## What would change the result?

These checks were open on 14 December. The [KOVAN 0.9 trial](competition.md#two-computer-trial) later demonstrated live management on two computers and recovery from application endpoint loss with SSH still connected. The desktop scope defers mobile interaction.

- **Live host management.** Open two explicitly configured hosts and one local session in the same navigator. Give them identical pane IDs. Disconnect one host and confirm the other two remain usable. Reconnect and verify that selecting a row reaches the intended host without creating a duplicate session.
- **Mobile interaction.** On a physical phone, open a real request from a paired test host, identify its source, reply once and verify the result on the intended terminal. Check disconnect, reconnection and cancellation. A static HTML report cannot satisfy this check.

After coverage reaches parity, compare task completion time, wrong-target actions, missed requests and recovery after disconnect under the same workload. Measure each separately and publish the number of attempts, failures and skipped scenarios. A full coverage count alone cannot establish a better user experience.
