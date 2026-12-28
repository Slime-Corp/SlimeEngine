# 0385. Debug builds with line tables only, a profile for the debugger

- Status: Accepted; supersedes in part [0104](0104-the-build-ci-and-measurements.md) (the debug
  information of debug builds)
- Date: 2026-12-26

## Context

[ADR-0104](0104-the-build-ci-and-measurements.md) gave the dependencies of a debug build their line
tables only, and kept the whole debug information of the workspace's crates, to step through them
in a debugger. The workspace has grown since: its crates' debug information is now some two
fifths of `target`, and compiling and linking it takes a large part of each build, while a debugger is
opened rarely.

`cargo test --workspace --no-run` from an empty target directory, on the machine of
[`measurements.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#debug-builds-with-line-tables-only-ryzen-7-7800x3d), took 20 %
less time on one disk and 26 % less on another with line tables only, and its target directory fell
from 26.8 to 15.4 GB.

## Decision

The owner's decision of 2026-12-26.

**Debug builds hold line tables only, the workspace's crates included**: `[profile.dev]` has
`debug = "line-tables-only"`. A backtrace still gives each frame's function, file and line.

**`build-override` matches `dev`**, with the same value: the procedural macro built for the crates
that use it is then the one built as a member, and `cargo test` after `cargo build` compiles no
library again.

**A profile for the debugger, `debugging`**: `dev`'s, with all the debug information, the
dependencies' included. `cargo build --profile debugging` builds into `target/debugging`, so that a
session in a debugger does not make the debug build again.

## Alternatives considered

- **No debug information at all**: 31 % faster again than line tables on the first disk, measured once, but a panic's
  backtrace no longer says where it comes from.
- **The setting in each developer's own cargo configuration**: it would override every project's
  choice without a word, and reach neither CI nor the contributors.
- **Debug information in files beside the programs** (`split-debuginfo`): not measured yet; it can be
  added to either profile.

## Consequences

- A debugger on a debug build shows functions and lines, but no variable: that takes the
  `debugging` profile, built from nothing the first time.
- The first build after this change compiles every crate again, and the older artifacts stay in
  `target` until `cargo clean`.
- A game outside the workspace writes the setting in its own manifest, as the
  [`README`](../../README.md#using-slimeengine-in-a-game) shows.
