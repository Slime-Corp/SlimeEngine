#!/usr/bin/env bash
# Builds and tests uwui without a file of the engine's: its crates alone, `crates/uwui*`, copied into
# an empty folder as a workspace of their own, as they leave for their own repository
# (docs/plan/m6d.11b.md). A crate that names one of the engine's, or a test that reads a file of the
# engine's, fails here and nowhere else. `scripts/check.sh uwui` runs it.
#
# The code for Windows, macOS and the web is compiled, with its tests, and not run; so are the tests
# that need a compositor: a file of the engine's that one of them would open as it runs is not seen.
#
#     scripts/uwui-alone.sh
#
# The copy holds the files that git tracks, as they are now, and new files once added to git's index.
# Its manifest is the workspace's, without what the engine alone needs. It is built in
# `target/uwui-alone`, so that the dependencies are built once.
set -euo pipefail
cd "$(dirname "$0")/.."

copy=$(mktemp -d "${TMPDIR:-/tmp}/uwui-alone.XXXXXX")
# The tests' sockets, apart from those of the person's session, which a machine of CI's lacks.
runtime=$(mktemp -d)
trap 'rm -rf "$copy" "$runtime"' EXIT
# A choice of drivers that the environment makes would hide lavapipe from the Vulkan loader.
unset VK_LOADER_DRIVERS_SELECT VK_LOADER_DRIVERS_DISABLE
export CARGO_TARGET_DIR="$PWD/target/uwui-alone"

# A file deleted in the working tree alone is still listed: it is left out.
git ls-files -z -- 'crates/uwui*' Cargo.lock rust-toolchain.toml .cargo/config.toml |
    while IFS= read -r -d '' file; do
        [ ! -e "$file" ] || printf '%s\0' "$file"
    done | xargs -0 cp --parents -t "$copy"

# The crates of the engine's and its games leave the manifest, and with them its members.
python3 -I - Cargo.toml "$copy/Cargo.toml" <<'EOF'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
text, members = re.subn(r"(?m)^members = .*$", 'members = ["crates/*"]', text)
text, engine = re.subn(r"(?m)^(slime-|hunnawood).* = \{ path = .*\n", "", text)
if members != 1 or engine == 0:
    sys.exit("the workspace's manifest is not written as this script reads it")
open(sys.argv[2], "w", encoding="utf-8").write(text)
EOF

cd "$copy"
# Takes out of the lock file what the engine alone needs, and changes no version.
cargo metadata --format-version 1 >lock.json
rm lock.json
echo "$(find crates -mindepth 1 -maxdepth 1 | wc -l) crates of uwui's, alone in $copy"

XDG_RUNTIME_DIR="$runtime" VK_DRIVER_FILES="${SLIME_LAVAPIPE_ICD:?run it in the development shell}" \
    cargo test --workspace --features uwui-desktop/agents --locked
# The tests that need a compositor or an X server of their own, which `cargo test` leaves out: built,
# with the files that they read as they are compiled.
cargo test --no-run --locked -p uwui-desktop -p uwui-windowing --features uwui-desktop/agents \
    --test rest --test x11 --test x11_clipboard

# The other systems' code. `test = false` leaves the tests named out of `--all-targets`.
windows=x86_64-pc-windows-msvc mac=aarch64-apple-darwin web=wasm32-unknown-unknown
cargo check --locked --workspace --all-targets --features uwui-desktop/agents,uwui-render/d3d12 --target $windows
cargo check --locked -p uwui-desktop -p uwui-windowing --features uwui-desktop/agents \
    --test rest --test windows --test tsf --target $windows
cargo check --locked --workspace --all-targets --features uwui-desktop/agents,uwui-render/metal --target $mac
cargo check --locked -p uwui-desktop --features agents --test macos --target $mac
cargo check --locked -p uwui-render --features webgpu --all-targets --target $web
