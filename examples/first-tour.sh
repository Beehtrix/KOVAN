#!/usr/bin/env bash
# Run from a built checkout. Keep the user's terminal and journal untouched.
set -euo pipefail
unset TMUX TMUX_PANE KOVAN_ACTIVITY_FILE
base=$(cd "$(dirname "$0")/.." && pwd -P)
out=${CARGO_TARGET_DIR:-"$base/target"}
bin="$out/release/kovan"
core="$out/core/tmux"
if [[ ! -x "$bin" || ! -x "$core" ]] || ! command -v jq >/dev/null; then
    echo "Build with make and install jq before starting this tour." >&2
    exit 1
fi

lab=$(mktemp -d /tmp/kovan-tour.XXXXXXXX)
export HOME="$lab" XDG_CONFIG_HOME="$lab/config" XDG_STATE_HOME="$lab/state"
export XDG_RUNTIME_DIR="$lab" SHELL=/bin/sh TERM=xterm-256color
socket="$lab/tour.sock"
demo_command() { "$bin" -S "$socket" -t demo "$@"; }
close_example() {
    if [[ -S "$socket" ]]; then
        "$core" -N -S "$socket" kill-session -t '=demo'
    fi
}
trap close_example EXIT
printf 'Example data stays in %s\n' "$lab"
"$bin" -S "$socket" demo --detach
for _ in {1..60}; do
    inventory=$(demo_command list)
    if jq -e 'length == 3 and any(.[]; .name == "design-system" and .state == "blocked")' \
        <<<"$inventory" >/dev/null; then break; fi
    sleep .1
done
printf '\n1   Find the decision\n'
demo_command inbox
source_pane=$(jq -er '.[] | select(.name == "design-system" and .state == "blocked") | .id' <<<"$inventory")
reviewer=$(jq -er '.[] | select(.name == "api-tests") | .id' <<<"$inventory")
demo_command wait "$source_pane" --until blocked --timeout-ms 3000 --json
printf '\n2   Propose a review and inspect its receipt\n'
demo_command task "$source_pane" "Check the sidebar labels"
offer=$(demo_command handoff "$source_pane" "$reviewer" --note "Compare both themes" --stage verify --json)
jq '{id,from,to,state,stage}' <<<"$offer"
id=$(jq -er 'select(.state == "pending") | .id' <<<"$offer")
demo_command inbox --json | jq -e --arg id "$id" 'any(.items[]; .id == $id)' >/dev/null
printf '\n3   Accept the title and read the board\n'
demo_command accept "$id" --json | jq -e 'select(.state == "accepted") | {id,state}'
demo_command board --print
demo_command list | jq -e --arg id "$reviewer" 'any(.[]; .id == $id and .task == "Check the sidebar labels")' >/dev/null
printf '\nThe title arrived. No agent was asked to execute it.\n'
