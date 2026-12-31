# Contributing to SlimeEngine

This guide explains how to set up a development environment, check a change and submit it. The rules of the project are in [`AGENTS.md`](AGENTS.md), written for AI agents, which do most of
the development, but binding for every contributor, and on the [pages of rules](docs/rules/README.md), one for each topic.

## Before you start

- [`docs/PLAN.md`](docs/PLAN.md) says which stage and milestone are in progress. Work outside the
  current milestone is discussed with the project owner before it starts.
- `scripts/rules.py <path>` names the [pages of rules](docs/rules/README.md) that concern a file: read them before changing it. A rule that no longer fits is changed on its page,
  [as it says](docs/rules/README.md#changing-a-rule); one marked `(owner)` waits for the owner.

## Development environment

The engine supports Linux and Windows, both on x86_64
([ADR-0015](docs/adr/0015-platforms-and-ci.md)), on a processor with AVX2 and FMA, which building it needs too
([why](docs/rules/engine/tiers.md#the-processor)); macOS comes later
([ADR-0014](docs/adr/0014-amend-roadmap-for-stage-2-and-windows.md)).
Development happens mostly on Linux, with Nix.

The Rust toolchain is pinned in [`rust-toolchain.toml`](rust-toolchain.toml): an exact stable
version with clippy, rustfmt, the standard library sources, rust-analyzer, and the standard
library of Windows so that the code can be checked for it from Linux.
[ADR-0003](docs/adr/0003-toolchain-edition-and-msrv.md) explains why and how it is bumped.

### On Linux, with Nix (recommended)

The repository is a [Nix flake](https://wiki.nixos.org/wiki/Flakes). With Nix installed and flakes
enabled, run this at the repository root:

```sh
nix develop
```

The shell it opens contains the pinned toolchain and the project's tools: `cargo-deny` (checks
dependency licenses and security advisories), `lychee` (checks links in the documentation),
`hyperfine` (times the programs' starts), `heaptrack` (records a program's heap over its run),
`toml-test` (the suite of TOML's own project, for the engine's reader),
mold (links what is built for Linux, which the shell sets through
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS`, [ADR-0221](docs/adr/0221-compiling-within-its-budgets.md)),
and Yuna (a Wayland
compositor without screen whose seat takes virtual input, in which the checks run the windowed samples
and the games, and in which the measures of windows are taken). It also puts the
windowing libraries that the engine loads at run time on the loader path.
[`flake.lock`](flake.lock) pins every input, so every contributor and CI get the same versions.
Yuna has no binary cache: the first `nix develop`, and the first after Yuna or nixpkgs is raised,
builds it from its source with a Rust toolchain of its own, about 2 minutes on the owner's Steam
Deck; CI keeps its build
([ADR-0327](docs/adr/0327-yunas-build-kept-in-cis-cache-an-exception-to-adr-0228.md)).
To run a single command in that environment without opening a shell, use
`nix develop -c <command>`.

Nix only sees the files that git tracks. If you change `flake.nix` so that it reads a new file,
`git add` that file before running `nix develop`.

### On Linux, without Nix

Install [rustup](https://rustup.rs). It reads `rust-toolchain.toml` and installs the pinned
toolchain the first time you run `cargo` in the repository. Install the tools with
`cargo install --locked cargo-deny lychee hyperfine`, Yuna from
[its repository](https://github.com/Slime-Corp/Yuna), `toml-test` from
[its own](https://github.com/toml-lang/toml-test), and heaptrack
from your distribution's packages; CI uses the versions pinned by `flake.lock`. To open
windows, the examples need the windowing system's libraries, which are loaded at run time: libxkbcommon for both
windowing systems; libwayland-client for Wayland; libX11, libX11-xcb, libXcursor, libXi, libxcb and libxkbcommon-x11
for X11. Without libxkbcommon, or libxkbcommon-x11 on X11, the examples panic instead of
reporting that the windowing system cannot be reached. A program that asks for the system's fonts
loads libfontconfig, and finds none without it. The editor's dialog to open a level loads
libdbus-1, through which it asks the desktop's portal, or runs `zenity`; without either, the editor
waits for the level's path typed. Most desktop distributions install them already.
Without the shell, cargo links with rustc's own lld rather than mold: to build as the shell does,
install mold and set `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=-fuse-ld=mold"`.
cargo keeps apart what it builds with each set of rustc's flags: going from the shell to a build
without it builds the workspace once more, beside the first. The workspace's flag for
[the processor](docs/rules/engine/tiers.md#the-processor) takes the place of a `build.rustflags` of
one's own cargo configuration, whose flags go in a `[target.<triple>]` instead; a `RUSTFLAGS` takes
the place of them all, and must then give `-C target-cpu=x86-64-v3` too.

### On Windows

Install [rustup](https://rustup.rs) and the Visual Studio Build Tools with the "Desktop development
with C++" workload, which provides the MSVC compiler and linker and the Windows SDK. rustup reads
`rust-toolchain.toml` like on Linux. `scripts/check.sh` needs Linux and Nix: on Windows, run the
cargo commands listed in [Commands](#commands) instead.

### Commands

The project's commands, run at the repository's root. Their comments say what each does and where
its details live; [Checks](#checks) says what `scripts/check.sh` runs.

```sh
nix develop                                               # enter the dev shell
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
scripts/check.sh                                          # everything above, plus the checks below
cargo run -p slime-cook -- cook examples/assets target/cooked/examples  # cook what the scene, world and interface examples read
cargo run --release -p slime-cook -- watch <sources> <output>  # cook again each change (ADR-0076)
cargo run -p slime-cook -- upgrade <directory>  # convert its scene files of layout 1, a copy of each kept (ADR-0362)
cargo run --example <name>                                # run an example (list in examples/README.md)
cargo run --release -p slime-benches -- [<name>...]       # run the benchmarks (benches/README.md)
taskset -c 0-3 cargo run --release -p slime-benches -- [<name>...]  # the CPU benchmarks on 4 cores, the handheld tier's proxy (ADR-0175)
cargo run -p slime-benches -- --counters [<name>...]      # check the benchmarks' counters and ratios, as CI does, on lavapipe (ADR-0186)
cargo run -p slime-benches -- --write-counters [<name>...]  # write the counters that a change changed on purpose into benches/counters.txt
scripts/measure.sh "<title>" >> docs/measurements.md      # time the build, run the benchmarks (ADR-0104)
scripts/compile-times.sh [--runs <count>] [--cold-runs <count>] [--shipping-runs <count>]  # time the steps of compiling that the budgets name, on a copy of the working tree (ADR-0221)
scripts/shaders.sh [--check]                              # compile the engine's shaders again, after a change of one; --check compares them (docs/rules/engine/shaders.md)
scripts/fetch-dxc.sh <directory>...                       # on Windows, put DXC beside the programs in each directory (ADR-0066)
scripts/test-directories.sh <cargo test arguments>       # build the tests, print the directories of the programs built, as Windows CI does for DXC
scripts/frame-pacing.py <trace.json>                      # the frames' pacing and the inputs to present in a trace written with SLIME_TRACE (ADR-0187, ADR-0189)
scripts/start-times.sh [--gpu] [--cold] [--runs <count>]  # time the editor's and the game's starts in a headless Yuna (ADR-0189, ADR-0337)
scripts/input-to-present.sh [--gpu] [--programs <directory>]  # measure their input to present, a person's input given in a headless Yuna; --programs runs those of another commit, kept there (ADR-0191, ADR-0337)
nix develop .#compositors -c scripts/compositors.sh yuna|sway|kwin|mutter|x11  # run the editor and the game in a headless compositor of the series, against docs/compositors.md (ADR-0195, ADR-0240, ADR-0337)
scripts/resources.sh [--gpu] [--heaptrack] [--undos <count>] [--plays <count>]  # measure the editor's and the game's memory, video memory and the GPU's power in a headless Yuna (ADR-0193, ADR-0337)
scripts/canvas-cost.sh [--gpu] [--runs <count>]           # measure what the renderer costs an interface against the canvas alone (ADR-0180)
UWUI_DESCRIBE=write cargo test -p slime-channel --lib described  # write the families' descriptions again, and the kept copy of a version raised (ADR-0308)
cargo test --release -p slime-app --features development --test channel -- --ignored frames_with_agents --nocapture  # measure a run's frames with agents at the channel's bounds (ADR-0250)
cargo test --release -p slime-editor --lib proposals_timed -- --ignored --nocapture  # measure what an agent's proposal costs the editor's thread (ADR-0377)
cargo test --release -p slime-editor --test files what_a_journal_costs -- --ignored --nocapture  # measure what the editor's journal costs a step, and what a long one costs as its level opens; TMPDIR=<directory> says which disk
SLIME_KILL_SEED=<number> cargo test -p slime-editor --lib killed  # kill the editor at other random moments than CI's; a failure prints its seed
cargo test --release -p slime-editor --lib journal_pages_timed -- --ignored --nocapture  # measure a page of the editor's journal on the editor's thread, on Linux (ADR-0265)
cargo test --release -p slime-mcp --test answer -- <cooked examples>  # time the engine's answer through its MCP server, and a step or a press to a waiting tool's answer, the editor's window in a headless Yuna with lavapipe (ADR-0269, ADR-0310, ADR-0316)
cargo test --release -p slime-mcp --test answer -- --at-once  # time what the MCP server and the channel add, on a program that answers at once; SLIME_MCP_SERVER=<another build> times that server instead (ADR-0274)
scripts/with-uwui.sh <a copy of uwui's repository> <command>  # run a command, scripts/check.sh among them, with the engine built on that copy of uwui (docs/rules/engine/following.md)
scripts/fetch-assets.sh                                   # fetch the game's source assets (games/hunnawood/README.md)
blender --background --factory-startup --python games/hunnawood/zone/build_zone.py  # rebuild the game's zone (same README)
cargo run -p hunnawood                                    # play the game (games/hunnawood/README.md)
cargo run -p hunnawood -- --watch                         # load its zone and the shaders again as they change
cargo run -p hunnawood -- --new --save <file>             # play a new run, saved to <file>, not to the user's save
cargo build -p hunnawood --no-default-features           # the game without the development channel and the dev overlay (ADR-0122, ADR-0152)
cargo build --profile shipping -p hunnawood --no-default-features  # the game built for shipping, optimised across its crates (ADR-0221)
cargo run --example editor -- --level <a copy of a level> --journal <file>  # the editor's window on the examples' yard (ADR-0135, ADR-0156); --headless without a window
cargo run --example editor -- --journal <file> --output <file.png>  # the editor's window drawn into an image, without a window
cargo run -p hunnawood-editor -- --level <a copy of the zone> --journal <file>  # the game's editor on its zone, Play building and running `hunnawood` (games/hunnawood-editor/README.md)
scripts/fetch-assets.sh --game open-world                 # fetch the test game's pieces and matters (games/open-world/README.md)
games/open-world/place/make.sh                            # says how to build them again, and to write the place's scene files (same README)
cargo run -p open-world -- --new --save <file>            # play the test game, once cooked (same README)
cargo run -p open-world-editor -- --level <a copy of the place> --journal <file>  # its editor (games/open-world-editor/README.md)
cargo run --example text -- --output <file.png>           # the interface's text in several writing systems, rasterized by the CPU (ADR-0136)
cargo run --example interface -- --output <file.png>      # an interface built as a tree of elements, styled by a theme: text, boxes, images, a view (ADR-0140, ADR-0141)
cargo run --example widgets -- --output <file.png>        # the widgets of a panel in the editor's look: check boxes, sliders, sections, tabs, two panels, scroll bars (ADR-0148), menus, a list to choose from, tooltips, a floating panel (ADR-0150), rich fields, notifications, the palette of commands (ADR-0151), a color well (ADR-0152)
cargo test -p slime-gfx --features wgpu --test door        # the tests of slime-gfx's guarded door alone, which need its feature (ADR-0244)
scripts/screen-reader-check.sh <the interface example's program> <cooked data>  # read and use it through AT-SPI, as a screen reader does, on a Wayland display (ADR-0147)
cargo run --quiet -p slime-mcp                            # the engine's MCP server, through which an agent drives a game (crates/slime-mcp/README.md)
```

`scripts/check.sh --fast` is the short check of each commit, and `scripts/check.sh <part>` runs one part of the whole: see [Checks](#checks).

### GPU

The GPU layer uses Vulkan on Linux and Direct3D 12 on Windows
([ADR-0016](docs/adr/0016-gpu-layer-with-wgpu.md)).

- On Linux, the engine needs the Vulkan loader (`libvulkan`) and a Vulkan driver: Mesa's RADV
  (AMD), ANV (Intel) or NVK (NVIDIA), or NVIDIA's own driver. The Nix shell provides the loader.
- On Windows, Direct3D 12 is part of the system. Without a GPU, for example in a virtual machine,
  wgpu uses WARP, Microsoft's software driver. On WARP, run the tests one at a time
  (`cargo test --workspace -- --test-threads=1`), as the Windows CI job does: WARP's shader
  compiler crashes the process now and then when several threads compile shaders at once (see
  [Known debt](docs/debt.md)).
- On Windows, wgpu compiles the engine's shaders for Direct3D 12 with DXC when its library,
  `dxcompiler.dll`, lies beside the program, and otherwise with FXC, part of Windows, whose code runs slower: a warning in
  the log says so ([ADR-0066](docs/adr/0066-shipping-dxc-beside-the-programs.md)). From Git Bash,
  `scripts/fetch-dxc.sh target/debug/examples target/debug` downloads DXC and puts it beside the
  samples and the game that cargo builds; `scripts/test-directories.sh --workspace | xargs -d '\n'
  scripts/fetch-dxc.sh` builds the tests and puts it beside each, and beside the programs they use,
  where cargo says it put them, as the Windows CI job does. Run the tests with the same arguments after, or cargo builds them again
  elsewhere.
  `WGPU_DX12_COMPILER=fxc` asks for FXC, and `WGPU_DX12_COMPILER=dxc` for DXC wherever Windows
  finds `dxcompiler.dll`.
- `scripts/check.sh` runs the tests and the samples on lavapipe, Mesa's Vulkan driver that renders
  on the CPU, so that they give the same results on every machine and in CI. To run the GPU tests
  on your own GPU, run `cargo test` without `VK_DRIVER_FILES`; to reproduce the checks, run
  `VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" cargo test` inside `nix develop`. If your environment
  chooses Vulkan drivers, with `VK_LOADER_DRIVERS_SELECT` or `VK_LOADER_DRIVERS_DISABLE`, that
  choice hides lavapipe from the Vulkan loader: unset them, as the script does
  (`env -u VK_LOADER_DRIVERS_SELECT -u VK_LOADER_DRIVERS_DISABLE ...`). Without Nix, install
  Mesa's Vulkan drivers (on Debian and Ubuntu, `mesa-vulkan-drivers`) and point `VK_DRIVER_FILES`
  at their `lvp_icd.x86_64.json` file.
- `WGPU_BACKEND` chooses another graphics API that the build supports (`WGPU_BACKEND=vulkan` on
  Windows), `WGPU_VALIDATION=1` turns on the validation layers of Vulkan or Direct3D 12, when
  they are installed, and `WGPU_DEBUG=1` passes the engine's labels and debug groups to the
  Vulkan driver in release builds, as debug builds always do (Direct3D 12 receives them in every
  build; `WGPU_DISCARD_HAL_LABELS=1` keeps them back).
- `SLIME_GPU_BACKEND=own` draws by [the engine's own Vulkan](docs/rules/engine/gpu-backends.md#vulkan-beside-wgpu) in wgpu's place, on Linux,
  in every test, example and benchmark that draws no interface of uwui's.
- `SLIME_GPU_FAULT_REPORT=1` adds to the reason of a lost device, in the log, what the GPU was doing, by the engine's own Vulkan
  and a driver that has `VK_EXT_device_fault`.
- `SLIME_GPU_VALIDATION=1` turns on the validation layers for the engine's own Vulkan; at their first message, the program stops, and a test fails. The Nix shell gives the layers; elsewhere, install
  Khronos's (on Debian and Ubuntu, `vulkan-validationlayers`).
- `cargo run --release -p slime-benches -- render.instances.10k`, then the same with `SLIME_GPU_BACKEND=own`, tells how long
  the renderer takes through wgpu and through the engine's own Vulkan, on your GPU.
- `SLIME_GPU_MEMORY_BUDGET`, a percentage from 1 to 100, makes creations fail with
  `GfxError::OutOfMemory` once the memory in use would pass that share of what the driver allows,
  to try how a game handles a full GPU memory
  ([ADR-0044](docs/adr/0044-running-out-of-gpu-memory.md)). By wgpu, it changes nothing on drivers whose
  memory budget wgpu does not read, RADV among them; the out-of-memory tests of `slime-gfx` then
  say they are skipped. By the engine's own Vulkan, it is a share of all the memory that the GPU has,
  on every driver.
- Image tests compare a render with a reference image stored in `examples/tests/reference/`,
  within a tolerance that depends on the driver
  ([ADR-0018](docs/adr/0018-reference-image-tests.md), amended by
  [ADR-0028](docs/adr/0028-image-tests-tolerate-a-few-pixels.md),
  [ADR-0030](docs/adr/0030-image-tests-strict-on-the-reference-driver.md) and
  [ADR-0054](docs/adr/0054-image-tests-allow-0-2-percent-on-other-drivers.md)). When one fails, it
  prints the path of the image it rendered; compare the two by eye. If your change alters what a
  test draws on purpose, render the reference again on lavapipe, look at the new image, and commit
  it with the change (this renders the references of every image test; each test names its
  reference in its module comment):

  ```sh
  SLIME_UPDATE_REFERENCE_IMAGES=1 VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
      cargo test -p slime-examples
  ```

  The same writes again the fixtures of styles, `examples/tests/reference/*-styles.txt`, the
  fingerprints of the `widgets` example's styles and of the editor's window
  (`examples/common/style_fixture.rs`): a change of the look or of `uwui::style::Style` changes
  them on purpose; a change of the cascade must not
  ([ADR-0229](docs/adr/0229-styles-typed-as-declarations.md)).

  The engine's drawing of uwui is held to a copy of uwui's own images, of one commit of its, in
  `crates/slime-app/tests/`, whose README says when it changes.

#### Looking at a window without a display

The checks run the windowed samples in a headless Yuna. To see what such a window shows, start
Yuna in a runtime directory of its own, start the sample in it, wait for its window, and copy
Yuna's screen with [grim](https://gitlab.freedesktop.org/emersion/grim), which the shell does not
hold and Nix fetches first:

```sh
cargo run -p slime-cook -- cook examples/assets target/cooked/examples   # what `scene` draws
cargo build --example scene
grim=$(nix build --no-link --print-out-paths --inputs-from . nixpkgs#grim)/bin/grim
runtime=$(mktemp -d)
XDG_RUNTIME_DIR=$runtime yuna --headless --agent-seat >"$runtime/yuna.env" 2>"$runtime/yuna.log" &
until grep -q YUNA_SOCKET "$runtime/yuna.env"; do
    kill -0 $! || { cat "$runtime/yuna.log"; break; }
    sleep 0.1
done
(
    set -a && . "$runtime/yuna.env" && XDG_RUNTIME_DIR=$runtime && VK_DRIVER_FILES=$SLIME_LAVAPIPE_ICD
    target/debug/examples/scene --frames 600 &
    yuna msg wait-window --pid $! --timeout 60 && sleep 5 && "$grim" target/window.png
)
kill %%
```

An agent whose tool has Yuna's MCP server (`yuna mcp`) does the same with its `spawn`, `windows`
and `capture`.

#### Capturing a frame in RenderDoc

Debug builds give GPU capture tools the names of the engine's GPU work: each render pass is named
after its target (the window's pass of frame 42 is `window, frame 42`), `RenderPass::debug_group`
names groups of commands (the samples' triangle is drawn in `triangle`), and every GPU object
carries its label. To look at a frame of the `window` example in
[RenderDoc](https://renderdoc.org), which the development shell does not include, launch the
example under RenderDoc from inside `nix develop`:

```sh
cargo build --example window
RENDERDOC=$(nix build --no-link --print-out-paths --inputs-from . nixpkgs#renderdoc)
VK_ADD_IMPLICIT_LAYER_PATH=$RENDERDOC/share/vulkan/implicit_layer.d \
    $RENDERDOC/bin/renderdoccmd capture -w -c /tmp/window target/debug/examples/window
```

`nix build` fetches RenderDoc from the same nixpkgs as the development shell, and
`VK_ADD_IMPLICIT_LAYER_PATH` lets the Vulkan loader find its layer without registering it on the
system. Then start `$RENDERDOC/bin/qrenderdoc` from a terminal outside `nix develop` (the shell's
library path does not suit RenderDoc's interface), attach it to the running example (File, Attach to
Running Instance), and trigger a capture. Captures on Windows, through Direct3D 12, have not been
tried yet.

### Writing and cooking a scene file

A scene file, `.scene`, is TOML that places entities and other scenes, glTF scenes or scene files,
as prefabs, each placement with values of its own
([ADR-0362](docs/adr/0362-levels-of-several-files.md)); the rustdoc of
`slime_world::SceneLibrary` lays out its keys. `examples/assets/yard.scene` places the sample scene
and four lamps of `lamp.scene`:

```toml
layout = 2

[assets]
lamp = { id = "6647a9c8-d378-4f9a-89d7-3ec9fc2b172a", path = "lamp.scene" }

[entities."lamp 2"]
prefab = "lamp"

[entities."lamp 2".changed.".".Transform]
translation = { x = -3.5, z = 3.5 }

[entities."lamp 2".changed.light.Light.Point]
color = { r = 1.0, g = 0.1, b = 0.05 }
```

The table of assets names each asset that the file uses by a short name: its ID decides, which a
source's metadata file holds; its path, relative to the file's directory and written with `/`, is a
hint, and the cooker warns when it is stale. Values name entities by their paths from the file's
root, and assets by their short names. A new scene file gets its metadata file as any source does,
from `cargo run -p slime-cook -- scan <directory>` or from the first cook; `check` refuses a source
without one. The cooker reads its layout and refuses, naming the file and the line, an asset that
the sources do not make, a prefab that is not a scene, a parent missing, and scene files that place
each other ([ADR-0095](docs/adr/0095-cooked-scene-files.md)); a game checks the values when it
resolves the scene, through its types, and names then the entity, the component and the field at
fault, without the line, since it reads the cooked file; its tests resolve each of its scenes. A
Blender node gives a game's component as a custom property named `slime:<type name>`: a text that
holds the component's value in the same notation, on one line, `{ height = 2.6 }`, or a boolean or a
number for a tuple struct of one field, which the cooker keeps typed. A type past version 1 gives
the version that its value is written in in the node's property `slime:$versions`,
`{ "hunnawood::Collider" = 2 }`, as an entity of a scene file does under `versions`: a type left out is at
version 1, and its value is brought through the type's upgrades.

A level is cut in several files so that several people change it at once. Its own file names the
others, its parts, which hold entities alone:

```toml
layout = 2

[assets]
north = { id = "<the ID in north.scene.meta>", path = "yard/north.scene" }

[parts.north]
scene = "north"
```

An entity's ID is unique in all the files of a level, and says nothing of the file that holds it: one
moved to another part keeps its saves and its links. One that is renamed says what it was,
`former = ["old name"]`. The editor
opens the level's own file, with all its parts; *File > Make a file of the level…* adds one, and
*Move to a file of the level…* moves what is selected there. A file `zone.scene.writing` beside a
level is a save that was cut: open the level in the editor, which ends it, and do not remove it by
hand. If a merge changed one of its files meanwhile, the editor says so, and `--discard` gives up that
save, and the steps not saved with it: an entity that moved between the files may then be in two of
them, or in none, and `zone.scene.writing.discarded` keeps what each file held. A file
`north.scene.withdrawn` is one that an undo, or a save given up, took out of a level. Delete these
two once you are sure. Git ignores all three.

### Changing assets while a game runs

`slime-cook watch` cooks a directory of sources again each time one of its files changes, and a
game started with `--watch` loads its scenes again when their cooked data changes, keeping what did
not change: a texture saved in an image editor, or a scene exported again from Blender, shows in the
running game shortly after ([ADR-0076](docs/adr/0076-hot-reload-of-cooked-data.md)). The
same option reads the renderer's shaders, in `crates/slime-render/src`, when they change: a shader
that compiles draws the next frame, and one that does not leaves the frames as they were, the log
naming its file, line and column ([ADR-0077](docs/adr/0077-hot-reload-of-shaders.md)).
Once a shader is as you want it, `scripts/shaders.sh`, in the Nix shell, writes its compiled files, which
the commit takes with it: a program embeds those ([the rules](docs/rules/engine/shaders.md)).
In two terminals:

```sh
cargo run --release -p slime-cook -- watch games/hunnawood/assets/zone target/cooked/hunnawood
cargo run -p hunnawood -- --watch
```

The `scene` and `world` examples take `--watch` too, with `examples/assets` cooked into
`target/cooked/examples`. A change of the zone's layout starts the game's run again; a change of how
it looks does not ([`games/hunnawood/README.md`](games/hunnawood/README.md#playing)). Each change
leaves the cooked files it replaced in the directory of cooked data, and a watch stopped with Ctrl+C
the temporary files of its cook: delete the directory to clean it.

### Driving a running game

A game built with its default features holds the engine's development channel, when they turn on
`slime-app`'s `development` feature, as *Hunna Wood*'s do
([ADR-0122](docs/adr/0122-the-development-channel.md)): started with a token in its environment, it
listens for the tools that drive it, on Linux at a socket in `$XDG_RUNTIME_DIR/uwui-agents`, on
Windows at a named pipe, the user's alone
([`crates/uwui-agent-channel/README.md`](https://github.com/Slime-Corp/uwui/blob/main/crates/uwui-agent-channel/README.md)); started without one, it does
not. A Linux run without `XDG_RUNTIME_DIR` does not listen: `scripts/check.sh` gives the tests a
runtime folder of its own, and a test run by hand needs one, a short one, `mktemp -d`, as a
socket's path holds at most 107 bytes.
The engine's MCP server, `slime-mcp`, starts a game so, and gives an agent the tools to pause and
step it, read and change its world, play it with keys, save and load its run to files of the agent's
own, capture its image or one of its views, change how a view draws, pick the entity at a pixel,
read its reports and its log, and read and use its interface element by element, its fields,
sliders and handles given values ([ADR-0143](docs/adr/0143-what-agents-see-of-the-interface.md),
[ADR-0146](docs/adr/0146-screen-readers.md)); its
[README](crates/slime-mcp/README.md) says how to give it to an agent. The game opens its window on
the display that the server's environment names: to keep it off your desktop, give the server the
environment of a headless Yuna, `XDG_RUNTIME_DIR` and the `WAYLAND_DISPLAY` that
`yuna --headless --agent-seat` prints, with
`VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD"` so that lavapipe draws it, as `scripts/check.sh` runs the
server's test. The editor's program is driven the same way: the server starts it with `start_game`,
as a game, on a copy of a level and with a journal of the agent's (`--level`, `--journal`), and its
editor's tools edit the level, `run_action` running the operations of its menus by name, but the
person's own. It opens
its window as a game does, in the server's environment; `--headless` runs it without one. Once its
Play runs the game, `drive_played_game` points the server's game tools at that game, the editor's
tools still reaching the editor ([ADR-0165](docs/adr/0165-editing-while-playing.md)).

A program that you start yourself listens for agents once you turn it on: `UWUI_AGENTS=listen` as
it starts, or, in the editor, File > Listen for agents. The server's `list_programs` finds it, and
`attach_program` attaches, once you answer the program's prompt, where you choose whether the agent
may look alone or act; *Always allow this agent* lets it in again later without asking. The mark in
the program's window names it; there you change what it may do, or detach it
([ADR-0321](docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
[ADR-0360](docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).
The program keeps the grants in its folder of your state directory, the server in its own: give a
program run by hand its own `XDG_STATE_HOME`, as for the editor.

A build for shipping leaves the channel and the dev overlay out: name the game alone, without its
default features, in the profile for shipping,
`cargo build --profile shipping -p hunnawood --no-default-features`. A build of the whole
workspace turns the channel on for every program, as cargo unifies the features of a build, through
`slime-editor`; one of its tests or examples (`cargo test --workspace`, `--all-targets`) turns on
the adapter of screen readers too, `slime-app`'s `accessibility` feature, which the examples turn
on and games leave out until Stage 7 ([ADR-0146](docs/adr/0146-screen-readers.md)).

### Screen readers

The examples give screen readers their windows' trees, through AccessKit's adapter: on Linux to the
desktop's AT-SPI service on the session bus, which Orca reads, and on Windows to UI Automation,
which Narrator reads. `scripts/screen-reader-check.sh`, which `scripts/check.sh` runs in a headless
Yuna, reads and uses the `interface` example through AT-SPI, as Orca does, on a session bus of
its own ([ADR-0147](docs/adr/0147-the-screen-readers-check-in-ci.md)); Orca and Narrator themselves
are checked by hand by the owner, on the `interface` example and on the `world` example's dev
overlay ([`docs/PLAN.md`](docs/PLAN.md)). To try one, start Orca (`orca`, or the desktop's setting
of accessibility), then the `interface` example, or the `world` example, whose panels F1, F2 and
F6 reach. A
program makes no tree until a screen reader asks for it; what the adapters cost before is measured
([`docs/measurements.md`](docs/measurements.md#m6d8d-screen-readers-in-uwuis-desktop-host)). With
`SLIME_LOG=info,zbus=warn,uwui_accesskit=debug`, the log says each action that a screen
reader asks.

### Checking Windows on a hosted machine

What no test keeps is checked by hand on GitHub's `windows-2025`, by the milestone that changes it
([ADR-0363](docs/adr/0363-windows-checked-by-hand-on-hosted-machines.md)):

1. On a throwaway branch, `try/<name>`, replace the workflows by one that builds the program, starts
   it from a PowerShell step, and uploads what the step wrote with `actions/upload-artifact`. Its log
   and its captures are public while the branch and the run last.
2. In that step, act as a person would: keys by their scan codes and the pointer through
   `SendInput`, which [a test of uwui's](https://github.com/Slime-Corp/uwui/blob/main/crates/uwui-desktop/tests/windows.rs) shows; elements found by their names
   through UI Automation (`UIAutomationClient`), where the program gives its tree. The display starts
   at 1024 × 768: `ChangeDisplaySettingsW` makes it larger.
3. Read each result in a capture (`Graphics.CopyFromScreen`), a window's title, `SLIME_TRACE`'s frames
   or the log, never in the script's own word. An image of the sample game's zone takes tens of
   seconds there: wait until the program takes no processor before the next step.
4. For a check of many steps, let the job fetch its next script from a second throwaway branch and
   run it, each a few minutes at most: the machine keeps its state, and one build serves them all.
5. Delete the branches. What must hold from then on becomes a test of CI's Windows jobs.

### Fuzzing

The fuzz targets give [the readers of files](docs/rules/engine/fuzzing.md) inputs that a program makes from valid files, guided by the code that each
reaches. They need a nightly Rust, in a shell of its own:

```sh
nix develop .#fuzz -c scripts/fuzz.sh 300 save    # one target, for five minutes
nix develop .#fuzz -c scripts/fuzz.sh             # every target, a minute each
```

A target uses one processor, and up to 1 GiB. It goes on from what its last run found, in `fuzz/target/corpus/`. When a reader breaks, the run stops and names the
input, in `fuzz/artifacts/<target>/`; in CI, the job's artifact holds it, for thirty days. Then:

1. Make it small: `nix develop .#fuzz -c cargo fuzz tmin <target> <input>`.
2. Keep it as `fuzz/seeds/<target>/<what-it-is>`: the crate's `tests/damaged.rs` now fails, on the stable toolchain.
3. Mend the reader, never the check, and look for the same fault in the others.

A new reader takes a function and its valid files in its crate's `tests/common/fuzzed.rs`, a line in its `tests/damaged.rs`, and a target in `fuzz/targets/` and
`fuzz/Cargo.toml`.

### Measuring

The engine's benchmarks are a program of the workspace, `slime-benches`; its
[README](benches/README.md) says what each measures and how its figures are read.
[`scripts/measure.sh`](scripts/measure.sh) runs them after timing the build, and prints a section
of [`docs/measurements.md`](docs/measurements.md), which keeps them from one milestone to the next
([ADR-0104](docs/adr/0104-the-build-ci-and-measurements.md)). A change that claims a gain shows the
figures before it and after it, measured on the same machine, driver and build:

```sh
cargo run --release -p slime-benches -- world        # the benchmarks whose names start with `world`
scripts/measure.sh "<milestone>, <GPU>" >> docs/measurements.md
```

[`scripts/compile-times.sh`](scripts/compile-times.sh) times the steps of compiling that the
quality bar's budgets name ([`docs/quality-bar.md`](docs/quality-bar.md#budgets)), at each milestone: the
workspace from nothing, a function's body changed in a game or an engine crate and built for an
editor and the game that its Play builds, a public function added, a game built for shipping. It
builds a copy of the working tree, prints a table of medians and ranges with the crates that each
step compiled, and is run in the development shell on a machine at rest
([ADR-0221](docs/adr/0221-compiling-within-its-budgets.md)).

To see where a frame's time goes, `SLIME_TRACE=<file>` makes a program that calls
`slime_app::init_diagnostics`, as the examples, the game and the benchmarks do, write a trace of
its spans, which [Perfetto](https://ui.perfetto.dev) opens in the browser, without sending the
file anywhere; the rustdoc of `slime_app::TRACE_ENV_VAR` says what it holds.
[`scripts/frame-pacing.py`](scripts/frame-pacing.py) reads such a trace and prints how the frames
were paced, their rate and the intervals between their starts
([ADR-0187](docs/adr/0187-a-hidden-window-at-rest.md)):

```sh
SLIME_TRACE=trace.json cargo run --release --example window -- --frames 600
scripts/frame-pacing.py trace.json
```

The same trace holds, on a track of its own, the interval from each input that a person gives the
window to the present of the image after it, which `scripts/frame-pacing.py` reads too, in frames
of the editor's budget of [input to present](docs/quality-bar.md#budgets), or of a game's with
`--frame <milliseconds>` ([ADR-0189](docs/adr/0189-first-measures-of-time.md)).
[`scripts/input-to-present.sh`](scripts/input-to-present.sh) measures it for the editor and the
game in a headless Yuna whose output refreshes at 240 Hz, `scripts/compositor-input.py` giving them a
person's input, on a machine at rest. That interval ends at the next image, whether or not a step of the
game read the input by then: it does not say when a press acts. On a desktop, by hand, the editor runs on a copy of a level, with a journal and a
state directory of its own, so that it writes none of the user's keys, layout and recent levels:

```sh
cp examples/assets/yard.scene examples/assets/yard.scene.meta /tmp/
XDG_STATE_HOME=/tmp/editor-state XDG_DATA_HOME=/tmp/editor-data SLIME_TRACE=editor.json \
    cargo run --release --example editor -- \
    --level /tmp/yard.scene --journal /tmp/yard.journal
scripts/frame-pacing.py editor.json
```

[`scripts/start-times.sh`](scripts/start-times.sh) times the warm starts that the
[quality bar](docs/quality-bar.md) budgets: the editor on the yard and the game's editor
on its zone, to their first image presented and to their level drawn whole, and *Hunna Wood* to its
zone drawn. `hyperfine` times each process whole and its launch alone, after three runs that fill
the system's caches; the programs' logs give the times since the engine's start
(`slime_app::since_start`); a start is the log's time to the first image plus the launch. It runs
them in a headless Yuna, with lavapipe, or with `--gpu` on the machine's GPU, which Yuna then draws
on too, on a machine at rest. `--cold` drops the system's caches before each run instead, through
`sudo`: a person runs it, never a check.

[`scripts/resources.sh`](scripts/resources.sh) measures the memory and the power that the quality
bar budgets ([ADR-0193](docs/adr/0193-first-measures-of-resources.md)): the editor on the game's
zone, its resident memory and its video memory at rest, then over the undos, redos and runs of Play
that the budget names; then the game at its schedule. The editor runs in a headless Yuna of its
own, at the high tier's resolution, driven through the MCP server by
`crates/slime-mcp/tests/resources.rs`. With `--gpu`, it draws on the machine's GPU, whose driver
counts its video memory, and reads the GPU's power from the driver's sensor before anything starts,
with the editor at rest, with the game running and after; on a machine at rest, its desktop still.
With `--heaptrack`, the editor runs under `heaptrack`, and the script prints its heap at the end of
each phase: the resident size counts memory that the allocator keeps after the program freed it,
the heap does not. The recording stays in `target/resources/`, which `heaptrack_gui` opens to show
where the memory went. `--undos` and `--plays` measure longer series than the budget's.

[`scripts/canvas-cost.sh`](scripts/canvas-cost.sh) measures what the renderer costs an application
that draws only interfaces, against the canvas alone
([ADR-0180](docs/adr/0180-one-canvas-and-the-frameworks-foundations.md)): the time to build each
and draw a first canvas, the resident memory each adds, the GPU memory that wgpu allocates and the
video memory that the driver gives the process. Each part, and the device alone, runs in a process
of its own, a test of the benchmarks' `tests/canvas_cost.rs` that `cargo test` ignores; with
`--gpu`, on the machine's GPU. Nothing opens a window.

A windowed run measured on the machine's GPU, kept off the desktop in a headless Yuna, needs
`yuna --headless --gpu`: without `--gpu`, Yuna draws on the processor, the GPU's Vulkan driver
(RADV, at least) cannot present to it, and wgpu takes the CPU driver instead without failing. The
log's `GPU adapter` line says which one the run took. The checks leave `--gpu` out, as they draw
with lavapipe. On a machine with two GPUs, `--gpu` alone takes the one that the firmware showed the
boot on, and `--gpu=<render node>` another.

Debug builds hold the tables that place a backtrace's frames in their source only, not the rest of
their debug information. To read variables in a debugger, or step through a dependency, build with
all of it, into `target/debugging`:

```sh
cargo build --profile debugging
```

## Checks

One script runs every automated check, and CI runs it unchanged:

```sh
nix develop -c scripts/check.sh --fast   # while working, before each commit
nix develop -c scripts/check.sh          # everything, before a merge
```

**`--fast`** checks the format, runs clippy for Linux, the unit tests of the packages that the change not committed yet touches, the checks of who may depend on whom, and those of the documents:
within two minutes once the workspace is built. It ends by naming what it left out: a change is ready to merge only once the whole script passed.

Without an argument, [`scripts/check.sh`](scripts/check.sh) runs eight parts, one after the other. Each can run alone, `scripts/check.sh lint`, and CI gives each a job of its own. The
script's comments say what each step checks, and why.

| Part | What it runs |
|---|---|
| `lint` | what reads the code without running it: formatting; clippy for Linux and for Windows; rustdoc; `cargo deny`; who may depend on whom; the commit of uwui; the documents. It needs the network |
| `headless` | the build, the tests, and every run that needs neither a compositor nor the sample game's zone: the sample cooked twice to the same bytes, the game built for shipping |
| `windowed` | the examples, agents' sessions, the windowed lifecycle test and that of the development channel in a window, in headless Yuna compositors |
| `windowed-vulkan` | the same runs, drawn by [the engine's own Vulkan](docs/rules/engine/gpu-windows.md) |
| `game` | all that reads the sample game's zone, fetched and cooked first: its tests, its editor, the benchmarks' counters, its runs in Yuna |
| `game-vulkan` | the games drawn by the engine's own Vulkan in Yuna, their images beside wgpu's |
| `vulkan` | the tests that draw without a compositor, by [the engine's own Vulkan](docs/rules/engine/gpu-backends.md#vulkan-beside-wgpu); `headless` runs them by wgpu; a thousand losses of the device |
| `miri` | the `unsafe` code of `slime-tasks` and `slime-math` under Miri, Rust's interpreter that finds undefined behaviour. The part enters a shell of its own, `nix develop .#miri`, which holds the nightly Rust that Miri needs |

`scripts/check.sh docs` runs the documents' checks alone: [what they check](docs/rules/engine/documentation.md#what-is-checked). [Commands](#commands) lists the commands to run one by one.

### What CI runs

- **[`ci.yml`](.github/workflows/ci.yml)** runs on every push to `main`, on every pull request, and every Monday at 06:17 UTC on `main`, for a project at rest to learn of new advisories and of
  changes to CI's machines. Its comments say what each job runs: the eight parts on Linux; on Windows, the tests in three jobs, and `windows-release`, whose artifact `slime-examples-windows`
  is to run by hand.
- **[`docs.yml`](.github/workflows/docs.yml)** runs `scripts/check.sh docs` alone, in a minute or so, for a change of Markdown files outside `crates/`. The crates' READMEs are their rustdoc, whose
  code runs as tests: a change of them runs CI whole.
- **[`compositors.yml`](.github/workflows/compositors.yml)** runs the windowed checks on a series of compositors, every Wednesday, and on a push to `main` or a pull request
  that touches what they check: [compositors](docs/rules/engine/compositors.md).
- **[`uwui-main.yml`](.github/workflows/uwui-main.yml)** builds the engine with uwui's `main` every Thursday at 06:23 UTC, and tells in its summary how many commits of uwui's the engine is behind.
  It blocks nothing, and is to fail once uwui's API moves on: [how the engine follows uwui](docs/rules/engine/following.md).
- **[`fuzz.yml`](.github/workflows/fuzz.yml)** runs [the fuzz targets](#fuzzing), five or eight minutes each, every Tuesday and Friday at 03:41 UTC, and by hand. It blocks nothing.
- **`all checks`**, the last job of a pull request, is the one that GitHub requires before a merge. One that failed by chance is run again: `gh run rerun <id> --failed`.
- **A merge refused "without `workflow` scope"**: the pull request and `main` both changed a file of `.github/workflows/`. Merge `main` into the branch, push it, and wait for its checks.
- **A failed image test** publishes what it drew, as an artifact named `image-test-failures-…`.
- **GitHub turns the weekly run off** after 60 days without activity; a click in the repository's Actions tab turns it on again.

[Checks and CI](docs/rules/engine/ci.md) holds the rules that the script and the workflows follow. The lints are set once for the workspace in [`Cargo.toml`](Cargo.toml), with clippy's settings in
[`clippy.toml`](clippy.toml): [their rules](docs/rules/engine/lints.md).

## Releasing

A release is an annotated git tag on a commit whose CI run is green on Linux and Windows
([ADR-0004](docs/adr/0004-workspace-layout-and-crate-naming.md)). Tags and GitHub releases wait for the
owner's go.

1. In one commit: set the version in the root `Cargo.toml` and the tag that the README's "Using
   SlimeEngine in a game" names, with its list of crates; run `scripts/changelog.py --merge`, which
   moves `changelog.d/`'s fragments into `CHANGELOG.md`, then rename its `[Unreleased]` section to
   `[<version>] - <date>`; take the finished stage out of [`docs/PLAN.md`](docs/PLAN.md) and [`docs/ROADMAP.md`](docs/ROADMAP.md).
2. Push that commit and wait for its CI run to pass.
3. Tag that commit, not a later one, then push the tag:
   `git tag -a v<version> -m "SlimeEngine <version>" <commit>`.
4. Create the GitHub release of the tag, its `CHANGELOG.md` section as its notes, with the
   `slime-examples-windows` artifact of that commit's CI run attached as
   `slime-examples-windows-<version>.zip`: CI keeps its artifacts 14 days, a release keeps them.
   Beside the programs, CI puts DXC's library and its licence, and the licenses of the fonts and
   icons that they embed: parts of Noto in `interface.exe`; Geist, Geist Mono and Lucide in
   `widgets.exe` and in the dev overlay of `scene.exe`, `world.exe` and `hunnawood.exe`. Add `LICENSE.md` and a `NOTICE.txt`.

## Making a change

1. Keep each commit to one logical change, small enough to review. Write the subject in the
   imperative, in English; explain in the body why the change is needed when it is not obvious.
2. Update every document the change affects, in the same commit: [each fact has one home](docs/rules/engine/documentation.md#one-home-for-each-fact), which the others link to.
3. Do not commit code that fails `scripts/check.sh --fast`, nor merge code that fails `scripts/check.sh`.
4. A change that users see adds a fragment to [`changelog.d/`](changelog.d/README.md), never an edit
   of `CHANGELOG.md`, so that two changes made at once do not meet there.
5. A source asset, a file that an importer of the cooker reads
   ([`slime-cook`](crates/slime-cook/README.md) lists the engine's), is committed with its metadata
   file, `<file>.meta`, which holds its asset ID
   ([ADR-0069](docs/adr/0069-the-asset-pipeline.md)): `cargo run -p slime-cook -- scan <directory>`
   writes one for each new file. Move or rename the two together, so that the asset keeps its ID;
   a copied file needs its own, so do not copy the metadata file with it.
   The source assets that the sample game downloads are not committed: they are listed, with
   their authors and licences, in `games/hunnawood/assets/sources.tsv`, mirrored, and fetched by
   `scripts/fetch-assets.sh` ([ADR-0070](docs/adr/0070-the-sample-games-source-assets.md);
   [`games/hunnawood/README.md`](games/hunnawood/README.md#its-assets) says how to add one, and
   how to build the zone again with Blender).
6. Code that reads a file from outside the program, cooked data, the manifest, a save, a scene
   file, a source asset or its metadata file, follows
   [ADR-0096](docs/adr/0096-the-files-the-engine-reads.md): a damaged or edited file gives an
   error, never a panic, a hang or memory exhausted, and the reader's tests damage its input,
   through a helper, `crates/slime-assets/tests/common/damage.rs`
   ([ADR-0102](docs/adr/0102-a-damaged-file-gives-an-error.md)).
7. Code reads plainly to someone who has never seen it: names that say what things are, the obvious solution over the clever one, comments that say why. Search the workspace for a helper
   before writing one.
8. A fix comes with a test that fails without it. No check is weakened to pass, a skipped test, a wider tolerance, a silenced lint, without the owner's go.
9. Every `unsafe` block has a `// SAFETY:` comment that says why it is sound; the first of a crate waits for the owner.
10. A commit holds no secret, no personal data and no path of one's own machine.
11. A change of the messages of one of the engine's families for agents writes their
   description again, `families/<family>.txt` beside the crate's code, in the same change, with
   the command that [Commands](#commands) gives. Where their test fails on what the version held,
   as `uwui_agent::description` says, raise the family's version: the same command then writes its
   new kept copy, `<family>.<version>.txt`. A kept copy is never edited, which `scripts/check.sh`
   checks
   ([ADR-0308](docs/adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)).

## Architecture decisions

The owner decides what is costly to undo: the architecture, a format, a look, a platform, a dependency, the roadmap. Propose two or three options with their trade-offs and a recommendation, one
decision at a time. Once taken, the decision goes on its topic's [page of rules](docs/rules/README.md#changing-a-rule), in the change that applies it. The [ADRs](docs/adr/README.md), numbered
records of decisions, are the project's history until 2026-12-28: no new one is written.

## Dependencies

Ask before adding a dependency, and explain why it is needed, which alternative was considered
and its license. [ADR-0006](docs/adr/0006-dependency-policy.md) gives the admission criteria and
the allowed licenses; `cargo deny` enforces the license and advisory rules. Record every
dependency in [`docs/dependencies.md`](docs/dependencies.md) in the same change that adds it, and
declare its version once, in `[workspace.dependencies]` of the root `Cargo.toml`.

Cargo does not choose a version of a crate published more recently than the age that
[`.cargo/config.toml`](.cargo/config.toml) sets
([ADR-0304](docs/adr/0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md)):
a broken or malicious release is often found and yanked within that time. The versions in
`Cargo.lock` stay. For an urgent fix, a security advisory for one, take the newer version for that
crate alone, and say why in the commit:

```sh
CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update -p <crate> --precise <version>
```

`cargo deny` and review then check it as any other change of `Cargo.lock`.

Cargo warns about a `[dependencies]` entry that neither the library nor a program of its package
uses, even if an example, a test or a benchmark does: such an entry belongs in
`[dev-dependencies]`, which Cargo does not check. `scripts/check.sh lint` makes this warning, and
Cargo's other lints, errors. Cargo can be wrong about a dependency kept only to pin the version of
another crate's dependency, or to turn on one of its features: for the first, Cargo's book moves
it to `[target.'cfg(false)'.dependencies]`; for the second, ask in review before silencing the
check.

## Review

A change is reviewed against [what done means](AGENTS.md#done), the rules in `AGENTS.md` and the pages of rules that concern its files.

## License of contributions

SlimeEngine is to be licensed under a licence of its own, with a royalty above a threshold;
[`LICENSE.md`](LICENSE.md) is its interim notice
([ADR-0214](docs/adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)). Contributions of
code are not accepted before 0.14; from then, under a contributor licence agreement, by which the
contributor keeps the copyright and grants the owner the right to use, sell and license it again.
`crates/slime-color`, which [`LICENSE.md`](LICENSE.md) puts under MIT OR Apache-2.0, takes
contributions under both, without further terms. The examples are under MIT-0, code made to be
copied into games ([ADR-0219](docs/adr/0219-test-games-in-place-of-hunna-wood.md)).
