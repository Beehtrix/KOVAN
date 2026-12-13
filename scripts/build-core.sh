#!/usr/bin/env bash
# Build only the source shipped in vendor/tmux. No installation into system paths.
set -euo pipefail
base=$(cd "$(dirname "$0")/.." && pwd -P)
dest=${CARGO_TARGET_DIR:-"$base/target"}
mkdir -p "$dest/core"
dest=$(cd "$dest" && pwd -P)
build=$(mktemp -d "$dest/tmux-build.XXXXXX")
(
    cd "$build"
    "$base/vendor/tmux/configure"
    # Git does not preserve release archive timestamps. Always use the
    # shipped configure inputs; a C-only build needs no maintainer Automake.
    make -j "${JOBS:-2}" -o "$base/vendor/tmux/aclocal.m4" \
        -o "$base/vendor/tmux/configure" -o "$base/vendor/tmux/Makefile.in" tmux
)
install -m 755 "$build/tmux" "$dest/core/tmux"
"$dest/core/tmux" -V
