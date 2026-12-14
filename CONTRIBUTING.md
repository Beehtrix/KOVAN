# Contributing to KOVAN

For a bug report, include the KOVAN version or commit, the tmux version, the terminal you used and the shortest steps that show the problem. Describe what you expected and what happened. For example, if typing went to the wrong pane, say whether you opened it from Home, the sidebar or a preview. Use a disposable session with sample text when sharing output. For security reports, follow SECURITY.md.

## Build and test

Use Rust 1.89 or newer. The README lists the native build dependencies.

- `make rust` builds the KOVAN release binary.
- `make test` runs the Rust tests, builds a debug binary and runs the shell and Python integration checks. The tmux core is built from the local vendor directory.
- `make check-core` builds KOVAN and the bundled tmux core, then runs the Rust tests and the integration checks. The integration checks use the release binary and the newly built core. Run `cargo fetch --locked` once to prepare a missing Rust cache. The core build uses local sources only.

## Update the comparison

Use a first-party reference pinned to a revision. Identify the surface, version, platform and whether you ran the check. Preserve the distinction between unverified and unsupported behavior. Update the [rubric](docs/comparison.md), README table and embedded data in [the offline comparison](docs/compare.html) together. Run `python3 scripts/check-docs.py`, test the presets at desktop and phone widths, and refresh the preview if the displayed data changes. Keep competitor references separate from the [source inventory](THIRD_PARTY.md).

## Submit a change

Keep each pull request focused on one behavior. For a bug fix, include a regression test when practical. For a change to keys, mouse actions or commands, update the corresponding README instructions. In the pull request, describe what a user can now do, list the checks you ran and identify any platform or terminal behavior you could not verify.
