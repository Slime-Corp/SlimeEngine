#!/usr/bin/env bash
# Runs the editor and the game in one compositor of the series, headless, and writes what it found
# (docs/adr/0195-a-series-of-headless-compositors.md,
# docs/adr/0240-the-series-input-its-table-and-its-jobs.md,
# docs/adr/0337-yuna-in-westons-place.md): Yuna, sway, KWin, Mutter, or X11 through Xvfb. CI's
# `compositors` workflow runs it for each, side by side.
#
#     nix develop .#compositors -c scripts/compositors.sh yuna|sway|kwin|mutter|x11
#
# On an output of 1920 by 1080 logical pixels, at 240 Hz where the compositor allows it, it lists
# the compositor's protocols (`wayland-info`); traces the frames of the `window` example, at most
# 240 a second; reads in the editor's log, written with WAYLAND_DEBUG, how it adapts: its
# decorations, its cursor, its clipboard, and a round trip through the clipboard by a person's keys,
# which scripts/compositor-input.py gives; runs the agents'
# sessions of the editor and of the game, which find them at rest, and minimizes the game
# (slime-mcp's `edit_window` and `drive`); runs uwui's desktop host's example, at rest, typed
# into, and reads who draws its bar and how its cursor is set; copies and pastes between two of it;
# writes in it through an input method that a test drives, where the compositor takes one; where uwui
# draws the bar, moves, resizes, maximizes, restores, minimizes and closes the window by it; then
# reads the window's scale, the engine's and the host's, on an output at a fractional
# scale. What it observes must match the compositor's column of docs/compositors.md, or
# it fails. Its report, logs and figures go to target/compositors/<compositor>/; drawn with
# lavapipe, on a session bus of its own. It fetches and cooks the game's zone first, as
# `scripts/check.sh game` does.
set -euo pipefail
cd "$(dirname "$0")/.."

name=${1:-}
case "$name" in
    yuna | sway | kwin | mutter | x11) ;;
    *)
        echo "usage: scripts/compositors.sh yuna|sway|kwin|mutter|x11" >&2
        exit 2
        ;;
esac
: "${SLIME_COMPOSITORS:?run this script in the shell of the series: nix develop .#compositors}"
unset VK_LOADER_DRIVERS_SELECT VK_LOADER_DRIVERS_DISABLE

# A session bus of its own, which activates no service: KWin and Mutter give their input there,
# and nothing reaches the desktop's.
if [ -z "${SLIME_COMPOSITORS_BUS:-}" ]; then
    bus=$(mktemp -d)
    trap 'rm -rf "$bus"' EXIT
    cat >"$bus/session.conf" <<CONF
<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:tmpdir=$bus</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
CONF
    status=0
    SLIME_COMPOSITORS_BUS=$bus dbus-run-session --config-file="$bus/session.conf" -- "$0" "$@" ||
        status=$?
    exit "$status"
fi

report=target/compositors/$name
rm -rf "$report"
mkdir -p "$report"
observations=$report/observations.txt
work=$(mktemp -d)
compositor_pid=
input_pid=
method_pid=
# Stops the input's servers, then the compositor, each by its own pid, killed if it has not ended
# within 10 s.
stop_compositor() {
    for pid in $input_pid $method_pid $compositor_pid; do
        kill "$pid" 2>/dev/null || true
        for _ in $(seq 100); do
            kill -0 "$pid" 2>/dev/null || break
            sleep 0.1
        done
        kill -KILL "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
    done
    input_pid= method_pid= compositor_pid=
}
trap 'stop_compositor; rm -rf "$work"' EXIT

step() { printf '\n==> %s: %s\n' "$name" "$*"; }
# Writes an observation, which the report and the comparison read.
observe() { echo "$1: $2" | tee -a "$observations"; }

# Reads and uses uwui's desktop host's example as a screen reader does, through AT-SPI (ADR-0397).
screen_reader() {
    step "uwui's desktop host read and used through AT-SPI"
    run UWUI_FRAME_SHADOW=1 timeout -k 10 180 scripts/screen-reader-check.sh application \
        target/debug/examples/application >"$report/screen-reader.txt" 2>&1 ||
        { cat "$report/screen-reader.txt"; exit 1; }
    observe "uwui's host's screen readers" \
        "read and used, $(sed -n 's/^boxes: //p' "$report/screen-reader.txt")"
}

