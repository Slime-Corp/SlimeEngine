#!/usr/bin/env bash
# What slime-math costs beside glam, as Markdown on standard output, for docs/measurements.md: the mathematics alone, then the
# engine's own benchmarks, the engine built on each in turns. For a quiet machine, inside `nix develop`:
#
#     crates/slime-math/reference/measure.sh
#     crates/slime-math/reference/measure.sh --build    # only builds the three programs, which can be done before
#
# No file of the engine's changes: `glam/` stands for glam by a `[patch]` given on the command line. Cargo.lock follows it while the
# engine is built so, and is put back at the end; one run at a time.
set -euo pipefail
cd "$(dirname "$0")/../../.."
here=crates/slime-math/reference

# In turns, so that what disturbs one library disturbs the other.
TURNS=3
BENCHMARKS=(world.transforms.100k world.frame.100k render.instances.10k render.instances.100k render.unseen.10k)

echo "building the bench of the mathematics" >&2
cargo build --release --locked --manifest-path "$here/Cargo.toml" >&2
echo "building the engine on glam" >&2
cargo build --release --locked -p slime-benches >&2

kept_lock=$(mktemp)
cp Cargo.lock "$kept_lock"
put_back() {
    cp "$kept_lock" Cargo.lock
    rm -f "$kept_lock"
}
trap put_back EXIT
trap 'exit 130' INT TERM
echo "building the engine on slime-math" >&2
patched=(--config "patch.crates-io.glam.path='$PWD/$here/glam'")
# A lockfile keeps the version that it has, until it is asked for the one of the patch.
cargo update "${patched[@]}" --offline --precise 0.34.99 glam >&2
cargo build "${patched[@]}" --release --locked --target-dir target/on-slime-math -p slime-benches >&2
[ "${1:-}" != --build ] || exit 0

echo "### The mathematics alone"
echo
"$here/target/release/slime-math-reference"
for turn in $(seq "$TURNS"); do
    for library in glam slime-math; do
        case $library in
            glam) program=target/release/slime-benches ;;
            slime-math) program=target/on-slime-math/release/slime-benches ;;
        esac
        echo
        echo "### The engine on $library, turn $turn"
        echo
        "$program" "${BENCHMARKS[@]}"
    done
done
