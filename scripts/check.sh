#!/usr/bin/env bash
# Runs every automated check that a merge asks (AGENTS.md, "Done"); CONTRIBUTING.md, "Checks", says
# what they are. CI runs it unchanged, inside the Nix development shell, in six jobs side by side
# (ADR-0123, ADR-0155, ADR-0228, ADR-0247): `nix develop --no-update-lock-file -c scripts/check.sh lint`, the
# checks that read the code without running it, formatting, clippy, rustdoc, the dependencies and
# the documentation's links, `... scripts/check.sh headless`, the build, the tests and every run
# that needs neither a compositor nor the sample game's zone, `... scripts/check.sh windowed`, the
# examples and the windowed lifecycle test run in headless Yuna compositors, and
# `... scripts/check.sh game`, everything that reads the sample game's zone, which it fetches and
# cooks first (the flag makes an incomplete flake.lock an error instead of a silent update), and
# `... scripts/check.sh gles`, the engine's drawing of uwui's canvas on wgpu's GL backend, which
# nothing else builds (ADR-0247), and `... scripts/check.sh web`, uwui's canvas and its display
# lists drawn with the browser's WebGPU, in a Chromium without a screen (ADR-0400), for which it
# enters the shell
# `.#web`. Without an argument, it runs the six parts, one after the other. `docs` checks the links
# between Markdown files, the form of the pages of rules, the lengths and the changelog's fragments
# alone, which the lint part does too: CI's `docs` workflow runs it, with lychee and Python alone, on
# a change of Markdown files outside the crates (ADR-0188, ADR-0281).
#
# `--fast` is for the work under way, before each commit: what can tell most within two minutes, once
# the workspace is built. It ends by naming what it left out, and never says that a change is ready to
# merge: that takes the six parts.
set -euo pipefail
cd "$(dirname "$0")/.."

part=${1:-all}
case "$part" in
    all | lint | headless | windowed | game | gles | web | docs | --fast) ;;
    *)
        echo "usage: scripts/check.sh [--fast|lint|headless|windowed|game|gles|web|docs]" >&2
        exit 2
        ;;
esac
# The Nix development shell sets this variable (flake.nix). Without the shell, the GPU tests and the
# samples would fail only after minutes of other checks.
[ "$part" = docs ] || : "${SLIME_LAVAPIPE_ICD:?run this script inside nix develop}"
# The checks render on lavapipe, which VK_DRIVER_FILES names: a choice of drivers that the user's
# environment makes, as `VK_LOADER_DRIVERS_SELECT=*radeon*`, would hide it from the Vulkan loader.
unset VK_LOADER_DRIVERS_SELECT VK_LOADER_DRIVERS_DISABLE

# Whether the part named runs.
runs() { [ "$part" = all ] || [ "$part" = "$1" ]; }

step() { printf '\n==> %s\n' "$*"; }

# The sample, cooked from empty directories by the headless part, and drawn by the windowed part.
cooked=target/check-cooked

# The windowed runs go into headless Yuna compositors (ADR-0321), each on a seat that takes a
# person's keys and pointer. A private runtime directory keeps them apart from the one the developer
# may be using; its path stays short, as a socket's is limited to 108 bytes.
runtime=$(mktemp -d)
# The compositors and the input's servers, ended with the script.
started=()
# Ends the web's browser and its driver, which outlive the tests' runner when it is killed. The
# script's directory tells them: the browser keeps its profile there, and writes over its own
# environment, which is all that tells its driver.
end_browser() {
    pkill -KILL -f -- "--user-data-dir=$runtime/" || true
    grep -slzxF "TMPDIR=$runtime" /proc/[0-9]*/environ | cut -d / -f 3 | xargs -r kill -KILL
}
# `kill` fails when a process has already exited; that must not skip the rest of the cleanup.
trap 'kill "${started[@]}" 2>/dev/null || true; end_browser 2>/dev/null || true; rm -rf "$runtime"' EXIT
# `start_yuna`, with `$runtime` and `started` above.
. scripts/yuna.sh
# Serves a person's keys and pointer on the Yuna whose socket the first argument names, through its
# virtual keyboard and pointer, on the socket that the second argument names, which
# `SLIME_COMPOSITOR_INPUT` gives the tests (scripts/compositor-input.py).
serve_input() {
    local pid
    XDG_RUNTIME_DIR=$runtime WAYLAND_DISPLAY=$1 scripts/compositor-input.py serve yuna "$2" \
        >"$runtime/input.log" 2>&1 &
    pid=$!
    started+=("$pid")
    # Longer than the server waits for its devices, 10 s, as scripts/compositors.sh waits.
    for _ in $(seq 200); do
        [ -S "$2" ] && return
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.1
    done
    echo "the input's server did not start:"
    cat "$runtime/input.log"
    exit 1
}

# Serves an input method that a test drives, in a Yuna of its own, on the socket `$runtime/method`,
# which `SLIME_INPUT_METHOD` gives the tests; writes its display in `$runtime/method.told`.
serve_method() {
    local pid
    XDG_RUNTIME_DIR=$runtime scripts/compositor-input.py method yuna "$runtime/method" \
        >"$runtime/method.told" 2>"$runtime/method.log" &
    pid=$!
    started+=("$pid")
    for _ in $(seq 200); do
        [ -S "$runtime/method" ] && return
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.1
    done
    echo "the input method did not start:"
    cat "$runtime/method.log"
    exit 1
}

# The packages that the change not committed yet touches, one a line.
changed_packages() {
    local file directory
    { git diff --name-only HEAD; git ls-files --others --exclude-standard; } | while read -r file; do
        directory=$(dirname "$file")
        while [ "$directory" != . ] && [ ! -f "$directory/Cargo.toml" ]; do
            directory=$(dirname "$directory")
        done
        [ "$directory" = . ] || sed -n '/^\[package\]/,/^\[/s/^name = "\(.*\)"/\1/p' "$directory/Cargo.toml"
    done | sort -u
}

