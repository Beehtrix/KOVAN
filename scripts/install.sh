#!/usr/bin/env bash
# User installation into a fresh prefix. Existing files must match exactly.
set -euo pipefail
bin=${1:?expected built kovan}
prefix=${2:?expected install prefix}
core="$(dirname "$bin")/../core/tmux"
[[ $prefix == /* && $prefix != / && -x $bin && -x $core ]] || {
    echo "Expected an absolute user prefix and both executables" >&2
    exit 1
}
for path in "$prefix" "$prefix/bin" "$prefix/lib" "$prefix/lib/kovan" "$prefix/bin/kovan" "$prefix/lib/kovan/tmux"; do
    if [[ -L $path ]]; then echo "Refusing linked install path" >&2; exit 1; fi
done
check_file() {
    if [[ -e $2 ]] && { [[ ! -f $2 || ! -x $2 ]] || ! cmp -s "$1" "$2"; }; then
        echo "Installation conflict at $2. Choose a fresh PREFIX." >&2
        exit 1
    fi
}
check_file "$bin" "$prefix/bin/kovan"
check_file "$core" "$prefix/lib/kovan/tmux"
mkdir -p "$prefix/bin" "$prefix/lib/kovan"
set -C
if [[ ! -e $prefix/lib/kovan/tmux ]]; then
    cat "$core" > "$prefix/lib/kovan/tmux"
    chmod 755 "$prefix/lib/kovan/tmux"
fi
cmp "$core" "$prefix/lib/kovan/tmux"
"$prefix/lib/kovan/tmux" -V
if [[ ! -e $prefix/bin/kovan ]]; then
    cat "$bin" > "$prefix/bin/kovan"
    chmod 755 "$prefix/bin/kovan"
fi
cmp "$bin" "$prefix/bin/kovan"
"$prefix/bin/kovan" --version
printf 'Installed %s/bin/kovan\nAdd %s/bin to PATH if needed.\n' "$prefix" "$prefix"
