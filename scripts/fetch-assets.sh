#!/usr/bin/env bash
# Fetches the source assets of a game of the workspace that its assets/sources.tsv lists
# (docs/rules/engine/cooking.md) into its assets/: each file from its mirror, or from where it was
# published if the mirror fails, checked against its SHA-256. A file already there with the right
# SHA-256 is not downloaded again. The game is Hunna Wood, games/hunnawood, unless `--game` names
# another folder of games/. With PREFIX arguments, only the files whose path starts with one of them
# are fetched, for example:
#   scripts/fetch-assets.sh                     # everything, the sources of the zone's Blender script too
#   scripts/fetch-assets.sh zone/               # what the cooker cooks
#   scripts/fetch-assets.sh --game open-world   # the pieces and the matters of the open world's place
# Before fetching anything, it checks the whole list, and refuses an asset under another licence
# than CC0-1.0. It needs curl and sha256sum, which Git for Windows provides too.
set -euo pipefail
cd "$(dirname "$0")/.."

game=hunnawood
if [[ ${1:-} == --game ]]; then
  game=${2:?--game needs the name of a folder of games/}
  shift 2
fi
assets=games/$game/assets
list=$assets/sources.tsv
[[ -f $list ]] || {
  echo "$list does not exist: no source asset of $game is listed" >&2
  exit 1
}

fail() {
  echo "$list:$1: $2" >&2
  exit 1
}

# The list first, whole: a wrong line stops the script before any download.
declare -A seen=()
line=0
asset=
while IFS= read -r text || [[ -n $text ]]; do
  line=$((line + 1))
  [[ -z $text || $text == \#* ]] && continue
  IFS=$'\t' read -r -a fields <<<"$text"
  case ${fields[0]} in
    asset)
      ((${#fields[@]} == 7)) || fail $line "an asset line has 7 fields"
      [[ ${fields[5]} == CC0-1.0 ]] ||
        fail $line "asset ${fields[1]} is under ${fields[5]}: only CC0-1.0 is accepted (ADR-0070)"
      asset=${fields[1]}
      ;;
    file)
      ((${#fields[@]} == 6)) || fail $line "a file line has 6 fields"
      [[ -n $asset ]] || fail $line "a file line comes after the line of its asset"
      path=${fields[1]}
      [[ $path != /* && /$path/ != */../* && /$path/ != */./* ]] ||
        fail $line "$path is not a path inside $assets"
      [[ -z ${seen[$path]:-} ]] || fail $line "$path is listed twice"
      seen[$path]=1
      [[ ${fields[2]} =~ ^[0-9]+$ ]] || fail $line "the size of $path is not a number"
      [[ ${fields[3]} =~ ^[0-9a-f]{64}$ ]] || fail $line "the SHA-256 of $path is not 64 hex digits"
      [[ ${fields[4]} == https://* && ${fields[5]} == https://* ]] ||
        fail $line "the addresses of $path are not https"
      ;;
    *) fail $line "a line starts with asset or file" ;;
  esac
done <"$list"

# Whether the file `$1` exists and has the SHA-256 `$2`.
matches() {
  [[ -f $1 ]] && echo "$2  $1" | sha256sum --check --quiet --status
}

# Downloads the file `$1`, whose SHA-256 is `$2`, from the first of the addresses that follow that gives it.
fetch() {
  local path=$1 sha256=$2 target=$assets/$1 address
  shift 2
  mkdir -p "$(dirname "$target")"
  for address in "$@"; do
    if curl --fail --silent --show-error --location --retry 3 --output "$target.part" "$address" &&
      matches "$target.part" "$sha256"; then
      mv "$target.part" "$target"
      return
    fi
    echo "$path: $address did not give the file listed" >&2
  done
  rm -f "$target.part"
  echo "$path: no address gave the file listed" >&2
  return 1
}

# Several downloads at once: of many small files, most of the time goes in waiting for an answer.
# The list is read from a string: `wait -n` would also give back a process that wrote it, in the place of
# a download, whose failure would then pass.
at_once=8
running=0
fetched=0
kept=0
failed=
while [[ -z $failed ]] && IFS=$'\t' read -r kind path _ sha256 published mirror; do
  [[ $kind == file ]] || continue
  if (($# > 0)); then
    wanted=
    for prefix in "$@"; do
      [[ $path == "$prefix"* ]] && wanted=1
    done
    [[ -n $wanted ]] || continue
  fi
  if matches "$assets/$path" "$sha256"; then
    kept=$((kept + 1))
    continue
  fi
  if ((running == at_once)); then
    wait -n || failed=1
    running=$((running - 1))
  fi
  fetch "$path" "$sha256" "$mirror" "$published" &
  running=$((running + 1))
  fetched=$((fetched + 1))
done <<<"$(grep -v '^#' "$list")"
for ((; running > 0; running--)); do
  wait -n || failed=1
done
[[ -z $failed ]] || exit 1
echo "$assets: $fetched fetched, $kept already there"
