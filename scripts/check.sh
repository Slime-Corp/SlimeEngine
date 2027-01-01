#!/usr/bin/env bash
# Runs every automated check that a merge asks (AGENTS.md, "Done"); CONTRIBUTING.md, "Checks", says
# what they are. CI runs it unchanged, inside the Nix development shell, in eight jobs side by side
# (ADR-0123, ADR-0155, ADR-0228): `nix develop --no-update-lock-file -c scripts/check.sh lint`, the
# checks that read the code without running it, formatting, clippy, rustdoc, the dependencies and
# the documentation's links, `... scripts/check.sh headless`, the build, the tests and every run
# that needs neither a compositor nor the sample game's zone, `... scripts/check.sh windowed`, the
# examples and the tests of a window run in headless Yuna compositors, `... scripts/check.sh
# windowed-vulkan`, the same runs drawn by the engine's own Vulkan (docs/plan/n.md),
# `... scripts/check.sh vulkan`, the tests that draw without a compositor, by it too, and
# `... scripts/check.sh game`, everything that reads the sample game's zone, which it fetches and
# cooks first (the flag makes an incomplete flake.lock an error instead of a silent update), `...
# scripts/check.sh game-vulkan`, the games drawn by the engine's own Vulkan, beside wgpu, and `... scripts/check.sh miri`, the `unsafe` code of
# the crates that Miri can run, in a shell of its own, which the script enters. Without an argument, it
# runs the eight parts, one after the other. What checks uwui alone is in its own repository. `docs` checks the links
# between Markdown files, the form of the pages of rules, the lengths and the changelog's fragments
# alone, which the lint part does too: CI's `docs` workflow runs it, with lychee and Python alone, on
# a change of Markdown files outside the crates (ADR-0188, ADR-0281).
#
# `--fast` is for the work under way, before each commit: what can tell most within two minutes, once
# the workspace is built. It ends by naming what it left out, and never says that a change is ready to
# merge: that takes the eight parts.
set -euo pipefail
cd "$(dirname "$0")/.."

part=${1:-all}
case "$part" in
    all | lint | headless | windowed | windowed-vulkan | game | game-vulkan | vulkan | miri | docs | --fast) ;;
    *)
        echo "usage: scripts/check.sh [--fast|lint|headless|windowed|windowed-vulkan|game|game-vulkan|vulkan|miri|docs]" >&2
        exit 2
        ;;
esac
# The Nix development shell sets this variable (flake.nix). Without the shell, the GPU tests and the
# samples would fail only after minutes of other checks.
case "$part" in docs | miri) ;; *) : "${SLIME_LAVAPIPE_ICD:?run this script inside nix develop}" ;; esac
# The checks render on lavapipe, which VK_DRIVER_FILES names: a choice of drivers that the user's
# environment makes, as `VK_LOADER_DRIVERS_SELECT=*radeon*`, would hide it from the Vulkan loader.
# Each part draws by the backend that it names, whichever one the user's environment asks for.
unset VK_LOADER_DRIVERS_SELECT VK_LOADER_DRIVERS_DISABLE SLIME_GPU_BACKEND

# Whether the part named runs.
runs() { [ "$part" = all ] || [ "$part" = "$1" ]; }

step() { printf '\n==> %s\n' "$*"; }

# The sample, cooked from empty directories by the headless part, and drawn by the windowed parts.
cooked=target/check-cooked

# The windowed runs go into headless Yuna compositors (ADR-0321), each on a seat that takes a
# person's keys and pointer. A private runtime directory keeps them apart from the one the developer
# may be using; its path stays short, as a socket's is limited to 108 bytes.
runtime=$(mktemp -d)
# The compositors and the input's servers, ended with the script.
started=()
# `kill` fails when a process has already exited; that must not skip the rest of the cleanup.
trap 'kill "${started[@]}" 2>/dev/null || true; rm -rf "$runtime"' EXIT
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

