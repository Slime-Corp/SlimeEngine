#!/usr/bin/env bash
# Measures input to present (docs/adr/0189-first-measures-of-time.md): the editor on a copy of the
# examples' yard, then Hunna Wood, each given a person's input in a headless Yuna of its own, their
# traces read by scripts/frame-pacing.py.
#
#     scripts/input-to-present.sh [--gpu] [--programs <directory>]
#
# The input reaches the window through the compositor, as a person's does, from one virtual pointer
# and one virtual keyboard that scripts/compositor-input.py holds for the whole run: inside this
# compositor alone, never the desktop's. Two runs each, read apart: inputs apart, every 100 ms, the
# program at rest between them; and inputs in a row, about 180 a second, the pointer in motion. Its
# output refreshes at 240 Hz, the high tier's display. Drawn with lavapipe, or with `--gpu` on the
# machine's GPU, Yuna too; a game's frame takes seconds on lavapipe, and gives few images after an
# input. With `--programs`, the `editor` and the `hunnawood` of that directory run, as another
# commit's kept there, and nothing is built. Run it on a machine at rest, in the development shell,
# once the game's zone is cooked (games/hunnawood/README.md).
set -euo pipefail
cd "$(dirname "$0")/.."

gpu=0
programs=
while [ $# -gt 0 ]; do
    case $1 in
        --gpu) gpu=1 ;;
        --programs)
            programs=${2:?--programs needs a directory}
            shift
            ;;
        *)
            echo "usage: scripts/input-to-present.sh [--gpu] [--programs <directory>]" >&2
            exit 2
            ;;
    esac
    shift
done
if [ "$gpu" = 0 ] && [ -z "${SLIME_LAVAPIPE_ICD:-}" ]; then
    echo "SLIME_LAVAPIPE_ICD is not set: run this in the development shell (nix develop)" >&2
    exit 1
fi
if [ ! -d target/cooked/hunnawood ]; then
    echo "the game's zone is not cooked in target/cooked/hunnawood: games/hunnawood/README.md says how" >&2
    exit 1
fi
if [ -n "$programs" ]; then
    editor=$programs/editor
    game=$programs/hunnawood
else
    cargo build --locked --release --example editor
    cargo build --locked --release -p hunnawood
    cargo run --locked --release -p slime-cook -- cook examples/assets target/cooked/examples
    editor=target/release/examples/editor
    game=target/release/hunnawood
fi

work=$(mktemp -d)
runtime=$work
started=()
program_pid=
# Stops what runs, each by its own pid, never by its name.
trap 'kill $program_pid "${started[@]}" 2>/dev/null || true; rm -rf "$work"' EXIT
. scripts/yuna.sh
cp examples/assets/yard.scene examples/assets/yard.scene.meta "$work/"

draw=()
[ "$gpu" = 1 ] && draw=(--gpu)
start_yuna yuna "1920x1080@240,1" "${draw[@]}"

export XDG_RUNTIME_DIR="$work" WAYLAND_DISPLAY=$yuna
export XDG_STATE_HOME="$work/state" XDG_DATA_HOME="$work/data"
unset DISPLAY DBUS_SESSION_BUS_ADDRESS SLIME_LOG
# The loader's own choices would hide the driver named.
unset VK_LOADER_DRIVERS_SELECT VK_LOADER_DRIVERS_DISABLE
if [ "$gpu" = 1 ]; then
    unset VK_DRIVER_FILES
else
    export VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD"
fi

# Starts the program named $1, whose command follows, traced, and waits until its log says the
# line that $2 names.
start() {
    local name=$1 ready=$2
    shift 2
    SLIME_TRACE="$work/$name.json" "$@" 2>"$work/$name.log" &
    program_pid=$!
    for _ in $(seq 600); do
        grep -q "$ready" "$work/$name.log" && return
        kill -0 "$program_pid" 2>/dev/null || break
        sleep 0.1
    done
    echo "$name did not say \"$ready\" within 60 s:" >&2
    cat "$work/$name.log" >&2
    exit 1
}

# Stops the program that runs, which must still run and stop well, then reads its trace.
finish() {
    local name=$1
    shift
    sleep 0.5
    kill -0 "$program_pid" 2>/dev/null || {
        echo "$name ended before its inputs did:" >&2
        cat "$work/$name.log" >&2
        exit 1
    }
    kill "$program_pid"
    local status=0
    wait "$program_pid" || status=$?
    program_pid=
    [ "$status" = 0 ] || {
        echo "$name ended with status $status:" >&2
        cat "$work/$name.log" >&2
        exit 1
    }
    echo "$name:"
    grep -m1 -o "GPU adapter name=[^=]*api" "$work/$name.log" | sed 's/ api$//' || true
    scripts/frame-pacing.py "$work/$name.json" --skip 0 "$@"
}

game_frame=$(python3 -I -c 'print(1000 / 60)')
for inputs in apart in-a-row; do
    start "editor, $inputs" "the first image is presented" "$editor" \
        --level "$work/yard.scene" --assets target/cooked/examples --journal "$work/yard.journal"
    scripts/compositor-input.py give "$inputs"
    finish "editor, $inputs"
    start "game, $inputs" "the world is drawn whole" "$game" --new --save "$work/run.save"
    scripts/compositor-input.py give "$inputs"
    finish "game, $inputs" --frame "$game_frame"
done
