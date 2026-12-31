#!/usr/bin/env bash
# Runs toml-test, the suite of TOML's own project, version 1.1 of the format, on the engine's reader: $1 is the
# program of this folder, built. `toml-test` is on the path (crates/slime-serialize/README.md).
set -euo pipefail
program=${1:?give the program slime-serialize-reference, built}

# The valid documents that hold a date or a time, which the engine's values do not: each must be refused.
refused=(
  valid/array/array
  valid/comment/everywhere
  valid/datetime/datetime
  valid/datetime/edge
  valid/datetime/leap-year
  valid/datetime/local
  valid/datetime/local-date
  valid/datetime/local-time
  valid/datetime/milliseconds
  valid/datetime/no-seconds
  valid/datetime/timezone
  valid/example
  valid/spec-1.1.0/common-27
  valid/spec-1.1.0/common-28
  valid/spec-1.1.0/common-29
  valid/spec-1.1.0/common-30
  valid/spec-1.1.0/common-31
  valid/spec-1.1.0/common-32
  valid/spec-1.1.0/common-33
  valid/spec-1.1.0/common-34
  valid/spec-1.1.0/common-44
  valid/spec-example-1
  valid/spec-example-1-compact
)
skip=("${refused[@]/#/-skip=}")
toml-test test -toml=1.1 -color=never -decoder="$program decode" "${skip[@]}"

# toml-test's own `-skip-must-err` takes a date read to a wrong value for a refusal: each must be refused for its date.
documents=$(mktemp -d)
trap 'rm -rf "$documents"' EXIT
toml-test copy -toml=1.1 "$documents"
for name in "${refused[@]}"; do
  if said=$("$program" decode <"$documents/$name.toml" 2>&1) || [[ $said != *": Date" ]]; then
    echo "$name is not refused for its date: $said" >&2
    exit 1
  fi
done
echo "${#refused[@]} valid documents refused for their date or time"
