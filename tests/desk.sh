#!/usr/bin/env bash
# Three test-only servers: terminal emulator, source, and Kovan's private layout.
# The source contains only cat processes and never receives targeted input.
set -euo pipefail
unset TMUX TMUX_PANE
root=$(mktemp -d "${TMPDIR:-/tmp}/kv-rail.XXXXXX")
source_socket="$root/source.sock"
display="$root/display.sock"
bin=${KOVAN_BIN:-"$PWD/target/debug/kovan"}
export HOME="$root" SHELL=/bin/sh TERM=xterm-256color
cleanup() {
    if [[ -S "$display" ]]; then tmux -S "$display" kill-session -t '=display' 2>/dev/null || true; fi
    if [[ -S "$source_socket" ]]; then
        tmux -S "$source_socket" kill-session -t '=studio' 2>/dev/null || true
        tmux -S "$source_socket" kill-session -t '=other' 2>/dev/null || true
    fi
}
trap cleanup EXIT
tmux -S "$source_socket" -f /dev/null new-session -d -s studio -n first -x 100 -y 24 /bin/cat -u
tmux -S "$source_socket" new-session -d -s other -n second -x 100 -y 24 /bin/cat -u
tmux -S "$source_socket" new-window -d -t studio: -n third /bin/cat -u
ids() { tmux -S "$source_socket" list-panes -a -F '#{pane_id} #{pane_pid}' | sort; }
before=$(ids)
tmux -S "$display" -f /dev/null new-session -d -s display -x 140 -y 32 \
    /usr/bin/env -u TMUX -u TMUX_PANE "$bin" -S "$source_socket" -t studio desk --interactive
screen() { tmux -S "$display" capture-pane -p -t '=display:'; }
wait_text() {
    for try in {1..120}; do
        if [[ $(screen) == *"$1"* ]]; then return 0; fi
        sleep .05
    done
    screen
    echo "Missing marker $1" >&2
    return 1
}
input() { tmux -S "$display" send-keys -t '=display:' "$@"; }
wait_text KOVAN
wait_text third
client=$(tmux -S "$source_socket" list-clients -F '#{client_pid}')
[[ -n "$client" ]]
for i in first second third; do
    if [[ "$i" != first ]]; then
        input F9
        sleep .15
        input / "$i"
        wait_text "/ $i"
        input Enter
    fi
    for try in {1..80}; do
        now=$(tmux -S "$source_socket" list-clients -F '#{client_pid} #{window_name}')
        [[ "$now" == "$client $i" ]] && break
        sleep .05
    done
    [[ "$now" == "$client $i" ]]
    sleep .1
    input -l "typed-$i"
    wait_text "typed-$i"
    wait_text KOVAN
done
for item in studio:first studio:third other:second; do
    [[ $(tmux -S "$source_socket" capture-pane -p -t "$item") == "typed-${item#*:}" ]]
done
input C-b d
for try in {1..100}; do
    [[ -z $(tmux -S "$source_socket" list-clients -F '#{client_pid}') ]] && break
    sleep .05
done
[[ -z $(tmux -S "$source_socket" list-clients -F '#{client_pid}') ]]
[[ $(ids) == "$before" ]]
echo "PASS  persistent rail, three distinct input paths, same client and preserved sources"