step "Build"
# `world` is the game that `edit_window`'s editor plays.
cargo build --locked --example editor --example window --example world
cargo build --locked -p hunnawood
cargo test --locked --no-run -p slime-mcp --test compositor --test edit_window --test drive
cargo build --locked -p uwui-desktop --example application
cargo test --locked --no-run -p uwui-desktop --test rest
# With its host named, here and where they run: alone, the layer asks other features of a few crates,
# and the screen readers' adapter would be built twice.
cargo test --locked --no-run -p uwui-desktop -p uwui-windowing --test x11 --test x11_clipboard
cooked=target/cooked/examples
cargo run --locked -p slime-cook -- cook examples/assets "$cooked"
scripts/fetch-assets.sh zone/
cargo run --locked --release -p slime-cook -- cook games/hunnawood/assets/zone target/cooked/hunnawood

# The compositor's output: 1920 by 1080 logical pixels, refreshing at 240 Hz where it can.
# Starts the compositor at the scale given, and sets the environment through which programs reach
# it; its own files go to the work directory, never the user's. KWin, which starts its input method
# itself, is given the program that a second argument names.
start_compositor() {
    local scale=$1 method=${2:-}
    stop_compositor
    rm -rf "$work/runtime" "$work/home"
    mkdir -m 700 "$work/runtime"
    mkdir -p "$work/home"
    export XDG_RUNTIME_DIR=$work/runtime
    export XDG_CONFIG_HOME=$work/home/config XDG_DATA_HOME=$work/home/data
    export XDG_STATE_HOME=$work/home/state XDG_CACHE_HOME=$work/home/cache
    unset WAYLAND_DISPLAY DISPLAY SLIME_COMPOSITOR_INPUT SLIME_INPUT_METHOD
    # KWin and Mutter draw with EGL on the CPU, as on CI's runners, which have no GPU. nixpkgs'
    # loader of EGL finds the system's drivers in /run/opengl-driver on NixOS, and none elsewhere:
    # there it is given nixpkgs' Mesa, which, given on NixOS, would mix with the system's.
    local egl=(env LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe)
    [ -d /run/opengl-driver/share/glvnd/egl_vendor.d ] ||
        egl+=(__EGL_VENDOR_LIBRARY_FILENAMES="$SLIME_MESA_EGL")
    local log=$report/compositor-$scale${method:+-method}.log socket=slime-series
    case "$name" in
        yuna)
            # Floating, a window opens at the size that it asks, as in Mutter, rather than in a
            # column that leaves the middle of the output, where the editor's session puts the
            # pointer. Its Xwayland takes a display in the system's /tmp/.X11-unix, which no option
            # turns off, and frees it as Yuna ends.
            yuna --headless --agent-seat --floating --output "1920x1080@240,$scale" >"$log" 2>&1 &
            ;;
        sway)
            # No Xwayland, which would write into the system's /tmp/.X11-unix.
            printf 'output HEADLESS-1 mode --custom 1920x1080@240Hz scale %s\nxwayland disable\n' \
                "$scale" >"$work/sway.config"
            WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman \
                sway -c "$work/sway.config" >"$log" 2>&1 &
            ;;
        kwin)
            # Its virtual output refreshes at 60 Hz, which neither an option nor a custom mode of
            # its settings changes. `--scale` is lost to the output's settings, which KWin writes
            # at its first start: they are given the scale, and KWin started again.
            local kwin=("${egl[@]}" kwin_wayland --virtual --socket $socket --width 1920 --height 1080
                --no-lockscreen ${method:+--inputmethod "$method"})
            if [ "$scale" != 1 ]; then
                "${kwin[@]}" >"$log" 2>&1 &
                compositor_pid=$!
                for _ in $(seq 100); do
                    [ -s "$XDG_CONFIG_HOME/kwinoutputconfig.json" ] && break
                    sleep 0.1
                done
                stop_compositor
                python3 -I -c 'import json, sys
path, scale = sys.argv[1], float(sys.argv[2])
settings = json.load(open(path))
for section in settings:
    if section["name"] == "outputs":
        for output in section["data"]:
            output["scale"] = scale
