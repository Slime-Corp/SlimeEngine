#!/usr/bin/env bash
# Compiles every shader of the engine and of its examples into the packages that the repository keeps, in
# the directory `compiled` beside each (docs/rules/engine/shaders.md): run it, inside `nix develop`, after a
# change of a `.wgsl` file, of the compiler (crates/slime-shader-compiler), of naga or of DXC. With
# `--check`, as scripts/check.sh runs it, it writes nothing, and fails if a package is not what its source makes.
set -euo pipefail
cd "$(dirname "$0")/.."

# read_texture.wgsl is no shader: a part that slime-app puts in uwui's.
mapfile -t shaders < <(git ls-files --cached --others --exclude-standard '*.wgsl' | grep -v '/read_texture\.wgsl$')
cargo run --locked -q -p slime-shader-compiler -- "$@" "${shaders[@]}"

# A package whose source is gone.
while IFS= read -r package; do
    directory=$(dirname "$(dirname "$package")") name=$(basename "$package")
    if [ ! -f "$directory/${name%.*}.wgsl" ]; then
        echo "$package has no source: delete it"
        exit 1
    fi
done < <(git ls-files --cached --others --exclude-standard '*/compiled/*.vulkan' '*/compiled/*.direct3d12')
