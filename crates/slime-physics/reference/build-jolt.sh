#!/usr/bin/env bash
# Builds Jolt, its source taken through Nix, for the program beside this script:
#   double  positions in double precision and the same bits on every machine, as slime-physics
#   single  positions in single precision, the same bits on every machine
#   usual   positions in single precision, as Jolt is built unless told otherwise, but for what is said below: the bits follow the machine
# Usage, with CMake and a C++ compiler: build-jolt.sh [double|single|usual ...]
set -euo pipefail
cd "$(dirname "$0")"
rev=$(python3 -c 'import json; print(json.load(open("../../../flake.lock"))["nodes"]["nixpkgs"]["locked"]["rev"])')
source=$(nix-build ./jolt.nix -I "nixpkgs=https://github.com/NixOS/nixpkgs/archive/$rev.tar.gz" --no-out-link)
# Nix's compiler adds flags that harden a program and slow it; Rust's code has none of them.
export NIX_HARDENING_ENABLE=""
for variant in "${@:-double}"; do
    double=ON same_bits=ON
    case "$variant" in
        double) ;;
        single) double=OFF ;;
        usual) double=OFF same_bits=OFF ;;
        *) echo "no build is named $variant" >&2; exit 2 ;;
    esac
    # Without optimisation across files: rustc's linker does not read what a C++ compiler writes for it. Jolt's own flags for speed
    # otherwise, AVX2 included. To give the same bits everywhere, Jolt does without FMA, which slime-physics has: `usual` has it too.
    cmake -S shim -B "target/jolt/$variant" -DJOLT_SOURCE="$source" -DCMAKE_BUILD_TYPE=Distribution \
        -DDOUBLE_PRECISION=$double -DCROSS_PLATFORM_DETERMINISTIC=$same_bits \
        -DINTERPROCEDURAL_OPTIMIZATION=OFF -DGENERATE_DEBUG_SYMBOLS=OFF -DENABLE_ALL_WARNINGS=OFF \
        -DTARGET_UNIT_TESTS=OFF -DTARGET_HELLO_WORLD=OFF -DTARGET_PERFORMANCE_TEST=OFF \
        -DTARGET_SAMPLES=OFF -DTARGET_VIEWER=OFF -DJPH_USE_VK=OFF -DJPH_USE_DX12=OFF \
        -DJPH_USE_MTL=OFF -DJPH_USE_CPU_COMPUTE=OFF -DENABLE_OBJECT_STREAM=OFF > /dev/null
    cmake --build "target/jolt/$variant" -j "${JOBS:-4}" --target jolt_shim | tail -1
done