json.dump(settings, open(path, "w"), indent=4)' "$XDG_CONFIG_HOME/kwinoutputconfig.json" "$scale"
            fi
            "${kwin[@]}" >>"$log" 2>&1 &
            ;;
        mutter)
            # Its settings in memory, never in the user's dconf.
            "${egl[@]}" GSETTINGS_BACKEND=memory mutter --no-x11 --headless \
                --virtual-monitor 1920x1080@240 --wayland-display $socket >"$log" 2>&1 &
            ;;
        x11)
            # Xvfb gives no refresh rate, and no scale.
            Xvfb -displayfd 3 -screen 0 1920x1080x24 -nolisten tcp 3>"$work/display" >"$log" 2>&1 &
            ;;
    esac
    compositor_pid=$!
    for _ in $(seq 100); do
        if [ "$name" = x11 ]; then
            [ -s "$work/display" ] && break
        else
            # Yuna and sway name their socket themselves, `wayland-1`.
            [ "$name" = yuna ] || [ "$name" = sway ] &&
                socket=$(find "$work/runtime" -maxdepth 1 -name 'wayland-*' -type s -printf '%f\n' |
                    head -n 1)
            [ -S "$work/runtime/$socket" ] && break
        fi
        kill -0 "$compositor_pid" 2>/dev/null || break
        sleep 0.1
    done
    if [ "$name" = x11 ]; then
        [ -s "$work/display" ] || { cat "$log"; exit 1; }
        export DISPLAY=:$(cat "$work/display")
    else
        [ -S "$work/runtime/$socket" ] || { echo "$name did not start:"; cat "$log"; exit 1; }
        export WAYLAND_DISPLAY=$socket
    fi
    if [ "$name" = mutter ] && [ "$scale" != 1 ]; then
        gdctl set --logical-monitor --primary --monitor Meta-0 --scale "$scale" >>"$log" 2>&1
    fi
    # The first client may come before the compositor has made its output: wait until one shows.
    for _ in $(seq 100); do
        if [ "$name" = x11 ]; then
            xdotool getdisplaygeometry >/dev/null 2>&1 && break
        else
            wayland-info 2>/dev/null | grep -q "'wl_output'" && break
        fi
        sleep 0.1
    done
    # The input's server, which holds a keyboard and a pointer for the whole session.
    local input=$work/input.socket
    rm -f "$input"
    scripts/compositor-input.py serve "$name" "$input" >"$report/input-$scale.log" 2>&1 &
    input_pid=$!
    # Longer than the server waits for its devices, 10 s.
    for _ in $(seq 200); do
        [ -S "$input" ] && break
        kill -0 "$input_pid" 2>/dev/null || break
        sleep 0.1
    done
    [ -S "$input" ] || { echo "the input's server did not start:"; cat "$report/input-$scale.log"; exit 1; }
    export SLIME_COMPOSITOR_INPUT=$input
}

# Starts the input method that uwui's host's tests drive (scripts/compositor-input.py), and sets the
# environment through which they reach it: a client of sway's; KWin's own, in a KWin started for it;
# Yuna's, whose agents alone drive it, in a Yuna of theirs, whose display the tests are given.
start_method() {
    local socket=$work/method.socket log=$report/method.log
    local serve=("$PWD/scripts/compositor-input.py" method "$name" "$socket")
    if [ "$name" = kwin ]; then
        printf '#!%s\nexec %s >"%s" 2>&1\n' "$BASH" "${serve[*]@Q}" "$PWD/$log" >"$work/method"
        chmod +x "$work/method"
        start_compositor 1 "$work/method"
    else
        "${serve[@]}" >"$work/method.told" 2>"$log" &
        method_pid=$!
    fi
    for _ in $(seq 200); do
        [ -S "$socket" ] && break
        sleep 0.1
    done
    [ -S "$socket" ] || { echo "the input method did not start:"; cat "$log"; exit 1; }
    export SLIME_INPUT_METHOD=$socket
    [ "$name" != yuna ] || export WAYLAND_DISPLAY="$(sed -n 's/^display //p' "$work/method.told")"
}

# A program of the engine's, drawn with lavapipe, without the series' bus, as CI runs it.
run() {
    env -u DBUS_SESSION_BUS_ADDRESS VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" SLIME_SERIES=$name "$@"
}
# The same with Vulkan's validation layer, for uwui's desktop host, which draws with Vulkan itself
# (ADR-0400): any message of it fails the test.
run_validated() { run VK_ADD_LAYER_PATH="$SLIME_VULKAN_LAYERS" "$@"; }

start_compositor 1

step "Protocols"
if [ "$name" = x11 ]; then
    echo "X11 has no protocols of Wayland's: wayland-info lists none" >"$report/protocols.txt"
