#!/usr/bin/env bash
# What slime-math costs beside glam, as Markdown on standard output, for docs/measurements.md: the mathematics alone, then the
# engine's own benchmarks, the engine built on each in turns. For a quiet machine, inside `nix develop`:
#
#     crates/slime-math/reference/measure.sh
#     crates/slime-math/reference/measure.sh --build    # only builds the three programs, which can be done before
set -euo pipefail
cd "$(dirname "$0")/../../.."
here=crates/slime-math/reference
# The programs are run from where they are built.
unset CARGO_TARGET_DIR
# Everything for the oldest processor supported (docs/rules/engine/tiers.md), as the engine is to be built: without it, slime-math calls a
# slow function for each multiply and add in one. A folder of its own, so that the workspace's own build stays.
export RUSTFLAGS="-C target-cpu=x86-64-v3"
built=target/x86-64-v3

# In turns, so that what disturbs one library disturbs the other.
TURNS=3
BENCHMARKS=(world.transforms.100k world.frame.100k render.instances.10k render.instances.100k render.unseen.10k)

echo "building the bench of the mathematics" >&2
cargo build --release --locked --manifest-path "$here/Cargo.toml" --target-dir "$built/mathematics" >&2
echo "building the engine on glam" >&2
cargo build --release --locked -p slime-benches --target-dir "$built" >&2

echo "building the engine on slime-math" >&2
"$here/on-slime-math.sh" build --release -p slime-benches >&2
[ "${1:-}" != --build ] || exit 0

echo "### The mathematics alone"
echo
"$built/mathematics/release/slime-math-reference"
for turn in $(seq "$TURNS"); do
    for library in glam slime-math; do
        case $library in
            glam) program=$built/release/slime-benches ;;
            slime-math) program=target/on-slime-math/release/slime-benches ;;
        esac
        echo
        echo "### The engine on $library, turn $turn"
        echo
        "$program" "${BENCHMARKS[@]}"
    done
done
