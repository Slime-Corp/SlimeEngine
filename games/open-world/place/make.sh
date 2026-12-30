#!/usr/bin/env bash
# Makes the open world's place again: the pictures of its matters, its pieces, its scene files.
#   games/open-world/place/make.sh matters [<matter>...]                    draws them, in assets/matter
#   games/open-world/place/make.sh pieces [<piece>, or <start>*]...         builds them, in assets/pieces
#   games/open-world/place/make.sh scenes                                   writes the scene files
#   games/open-world/place/make.sh whole <file.blend>                       puts the whole place in one Blender file
# The scenes are written from what every piece noted as it was built: build them all once, first. A piece built
# again is not the same bytes, so build only those that change. It needs Nix, which provides Blender 5.3, and
# for the pieces a copy of the folder `ofl` of https://github.com/google/fonts, which FONTS names.
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
place=$(cd "$(dirname "$0")" && pwd)
plans=$place/../../../target/open-world-plans
what=${1:-}
shift || true
case $what in
  matters)
    nix shell --impure --expr \
      'with import <nixpkgs> {}; python3.withPackages (python: [ python.numpy python.pillow python.scipy ])' \
      --command python3 "$place/matter.py" "$@"
    ;;
  pieces)
    : "${FONTS:?names the folder ofl of a copy of google/fonts}"
    export FONTS PARTS=${PARTS:-6}
    running=()
    for ((part = 0; part < PARTS; part++)); do
      PART=$part nix shell nixpkgs#blender --command blender --background --factory-startup \
        --python-exit-code 1 --python "$place/build.py" -- "$plans" "$@" |
        { grep '^PIECE' || true; } &
      running+=($!)
    done
    for one in "${running[@]}"; do wait "$one"; done
    ;;
  whole)
    nix shell nixpkgs#blender --command blender --background --factory-startup --python-exit-code 1 \
      --python "$place/whole.py" -- "${1:?names the file to write}" | grep '^WHOLE'
    ;;
  scenes) python3 "$place/write_scenes.py" "$plans" ;;
  *)
    sed -n '2,9s/^# \{0,1\}//p' "$0" >&2
    exit 1
    ;;
esac