else
    wayland-info >"$report/protocols.txt"
    scripts/compositors.py protocols "$report/protocols.txt" | tee -a "$observations"
fi

step "Frames: the window example's, 600 of them at most 240 a second, traced"
run SLIME_TRACE="$work/window.json" SLIME_LOG=info timeout -k 10 120 \
    target/debug/examples/window --frames 600 --frame-rate 240 2>"$report/window.log" ||
    { cat "$report/window.log" "$report/compositor-1.log"; exit 1; }
grep -o 'backend="[a-z0-9]*"' "$report/window.log" | head -n 1 | tr -d '"' | sed 's/backend=/Backend: /' |
    tee -a "$observations"
scripts/frame-pacing.py "$work/window.json" | tee "$report/frames.txt"

step "How the editor adapts: an agent's session through the MCP server, with a person's input"
debug=
[ "$name" = x11 ] || debug=client
run WAYLAND_DEBUG=$debug timeout -k 10 300 \
    cargo test --locked -p slime-mcp --test compositor -- "$cooked" | tee "$work/adapts.txt" ||
    { cat "$report/compositor-1.log"; exit 1; }
grep '^clipboard: ' "$work/adapts.txt" | sed 's/^clipboard: /Clipboard round trip: /' |
    tee -a "$observations"
editor_log=$(sed -n 's/^log: //p' "$work/adapts.txt")
cp "$editor_log" "$report/editor.log"
if grep -q "fields will copy and paste nothing" "$report/editor.log"; then
    observe "Clipboard" "none"
else
    observe "Clipboard" "opened"
fi
[ "$name" = x11 ] || scripts/compositors.py trace "$report/editor.log" | tee -a "$observations"

step "The agents' sessions of the editor and of the game, and their rest"
run timeout -k 10 300 cargo test --locked -p slime-mcp --test edit_window -- "$cooked" ||
    { cat "$report/compositor-1.log"; exit 1; }
run timeout -k 10 300 cargo test --locked -p slime-mcp --test drive | tee "$work/drive.txt" ||
    { cat "$report/compositor-1.log"; exit 1; }
grep '^minimized: ' "$work/drive.txt" | sed 's/^minimized: /Game minimized: /' | tee -a "$observations"
observe "Agents' sessions and rest" "pass"

step "uwui's desktop host: an application on uwui alone, at rest, woken by the pointer, typed into, ended by a signal, its device and surface lost, several windows"
# Its own layers (ADR-0270, ADR-0311, ADR-0313): Wayland's, and X11's, whose window under Xvfb has
# no window manager and takes the keys as the window under the pointer.
# On Wayland, the test writes the example's protocol, logged with WAYLAND_DEBUG=client, on its
# standard error.
run_validated timeout -k 10 300 cargo test --locked -p uwui-desktop --test rest -- --nocapture --exact \
    the_application_rests_wakes_for_the_pointer_and_ends_on_a_signal \
    2>"$report/application.log" | tee "$work/application.txt" ||
    { cat "$report/application.log"; exit 1; }
observe "uwui's host at rest" "pass"
observe "uwui's host's keys" "$(sed -n 's/^keys: //p' "$work/application.txt")"
if [ "$name" = x11 ]; then
    # Xvfb has no window manager to draw a bar. Present tells each image shown where the driver
    # presents through it, which a software one does not, with RandR's period, which Xvfb does not
    # give: the test tells which.
    observe "uwui's host's period told" "$(sed -n 's/^period: //p' "$work/application.txt")"
else
    observe "uwui's host's cursor" "$(sed -n 's/^cursor: //p' "$work/application.txt")"
    # xdg-decoration's mode 2 is the server's side; elsewhere uwui draws the bar (ADR-0326).
    if grep -q -E 'zxdg_toplevel_decoration_v1#[0-9]+\.configure\(2\)' "$report/application.log"; then
        observe "uwui's host's bar" "the compositor's"
    elif grep -q 'zxdg_toplevel_decoration_v1' "$report/application.log"; then
        observe "uwui's host's bar" "uwui's, the compositor's refused"
    else
        observe "uwui's host's bar" "uwui's, no protocol"
    fi
    # The display's period that wp_presentation tells with each image shown, `presented`'s fourth
    # argument in nanoseconds, zero where the compositor does not know it (ADR-0309).
    refresh=$(grep -m 1 -o -E 'wp_presentation_feedback#[0-9]+\.presented\([^)]*\)' \
        "$report/application.log" | cut -d, -f4 | tr -d ' ' || true)
    case "$refresh" in
        "") observe "uwui's host's period told" "no image shown told" ;;
        0) observe "uwui's host's period told" "none, measured from the signals" ;;
        *) observe "uwui's host's period told" "$(awk -v nanos="$refresh" 'BEGIN { printf "%.3f ms", nanos / 1e6 }')" ;;
    esac
