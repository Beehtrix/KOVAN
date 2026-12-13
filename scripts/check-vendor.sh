#!/usr/bin/env bash
# Compare shipped source against the local manifest or an exact release replay.
set -euo pipefail
export LC_ALL=C
base=$(cd "$(dirname "$0")/.." && pwd -P)
[[ $# -le 1 ]] || { echo "usage: check-vendor.sh [archive]" >&2; exit 2; }
archive=${1:-${TMUX_ARCHIVE:-}}
if [[ -n $archive && $archive != /* ]]; then archive="$PWD/$archive"; fi
cd "$base"
pin=vendor/tmux/KOVAN-BASE
series=patches/tmux/series
verify_sha256() {
    if command -v sha256sum >/dev/null; then
        sha256sum "$@"
    else
        shasum -a 256 "$@"
    fi
}
if [[ -n $(find vendor/tmux patches/tmux ! -type f ! -type d -print -quit) ]]; then
    echo 'Only regular files and directories are allowed in the vendor tree and patch series.' >&2
    exit 1
fi
version=$(awk '$1=="version"{print $2}' "$pin")
expected=$(awk '$1=="sha256"{print $2}' "$pin")
[[ $version == 3.8a && $expected == fabf29af2d69e2760f3d07aed912f281907290a25ec4459e31e4b8cff154d0c9 ]]
grep -Fxq 'commit f07aba2f99e150d262f28844c2ccd6a8a34fb809' "$pin"
grep -Fxq 'archive https://github.com/tmux/tmux/releases/download/3.8a/tmux-3.8a.tar.gz' "$pin"
mkdir -p target
scratch=$(mktemp -d "$base/target/vendor-check.XXXXXX")
: > "$scratch/list"
while IFS= read -r name || [[ -n $name ]]; do
    [[ -z $name || $name == '#'* ]] && continue
    if [[ ! $name =~ ^[0-9]{4}-[a-z0-9-]+\.patch$ || ! -f patches/tmux/$name ]]; then
        echo "Invalid patch entry: $name" >&2
        exit 1
    fi
    printf '%s\n' "$name" >> "$scratch/list"
done < "$series"
sort "$scratch/list" > "$scratch/ordered"
find patches/tmux -name '*.patch' -type f | sed 's@^patches/tmux/@@' | sort > "$scratch/files"
diff -u "$scratch/ordered" "$scratch/files"
if [[ -z $archive ]]; then
    if [[ -s $scratch/list ]]; then
        echo 'Set TMUX_ARCHIVE for a build with patches.' >&2
        exit 1
    fi
    manifest="licenses/tmux-$version.sha256"
    find vendor/tmux -type f ! -path "$pin" | sort > "$scratch/vendor"
    cut -c 67- "$manifest" | sort > "$scratch/manifest"
    diff -u "$scratch/manifest" "$scratch/vendor"
    verify_sha256 -c "$manifest" > "$scratch/checks"
    echo "PASS tmux $version local file manifest. Set TMUX_ARCHIVE to replay the upstream archive."
    exit 0
fi
[[ -f $archive ]] || { echo 'Missing source archive' >&2; exit 1; }
cp "$archive" "$scratch/base.tar.gz"
actual=$(verify_sha256 "$scratch/base.tar.gz" | awk '{print $1}')
[[ $actual == "$expected" ]] || { echo 'Archive SHA-256 mismatch' >&2; exit 1; }
tar -xzf "$scratch/base.tar.gz" -C "$scratch"
tree="$scratch/tmux-$version"
while IFS= read -r name; do
    (cd "$tree" && GIT_CEILING_DIRECTORIES="$scratch" git apply --whitespace=error "$base/patches/tmux/$name")
done < "$scratch/list"
cp "$pin" "$tree/KOVAN-BASE"
diff -rq "$tree" vendor/tmux
echo "PASS tmux $version archive $actual + $(awk 'END{print NR}' "$scratch/list") patches"
