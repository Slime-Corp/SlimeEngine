#!/usr/bin/env bash
# Runs a cargo command with the engine built on slime-math in glam's place, in `target/on-slime-math`, inside `nix develop`:
#
#     crates/slime-math/reference/on-slime-math.sh test -p slime-world -p slime-render --lib
#
# No file of the engine's changes: `glam/` stands for glam by a `[patch]` given on the command line. Cargo.lock follows it while the
# command runs, and is put back at the end; killed outright, the script leaves it so, which Git shows. One run at a time.
set -euo pipefail
cd "$(dirname "$0")/../../.."

if [ $# -lt 1 ]; then
    echo "usage: crates/slime-math/reference/on-slime-math.sh <cargo command> [argument]..." >&2
    exit 2
fi
if grep -q -F 'version = "0.34.99"' Cargo.lock; then
    echo "Cargo.lock already names slime-math for glam: another run is under way, or one was killed. Put Cargo.lock back." >&2
    exit 1
fi

kept_lock=$(mktemp)
cp Cargo.lock "$kept_lock"
put_back() {
    cp "$kept_lock" Cargo.lock
    rm -f "$kept_lock"
}
trap put_back EXIT
# A signal ends the script by its trap, once the command ended.
trap 'exit 130' INT TERM

command=$1
shift
patched=(--config "patch.crates-io.glam.path='$PWD/crates/slime-math/reference/glam'")
# A lockfile keeps the version that it has, until it is asked for the one of the patch.
cargo update --quiet "${patched[@]}" --offline --precise 0.34.99 glam
cargo "$command" "${patched[@]}" --locked --target-dir target/on-slime-math "$@"