# The packages that the change not committed yet touches, one a line.
changed_packages() {
    local file directory
    # Without quotes around a name of other letters than ASCII's, which would name no file.
    { git -c core.quotePath=false diff --name-only HEAD
      git -c core.quotePath=false ls-files --others --exclude-standard; } | while read -r file; do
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
            SLIME_GPU_VALIDATION=1 cargo test --locked "${targets[@]}"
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
    # `--all-targets` leaves out the test targets marked `test = false`, so they are named here, in a
    # separate command: cargo ignores `--test` when `--all-targets` is given.
    cargo clippy --locked -p slime-app --test windowed_lifecycle --test window_frames -- -D warnings
    cargo clippy --locked -p slime-app --features development --test windowed_channel -- -D warnings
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
    cargo clippy --locked -p slime-mcp --test by_both -- -D warnings
    # The game built for shipping, without the development channel (ADR-0122): the code that stands in
    # for the channel is compiled only there.
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p hunnawood --no-default-features --all-targets -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p open-world --no-default-features --all-targets -- -D warnings

    step "Clippy for Windows (compiles the Windows code paths without a Windows machine)"
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-app --test windowed_lifecycle --test window_frames --target x86_64-pc-windows-msvc -- -D warnings
    cargo clippy --locked -p slime-app --features development --test windowed_channel --target x86_64-pc-windows-msvc -- -D warnings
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
    cargo clippy --locked -p slime-mcp --test by_both --target x86_64-pc-windows-msvc -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p hunnawood --no-default-features --all-targets --target x86_64-pc-windows-msvc -- -D warnings
    CARGO_BUILD_WARNINGS=deny cargo clippy --locked -p open-world --no-default-features --all-targets --target x86_64-pc-windows-msvc -- -D warnings

    step "The constants of slime-math are those that its script computes"
    python3 crates/slime-math/tools/tables.py --check

    step "Clippy, for the bench of slime-math beside glam, a workspace apart"
    cargo clippy --locked --manifest-path crates/slime-math/reference/Cargo.toml --target-dir target/slime-math-reference --workspace --all-targets -- -D warnings

    step "Clippy, for what compares the engine's small parts with the libraries replaced, a workspace apart"
    cargo clippy --locked --manifest-path crates/slime-cook/reference/Cargo.toml --target-dir target/slime-cook-reference --workspace --all-targets -- -D warnings

    step "Clippy, for what compares the engine's reader of TOML with the library replaced, a workspace apart"
    cargo clippy --locked --manifest-path crates/slime-serialize/reference/Cargo.toml --target-dir target/slime-serialize-reference --workspace --all-targets -- -D warnings

    step "The fuzz targets, a workspace apart, build, with the engine's versions of what it uses"
    # Only their run in CI's `fuzz` workflow would otherwise tell that a change of a test broke one.
    cargo fmt --manifest-path fuzz/Cargo.toml --check
    cargo clippy --locked --manifest-path fuzz/Cargo.toml --target-dir target/fuzz --all-features --all-targets -- -D warnings
    # The name and the version of each package of a lockfile, on a line.
    locked_versions() { sed -n '/^name = /{N;s/name = "\(.*\)"\nversion = "\(.*\)"/\1 \2/p}' "$1" | LC_ALL=C sort; }
    others=$(LC_ALL=C comm -13 <(locked_versions Cargo.lock) <(locked_versions fuzz/Cargo.lock) |
        grep -v -E '^(arbitrary|jobserver|libfuzzer-sys|slime-fuzz) ' || true)
    if [ -n "$others" ]; then
        echo "$others"
        echo "fuzz/Cargo.lock holds the packages above, which Cargo.lock does not: take the engine's versions,"
        echo "cp Cargo.lock fuzz/ && cargo metadata --format-version 1 --manifest-path fuzz/Cargo.toml > /dev/null"
        exit 1
    fi
    # An input kept under a name that no target has would never be tried again.
    for kept in fuzz/seeds/*/; do
        [ -d "$kept" ] || continue
        [ -f "fuzz/targets/$(basename "$kept").rs" ] || { echo "$kept is of no target of fuzz/targets"; exit 1; }
    done
    for target in fuzz/targets/*.rs; do
        target=$(basename "$target" .rs)
        git grep -q -F "\"$target\"" -- 'crates/*/tests/damaged.rs' || {
            echo "no tests/damaged.rs tries the reader $target: its inputs kept in fuzz/seeds would not run"
            exit 1
        }
    done

    step "Rustdoc"
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

    step "Dependencies (licenses, advisories, sources)"
    cargo deny --locked check
    cargo deny --locked --manifest-path fuzz/Cargo.toml --all-features --config deny.toml check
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
            "${elsewhere[@]}" ':!crates/slime-world/'; then
        echo "the lines above open slime-gfx's door or uwui-render's: only slime-app's bridge and the engine's tests may"
        exit 1
    fi
    # What uwui-render opens to the engine is no contract of uwui's: no other manifest turns it on,
    # by its name alone or after the name of a dependency, itself optional or not.
    if git grep -n -E "[\"']([A-Za-z0-9_-]+\??/)?parts[\"']" -- '*Cargo.toml' ':!crates/slime-app/Cargo.toml'; then
        echo "the lines above turn on uwui-render's feature \`parts\`: slime-app alone may"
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
    # A test game under MIT-0 holds that licence's text, which goes with its code wherever it is copied.
    for manifest in games/*/Cargo.toml; do
        grep -q '^license = "MIT-0"$' "$manifest" || continue
        [ -f "$(dirname "$manifest")/LICENSE-MIT-0" ] || {
            echo "$(dirname "$manifest") is under MIT-0 but holds no LICENSE-MIT-0"
            exit 1
        }
    done
    # slime-color is among them: a manifest's line written otherwise would skip it.
    if ! grep -q '^license = "MIT OR Apache-2.0"$' crates/slime-color/Cargo.toml || [ "$licensed_crates" -eq 0 ]; then
        echo "no crate's manifest reads as MIT OR Apache-2.0: the check above would pass on any"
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

    step "In the engine and its games, slime-gfx alone holds wgpu, and slime-platform alone winit (ADR-0016, ADR-0400)"
    # Prints the packages of Cargo.lock whose names match the pattern given, one a line.
    locked_packages() { sed -n -E "s/^name = \"($1)\"\$/\1/p" Cargo.lock | sort -u; }
    # The packages of the workspace, and of what it is built from, that depend on one of the packages
    # given, with every feature, their tests and every system. A failure of cargo, or a list of packages
    # that is empty, stops the check rather than passing it; so does an answer without the crate that may.
    users_of() {
        local package inverted=()
        for package in "$@"; do inverted+=(--invert "$package"); done
        [ "${#inverted[@]}" -gt 0 ] || { echo "no package to look for" >&2; return 1; }
        cargo tree --locked --workspace -e normal,build,dev --target all --all-features \
            "${inverted[@]}" --depth 1 --prefix none
    }
    # wgpu, and the crates that it is made of: wgpu-core, wgpu-hal, wgpu-types and the others that the
    # lockfile names. The editor, the games and the examples reach the GPU through slime-gfx.
    mapfile -t wgpu_packages < <(locked_packages 'wgpu[a-z0-9-]*')
    wgpu_users=$(users_of "${wgpu_packages[@]}")
    if ! grep -q '^slime-gfx ' <<< "$wgpu_users"; then
        echo "cargo tree does not find that slime-gfx depends on wgpu: this check reads it wrongly"
        exit 1
    fi
    if grep -v -E '^((wgpu[a-z0-9-]*|slime-gfx) |$)' <<< "$wgpu_users"; then
        echo "the crates above depend on wgpu: slime-gfx alone may"
        exit 1
    fi
    # winit, and AccessKit's adapter for its windows, which would bring it along.
    mapfile -t winit_packages < <(locked_packages '(accesskit_)?winit[a-z0-9_-]*')
    winit_users=$(users_of "${winit_packages[@]}")
    if ! grep -q '^slime-platform ' <<< "$winit_users"; then
        echo "cargo tree does not find that slime-platform depends on winit: this check reads it wrongly"
        exit 1
    fi
    if grep -v -E '^(((accesskit_)?winit[a-z0-9_-]*|slime-platform) |$)' <<< "$winit_users"; then
        echo "the crates above depend on winit: slime-platform alone may"
        exit 1
    fi

    step "The engine follows uwui by one commit of its repository, which stays there to be fetched (ADR-0276)"
    if [ -n "${SLIME_UWUI_COPY:-}" ]; then
        # Set by scripts/with-uwui.sh, for a change of both sides under way.
        echo "NOT CHECKED: the engine is built with the copy of uwui in $SLIME_UWUI_COPY"
    else
        uwui_repository=https://github.com/Slime-Corp/uwui
        uwui_commit=$(sed -n -E 's/^uwui = .*[ ,{]rev = "([0-9a-f]{40})".*$/\1/p' Cargo.toml)
        [ -n "$uwui_commit" ] || { echo "Cargo.toml names no whole commit of uwui's"; exit 1; }
        # Two uwuis would hold types that do not meet. Every crate of uwui's in the lockfile, its source on the third line of its entry: each comes from
        # that commit, whoever names it. A crate without a source is read from the disk.
        uwui_sources=$(sed -n -E '/^name = "uwui[a-z-]*"$/{N;N;s/\n/ /g;p}' Cargo.lock)
        uwui_source="source = \"git+$uwui_repository?rev=$uwui_commit#$uwui_commit\""
        if [ -z "$uwui_sources" ] || grep -v -F -e "$uwui_source" <<< "$uwui_sources"; then
            echo "the crates of uwui's above do not come from $uwui_repository at $uwui_commit,"
            echo "the commit that Cargo.toml gives to \`uwui\`: the engine follows one"
            exit 1
        fi
        # On `main`, or on `slime-engine`, the branch of the fixes that the engine needs before its port,
        # whose histories are never rewritten: a commit on neither could disappear. The commits alone are
        # fetched, not their files.
        if [ "$part" != --fast ]; then
            git clone --quiet --bare --filter=tree:0 "$uwui_repository" "$runtime/uwui.git"
            uwui_branch=
            for branch in main slime-engine; do
                git -C "$runtime/uwui.git" rev-parse --quiet --verify "refs/heads/$branch" > /dev/null || continue
                if git -C "$runtime/uwui.git" merge-base --is-ancestor "$uwui_commit" "refs/heads/$branch"; then
                    uwui_branch=$branch
                    break
                fi
            done
            [ -n "$uwui_branch" ] || {
                echo "uwui's commit $uwui_commit is neither on its branch main nor on slime-engine"
                exit 1
            }
            echo "$uwui_commit, on uwui's branch $uwui_branch"
        fi
    fi

    step "Nothing in the workspace builds wgpu's OpenGL, on which no program draws (docs/rules/engine/gpu-layer.md)"
    # glow, the bindings that this backend alone brings, stands for it in the tree.
    workspace_dependencies=$(cargo tree --locked --workspace -e normal,build,dev --target all \
        --prefix none)
    if grep '^glow ' <<< "$workspace_dependencies"; then
        echo "the workspace builds wgpu's OpenGL"
        exit 1
    fi

    # The windowing libraries and the GPU's, which the data layer builds without.
    window_and_gpu='winit|wgpu|wgpu-core|wgpu-hal|wgpu-types|naga|ash|raw-window-handle|wayland-client|wayland-backend|wayland-protocols|wayland-sys|xkbcommon-dl|x11rb|x11-dl|smithay-client-toolkit|objc2-app-kit'

    step "The engine's data layer, its safe files and the simulation's host build without the GPU, the window or uwui (AGENTS.md, ADR-0297, ADR-0364)"
    # The engine runs headless: these crates are what a server or a tool without a window builds.
    # Every edge but tests', on every platform and with every feature; the tree is read first, so
    # that a failure of cargo stops the check rather than passing it.
    data_dependencies=$(cargo tree --locked -p slime-files -p slime-color -p slime-math -p slime-physics -p slime-reflect \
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

    step "The rules of the open-world test game build without a window, the GPU, sound or uwui (docs/rules/engine/test-game-open-world.md)"
    # What a server, a replay or a test of the game builds. Its program holds a window, the GPU and uwui,
    # so the search must find them there, or it would pass on any crate. No crate of the engine plays
    # sound yet: the names of the usual ones stand for it until then.
    not_in_rules="^($window_and_gpu|uwui[a-z-]*|cpal|rodio|kira|alsa(-sys)?|coreaudio[a-z-]*|slime-(gfx|platform|render|world-render|presentation|app|devui|look|channel|audio|sound)) "
    program_dependencies=$(cargo tree --locked -p open-world -e normal,build --target all --all-features --prefix none)
    found_in_program=$(grep -E "$not_in_rules" <<< "$program_dependencies" || true)
    for held in winit wgpu uwui; do
        grep -q "^$held " <<< "$found_in_program" || {
            echo "the search does not find $held in the game's program: it would pass on any rules"
            exit 1
        }
    done
    rules_dependencies=$(cargo tree --locked -p open-world-rules -e normal,build --target all --all-features --prefix none)
    if grep -E "$not_in_rules" <<< "$rules_dependencies"; then
        echo "the rules of open-world depend on the crates above: they build without a window, the GPU, sound or uwui"
        exit 1
    fi

    step "The engine's programs build none of uwui's hosts, nor the layer below its desktop's (ADR-0226, ADR-0279)"
    # With every feature, their tests and every system. The tree is read first, so that a failure of
    # cargo stops the check rather than passing it.
    engine_dependencies=$(cargo tree --locked --workspace -e normal,build,dev --target all --all-features \
        --prefix none)
    if grep -E '^uwui-(desktop|windowing) ' <<< "$engine_dependencies"; then
        echo "a crate of the workspace depends on the crates above: the engine opens its windows itself"
        exit 1
    fi

    step "slime-platform and slime-gfx do not know each other (docs/ARCHITECTURE.md)"
    platform_dependencies=$(cargo tree --locked -p slime-platform -e normal,build,dev --target all \
        --all-features --prefix none)
    gfx_dependencies=$(cargo tree --locked -p slime-gfx -e normal,build,dev --target all \
        --all-features --prefix none)
    if grep '^slime-gfx ' <<< "$platform_dependencies" \
        || grep '^slime-platform ' <<< "$gfx_dependencies"; then
        echo "one of the two depends on the other: a window reaches the GPU by raw-window-handle's traits"
        exit 1
    fi
fi

if runs headless; then
    step "Build"
    cargo build --workspace --all-targets --locked

    step "The shaders compiled ahead are what their sources make, and Khronos's validator takes them (docs/rules/engine/shaders.md)"
    scripts/shaders.sh --check

    step "Tests (GPU tests on lavapipe, the Vulkan driver that renders on the CPU, as in CI)"
    # The channel for agents listens in the user's runtime folder (ADR-0321): the tests' programs
    # listen in the script's own, which CI's runners may lack, and which keeps their sockets apart
    # from the developer's.
    # Those of the engine's own Vulkan fail at the first message of the validation layers
    # (docs/rules/engine/gpu-backends.md).
    XDG_RUNTIME_DIR="$runtime" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" SLIME_GPU_VALIDATION=1 \
        cargo test --workspace --locked

    step "The engine's reader of TOML passes the suite of the format's own project (docs/rules/engine/independence.md)"
    cargo build --locked --manifest-path crates/slime-serialize/reference/Cargo.toml --target-dir target/slime-serialize-reference
    crates/slime-serialize/reference/suite.sh target/slime-serialize-reference/debug/slime-serialize-reference

    step "The engine's mathematics give in a release build the bits of a debug one (docs/rules/engine/tasks.md)"
    cargo test --locked --release -p slime-math
    # Without the vector instructions, as on ARM: numbers one after the other, the same bits.
    RUSTFLAGS="-C target-cpu=x86-64" cargo test --locked -p slime-math --target-dir target/any-x86-64

    step "The engine's physics gives in a release build the bits of a debug one, and holds its piles for a minute (docs/rules/engine/physics.md)"
    cargo test --locked --release -p slime-physics
    RUSTFLAGS="-C target-cpu=x86-64" cargo test --locked --release -p slime-physics --test golden \
        --target-dir target/any-x86-64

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

# Every run in a window, drawn by the way that the first argument names, `wgpu` or `own`, the engine's own
# Vulkan, with the validation layers: a message of theirs ends the program.
windowed_runs() {
    # What the runs write, apart from those by the other way.
    local mine=$runtime/$1 input=$runtime/input-$1
    mkdir "$mine"
    if [ "$1" = own ]; then export SLIME_GPU_BACKEND=own SLIME_GPU_VALIDATION=1; fi
    if [ "$part" != all ]; then
        # What the headless part cooks, when it does not run first.
        step "What the windowed runs draw: the sample, cooked"
        cargo run --locked -p slime-cook -- cook examples/assets "$cooked/first"
    fi

    step "Windowed samples and the lifecycle test in headless Wayland compositors (Yuna), drawn with lavapipe by $1"
    # Built first, with the features of the runs below, so that `timeout` bounds the runs alone: a
    # build from nothing, its dependencies optimised (ADR-0221), takes longer on CI's runners.
    cargo build --locked --examples
    cargo test --locked --no-run -p slime-mcp --test interface --test widgets --test edit_window --test views \
        --test attach
    cargo test --locked --no-run -p slime-app --test windowed_lifecycle --test window_frames
    cargo test --locked --no-run -p slime-app --features development --test windowed_channel
    # A Yuna of its own for the runs given a person's keys and pointer, so that the pointer that they
    # leave lies over none of the windows that the others open; at 1920 by 1080 and a scale of 1, the
    # output that scripts/compositor-input.py counts in.
    start_yuna yuna_input 1920x1080@60,1
    serve_input "$yuna_input" "$input"
    # Agents attach to the `interface` example, started listening as a person would, through the
    # MCP server: the person allows one to look by the keys through the seat, then to act by a click
    # in the mark, refuses another, whose prompt an attached agent's `accept` leaves as it is, and
    # grants the first always, which lets it in again, to act, once the example runs again; then an
    # agent that the person lowers in the `editor` example is refused by the game that it plays, and
    # proposes a step that the person shows and keeps by clicks (ADR-0321, ADR-0333, ADR-0360,
    # ADR-0377).
    env -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_input" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" SLIME_COMPOSITOR_INPUT="$input" \
        timeout -k 10 600 cargo test --locked -p slime-mcp --test attach -- "$cooked/first" ||
        { cat "$runtime/yuna_input.log"; exit 1; }
    # A person's keys typed into a window that shows 4 images a second: each is read by the step of
    # game time that it falls in (ADR-0364).
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_input" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        SLIME_COMPOSITOR_INPUT="$input" timeout -k 10 120 cargo test --locked -p slime-app --test windowed_lifecycle ||
        { cat "$runtime/yuna_input.log"; exit 1; }
    # The runs below, in a Yuna that takes no input.
    start_yuna yuna_check 1920x1080@60,1
    # Each run takes a few seconds; `timeout` ends a stalled one, with SIGTERM, which stops the engine
    # cleanly, then SIGKILL if that is not enough, and the failure then prints Yuna's log.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example window -- --frames 120 2>&1 | tee "$mine/window.log" ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # A name of the backend that the engine does not know is ignored: every run would then be wgpu's.
    [ "$1" = wgpu ] || grep -q "by the engine's own Vulkan" "$mine/window.log" ||
        { echo "the engine's own Vulkan did not draw"; exit 1; }
    # The images of a window kept beyond their time, each refused by slime-gfx.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo test --locked -p slime-app --test window_frames ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # The same interface over the window, which the canvas draws into without its sRGB encoding.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example interface -- --assets "$cooked/first" --frames 120 ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # An agent's session through the MCP server finds a button of its bar by its role and its name,
    # presses it, reads the count that the press changed in its world, captures the button, and opens
    # and closes its dialog (ADR-0143).
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$mine/data" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test interface -- "$cooked/first" ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # The widgets of a panel over the window, and an agent's session through the MCP server that uses
    # each of them through its actions (ADR-0148).
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example widgets -- --frames 120 ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$mine/data" WAYLAND_DISPLAY="$yuna_check" \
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
    cp examples/assets/yard.scene examples/assets/yard.scene.meta "$mine/"
    editor=(env -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check"
        XDG_STATE_HOME="$mine/state" XDG_DATA_HOME="$mine/data" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD"
        target/debug/examples/editor --level "$mine/yard.scene" --assets "$cooked/first"
        --journal "$mine/yard.journal")
    timeout -k 10 120 "${editor[@]}" --frames 1 2>"$mine/editor.log" ||
        { cat "$mine/editor.log" "$runtime/yuna_check.log"; exit 1; }
    grep -q "the first image is presented" "$mine/editor.log" || {
        echo "the editor's log does not say when it presented its first image"
        cat "$mine/editor.log"
        exit 1
    }
    "${editor[@]}" 2>"$mine/editor.log" &
    editor_pid=$!
    for _ in $(seq 600); do
        grep -q "the level is drawn whole" "$mine/editor.log" && break
        kill -0 "$editor_pid" 2>/dev/null || break
        sleep 0.1
    done
    kill "$editor_pid" 2>/dev/null || true
    wait "$editor_pid" || true
    grep -q "the level is drawn whole" "$mine/editor.log" || {
        echo "the editor's log does not say, within 60 s, when it drew its level whole"
        cat "$mine/editor.log"
        exit 1
    }
    # A client of AT-SPI, the service that Orca reads, reads and uses the same example as a screen
    # reader does, on a bus of D-Bus of its own (ADR-0146, ADR-0147).
    cargo build --locked --example interface
    env -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 180 scripts/screen-reader-check.sh target/debug/examples/interface "$cooked/first" ||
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
    # Once more, losing its GPU device at the first of these frames: it must draw the whole world again
    # with a new one, or it fails, and let game time go on, which floats the ring.
    # And the example that shows a world in a few lines.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example world -- --assets "$cooked/first" --frames 20 --lose-device-at 1 2>&1 |
        tee "$mine/lost.log" ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    grep -q "ring_lowest=0" "$mine/lost.log" ||
        { echo "game time did not go on after the lost GPU device"; exit 1; }
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 120 cargo run --locked --example overlook -- "$cooked/first" 60 ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # An agent's session through the MCP server captures each of its two views, the yard and the map
    # (ADR-0126), shows the map's normals, a setting of the view (ADR-0127), reads its reports
    # (ADR-0128) and picks an entity at a pixel (ADR-0130). The test needs a compositor, so it is
    # outside the default test run.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$mine/data" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test views -- "$cooked/first" ||
        { cat "$runtime/yuna_check.log"; exit 1; }
    # A run with a window, driven through its development channel as its window hides, rests, loses its
    # surface or its GPU device, takes the focus while the person is asked about an agent, and closes:
    # the test asks Yuna for what a person does to a window, through its command socket.
    env -u DISPLAY -u YUNA_SOCKET XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$yuna_check" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo test --locked -p slime-app --features development --test windowed_channel ||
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
    unset SLIME_GPU_BACKEND SLIME_GPU_VALIDATION
}

if runs windowed; then windowed_runs wgpu; fi

if runs windowed-vulkan; then windowed_runs own; fi

if runs game || runs game-vulkan; then
    step "The sample game's list of source assets, and the files of it that are cooked (ADR-0070)"
    scripts/fetch-assets.sh zone/

    step "The sample game's source assets (each with a metadata file of its own, ADR-0069)"
    cargo run --locked -p slime-cook -- check games/hunnawood/assets/zone

    # A release build: a debug build of the cooker takes minutes to compress the zone's textures. A
    # cache may hold the zone cooked already, which is cooked again only where it changed.
    step "The sample game's zone, cooked"
    cargo run --locked --release -p slime-cook -- cook games/hunnawood/assets/zone target/cooked/hunnawood

    step "The open world's pieces, fetched, checked and cooked"
    scripts/fetch-assets.sh --game open-world
    cargo run --locked -p slime-cook -- check games/open-world/assets
    cargo run --locked --release -p slime-cook -- cook games/open-world/assets target/cooked/open-world
fi

if runs game; then
    step "The tests that read the sample game's zone"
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
        env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state" \
            WAYLAND_DISPLAY="$yuna_game" \
            VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
            timeout -k 10 300 cargo run --locked -p hunnawood -- --new --frames 1 ${time:+"$time"} ||
            { cat "$runtime/yuna_game.log"; exit 1; }
    done
    # And once more, losing its GPU device after its first frame of the zone: it must open a new one,
    # load its zone again and draw it once more, or it fails (ADR-0075).
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state" \
        WAYLAND_DISPLAY="$yuna_game" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo run --locked -p hunnawood -- --new --frames 2 --lose-device-at 1 ||
        { cat "$runtime/yuna_game.log"; exit 1; }
    # And resumed from a copy of the save committed as a fixture, which it must resume (ADR-0088).
    cp games/hunnawood/fixtures/save.toml "$runtime/save.toml"
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state" \
        WAYLAND_DISPLAY="$yuna_game" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo run --locked -p hunnawood -- --save "$runtime/save.toml" --frames 1 2>&1 |
        tee "$runtime/resumed.log" ||
        { cat "$runtime/yuna_game.log"; exit 1; }
    grep -q "the run resumes from" "$runtime/resumed.log" ||
        { echo "the game did not resume the run of its save"; exit 1; }
    # The open world: a new run by night, whose device is lost after its first frame of the place, saved as
    # it stops; that run resumed; a new one by day. Then its editor, on a copy of the place, with a
    # journal of its own.
    open_world() {
        env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state" \
            WAYLAND_DISPLAY="$yuna_game" \
            VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
            timeout -k 10 300 cargo run --locked -p open-world -- --save "$runtime/open-world.toml" "$@" 2>&1 |
            tee "$runtime/open-world.log" ||
            { cat "$runtime/yuna_game.log"; exit 1; }
    }
    cargo build --locked -p open-world -p open-world-editor
    open_world --new --frames 2 --lose-device-at 1
    open_world --frames 1
    grep -q "the run resumes from" "$runtime/open-world.log" ||
        { echo "the open world did not resume its run"; exit 1; }
    open_world --new --day --frames 1
    cp games/open-world/assets/place.scene games/open-world/assets/place.scene.meta "$runtime/"
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state" \
        WAYLAND_DISPLAY="$yuna_game" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo run --locked -p open-world-editor -- --level "$runtime/place.scene" \
        --journal "$runtime/place.journal" --frames 3 ||
        { cat "$runtime/yuna_game.log"; exit 1; }
    # And driven by an agent's session through the MCP server, which starts it with a token and
    # connects to its development channel: pauses it, draws its view without shadows, steps it,
    # reads and changes the hero, walks it with a scripted key, saves its run and loads it back, uses
    # its dev overlay, captures its image, finds it at rest while paused, then minimized, its game
    # time running, none of its threads waking in 10 s, and reads its log (ADR-0122, ADR-0125,
    # ADR-0152, ADR-0185, ADR-0187). The test needs a compositor, so it is outside the default test
    # run, as the lifecycle test is.
    env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state" \
        WAYLAND_DISPLAY="$yuna_game" \
        VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
        timeout -k 10 300 cargo test --locked -p slime-mcp --test drive ||
        { cat "$runtime/yuna_game.log"; exit 1; }
fi

if runs game-vulkan; then
    step "The games by the engine's own Vulkan, in a headless Wayland compositor (Yuna), drawn with lavapipe"
    # The one that gives the zone to a renderer, which the part `vulkan` has not.
    VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" SLIME_GPU_BACKEND=own SLIME_GPU_VALIDATION=1 \
        cargo test --locked -p hunnawood -- --ignored --exact \
        screen::tests::the_hero_arrives_before_the_zone_asked_for_before_it 2>&1 | tee "$runtime/hero.log"
    # Under another name, no test would run, and none fail.
    grep -q "1 passed" "$runtime/hero.log" || { echo "the test of the hero did not run"; exit 1; }
    # Built first, so that `timeout` bounds the runs alone.
    cargo build --locked -p hunnawood -p open-world -p open-world-editor
    cargo test --locked --no-run -p slime-mcp --test by_both --test drive
    start_yuna yuna_own 1024x640@60,1
    # Each game by wgpu, then by the engine's own: the same image of its window. Then, by the engine's own
    # alone, what follows a lost device in each, the open world's editor, on a copy of its place, and the
    # game driven by an agent's session.
    in_yuna=(
        env -u DISPLAY XDG_RUNTIME_DIR="$runtime" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state"
        WAYLAND_DISPLAY="$yuna_own" VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" SLIME_GPU_VALIDATION=1
        timeout -k 10 600
    )
    by_own=("${in_yuna[@]}" env SLIME_GPU_BACKEND=own)
    "${in_yuna[@]}" cargo test --locked -p slime-mcp --test by_both -- \
        hunnawood --assets target/cooked/hunnawood --new --save "$runtime/both.toml" ||
        { cat "$runtime/yuna_own.log"; exit 1; }
    "${in_yuna[@]}" cargo test --locked -p slime-mcp --test by_both -- \
        open-world --assets target/cooked/open-world --new --save "$runtime/both-open-world.toml" ||
        { cat "$runtime/yuna_own.log"; exit 1; }
    "${by_own[@]}" cargo run --locked -p hunnawood -- --new --frames 2 --lose-device-at 1 2>&1 |
        tee "$runtime/own.log" ||
        { cat "$runtime/yuna_own.log"; exit 1; }
    # A name of the backend that the engine does not know is ignored: every run would then be wgpu's.
    grep -q "by the engine's own Vulkan" "$runtime/own.log" ||
        { echo "the engine's own Vulkan did not draw"; exit 1; }
    "${by_own[@]}" cargo run --locked -p open-world -- \
        --save "$runtime/own.toml" --new --frames 2 --lose-device-at 1 ||
        { cat "$runtime/yuna_own.log"; exit 1; }
    cp games/open-world/assets/place.scene games/open-world/assets/place.scene.meta "$runtime/"
    "${by_own[@]}" cargo run --locked -p open-world-editor -- \
        --level "$runtime/place.scene" --journal "$runtime/own.journal" --frames 3 ||
        { cat "$runtime/yuna_own.log"; exit 1; }
    "${by_own[@]}" cargo test --locked -p slime-mcp --test drive ||
        { cat "$runtime/yuna_own.log"; exit 1; }
fi

if runs headless; then
    step "The game built for shipping holds neither the development channel, the MCP server, the dev overlay, the compiler of shaders nor uwui's answers to agents (ADR-0122, ADR-0152, ADR-0259, docs/rules/engine/shaders.md)"
    # Each detector runs first on the game built with its default features, where it must find what
    # it looks for: a crate or a feature renamed, an output of cargo changed or a string moved would
    # otherwise leave a check that always passes. Each tree is read into a variable first, so that a
    # failure of cargo stops the check rather than passing it. The MCP server is a program that no
    # game links, so it has no such control.
    shipped_crates=(slime-channel slime-devui slime-look slime-shader-compiler uwui-agent uwui-agent-channel)
    # uwui's features are read in its inverted tree, the one that shows a feature that another
    # feature turns on, as `slime-app`'s `development` turns on `agents`. The editor's look and its
    # fonts, `slime-look`, are the overlay's; the interface itself is slime-app's, in every build, and so is
    # uwui-render, which its bridge draws the interface with (ADR-0244).
    shipped_features=(agents)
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
    # The other game, whose own interface draws in the editor's look: the compiler alone.
    crates=$(cargo tree --locked -p open-world -e normal --target all --prefix none)
    grep -q '^slime-shader-compiler ' <<< "$crates" || {
        echo "open-world built for development holds no slime-shader-compiler: the check would pass on any build"
        exit 1
    }
    crates=$(cargo tree --locked -p open-world --no-default-features -e normal --target all --prefix none)
    if grep '^slime-shader-compiler ' <<< "$crates"; then
        echo "open-world built for shipping holds the compiler of shaders"
        exit 1
    fi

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

if runs vulkan; then
    # The part `headless` runs the same tests by wgpu. Here too, a message of the validation layers fails a
    # test, and the images are compared with the same references, within the same tolerances.
    by_vulkan=(
        env -u WAYLAND_DISPLAY -u DISPLAY VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD"
        SLIME_GPU_BACKEND=own SLIME_GPU_VALIDATION=1
    )

    step "What the engine draws without a compositor, by its own Vulkan on lavapipe (docs/rules/engine/gpu-backends.md)"
    "${by_vulkan[@]}" cargo test --locked -p slime-gfx -p slime-render -p slime-world-render -p slime-presentation \
        -p slime-app -p slime-devui

    step "A thousand losses of the device in a row, which leave nothing behind (docs/rules/engine/gpu-windows.md)"
    # Alone in its process, whose memory, threads and files it counts; uwui's renderer made again each time.
    "${by_vulkan[@]}" cargo test --locked -p slime-gfx --features uwui --lib -- --ignored --exact --nocapture \
        native::vulkan::tests::windows::a_thousand_losses_leave_nothing 2>&1 | tee target/losses.log
    # Under another name, no test would run, and none fail.
    grep -q "1 passed" target/losses.log || { echo "the test of a thousand losses did not run"; exit 1; }

    step "The images of the examples, the editor's window among them, by the engine's own Vulkan on lavapipe"
    "${by_vulkan[@]}" cargo test --locked -p slime-examples
    "${by_vulkan[@]}" cargo test --locked -p slime-editor --lib viewport
fi

if runs miri; then
    step "The \`unsafe\` code of slime-tasks and slime-math under Miri, which finds undefined behaviour (docs/rules/engine/lints.md)"
    # Miri needs a nightly Rust, which its own shell holds, so that nothing else is built with one. The
    # pool's threads live as long as the process, which Miri would call a leak. Each seed is another
    # order of the threads.
    miri='
        MIRIFLAGS="-Zmiri-ignore-leaks -Zmiri-many-seeds=0..32" cargo miri test --locked -p slime-tasks --lib
        cargo miri test --locked -p slime-math --lib lanes'
    if [ -n "${SLIME_MIRI:-}" ]; then
        CARGO_TARGET_DIR=target/miri bash -euc "$miri"
    else
        CARGO_TARGET_DIR=target/miri nix develop --no-update-lock-file .#miri --command bash -euc "$miri"
    fi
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
        step "The quick checks passed. Left out: clippy for Windows, for the features that the workspace leaves off and for the tests marked \`test = false\`, rustdoc, cargo deny, the integration tests and those in the documentation, the unit tests of the packages not changed, whether uwui's repository keeps the commit that the engine follows, and all that the parts headless, windowed, windowed-vulkan, game, game-vulkan, vulkan and miri run. Before a merge: scripts/check.sh"
        ;;
    *) step "The checks of the part $part passed" ;;
esac
