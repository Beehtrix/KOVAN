# Desktop quality review · 17 December 2026

[Documentation](../README.md#documentation) · [Roadmap](ROADMAP.md) · [Tests](testing.md)

The review started at [2eaa2b5](https://github.com/umitkacar/KOVAN/commit/2eaa2b52bf4392eb6755944265afd42b4d41d99c). The issue tracker had 69 open reports at intake, including 12 high, 35 medium and 22 low. These are reporter priorities. Several reports cover the same root cause or describe behavior from an earlier build.

## Reproduced and corrected

| Observation | Behavior to preserve | Evidence |
| --- | --- | --- |
| A wrapped Codex goal could leave a worker eligible for new work. | Inspect the actual footer and adjacent progress line. Keep earlier completed work out of the match. A live approval takes precedence. | [Detector cases](../src/detect/mod.rs) |
| A Claude draft or a Qwen prompt containing a placeholder fragment could appear idle. | Withhold idle until the composer is unambiguous. A Claude busy title can coexist with an empty prompt. | [Detector cases](../src/detect/mod.rs) |
| Home promised typing when Enter opened a monitor. Short footers lost the exit key. | Identify monitor mode and keep the exit hint visible down to 40 columns. | [Home tests](../src/mux/home.rs) |
| A workspace read failure could look like an empty list. | Keep an unavailable row with no activation target. Retain other workspaces. | [Desk](../src/mux/home/desk.rs) |
| After a monitor search, Enter left focus on the query and q became text. | Enter keeps the filter and returns to navigation. Esc clears it. | [Private server check](../tests/readonly.sh) |
| Mac prerequisites, verification status and the historical comparison link disagreed across guides. | Use one [install guide](install.md), one platform status and the [archived baseline](comparison-archive.md). | [Documentation checks](../scripts/check-docs.py) |

## File inventory

A SHA-256 comparison of the 369 tracked files found one exact pair. The installer checks [the bundled copyright](../vendor/tmux/COPYING) against [the distributed notice](../licenses/tmux-COPYING). Keep both. The historic comparison and current evidence serve different purposes. A matching digest alone is never a removal instruction.

Generated build directories can consume space after repeated package checks. Keep them outside source control and separate them from user installations. The [package check](../tests/package.sh) now covers the default user prefix alongside custom paths.

## Remaining acceptance work

- Recheck readiness against labelled, real-world Claude and Codex transitions. Regression fixtures alone cannot establish a detection accuracy percentage.
- Test complete recovery of window geometry, folders, labels and task state on a new server. A task record alone cannot restore a process.
- Launch a prepared agent from one explicit operator action. Record process creation, readiness and actual work separately.
- Before distributing binaries, check clean-host dependencies, verify signatures and download the published files independently. A successful build on the packaging host covers only that environment.
