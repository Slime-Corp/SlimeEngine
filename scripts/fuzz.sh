#!/usr/bin/env bash
# Runs the fuzz targets of fuzz/, or those named, each for as many seconds as asked, 60 by default
# (docs/rules/engine/fuzzing.md):
#
#   nix develop .#fuzz -c scripts/fuzz.sh [seconds [target...]]
#
# A target starts from its valid files, which it writes itself, and from fuzz/seeds/, the inputs that
# broke a reader once. It keeps what it finds of new in fuzz/target/corpus/, so that a second run goes on
# from the first. One that crashes stops the script: libFuzzer names the input's file, in
# fuzz/artifacts/, which joins the corpus too, so that the next run meets it at once until the reader is
# mended. CONTRIBUTING.md, "Fuzzing", says what to do with it.
set -euo pipefail
cd "$(dirname "$0")/.."

: "${SLIME_FUZZ:?run this script inside the fuzz shell: nix develop .#fuzz -c scripts/fuzz.sh}"
seconds=${1:-60}

# On a line of its own: a failure inside the loop's words would pass for no target.
targets=${*:2}
: "${targets:=$(cargo fuzz list)}"
: "${targets:?fuzz/ has no target}"

# What a target writes goes to memory where the system has such a directory, and goes with the script.
if [ -d /dev/shm ]; then memory=/dev/shm; else memory=${TMPDIR:-/tmp}; fi
TMPDIR=$(mktemp -d "$memory/slime-fuzz-XXXXXX")
export TMPDIR
trap 'rm -rf "$TMPDIR"' EXIT

# The processor that the engine asks for (.cargo/config.toml), which the flags of `cargo fuzz` replace.
export RUSTFLAGS="-C target-cpu=x86-64-v3 ${RUSTFLAGS:-}"

for target in $targets; do
    printf '\n==> %s, %s s\n' "$target" "$seconds"
    found=fuzz/target/corpus/$target
    kept=fuzz/seeds/$target
    export SLIME_FUZZ_VALID=$TMPDIR/valid-$target
    mkdir -p "$found" "$SLIME_FUZZ_VALID"
    inputs=("$found" "$SLIME_FUZZ_VALID")
    [ ! -d "$kept" ] || inputs+=("$kept")
    features=()
    # The two targets that build the editor (fuzz/Cargo.toml).
    if grep -q 'slime-editor' "fuzz/targets/$target.rs"; then features=(--features editor); fi
    # 8 KiB: longer than any valid file here. A small file is read in milliseconds and within a small
    # multiple of its size; 10 s and 1 GiB leave room for the sanitizer, and for other work that holds
    # the machine.
    if ! cargo fuzz run "${features[@]}" "$target" "${inputs[@]}" -- \
        -max_total_time="$seconds" -print_final_stats=1 -max_len=8192 -timeout=10 -rss_limit_mb=1024; then
        [ ! -d "fuzz/artifacts/$target" ] || cp -r "fuzz/artifacts/$target/." "$found/"
        exit 1
    fi
done
