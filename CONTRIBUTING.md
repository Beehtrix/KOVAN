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

## Maintaining the tmux core

The version, tag commit, archive URL and SHA-256 live in [KOVAN-BASE](vendor/tmux/KOVAN-BASE).
Keep upstream history out of this repository. For a local replay, pass the downloaded release archive explicitly.

```sh
scripts/check-vendor.sh /path/to/tmux-3.8a.tar.gz
TMUX_ARCHIVE=/path/to/tmux-3.8a.tar.gz make check
```

The replay hashes a private copy before extraction, applies the [series](patches/tmux/series) in file order and compares the result with the full source tree. It leaves the verification files under the ignored target directory. No network access is required. With an empty series and no archive, the default check compares the local file set and per-file SHA-256 manifest. Once patches exist the archive is required.

1. Keep tmux changes in self-contained ISC patches named `NNNN-short-description.patch`. Create each with `git format-patch` relative to the tmux source root in a separate scratch repository. List each filename once in application order.
2. Retain the existing license headers and add a line `Modified for KOVAN <year>: <what>` to every edited tmux C file. The Rust code remains Apache-2.0.
3. With the first patch, replace the bundled-source statement in NOTICE with the upstream version and “KOVAN applies the patches in patches/tmux/ to this source”. Keep the upstream notices.
4. Apply the same patches to the shipped source, run the full archive replay and verify the newly built core with the Rust and integration tests.