fi
# Its device lost on purpose, then its surface, each drawn again; the fourth device lost ends it
# (ADR-0264, ADR-0305).
run_validated timeout -k 10 120 cargo test --locked -p uwui-desktop --test rest -- --nocapture --exact \
    the_application_draws_again_after_its_device_and_its_surface_are_lost \
    2>"$report/application-lost.log" | tee "$work/application-lost.txt" ||
    { cat "$report/application-lost.log"; exit 1; }
observe "uwui's host's losses" "$(sed -n 's/^lost: //p' "$work/application-lost.txt")"
# The same losses while its window changes its size, alone and together.
run_validated timeout -k 10 120 cargo test --locked -p uwui-desktop --test rest -- --nocapture --exact \
    the_application_draws_again_after_losses_during_a_resize 2>"$report/application-lost-resized.log" ||
    { cat "$report/application-lost-resized.log"; exit 1; }
# Several windows (ADR-0324): two at rest, the first closed while the second goes on, a third
# opened, a termination signal asked once for both; then the last window closed ending the run.
run_validated timeout -k 10 120 cargo test --locked -p uwui-desktop --test rest -- --nocapture \
    --test-threads=1 --exact several_windows_rest_close_one_by_one_and_end_on_one_question \
    the_last_window_closed_ends_the_run 2>"$report/application-windows.log" ||
    { cat "$report/application-windows.log"; exit 1; }
observe "uwui's host's windows" "two at rest, closed one by one"
# A text copied and pasted between two programs (ADR-0379), and whether the compositor keeps it once
# its program ended.
run_validated timeout -k 10 120 cargo test --locked -p uwui-desktop --test rest -- --nocapture --exact \
    a_text_is_copied_and_pasted_between_programs \
    2>"$report/application-clipboard.log" | tee "$work/application-clipboard.txt" ||
    { cat "$report/application-clipboard.log"; exit 1; }
observe "uwui's host's clipboard" "$(sed -n 's/^clipboard: //p' "$work/application-clipboard.txt")"
if [ "$name" != x11 ]; then
    # uwui's frame, its shadow forced on lavapipe (ADR-0328): its margins, geometry, input and
    # opaque regions and its image's alpha, read in its protocol.
    run_validated timeout -k 10 120 cargo test --locked -p uwui-desktop --test rest -- --nocapture \
        --exact the_frame_gives_the_compositor_its_margins_regions_and_alpha 2>"$report/application-frame.log" |
        tee "$work/application-frame.txt" ||
        { cat "$report/application-frame.log"; exit 1; }
    observe "uwui's host's frame" \
        "$(sed -n 's/^\(test .* \.\.\. \)\{0,1\}frame: //p' "$work/application-frame.txt")"
fi
if [ "$name" = x11 ]; then
    # X11's layer as another client sees it: its fullscreen hint not taken for a window manager's
    # where none runs, believed where one does, its pings answered, its start told ended, its
    # signal held while hidden, a present told across a resize, a Wayland compositor that does not
    # answer leaving it to X11; keys typed, composed from the tests' own compose file; each
    # cursor's shape as XFixes shows it; the scale of the X resources' `Xft.dpi`. One test at a
    # time: one covers the whole screen.
    run env -u WAYLAND_DISPLAY DESKTOP_STARTUP_ID='launcher "q" back\slash_TIME1234567890' \
        XCOMPOSEFILE="$PWD/crates/uwui-windowing/tests/compose/Compose" \
        timeout -k 10 120 cargo test --locked -p uwui-desktop -p uwui-windowing --test x11 -- --test-threads=1 \
        --nocapture 2>"$report/x11-layer.log" | tee "$work/x11-layer.txt" ||
        { cat "$report/x11-layer.log"; exit 1; }
    observe "uwui's host's cursor" "$(sed -n 's/^\(test .* \.\.\. \)\{0,1\}cursor: //p' "$work/x11-layer.txt")"
    # X11's clipboard against another client, which the tests play (ADR-0384): its forms, its long
    # texts in pieces, programs that leave or say nothing, a clipboard manager as the run ends.
    run env -u WAYLAND_DISPLAY timeout -k 10 120 cargo test --locked -p uwui-desktop -p uwui-windowing \
        --test x11_clipboard -- --test-threads=1 --nocapture 2>"$report/x11-clipboard.log" |
        tee "$report/x11-clipboard.txt" ||
        { cat "$report/x11-clipboard.log"; exit 1; }
    # The example at rest while another window is clicked, scrolled and typed Shift into.
    run_validated timeout -k 10 120 cargo test --locked -p uwui-desktop --test rest -- --nocapture --exact \
        the_application_rests_through_a_click_elsewhere 2>"$report/application-elsewhere.log" ||
        { cat "$report/application-elsewhere.log"; exit 1; }
    screen_reader
