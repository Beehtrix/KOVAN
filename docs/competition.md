[KOVAN](../README.md) / [All check definitions](comparison.md#method) / [Interactive table](compare.html) / [Backlog](BACKLOG.md)

# Desktop comparison · 15 December 2026

**KOVAN 0.9, Orca and T3 Code each cover 19 of 19 desktop checks.** In the [two-computer trial](#two-computer-trial), the KOVAN operator reached the intended pane on all five attempts, including a return to a restored endpoint. The result establishes functional coverage. A speed or reliability lead would require [matched trials](#how-to-measure-a-lead).

The [14 December record](comparison.md#evidence-matrix) preserves the original 20 checks. The desktop view omits **Interfaces B** for all six tools. Every retained check has weight one. We also refreshed the evidence, so simply subtracting mobile from the older totals gives different results. The scores measure breadth. Two tools with the same score can provide very different experiences.

## Evidence matrix

**A** and **B** refer to the two [checks in each category](comparison.md#method). A dash means the selected sources did not establish the feature. The last row before the total has a single possible point.

| Category | KOVAN 0.9 | tmux | Herdr | Orca | cmux | T3 Code |
| --- | --- | --- | --- | --- | --- | --- |
| Terminal | AB | A | AB | AB | AB | AB |
| Activity | AB | — | AB | AB | AB | AB |
| Attention | AB | AB | AB | AB | AB | AB |
| Organization | AB | AB | AB | AB | AB | AB |
| Handoff | AB | — | AB | AB | AB | AB |
| Review | AB | — | — | AB | A | AB |
| Automation | AB | A | AB | AB | AB | AB |
| Remote | AB | A | AB | AB | AB | AB |
| Continuity | AB | A | AB | AB | AB | AB |
| Interfaces | A | — | — | A | A | A |
| **Desktop / 19** | **19** | **8** | **16** | **19** | **18** | **19** |

The same capabilities qualify across first-party clients, including disclosed opt-in features. A product can earn a point from a documented interface even when we have not exercised it. KOVAN's Remote B point also required a two-machine trial. We did not run head-to-head benchmarks.

## Two-computer trial

**One Linux trial · KOVAN 0.9.0-alpha.1 · 5/5 input markers reached only their intended pane.**

The [machine desk](machines.md) connected one local tmux server on a workstation to two independent remote tmux servers on a single remote Linux computer over SSH. Those are **two physical computers and three endpoints**. Every server used session `studio` and pane `%0`, so a pane number alone could not distinguish them.

| Phase | Selected endpoints in order | Observation |
| --- | --- | --- |
| Connected | West, local | Each selected source received its own marker. The other two remained unchanged. |
| West unavailable | East, local | The desk reported West offline. East and local each accepted one more marker. |
| West restored | West | The fifth marker appended to the original West pane. Server, session, window, pane and process identifiers matched. All clients detached on exit. |

The [network test](../tests/network.py) ran with `--run --manual-outage`. The operator temporarily moved only the isolated West KOVAN executable after detaching its client, then restored it. SSH remained available. No duplicate session or stray input was observed. This exercises application endpoint loss and recovery. Failure of the physical link, a dropped active connection during typing, host restart, two independent remote computers and macOS remain separate test cases.

## What changed in the evidence

| Tool | Finding and scoring decision |
| --- | --- |
| [KOVAN 0.9](../README.md) | The [0.8 baseline](https://github.com/umitkacar/KOVAN/tree/13ff7e960c490bd4c95ef710434a93660b3b3aa5) covered [local servers](../tests/machines.sh), duplicate proposals and stale targets. The [two-computer trial](#two-computer-trial) adds the live management point for Remote B. |
| [tmux](https://github.com/tmux/tmux/blob/037105eafd2b63b05a108277d377048188c710aa/tmux.1#L6295-L6300) | A bell highlights a window. [Alert navigation](https://github.com/tmux/tmux/blob/037105eafd2b63b05a108277d377048188c710aa/tmux.1#L3954-L3962) can jump to it. Both qualify for Attention under the original wording. Neither identifies an agent's work state. This upstream manual can differ from the bundled core. |
| [Herdr](https://github.com/herdrdev/herdr/blob/fc0f99a5c54e40e60270c4f91c20ebaef03bb924/README.md) | [Agent prompts and waits](https://github.com/herdrdev/herdr/blob/fc0f99a5c54e40e60270c4f91c20ebaef03bb924/docs/next/website/src/content/docs/cli-reference.mdx#L345-L363) support dispatch with bounded state observation. [Restore behavior](https://github.com/herdrdev/herdr/blob/fc0f99a5c54e40e60270c4f91c20ebaef03bb924/docs/next/website/src/content/docs/session-state.mdx) distinguishes preserved screens from resumed conversations. Our sources did not establish a first-party desktop browser or either code review check. |
| [Orca](https://github.com/stablyai/orca/blob/65664f0d64343b62d5a10459852587c4e475f772/README.md) | [Runs, tasks and dispatches](https://github.com/stablyai/orca/blob/65664f0d64343b62d5a10459852587c4e475f772/docs/site/content/docs/cli/orchestration.mdx) support scoped completion, decisions and waits. [Session restore](https://github.com/stablyai/orca/blob/65664f0d64343b62d5a10459852587c4e475f772/docs/site/content/docs/model/session-restore.mdx) provides retained context. A full score says nothing about whether a specific interrupted process survives. |
| [cmux](https://github.com/manaflow-ai/cmux/blob/23532758bf7777befe8d3127da5b254c80479b7f/README.md) | The Mac [agent message and inbox commands](https://github.com/manaflow-ai/cmux/blob/23532758bf7777befe8d3127da5b254c80479b7f/CLI/CMUXCLI%2BAgentMessages.swift#L3-L32) can route task text to another agent through hooks and track replies. This satisfies Handoff A on the same basis as Herdr prompts. [Machine navigation](https://github.com/manaflow-ai/cmux/blob/23532758bf7777befe8d3127da5b254c80479b7f/cmux-tui/docs/machines.md) is optional in the TUI. The [diff viewer](https://github.com/manaflow-ai/cmux/blob/23532758bf7777befe8d3127da5b254c80479b7f/CLI/CMUXCLI%2BTypedDiffViewer.swift#L118-L121) earns Review A. [Linking an existing PR](https://github.com/manaflow-ai/cmux/blob/23532758bf7777befe8d3127da5b254c80479b7f/docs/pr-handoff.md) leaves creation to an external tool. |
| [T3 Code](https://github.com/pingdotgg/t3code/blob/59557c97061664f82027bd8da72804a0af42aacd/README.md) | [Delegated work](https://github.com/pingdotgg/t3code/blob/59557c97061664f82027bd8da72804a0af42aacd/docs/user/subagents.md) can run on another linked machine. Beyond the CLI reviewed earlier, the [MCP wait tool](https://github.com/pingdotgg/t3code/blob/59557c97061664f82027bd8da72804a0af42aacd/apps/server/src/mcp/toolkits/orchestrator/tools.ts#L304-L315) accepts [a deadline and a named settlement condition](https://github.com/pingdotgg/t3code/blob/59557c97061664f82027bd8da72804a0af42aacd/packages/contracts/src/orchestratorMcp.ts#L653-L685). This earns Automation B. [Durable workflows](https://github.com/pingdotgg/t3code/blob/59557c97061664f82027bd8da72804a0af42aacd/docs/user/workflows.md) require enabling Labs. |

The review changes how we score previously overlooked evidence. It does not establish when any capability first shipped. The [source inventory](../THIRD_PARTY.md) separately records code provenance.

## Local contention trial

A Linux release build ran [100 local races](../tests/flow_race.py) on 15 December. Each request had two simultaneous submitters. After discarding those responses, the client replayed the original ID. Two callers then tried to record a start. Each job received the same result twice.

| Interval | Pairs | Median | p95 |
| --- | ---: | ---: | ---: |
| Submit both CLI calls | 100 | 265.9 ms | 427.0 ms |
| Start both CLI calls | 100 | 290.5 ms | 438.2 ms |

Each interval spans the first caller's launch to the last caller's return. All pairs overlapped. The journal held 100 distinct jobs, 100 start events and 100 results, with zero automatic verifications. This tests local bookkeeping on one private tmux server, including CLI startup. The agents were represented by a test composer. No external model ran, and the timing does not measure model response time. No other product was timed.

## How to measure a lead

A perfect coverage score can only tie another perfect score. For a stronger claim, publish a paired experiment under the following protocol. **All numbers below are proposed thresholds. No measurement is implied.**

| User action | What to time or count | Target and failure condition |
| --- | --- | --- |
| Find the agent needing a decision | From an independently timestamped approval prompt to a visible actionable indicator, with 20 panes | p95 within 500 ms across 100 prompts. Report false alarms and every missed prompt. |
| Switch to another machine | Select a row, then observe the intended test terminal echo a unique operator marker | p95 within 1 second on the same LAN over 100 warm switches. Any wrong target, duplicated marker or changed draft fails. |
| Recover from lost connectivity | Restore a link while other machines are still active and measure time to a fresh, selectable row | p95 within 10 seconds over 30 reconnects. No input may move to a fallback target. |
| Retry a delegated task | Repeat the same request concurrently, then retry after losing the receipt | 100 races. Require one durable record per request. Report worker starts separately. Any duplicate start or false completion fails. |
| Account for an interrupted worker | Stop the test worker before acceptance, after acceptance and after starting | 10 attempts per boundary. Each missing heartbeat yields one actionable alert within the configured deadline plus one observation interval. Zero false verified results. |

Use the same workstation, remote hosts, terminal dimensions, versions, agent workload and network conditions within each pair. Separate cold starts from warm switches. Randomize product order and repeat each scenario in three independent batches. Include timeouts and skipped scenarios in the report. Preserve anonymized event IDs, elapsed times and failure counts. If a product lacks a comparable path, record it as untested for that experiment. Never convert a missing timing into a win.

Claim a lead only for a named activity. For example, require every batch to satisfy the safety conditions and show a p95 at least 20% lower than the fastest comparable peer. Publish the raw sample counts, median, p95 and error rates with the claim. A run with no observed failures still has uncertainty.