if [ "$part" = --fast ]; then
    step "Formatting"
    cargo fmt --all --check

    step "Clippy, for Linux, with the features that the workspace turns on"
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --locked -- -D warnings

    step "The unit tests of the packages changed since the last commit"
    packages=$(changed_packages)
    if [ -n "$packages" ]; then
        echo "${packages//$'\n'/ }"
        # A library, programs, or both: cargo fails on `--lib` where no package asked has a library.
        mapfile -t targets < <(cargo metadata --no-deps --format-version 1 --locked | python3 -I -c '
import json, sys
changed, kinds = set(sys.argv[1:]), set()
for package in json.load(sys.stdin)["packages"]:
    held = {kind for target in package["targets"] if target["test"] for kind in target["kind"]}
    held = {"--bins" if kind == "bin" else "--lib" for kind in held if kind == "bin" or kind.endswith("lib") or kind == "proc-macro"}
    if package["name"] in changed and held:
        kinds |= held
        print("--package=" + package["name"])
print("\n".join(sorted(kinds)))' $packages)
        if [ -n "${targets[*]}" ]; then
            cargo test --locked "${targets[@]}"
        else
            echo "no library nor program among them"
        fi
    else
        echo "none is changed"
    fi
fi

if runs lint; then
    step "Formatting"
    cargo fmt --all --check

    step "Clippy"
    # `CARGO_BUILD_WARNINGS=deny` makes Cargo's lints errors too, as `-D warnings` does rustc's and
    # clippy's (ADR-0304): among them, a `[dependencies]` entry that neither the library nor a
    # program uses, even if an example or a test does, which belongs in dev-dependencies, and a
    # `[build-dependencies]` entry that the build script does not use. Dev-dependencies it does not
    # check. CONTRIBUTING.md, "Dependencies", says what to do when it is wrong.
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --locked -- -D warnings
    # uwui's desktop host with its channel for agents, which nothing in the workspace turns on
    # (ADR-0336): asked of the workspace, so that the host alone is compiled again.
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --features uwui-desktop/agents --locked -- -D warnings
    # `--all-targets` leaves out the test targets marked `test = false`, so they are named here, in a
    # separate command: cargo ignores `--test` when `--all-targets` is given.
    cargo clippy --locked -p slime-app --test windowed_lifecycle -- -D warnings
    cargo clippy --locked -p slime-mcp --test drive -- -D warnings
    cargo clippy --locked -p slime-mcp --test views -- -D warnings
    cargo clippy --locked -p slime-mcp --test interface -- -D warnings
    cargo clippy --locked -p slime-mcp --test attach -- -D warnings
    cargo clippy --locked -p slime-mcp --test widgets -- -D warnings
    cargo clippy --locked -p slime-mcp --test edit -- -D warnings
    cargo clippy --locked -p slime-mcp --test edit_files -- -D warnings
    cargo clippy --locked -p slime-mcp --test edit_window -- -D warnings
    cargo clippy --locked -p slime-mcp --test edit_zone -- -D warnings
    cargo clippy --locked -p slime-mcp --test resources -- -D warnings
    cargo clippy --locked -p slime-mcp --test answer -- -D warnings
    cargo clippy --locked -p slime-mcp --test compositor -- -D warnings
    cargo clippy --locked -p uwui-desktop --features agents --test rest -- -D warnings
    cargo clippy --locked -p uwui-windowing --test x11_clipboard -- -D warnings
    # The game built for shipping, without the development channel (ADR-0122): the code that stands in
    # for the channel is compiled only there.
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p hunnawood --no-default-features --all-targets -- -D warnings
    # uwui's interfaces drawn with Vulkan (ADR-0400), as its programs build it: without what the
    # engine alone is given of it, which the workspace's build turns on.
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-render --features vulkan --all-targets -- -D warnings
    # With Direct3D 12, on Windows alone, and with Metal, on macOS alone: elsewhere, the feature
    # brings nothing and breaks nothing.
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-render --features d3d12 --all-targets -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-render --features metal --all-targets -- -D warnings
    # uwui's desktop host as a program of uwui's builds it: without its tests, whose dependencies
    # would turn on features that it lacks.
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-desktop --lib -- -D warnings

    step "Clippy for Windows (compiles the Windows code paths without a Windows machine)"
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --features uwui-desktop/agents --locked --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-app --test windowed_lifecycle --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test drive --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test views --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test interface --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test attach --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test widgets --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test edit --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test edit_files --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test edit_window --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test edit_zone --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test resources --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test answer --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-mcp --test compositor --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p uwui-desktop --features agents --test rest --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p uwui-desktop --features agents --test windows --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p uwui-windowing --test tsf --target x86_64-pc-windows-msvc -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p hunnawood --no-default-features --all-targets --target x86_64-pc-windows-msvc -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-render --features d3d12 --all-targets --target x86_64-pc-windows-msvc -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-render --features vulkan,d3d12 --all-targets --target x86_64-pc-windows-msvc -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-desktop --lib --target x86_64-pc-windows-msvc -- -D warnings

    step "Clippy for macOS (compiles uwui's code for macOS without a Mac)"
    # uwui's crates and the engine's one that they use, which CI's macOS job tests
    # (ADR-0338).
    CARGO_BUILD_WARNINGS=deny cargo clippy -p 'uwui*' -p slime-color --all-targets \
        --features uwui-desktop/agents --locked --target aarch64-apple-darwin -- -D warnings
    # Left out of `--all-targets` by its `test = false`.
    cargo clippy --locked -p uwui-desktop --features agents --test macos --target aarch64-apple-darwin -- -D warnings
    # The canvas and the display lists drawn with Metal (ADR-0400): alone, then beside Vulkan's.
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-render --features metal --all-targets --target aarch64-apple-darwin -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-render --features vulkan,metal --all-targets --target aarch64-apple-darwin -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-desktop --lib --target aarch64-apple-darwin -- -D warnings

    step "Rustdoc"
    # With uwui's desktop host's channel for agents, whose items it documents (ADR-0336).
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --features uwui-desktop/agents --no-deps --locked
    # The editor's look, which only the examples' dev-dependency turns on, and so the workspace's
    # documentation leaves out (ADR-0148).
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked -p uwui --features editor-look
    # Interfaces drawn with Vulkan (ADR-0400), without what the engine alone is given.
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked -p uwui-render --features vulkan
    # And with Direct3D 12, which Windows' build alone holds, and Metal, which macOS's alone does.
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked -p uwui-render --features d3d12 --target x86_64-pc-windows-msvc
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked -p uwui-render --features metal --target aarch64-apple-darwin

    step "Dependencies (licenses, advisories, sources)"
    cargo deny --locked check
fi

if runs lint || [ "$part" = --fast ]; then
    step "No file nor function too long, but those listed, which may only shrink"
    python3 -I scripts/lengths.py

    step "Only slime-app's bridge and the engine's tests open slime-gfx's door to wgpu, and uwui-render's to the engine (ADR-0244, ADR-0406)"
    # Both features, `wgpu` and `parts`, are on wherever slime-app is, in every game: this check, not
    # the features, keeps the doors to the crate of each, to the bridge (crates/slime-app/src/drawing.rs
    # and the folder beside it) and to the engine's tests, the `tests` folders of its crates. The first
    # search reads comments too, for an example in the documentation is code. An import may also name a
    # module on a line of its own, or under another name: the second search finds the word `wgpu`
    # anywhere but in a comment, and the third finds `parts` where a path starts from it or where it is
    # renamed. slime-world is left out of the third, for a module of its own of that name.
    elsewhere=(-- '*.rs' ':!crates/slime-gfx/' ':!crates/slime-app/src/drawing.rs'
        ':!crates/slime-app/src/drawing/' ':(glob,exclude)crates/slime-*/tests/**')
    if git grep -n -E 'with_wgpu|WgpuLoan|EngineObjects|wgpu::|slime_gfx.*\bwgpu\b|uwui_render.*\bparts\b' \
        "${elsewhere[@]}" \
        || git grep -n -E -e '\bwgpu\b' --and --not -e '^[[:space:]]*//' "${elsewhere[@]}" \
        || git grep -n -E -e '\bparts(::| as\b)' --and --not -e '\bparts as ([iuf][0-9]+|[iu]size)\b' \
            "${elsewhere[@]}" ':!crates/slime-world/' ':!crates/uwui-render/'; then
        echo "the lines above open slime-gfx's door or uwui-render's: only slime-app's bridge and the engine's tests may"
        exit 1
    fi
    # What uwui-render opens to the engine is no contract of its own: no other manifest turns it on,
    # by its name alone or after the name of a dependency, itself optional or not.
    if git grep -n -E "[\"']([A-Za-z0-9_-]+\??/)?parts[\"']" -- '*Cargo.toml' ':!crates/slime-app/Cargo.toml'; then
        echo "the lines above turn on uwui-render's feature \`parts\`: slime-app alone may"
        exit 1
    fi
    # uwui-render names no engine crate but slime-color, which leaves with it; uwui's own links to
    # the engine leave at M6d.11 (docs/plan/m6d.11b.md). The tree is read first, so that a failure of
    # cargo stops the check rather than passing it.
    uwui_render_dependencies=$(cargo tree --locked -p uwui-render -e normal --depth 1 --prefix none)
    if grep -E '^slime-' <<< "$uwui_render_dependencies" | grep -v '^slime-color '; then
        echo "uwui-render depends on the engine crates above"
        exit 1
    fi
    # uwui-accesskit names no engine crate either, its tests none but slime-color, the color of a
    # color well, which leaves with uwui (ADR-0262).
    uwui_accesskit_dependencies=$(cargo tree --locked -p uwui-accesskit -e normal,dev --target all \
        --depth 1 --prefix none)
    if grep -E '^slime-' <<< "$uwui_accesskit_dependencies" | grep -v '^slime-color '; then
        echo "uwui-accesskit depends on the engine crates above"
        exit 1
    fi
    # Each crate under MIT OR Apache-2.0 holds both licences' texts, and LICENSE.md names it among
    # those that the engine's notice does not cover, or LICENSE.md would leave it under that notice.
    licensed_crates=0
    for manifest in crates/*/Cargo.toml; do
        grep -q '^license = "MIT OR Apache-2.0"$' "$manifest" || continue
        licensed_crates=$((licensed_crates + 1))
        crate=$(dirname "$manifest")
        for file in LICENSE-MIT LICENSE-APACHE; do
            [ -f "$crate/$file" ] || { echo "$crate is under MIT OR Apache-2.0 but holds no $file"; exit 1; }
        done
        grep -q -F "\`$crate\`" LICENSE.md || {
            echo "LICENSE.md does not name $crate among the crates under MIT OR Apache-2.0"
            exit 1
        }
    done
    # uwui's own crate is among them: a manifest's line written otherwise would skip them all.
    if ! grep -q '^license = "MIT OR Apache-2.0"$' crates/uwui/Cargo.toml || [ "$licensed_crates" -eq 0 ]; then
        echo "no crate's manifest reads as MIT OR Apache-2.0: the check above would pass on any"
        exit 1
    fi
    # uwui reads its documents in KDL, without the engine's reflection: neither slime-reflect nor
    # slime-serialize is in its tree, its tests' included, on any platform and with any feature
    # (ADR-0241).
    uwui_dependencies=$(cargo tree --locked -p uwui -e normal,build,dev --target all --all-features \
        --prefix none)
    if grep -E '^slime-(reflect|serialize) ' <<< "$uwui_dependencies"; then
        echo "uwui depends on the engine's reflection through the crates above"
        exit 1
    fi
    # uwui's core for agents depends on no other crate of uwui's nor of the engine's, so that a tool
    # speaks the protocol without building uwui's text and layout (ADR-0246).
    uwui_agent_dependencies=$(cargo tree --locked -p uwui-agent -e normal --target all \
        --all-features --prefix none)
    if grep -E '^(uwui|slime)-' <<< "$uwui_agent_dependencies" | grep -v '^uwui-agent '; then
        echo "uwui-agent depends on the crates above"
        exit 1
    fi
    # uwui's channel for agents depends on none of the engine's crates, and of uwui's on its core
    # for agents and its reader of KDL alone, so that a tool links it without uwui's text and layout
    # (ADR-0321, ADR-0333).
    uwui_agent_channel_dependencies=$(cargo tree --locked -p uwui-agent-channel -e normal --target all \
        --prefix none)
    if grep -E '^(uwui|slime)-' <<< "$uwui_agent_channel_dependencies" |
        grep -v -E '^uwui-(agent-channel|agent|kdl) '; then
        echo "uwui-agent-channel depends on the crates above"
        exit 1
    fi
    # uwui's MCP library depends on no crate of the engine's: the engine's families are added by
    # slime-mcp (ADR-0269).
    uwui_mcp_dependencies=$(cargo tree --locked -p uwui-mcp -e normal --target all --prefix none)
    if grep -E '^slime-' <<< "$uwui_mcp_dependencies"; then
        echo "uwui-mcp depends on the engine crates above"
        exit 1
    fi

    step "No kept copy of a family's version changed (ADR-0308)"
    # A family's kept copy, `families/<family>.<version>.txt`, holds what its version held when it
    # was raised: each one tracked, in the working tree, must hold what it held in the commit that
    # first added it at its path. A slip reverted passes, as does a crate that moves; a kept copy
    # removed is not checked here, but its family's test fails while its version's is missing. The
    # history is read, so a shallow clone, which lacks it, is refused: CI's lint job fetches it whole.
    if [ "$(git rev-parse --is-shallow-repository)" = true ]; then
        echo "a shallow clone holds too little history to check the kept copies: fetch it whole"
        exit 1
    fi
    # Read first, so that a failure of git stops the check rather than passing it.
    kept_copies=$(git ls-files -- ':(glob)crates/*/families/*.[0-9]*.txt')
    changed=()
    while IFS= read -r kept_copy; do
        [ -n "$kept_copy" ] || continue
        added=$(git log --diff-filter=A --no-renames --reverse --format=%H -- "$kept_copy")
        added=${added%%$'\n'*}
        # A kept copy added in the working tree alone has nothing to be compared with.
        [ -n "$added" ] || continue
        status=0
        git diff --quiet "$added" -- "$kept_copy" || status=$?
        case $status in
            0) ;;
            1) changed+=("$kept_copy, added by $added") ;;
            *) exit "$status" ;;
        esac
    done <<< "$kept_copies"
    if [ "${#changed[@]}" -gt 0 ]; then
        printf '%s\n' "${changed[@]}"
        echo "the kept copies above changed since they were added: a version's kept copy is never"
        echo "edited; restore it, and raise the family's version, whose test writes a new one"
        exit 1
    fi

    step "uwui holds neither wgpu nor, in its programs, a compiler of shaders; in the engine and its games, slime-gfx alone holds wgpu (ADR-0400, ADR-0406)"
    # uwui draws with the graphics interface of each system. Its crates are read with every feature and
    # their tests, on every system at once: Linux, Windows, macOS and the web among them. The trees are
    # read first, so that a failure of cargo stops the check rather than passing it.
    uwui_crates=()
    for manifest in crates/uwui*/Cargo.toml; do
        uwui_crates+=(-p "$(basename "$(dirname "$manifest")")")
    done
    uwui_tree=$(cargo tree --locked "${uwui_crates[@]}" -e normal,build,dev --target all \
        --all-features --prefix none)
    if grep -E '^wgpu[a-z-]* ' <<< "$uwui_tree"; then
        echo "uwui depends on the crates above: it draws with each system's own graphics interface"
        exit 1
    fi
    # In the whole workspace, slime-gfx alone depends on wgpu, or on one of the crates that wgpu is made
    # of (wgpu-core, wgpu-hal, wgpu-types and the others that the lockfile names): the editor, the games
    # and the examples, which hold uwui's interfaces, reach the GPU through it.
    wgpu_crates=()
    for crate in $(sed -n -E 's/^name = "(wgpu[a-z0-9-]*)"$/\1/p' Cargo.lock | sort -u); do
        wgpu_crates+=(--invert "$crate")
    done
    wgpu_users=$(cargo tree --locked --workspace -e normal,build,dev --target all --all-features \
        "${wgpu_crates[@]}" --depth 1 --prefix none)
    if grep -v -E '^((wgpu[a-z0-9-]*|slime-gfx) |$)' <<< "$wgpu_users"; then
        echo "the crates above depend on wgpu: slime-gfx alone may"
        exit 1
    fi
    # uwui's sources do not name it either, nor their comments nor documents, but in an ADR's name.
    if git grep -n -i wgpu -- 'crates/uwui*' | sed -E 's|adr/[0-9]{4}-[a-z0-9-]+\.md||g' | grep -i ':.*:.*wgpu'; then
        echo "the lines above name wgpu, which uwui left"
        exit 1
    fi
    # naga, which turns the canvas's shader into the forms that the interfaces read, enters no program;
    # it is built for Vulkan's alone, the others being kept compiled, and for the tests.
    uwui_programs=$(cargo tree --locked "${uwui_crates[@]}" -e normal --target all --all-features \
        --prefix none)
    uwui_render_kept=$(cargo tree --locked -p uwui-render -e normal,build --target all \
        --features d3d12,metal,webgpu --prefix none)
    if grep -E '^naga(-types)? ' <<< "$uwui_programs"$'\n'"$uwui_render_kept"; then
        echo "a program on uwui holds the compiler of shaders above, or builds it for shaders that are kept compiled"
        exit 1
    fi

    step "Nothing in the workspace builds wgpu's GL backend, which slime-app's gles feature alone turns on (ADR-0247)"
    # glow, the GL bindings that the backend alone brings, stands for it in the tree.
    workspace_dependencies=$(cargo tree --locked --workspace -e normal,build,dev --target all \
        --prefix none)
    if grep '^glow ' <<< "$workspace_dependencies"; then
        echo "the workspace builds wgpu's GL backend: only scripts/check.sh gles may"
        exit 1
    fi

    # The windowing libraries and the GPU's, which the data layer and uwui's core both build without.
    window_and_gpu='winit|wgpu|wgpu-core|wgpu-hal|wgpu-types|naga|ash|raw-window-handle|wayland-client|wayland-backend|wayland-protocols|wayland-sys|xkbcommon-dl|x11rb|x11-dl|smithay-client-toolkit|objc2-app-kit'

    step "The engine's data layer, its safe files and the simulation's host build without the GPU, the window or uwui (AGENTS.md, ADR-0297, ADR-0364)"
    # The engine runs headless: these crates are what a server or a tool without a window builds.
    # Every edge but tests', on every platform and with every feature; the tree is read first, so
    # that a failure of cargo stops the check rather than passing it.
    data_dependencies=$(cargo tree --locked -p slime-files -p slime-color -p slime-reflect \
        -p slime-serialize -p slime-assets -p slime-world -e normal,build \
        --target all --all-features --prefix none)
    # The simulation's host names no key, whose types are uwui's (ADR-0407): an input is
    # the value of a named action (ADR-0364).
    simulation_dependencies=$(cargo tree --locked -p slime-sim -e normal,build \
        --target all --all-features --prefix none)
    if grep -E "^($window_and_gpu|uwui[a-z-]*|slime-(gfx|platform|render|app)) " \
        <<< "$data_dependencies"$'\n'"$simulation_dependencies"; then
        echo "the engine's data layer or the simulation's host depends on the crates above: they build without the GPU, the window or uwui"
        exit 1
    fi

    step "uwui's desktop host and the engine pull nothing of each other; uwui no windowing library; the host's layer neither uwui nor the GPU (ADR-0226, ADR-0270, ADR-0279)"
    # Every edge, on every platform and with every feature, at any depth. The trees are read first,
    # so that a failure of cargo stops the check rather than passing it.
    host_dependencies=$(cargo tree --locked -p uwui-desktop -e normal,build,dev --target all \
        --all-features --prefix none)
    if grep -E '^slime-' <<< "$host_dependencies" | grep -v '^slime-color '; then
        echo "uwui-desktop depends on the engine crates above: an application on uwui builds none"
        exit 1
    fi
    engine_dependencies=$(cargo tree --locked --workspace --exclude uwui-desktop \
        -e normal,build,dev --target all --all-features --prefix none)
    if grep '^uwui-desktop ' <<< "$engine_dependencies"; then
        echo "a crate of the workspace depends on uwui-desktop: the engine's programs build none of uwui's hosts"
        exit 1
    fi
    # Where the shader is kept compiled, for Windows and macOS, a program on uwui builds no compiler of
    # shaders either (ADR-0400).
    for target in x86_64-pc-windows-msvc aarch64-apple-darwin x86_64-apple-darwin; do
        host_system_dependencies=$(cargo tree --locked -p uwui-desktop -e normal,build \
            --target "$target" --all-features --prefix none)
        if grep -E '^naga(-types)? ' <<< "$host_system_dependencies"; then
            echo "uwui-desktop builds the compiler of shaders above for $target, whose shaders are kept compiled"
            exit 1
        fi
    done
    # The host's platform layer knows neither uwui's interface nor the GPU, and is public nowhere but
    # to the host above it (ADR-0279).
    layer_dependencies=$(cargo tree --locked -p uwui-windowing -e normal,build,dev --target all \
        --all-features --prefix none)
    if grep -E '^(uwui|uwui-render|naga|ash) ' <<< "$layer_dependencies"; then
        echo "uwui-windowing depends on uwui's interface or the GPU above: only the host above it may"
        exit 1
    fi
    if grep -E '^slime-' <<< "$layer_dependencies"; then
        echo "uwui-windowing depends on the engine crates above"
        exit 1
    fi
    # The types that uwui's core shares depend on nothing, their tests' included (ADR-0407).
    types_dependencies=$(cargo tree --locked -p uwui-types -e normal,build,dev --target all \
        --all-features --prefix none)
    if grep -v '^uwui-types ' <<< "$types_dependencies" | grep -E '^[a-z]'; then
        echo "uwui-types depends on the crates above"
        exit 1
    fi
    # The host speaks no platform itself: its layer does. It calls the GPU's interfaces alone, each within
    # one module of its own: Vulkan by `ash`, Direct3D 12 by `windows`, whose features say which interfaces
    # it names, the GPU's and the events that a wait for it sleeps on, and Metal by Apple's bindings, of
    # the window's view and its layer too (ADR-0400).
    host_direct=$(cargo tree --locked -p uwui-desktop -e normal --target all --depth 1 --prefix none)
    if grep -E '^(wayland-client|wayland-backend|wayland-protocols|wayland-sys|xkbcommon-dl|rustix|ctrlc|x11rb|windows-core|windows-sys|objc2|objc2-[a-z-]+|accesskit_[a-z]+) ' \
        <<< "$host_direct" \
        | grep -v -E '^objc2(-app-kit|-core-foundation|-core-graphics|-foundation|-metal|-quartz-core)? '; then
        echo "uwui-desktop speaks a platform through the crates above: only its layer may"
        exit 1
    fi
    host_features=$(cargo tree --locked -p uwui-desktop -e normal,features \
        --target x86_64-pc-windows-msvc --all-features --depth 1 --prefix none)
    if grep '^windows feature ' <<< "$host_features" |
        grep -v -E '"(std|Win32_(Foundation|Graphics_(Direct3D|Direct3D12|Dxgi|Dxgi_Common)|Security|System_Threading))"'; then
        echo "uwui-desktop speaks to Windows through the features above: only its layer may, but for the GPU"
        exit 1
    fi
    for module in 'ash:vulkan' 'windows:direct3d' 'objc2[a-z_]*:metal'; do
        if git grep -n -E "(^|[^a-z0-9_:])${module%:*}::" -- crates/uwui-desktop/src \
            ":!crates/uwui-desktop/src/gpu/${module#*:}.rs" ":!crates/uwui-desktop/src/gpu/${module#*:}/"; then
            echo "the lines above of uwui-desktop call the GPU's bindings: only gpu/${module#*:} may"
            exit 1
        fi
    done
    layer_users=$(cargo tree --locked --workspace --exclude uwui-desktop --exclude uwui-windowing \
        -e normal,build,dev --target all --all-features --prefix none)
    if grep '^uwui-windowing ' <<< "$layer_users"; then
        echo "a crate of the workspace but uwui-desktop depends on uwui-windowing, which is public nowhere"
        exit 1
    fi
    if grep -E "^($window_and_gpu) " <<< "$uwui_dependencies"; then
        echo "uwui depends on the windowing libraries or the GPU's above: only its hosts and its renderer may"
        exit 1
    fi
fi

if runs headless; then
    step "Build"
    # With uwui's desktop host's channel for agents, whose tests run with the others (ADR-0336).
    cargo build --workspace --all-targets --features uwui-desktop/agents --locked

    step "Tests (GPU tests on lavapipe, the Vulkan driver that renders on the CPU, as in CI)"
    # The channel for agents listens in the user's runtime folder (ADR-0321): the tests' programs
    # listen in the script's own, which CI's runners may lack, and which keeps their sockets apart
    # from the developer's.
    XDG_RUNTIME_DIR="$runtime" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" cargo test --workspace --features uwui-desktop/agents --locked
    # glam checks the preconditions of its functions only when its assertions are on, which a game
    # that turns them on also turns on in the engine (feature unification): the renderer and the
    # world must keep them.
    VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" cargo test --locked -p slime-render -p slime-world --features glam/debug-glam-assert
    # uwui's canvas and display lists drawn with Vulkan (ADR-0400), with Vulkan's validation layer, any
    # message of which fails a test: the workspace's tests above ran them without it.
    VK_ADD_LAYER_PATH="$SLIME_VULKAN_LAYERS" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        cargo test --locked -p uwui-render --features vulkan
    # uwui's desktop host's device and swap chains by Vulkan itself, on surfaces without a window,
    # with the same layer (ADR-0400): the workspace's tests above ran them without it.
    VK_ADD_LAYER_PATH="$SLIME_VULKAN_LAYERS" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        cargo test --locked -p uwui-desktop --lib -- gpu::
    # The shader kept for Metal is still what naga writes: the one check of that path that needs no
    # Mac. The others run in CI's macOS job.
    cargo test --locked -p uwui-render --features metal --test shader_metal

    # A clock set is the one way short of a suspend to make the kernel cancel the notice of a
    # resume, and it needs root: CI's throwaway runners alone run it, never a person's machine
    # (ADR-0315). Run through the workspace's build, which it reuses; it fails unless the test ran,
    # since a filter that matches no test passes; and on GitHub, wherever this step lies, unless it
    # was asked, so that a workflow reshaped cannot skip it in silence.
    if [ "${UWUI_TEST_SETS_CLOCK:-}" = 1 ]; then
        step "The kernel's notice of a resume, from the clock set to now through sudo (CI alone)"
        clock_test=wait::tests::a_clock_set_ends_the_wait_and_leaves_the_notice_watching
        cargo test --locked --workspace --features uwui-desktop/agents --lib -- --ignored --exact "$clock_test" 2>&1 |
            tee "$runtime/clock-set.log"
        if [ "$(grep -cxF "test $clock_test ... ok" "$runtime/clock-set.log")" != 1 ]; then
            echo "the kernel's notice of a resume: its test did not run once and pass" >&2
            exit 1
        fi
    elif [ "${GITHUB_ACTIONS:-}" = true ]; then
        echo "check.sh $part runs on GitHub without UWUI_TEST_SETS_CLOCK=1: the kernel's notice of a resume would go untested" >&2
        exit 1
    fi

    step "Source assets (each with a metadata file of its own, ADR-0069)"
    cargo run --locked -p slime-cook -- check examples/assets

    step "Cooking the sample twice, from empty directories, gives the same bytes; a third cook cooks nothing"
    rm -rf "$cooked"
    cargo run --locked -p slime-cook -- cook examples/assets "$cooked/first"
    cargo run --locked -p slime-cook -- cook examples/assets "$cooked/second"
    diff -r "$cooked/first" "$cooked/second"
    cargo run --locked -p slime-cook -- cook examples/assets "$cooked/first" | grep -q ': 0 assets cooked'

    step "Headless samples (no display server)"
    env -u WAYLAND_DISPLAY -u DISPLAY cargo run --locked --example headless -- --frames 600
    env -u WAYLAND_DISPLAY -u DISPLAY cargo run --locked --example window -- --headless --frames 600
    # The world example's world runs without a window; it fails if its ring did not float.
    env -u WAYLAND_DISPLAY -u DISPLAY \
        cargo run --locked --example world -- --assets "$cooked/first" --headless --frames 600
    env -u WAYLAND_DISPLAY -u DISPLAY VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        cargo run --locked --example offscreen -- --output target/triangle.png
    # An interface built as a tree of elements, styled by the sample's style sheet and theme cooked
    # above, drawn into an image, its text in eight writing systems (ADR-0139, ADR-0140, ADR-0141).
    env -u WAYLAND_DISPLAY -u DISPLAY VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        cargo run --locked --example interface -- --assets "$cooked/first" --output target/interface.png
    # The widgets of a panel, in the editor's look, drawn into an image (ADR-0148).
    env -u WAYLAND_DISPLAY -u DISPLAY VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        cargo run --locked --example widgets -- --output target/widgets.png
    # The interface's text, laid out and rasterized by the CPU into an image (ADR-0136).
    cargo run --locked --example text -- --output target/text.png
    # The editor's window on the yard, drawn into an image without a window, its journal one of the
    # check's own (ADR-0156).
    rm -f target/editor-check.journal
    env -u WAYLAND_DISPLAY -u DISPLAY VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        cargo run --locked --example editor -- --assets "$cooked/first" \
        --journal target/editor-check.journal --output target/editor.png
    # An agent's session through the MCP server edits a copy of the yard with the `editor` example,
    # run without its window: steps made, undone and redone, some by the operations' names, the
    # level written back and opened again, a step not written recovered from the journal, and the
    # yard played in the `world` example without its window (ADR-0135, ADR-0156, ADR-0164).
    cargo build --locked --example editor --example world
    env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$runtime" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test edit -- "$cooked/first"
    # Another splits a copy of the yard into three files, saves them, plays them, opens them again
    # and takes back one more (ADR-0383).
    env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$runtime" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test edit_files -- "$cooked/first"
fi

if runs windowed; then
    if [ "$part" = windowed ]; then
        # What the headless part cooks, when it does not run first.
        step "What the windowed runs draw: the sample, cooked"
        cargo run --locked -p slime-cook -- cook examples/assets "$cooked/first"
    fi

    step "Windowed samples and the lifecycle test in headless Wayland compositors (Yuna), drawn with lavapipe"
    # Built first, with the features of the runs below, so that `timeout` bounds the runs alone: a
    # build from nothing, its dependencies optimised (ADR-0221), takes longer on CI's runners.
    cargo build --locked --examples
    # uwui's desktop host's examples with its channel for agents, in place of those that the line
    # above built without it.
    cargo build --locked -p uwui-desktop --features agents --example application --example blank
    cargo test --locked --no-run -p slime-mcp --test interface --test widgets --test edit_window --test views \
        --test attach
    cargo test --locked --no-run -p slime-app --test windowed_lifecycle
    cargo test --locked --no-run -p uwui-desktop --features agents --test rest
    # A Yuna of its own for the application on uwui alone, given a person's keys and pointer, so
    # that the pointer it leaves lies over none of the windows that the runs after it open; at
    # 1920 by 1080 and a scale of 1, the output that scripts/compositor-input.py counts in.
    start_yuna yuna_input 1920x1080@60,1
    serve_input "$yuna_input" "$runtime/input"
    # An application on uwui alone, on its own Wayland layer: at rest after its start, none of its
    # threads waking in 10 s; hovered, clicked and typed into through the seat's virtual pointer
    # and keyboard as a person would, its *Add* clicked, at rest again; then ended by SIGTERM
    # through its closing (ADR-0270, ADR-0271, ADR-0321); its device and its surface lost on
    # purpose, each drawn again, while its window changes its size too (ADR-0305); then drawn at the
    # compositor's scale, and at another's as its window goes to a second output and comes back, or as
    # its output's changes; a panic and a killed run leaving their report and marker, and a second
    # termination ending it (ADR-0306); an agent let in by the person's click, at rest with its
    # mark, and let go by another (ADR-0336); a text copied and pasted between two of it (ADR-0379);
    # the blank window that the host is measured above, ended by SIGTERM (ADR-0307). One test at a
    # time: each test of rest watches a window alone in its compositor. The test fails unless the
    # keys typed reached the row added, and on any message of Vulkan's validation layer (ADR-0400).
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_input" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        VK_ADD_LAYER_PATH="$SLIME_VULKAN_LAYERS" SLIME_COMPOSITOR_INPUT="$runtime/input" UWUI_TEST_SETS_SCALE=1 \
        timeout -k 10 300 cargo test --locked -p uwui-desktop --features agents --test rest -- --test-threads=1 ||
        { cat "$runtime/yuna_input.log"; exit 1; }
    # The same application written in through an input method (ADR-0387): what it composes, commits
    # and deletes, a composition left for another field or window, at rest while it composes. Yuna
    # gives its method to an agent alone: scripts/compositor-input.py drives it as one, in a Yuna of
    # its own, whose display it tells. The series does the same in sway and KWin.
    serve_method
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$(sed -n 's/^display //p' "$runtime/method.told")" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" VK_ADD_LAYER_PATH="$SLIME_VULKAN_LAYERS" \
        SLIME_SERIES=yuna SLIME_INPUT_METHOD="$runtime/method" \
        timeout -k 10 60 cargo test --locked -p uwui-desktop --features agents --test rest -- --test-threads=1 --exact \
        an_input_method_writes_in_a_field a_composition_left_is_kept_and_nothing_of_it_comes_late \
        a_field_that_takes_text_rests ||
        { cat "$runtime/method.log"; exit 1; }
    # Agents attach to the `interface` example, started listening as a person would, through the
    # MCP server: the person allows one to look by the keys through the seat, then to act by a click
    # in the mark, refuses another, whose prompt an attached agent's `accept` leaves as it is, and
    # grants the first always, which lets it in again, to act, once the example runs again; then an
    # agent that the person lowers in the `editor` example is refused by the game that it plays, and
    # proposes a step that the person shows and keeps by clicks (ADR-0321, ADR-0333, ADR-0360,
    # ADR-0377).
    env -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_input" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" SLIME_COMPOSITOR_INPUT="$runtime/input" \
        timeout -k 10 600 cargo test --locked -p slime-mcp --test attach -- "$cooked/first" ||
        { cat "$runtime/yuna_input.log"; exit 1; }
    # A person's keys typed into a window that shows 4 images a second: each is read by the step of
    # game time that it falls in (ADR-0364).
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_input" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        SLIME_COMPOSITOR_INPUT="$runtime/input" timeout -k 10 120 cargo test --locked -p slime-app --test windowed_lifecycle ||
        { cat "$runtime/yuna_input.log"; exit 1; }
    # The runs below, in a Yuna that takes no input.
    start_yuna yuna_check 1920x1080@60,1
    # Each run takes a few seconds; `timeout` ends a stalled one, with SIGTERM, which stops the engine
    # cleanly, then SIGKILL if that is not enough, and the failure then prints Yuna's log.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example window -- --frames 120 ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # The same interface over the window, which the canvas draws into without its sRGB encoding.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example interface -- --assets "$cooked/first" --frames 120 ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # An agent's session through the MCP server finds a button of its bar by its role and its name,
    # presses it, reads the count that the press changed in its world, captures the button, and opens
    # and closes its dialog (ADR-0143).
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test interface -- "$cooked/first" ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # The widgets of a panel over the window, and an agent's session through the MCP server that uses
    # each of them through its actions (ADR-0148).
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example widgets -- --frames 120 ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test widgets ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # The editor's window used by an agent's session through the MCP server: operations run by
    # name, its menu and its palette, a level opened by its path typed where no dialog of the
    # system opens, the first run's hint, and at rest, a panel floating, none of its threads waking
    # in 10 s (ADR-0156, ADR-0157, ADR-0185), then its level played in the `world` example, whose
    # interface the agent reaches while it drives the game (ADR-0165, ADR-0274). Without the
    # developer's session bus of D-Bus, which its adapter for screen readers would reach, the editor
    # at rest is the one that CI runs.
    cargo build --locked --example editor --example world
    env -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test edit_window -- "$cooked/first" ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # The editor's start as scripts/start-times.sh times it: on a copy of the yard, with a journal
    # and a state of its own, it presents its first image and quits after its first frame, its log saying when,
    # since the start; then, run again until its log says that it drew its level whole, it is
    # stopped by its pid (ADR-0189).
    cp examples/assets/yard.scene examples/assets/yard.scene.meta "$runtime/"
    editor=(env -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check"
        XDG_STATE_HOME="$runtime/state" XDG_DATA_HOME="$runtime/data" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD"
        target/debug/examples/editor --level "$runtime/yard.scene" --assets "$cooked/first"
        --journal "$runtime/yard.journal")
    timeout -k 10 120 "${editor[@]}" --frames 1 2>"$runtime/editor.log" ||
        { cat "$runtime/editor.log" "$runtime/yuna_check.log"; exit 1; }
    grep -q "the first image is presented" "$runtime/editor.log" || {
        echo "the editor's log does not say when it presented its first image"
        cat "$runtime/editor.log"
        exit 1
    }
    "${editor[@]}" 2>"$runtime/editor.log" &
    editor_pid=$!
    for _ in $(seq 600); do
        grep -q "the level is drawn whole" "$runtime/editor.log" && break
        kill -0 "$editor_pid" 2>/dev/null || break
        sleep 0.1
    done
    kill "$editor_pid" 2>/dev/null || true
    wait "$editor_pid" || true
    grep -q "the level is drawn whole" "$runtime/editor.log" || {
        echo "the editor's log does not say, within 60 s, when it drew its level whole"
        cat "$runtime/editor.log"
        exit 1
    }
    # A client of AT-SPI, the service that Orca reads, reads and uses the same example as a screen
    # reader does, on a bus of D-Bus of its own (ADR-0146, ADR-0147).
    cargo build --locked --example interface
    env -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 180 scripts/screen-reader-check.sh interface target/debug/examples/interface "$cooked/first" ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # Then the application on uwui alone, whose windowing layer serves AT-SPI itself (ADR-0397).
    env -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 180 scripts/screen-reader-check.sh application target/debug/examples/application ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # The scene example draws the sample cooked above.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example scene -- --assets "$cooked/first" --frames 120 ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # On a copy of the sample with one byte of a mesh changed, the first of its name, which is then not
    # UTF-8, it ends with an error, status 1, not a panic, status 101 (ADR-0096).
    damaged="$cooked/damaged"
    rm -rf "$damaged"
    cp -r "$cooked/first" "$damaged"
    mesh=$(find "$damaged" -name '*.mesh' | sort | head -n 1)
    printf '\377' | dd of="$mesh" bs=1 seek=12 conv=notrunc status=none
    status=0
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example scene -- --assets "$damaged" --frames 120 ||
        status=$?
    [ "$status" -eq 1 ] || {
        echo "the scene example ended with status $status on damaged cooked data, where an error gives 1"
        cat "$runtime/yuna_check.log"
        exit 1
    }
    # The world example draws it from a world, and fails if no frame drew all of it.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example world -- --assets "$cooked/first" --frames 120 ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # An agent's session through the MCP server captures each of its two views, the yard and the map
    # (ADR-0126), shows the map's normals, a setting of the view (ADR-0127), reads its reports
    # (ADR-0128) and picks an entity at a pixel (ADR-0130). The test needs a compositor, so it is
    # outside the default test run.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test views -- "$cooked/first" ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # The windowed lifecycle test needs a compositor too, so it is outside the default test run
    # (ADR-0024). Its own refreshes at 240 Hz: on Wayland, the redraws that a program asks for wait for
    # the compositor's signal, which then comes every 4.2 ms, and its burst of redraws runs frames
    # less than 10 ms apart, ahead of their schedule (ADR-0187).
    start_yuna yuna_fast 1024x640@240,1
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_fast" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo test --locked -p slime-app --test windowed_lifecycle ||
        { cat "$runtime/yuna_fast.log"; exit 1; }
    # Nothing resizes a window in that compositor once it exists. In one whose windows float at the
    # size that they ask, the test turns the output's scale from 1 to 2 through `yuna msg` once
    # the window has opened, as a compositor may tell its scale after the first frame, and the
    # window doubles in pixels: the lifecycle test's `resized` and `oversize` scenarios run there,
    # alone (ADR-0024, ADR-0321): the window resized, alone and while another thread submits work,
    # and doubled past the largest image that the device accepts. `yuna msg` is sent to this Yuna
    # alone, whatever command socket the caller's environment names.
    start_yuna yuna_floating 1024x640@60,1 --floating
    env -u DISPLAY -u YUNA_SOCKET XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_floating" \
        SLIME_APP_TEST_RESCALED=1 VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo test --locked -p slime-app --test windowed_lifecycle ||
        { cat "$runtime/yuna_floating.log"; exit 1; }
fi

if runs game; then
    step "The sample game's list of source assets, and the files of it that are cooked (ADR-0070)"
    scripts/fetch-assets.sh zone/

    step "The sample game's source assets (each with a metadata file of its own, ADR-0069)"
    cargo run --locked -p slime-cook -- check games/hunnawood/assets/zone

    # A release build: a debug build of the cooker takes minutes to compress the zone's textures. A
    # cache may hold the zone cooked already, which is cooked again only where it changed.
    step "The sample game's zone, cooked, and the tests that read it"
    cargo run --locked --release -p slime-cook -- cook games/hunnawood/assets/zone target/cooked/hunnawood
    # Its editor's too, which writes the zone back with its comments (ADR-0135).
    VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" cargo test --locked -p hunnawood -p hunnawood-editor -- --ignored
    # An agent's session through the MCP server edits a copy of the zone with the game's editor, run
    # without its window: a component of the game changed, an entity created, undone, redone,
    # written back.
    cargo build --locked -p hunnawood-editor
    # Built first, so that `timeout` bounds the runs alone, here and in the game's runs below.
    cargo test --locked --no-run -p slime-mcp --test edit_zone --test drive --test edit
    cargo build --locked -p hunnawood
    env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$runtime" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test edit_zone

    step "The benchmarks' counters and ratios, on lavapipe (ADR-0186)"
    # Each scenario that gives counters runs once, its ratios of times in whole series, and its
    # counters must equal those that benches/counters.txt records; the zone's apart, which only
    # this part has cooked.
    env -u WAYLAND_DISPLAY -u DISPLAY VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        cargo run --locked -p slime-benches -- --counters
    env -u WAYLAND_DISPLAY -u DISPLAY VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        cargo run --locked -p slime-benches -- --counters editor.window.zone

    step "The game in a headless Wayland compositor (Yuna), drawn with lavapipe"
    start_yuna yuna_game 1024x640@60,1
    # The game (ADR-0055), by day and at night, each run a new one. A frame of its zone takes seconds
    # on lavapipe, most of them in the shadows of the sun or the moon through the leaves (docs/debt.md),
    # so each run draws one frame only. Its saves go to the private runtime directory,
    # never to the user's (ADR-0088).
    for time in "" --night; do
        env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" WAYLAND_DISPLAY="$yuna_game" \
            VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
            timeout -k 10 300 cargo run --locked -p hunnawood -- --new --frames 1 ${time:+"$time"} ||
            { cat "$runtime/yuna_game.log"; exit 1; }
    done
    # And once more, losing its GPU device after its first frame of the zone: it must open a new one,
    # load its zone again and draw it once more, or it fails (ADR-0075).
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" WAYLAND_DISPLAY="$yuna_game" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo run --locked -p hunnawood -- --new --frames 2 --lose-device-at 1 ||
        { cat "$runtime/yuna_game.log"; exit 1; }
    # And resumed from a copy of the save committed as a fixture, which it must resume (ADR-0088).
    cp games/hunnawood/fixtures/save.toml "$runtime/save.toml"
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" WAYLAND_DISPLAY="$yuna_game" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo run --locked -p hunnawood -- --save "$runtime/save.toml" --frames 1 2>&1 |
        tee "$runtime/resumed.log" ||
        { cat "$runtime/yuna_game.log"; exit 1; }
    grep -q "the run resumes from" "$runtime/resumed.log" ||
        { echo "the game did not resume the run of its save"; exit 1; }
    # And driven by an agent's session through the MCP server, which starts it with a token and
    # connects to its development channel: pauses it, draws its view without shadows, steps it,
    # reads and changes the hero, walks it with a scripted key, saves its run and loads it back, uses
    # its dev overlay, captures its image, finds it at rest while paused, then minimized, its game
    # time running, none of its threads waking in 10 s, and reads its log (ADR-0122, ADR-0125,
    # ADR-0152, ADR-0185, ADR-0187). The test needs a compositor, so it is outside the default test
    # run, as the lifecycle test is.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" WAYLAND_DISPLAY="$yuna_game" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test drive ||
        { cat "$runtime/yuna_game.log"; exit 1; }
fi

if runs headless; then
    step "The game built for shipping holds neither the development channel, the MCP server, the dev overlay nor uwui's answers to agents (ADR-0122, ADR-0152, ADR-0259)"
    # Each detector runs first on the game built with its default features, where it must find what
    # it looks for: a crate or a feature renamed, an output of cargo changed or a string moved would
    # otherwise leave a check that always passes. Each tree is read into a variable first, so that a
    # failure of cargo stops the check rather than passing it. The MCP server is a program that no
    # game links, so it has no such control.
    shipped_crates=(slime-channel slime-devui uwui-agent uwui-agent-channel)
    # uwui's features are read in its inverted tree, the one that shows a feature that another
    # feature turns on, as `slime-app`'s `development` turns on `agents`. The editor's look and its
    # fonts are the overlay's; the interface itself is slime-app's, in every build, and so is
    # uwui-render, which its bridge draws the interface with (ADR-0244).
    shipped_features=(editor-look agents)
    # The channel's variable and announcement, a method of the interface's family, and a refusal
    # that uwui's answers write. A text of code that no call reaches, which the linker drops, is not
    # found: the trees find its crate and its feature then. The announcement ends with a space, which
    # tells it from its crate's own paths.
    shipped_strings=(UWUI_AGENT_TOKEN "uwui-agent-channel " interface/elements "is no offset: finite numbers are")
    game_binary="${CARGO_TARGET_DIR:-target}/debug/hunnawood"
    # This part's build of the workspace above built the game with its default features, and more
    # that other crates turn on; the trees read the game's own.
    [ -f "$game_binary" ] || { echo "$game_binary is missing: the game was not built"; exit 1; }
    for build in development shipping; do
        flags=()
        if [ "$build" = shipping ]; then
            flags=(--no-default-features)
            # The next `cargo build` or `cargo run` that names the game builds it again with its
            # default features.
            cargo build --locked -p hunnawood "${flags[@]}"
        fi
        crates=$(cargo tree --locked -p hunnawood "${flags[@]}" -e normal --target all --prefix none)
        # No application links an MCP server's crates: rmcp is under Apache-2.0 alone (ADR-0269).
        if grep -E '^(uwui-mcp|rmcp) ' <<< "$crates"; then
            echo "the game built for $build holds the MCP crates above"
            exit 1
        fi
        features=$(cargo tree --locked -p hunnawood "${flags[@]}" -e features --target all -i uwui \
            --prefix none)
        found=()
        for crate in "${shipped_crates[@]}"; do
            if grep -q "^$crate " <<< "$crates"; then found+=("crate $crate"); fi
        done
        if [ "$build" = shipping ] && grep -q '^slime-mcp ' <<< "$crates"; then
            found+=("crate slime-mcp")
        fi
        for feature in "${shipped_features[@]}"; do
            if grep -q "^uwui feature \"$feature\"" <<< "$features"; then found+=("uwui's feature $feature"); fi
        done
        for text in "${shipped_strings[@]}"; do
            if grep -a -q -F -e "$text" "$game_binary"; then found+=("the text \"$text\""); fi
        done
        if [ "$build" = development ]; then
            wanted=$((${#shipped_crates[@]} + ${#shipped_features[@]} + ${#shipped_strings[@]}))
            if [ "${#found[@]}" -ne "$wanted" ]; then
                printf '%s\n' "${found[@]}"
                echo "the check finds only the above in the game built with its default features: it would pass on any build"
                exit 1
            fi
        elif [ "${#found[@]}" -ne 0 ]; then
            printf '%s\n' "${found[@]}"
            echo "the game built for shipping holds the above"
            exit 1
        fi
    done

    step "The game holds no adapter for screen readers nor uwui-accesskit, which games leave out until Stage 7 (ADR-0146, ADR-0261)"
    # The game with slime-app's `accessibility` feature turned on holds both crates, or the search
    # below would pass on any build. Each tree is read first, so that a failure of cargo stops the
    # check rather than passing it.
    screen_reader_crates=(accesskit_winit uwui-accesskit)
    control_crates=$(cargo tree --locked -p hunnawood --features=default,slime-app/accessibility \
        -e normal --target all --prefix none)
    for crate in "${screen_reader_crates[@]}"; do
        if ! grep -q "^$crate " <<< "$control_crates"; then
            echo "the game with slime-app's accessibility holds no $crate: the check would pass on any build"
            exit 1
        fi
    done
    for flags in --features=default --no-default-features; do
        game_crates=$(cargo tree --locked -p hunnawood "$flags" -e normal --target all --prefix none)
        for crate in "${screen_reader_crates[@]}"; do
            if grep -q "^$crate " <<< "$game_crates"; then
                echo "the game built with $flags depends on $crate"
                exit 1
            fi
        done
    done
fi

if runs gles; then
    step "slime-app's gles feature, wgpu's GL backend, on Linux and Windows"
    cargo clippy --locked -p slime-app --all-targets --features gles -- -D warnings
    cargo clippy --locked -p slime-app --all-targets --features gles --target x86_64-pc-windows-msvc -- -D warnings

    # wgpu asks EGL for desktop GL 3.3 first: Mesa, told to offer desktop GL up to 3.2 alone,
    # refuses it, and wgpu falls back to OpenGL ES 3.0, whose shaders are WebGL2's; the tests
    # refuse any other context. glvnd's loader of EGL and Mesa's driver of it are named, which a
    # runner outside NixOS lacks (flake.nix).
    mesa_gles=(
        LD_LIBRARY_PATH="$SLIME_GLVND:$LD_LIBRARY_PATH" __EGL_VENDOR_LIBRARY_FILENAMES="$SLIME_MESA_EGL"
        LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe
        MESA_GL_VERSION_OVERRIDE=3.2 MESA_GLES_VERSION_OVERRIDE=3.0
    )

    step "The engine's drawing of uwui on lavapipe at WebGL2's limits, the canvas reading from a texture (ADR-0243)"
    # The device gives no storage buffer; the test that compares OpenGL ES with lavapipe runs too.
    env -u WAYLAND_DISPLAY -u DISPLAY "${mesa_gles[@]}" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" UWUI_RENDER_LIMITS=webgl2 \
        cargo test --locked -p slime-app --features gles --test canvas_wgpu --test drawing_wgpu

    step "The engine's drawing of uwui on Mesa's OpenGL ES 3.0 on the CPU, at WebGL2's limits, and compared with lavapipe's (ADR-0247)"
    env -u WAYLAND_DISPLAY -u DISPLAY "${mesa_gles[@]}" \
        WGPU_BACKEND=gl UWUI_RENDER_LIMITS=webgl2 VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        cargo test --locked -p slime-app --features gles --test canvas_wgpu --test drawing_wgpu
fi

if runs web; then
    step "uwui-render's webgpu feature, compiled for the web, and for Linux, where it adds nothing (ADR-0400)"
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-render --features webgpu --all-targets --target wasm32-unknown-unknown -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p uwui-render --features webgpu --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked -p uwui-render --features webgpu --target wasm32-unknown-unknown
    # It reaches WebGPU through a module of JavaScript of its own: web-sys, whose WebGPU changes with
    # its versions, is not downloaded with a page. The tree is read first, so that a failure of cargo
    # stops the check rather than passing it.
    uwui_render_web_dependencies=$(cargo tree --locked -p uwui-render --features webgpu -e normal \
        --target wasm32-unknown-unknown --prefix none)
    if grep '^web-sys ' <<< "$uwui_render_web_dependencies"; then
        echo "uwui-render depends on web-sys on the web"
        exit 1
    fi

    step "uwui-render's tests in Chromium without a screen, on its WebGPU on the CPU, SwiftShader (ADR-0400)"
    # The browser is in a shell of its own (flake.nix), which this enters unless it runs there.
    web_shell=()
    [ -n "${SLIME_WEB:-}" ] || web_shell=(nix develop --no-update-lock-file .#web --command)
    # The browser writes its settings and its caches in the script's folder, never in the person's.
    mkdir "$runtime/browser"
    "${web_shell[@]}" env -u WAYLAND_DISPLAY -u DISPLAY \
        -u XDG_CONFIG_HOME -u XDG_CACHE_HOME -u XDG_DATA_HOME -u XDG_STATE_HOME \
        HOME="$runtime/browser" TMPDIR="$runtime" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" \
        cargo test --locked -p uwui-render --features webgpu \
        --target wasm32-unknown-unknown --test canvas_webgpu --test drawing_webgpu
fi

if runs lint || [ "$part" = docs ] || [ "$part" = --fast ]; then
    step "Documentation links"
    # Tracked and new, non-ignored Markdown files. External links are not checked: they fail for
    # reasons unrelated to the change being checked.
    if git rev-parse --is-inside-work-tree > /dev/null 2>&1; then
        # One removed in the working tree alone is still listed: it is not checked.
        mapfile -t markdown < <(git ls-files --cached --others --exclude-standard '*.md' |
            while read -r file; do [ ! -f "$file" ] || echo "$file"; done)
    else
        # Outside a git checkout, such as an archive of a release: every Markdown file but the build's.
        mapfile -t markdown < <(find . -name '*.md' -not -path './target/*' -not -path './.git/*')
    fi
    lychee --offline --include-fragments --no-progress "${markdown[@]}"

    step "The pages of rules, the lengths and the changelog's fragments"
    python3 -I scripts/rules.py
    # Each fragment waits for a release (ADR-0281).
    python3 -I scripts/changelog.py

    step "The tests of the scripts that check documents"
    python3 -I -B -m unittest discover --start-directory scripts --pattern "test_*.py"
fi

case "$part" in
    all) step "All checks passed" ;;
    --fast)
        step "The quick checks passed. Left out: clippy for Windows, for macOS, for the web and for the features that the workspace leaves off, for the tests marked \`test = false\`, rustdoc, cargo deny, the integration tests and those in the documentation, the unit tests of the packages not changed, and all that the parts headless, windowed, game, gles and web run. Before a merge: scripts/check.sh"
        ;;
    *) step "The checks of the part $part passed" ;;
esac
