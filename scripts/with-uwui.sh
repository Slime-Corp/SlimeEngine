#!/usr/bin/env bash
# Runs a command with the engine built on a copy of uwui's repository, as it is on the disk, in place of
# the commit that Cargo.toml names: how a change of both sides is made
# (docs/rules/engine/following.md). Run it inside `nix develop`:
#
#     scripts/with-uwui.sh ../uwui scripts/check.sh
#
# While the command runs, Cargo.toml ends with a `[patch]` section that names the copy, and Cargo.lock
# follows it; both are put back at the end. Killed outright, the script leaves them so, which Git shows
# and `scripts/check.sh lint` refuses. One run at a time.
set -euo pipefail

if [ $# -lt 2 ] || [ ! -f "$1/crates/uwui/Cargo.toml" ]; then
    echo "usage: scripts/with-uwui.sh <a copy of uwui's repository> <command> [argument]..." >&2
    exit 2
fi
copy=$(cd "$1" && pwd)
shift
cd "$(dirname "$0")/.."

mark="# Written by scripts/with-uwui.sh, which takes it out: never commit what follows."
if grep -q -F -x "$mark" Cargo.toml; then
    echo "Cargo.toml already names a copy of uwui: another run is under way, or one was killed." >&2
    echo "In that case, take out of Cargo.toml its last lines, from \"$mark\", and put Cargo.lock back." >&2
    exit 1
fi

kept_lock=$(mktemp)
cp Cargo.lock "$kept_lock"
# Only the section goes: what was changed above it while the command ran stays.
put_back() {
    sed -i "/^$(sed 's/[.[\*^$/]/\\&/g' <<< "$mark")\$/,\$d" Cargo.toml
    cp "$kept_lock" Cargo.lock
    rm -f "$kept_lock"
}
trap put_back EXIT
# A signal ends the script by its trap, once the command ended.
trap 'exit 130' INT TERM

# The crates of uwui's that the engine is built with, each where the copy holds it. One that the copy no
# longer has is left out: cargo then takes it from the commit, and the build tells what does not meet.
{
    echo "$mark"
    echo '[patch."https://github.com/Slime-Corp/uwui"]'
    sed -n -E 's/^name = "(uwui[a-z-]*)"$/\1/p' Cargo.lock | sort -u | while read -r crate; do
        [ ! -f "$copy/crates/$crate/Cargo.toml" ] || echo "$crate = { path = '$copy/crates/$crate' }"
    done
} >> Cargo.toml
# Moves uwui alone in Cargo.lock, so that `--locked` passes in the command.
cargo metadata --format-version 1 > /dev/null

SLIME_UWUI_COPY=$copy "$@"
