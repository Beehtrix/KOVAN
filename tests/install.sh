#!/usr/bin/env bash
set -euo pipefail
unset TMUX TMUX_PANE
bin=${KOVAN_BIN:-"$PWD/target/debug/kovan"}
root=$(mktemp -d "${TMPDIR:-/tmp}/kv-inst.XXXXXX")
export HOME="$root" SHELL=/bin/sh TMUX_TMPDIR="$root"
prefix="$root/with spaces"
bash scripts/install.sh "$bin" "$prefix"
expected=$("$bin" --version)
installed="$prefix/bin/kovan"
[[ $("$installed" --version) == "$expected" ]]
socket="$root/i.sock"
trap 'if [[ -S $socket ]]; then tmux -S "$socket" kill-session -t "=studio"; fi' EXIT
tmux -S "$socket" -f /dev/null new-session -d -s studio /bin/cat
"$installed" -S "$socket" -t studio list | jq -e 'length==1' >/dev/null
bash scripts/install.sh "$bin" "$prefix" >/dev/null
"$installed" -S "$socket" -t studio list | jq -e 'length==1' >/dev/null
mkdir -p "$root/occupied/bin"
echo 'unrelated' > "$root/occupied/bin/kovan"
if bash scripts/install.sh "$bin" "$root/occupied" >/dev/null 2>&1; then exit 1; fi
[[ $(cat "$root/occupied/bin/kovan") == unrelated ]]
echo 'PASS  user install, embedded core, spaces, repeat install and unrelated file preserved'