fi

# uwui's bar, where the compositor draws none (ADR-0326): the window moved by its caption, resized
# by its corner, maximized, restored, minimized, then closed by its buttons.
if [ "$name" != x11 ]; then
    step "uwui's bar: the window moved, resized, maximized, restored, minimized and closed by it"
    run_validated timeout -k 10 120 cargo test --locked -p uwui-desktop --test rest -- --nocapture --exact \
        the_window_moves_resizes_maximizes_minimizes_and_closes_by_its_bar \
        2>"$report/application-bar.log" | tee "$work/application-bar.txt" ||
        { cat "$report/application-bar.log"; exit 1; }
    observe "uwui's host's bar's parts" "$(sed -n 's/^bar: //p' "$work/application-bar.txt")"
fi

# An input method (ADR-0387), which Mutter takes from GNOME Shell alone, and which X11's layer does
# not serve.
case "$name" in
    yuna | sway | kwin)
        step "uwui's desktop host written in through an input method, which a test drives"
        start_method
        run_validated timeout -k 10 120 cargo test --locked -p uwui-desktop --test rest -- --nocapture \
            --test-threads=1 --exact an_input_method_writes_in_a_field \
            a_composition_left_is_kept_and_nothing_of_it_comes_late \
            an_input_method_ends_and_another_comes a_field_that_takes_text_rests \
            2>"$report/application-method.log" | tee "$work/application-method.txt" ||
            { cat "$report/application-method.log" "$report/method.log"; exit 1; }
        observe "uwui's host's input method" \
            "$(sed -n 's/^\(test .* \.\.\. \)\{0,1\}method: //p' "$work/application-method.txt" |
                paste -s -d ';' | sed 's/;/; /g')"
        ;;
esac

step "Scale: the window example on an output at a fractional scale"
case "$name" in
    x11)
        observe "Window's scale" "— X11 gives no scale for an output"
        # The layer's own test, above, sets `Xft.dpi` to 144.
        observe "uwui's host's scale" "$(sed -n 's/^\(test .* \.\.\. \)\{0,1\}scale: //p' "$work/x11-layer.txt")"
        ;;
    *)
        start_compositor 1.5
        run SLIME_LOG=info timeout -k 10 120 target/debug/examples/window --frames 30 \
            2>"$report/window-scaled.log" ||
            { cat "$report/window-scaled.log"; exit 1; }
        # The scale that the window was created at, or the last that the compositor gave it after.
        scale=$(grep -o 'scale_factor[=:] *[0-9.]*' "$report/window-scaled.log" | tail -n 1 |
            grep -o '[0-9.]*$')
        observe "Window's scale" "$scale"
        # uwui's desktop host, on its own Wayland layer: the scale that its window drew at.
        run_validated timeout -k 10 120 cargo test --locked -p uwui-desktop --test rest -- --nocapture \
            --exact the_window_draws_at_the_scale_that_the_compositor_prefers \
            2>"$report/application-scaled.log" | tee "$work/application-scaled.txt" ||
            { cat "$report/application-scaled.log"; exit 1; }
        observe "uwui's host's scale" "$(sed -n 's/^scale: //p' "$work/application-scaled.txt")"
        # At this scale, and in a frame whose margins uwui draws where the compositor draws none.
        screen_reader
        ;;
esac
stop_compositor

step "Compared with docs/compositors.md"
scripts/compositors.py compare docs/compositors.md "$name" "$observations" | tee "$report/compared.txt"
