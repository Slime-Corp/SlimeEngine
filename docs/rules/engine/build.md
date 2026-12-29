# Building within budgets

Concerns: `Cargo.toml`, `flake.nix`, `scripts/compile-times.sh`

What keeps the engine and its games quick to compile, and which build serves what. It concerns the profiles of the root `Cargo.toml`, the
Nix development shell in `flake.nix`, and whoever makes a game outside this repository.

## The budgets

- **Compiling has budgets,** as a frame has: for a change of a game's code to run, for the editor built again after a change of an
  engine crate, for the whole engine from nothing, for a game built for shipping. [The quality bar](../../quality-bar.md#budgets) holds
  their figures; one missed is debt. ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **They are measured at each milestone** by `scripts/compile-times.sh`, whose tables go into [`measurements.md`](../../measurements.md).
  ([ADR-0221](../../adr/0221-compiling-within-its-budgets.md))

## Debug builds

- **They hold line tables only,** the workspace's crates included (`debug = "line-tables-only"`): a backtrace gives each frame's function,
  file and line, but a debugger shows no variable.
  ([ADR-0385](../../adr/0385-debug-builds-with-line-tables-only-a-profile-for-the-debugger.md))
- **For a debugger, build with `cargo build --profile debugging`:** all the debug information, the dependencies' included, in
  `target/debugging`, so that the debug build is not made again.
  ([ADR-0385](../../adr/0385-debug-builds-with-line-tables-only-a-profile-for-the-debugger.md))
- **`[profile.dev.build-override]` has the same `debug` as `[profile.dev]`.** Otherwise `cargo test` after `cargo build` compiles the
  workspace's procedural macros a second time, and every crate that depends on them.
  ([ADR-0385](../../adr/0385-debug-builds-with-line-tables-only-a-profile-for-the-debugger.md))
- **Dependencies are optimised, at the first level:** measured, the higher levels gave no more, and took longer to build. The engine's own
  crates are not, so that a debugger can step through them.
  ([ADR-0221](../../adr/0221-compiling-within-its-budgets.md))

## Linking and features

- **mold, a faster linker, links what is built for Linux in the Nix shell,** CI's Linux jobs included. The shell sets it, not
  `.cargo/config.toml`, so that whoever builds without Nix keeps rustc's own linker and needs nothing more. A `RUSTFLAGS` of one's own
  replaces the shell's flags, and the processor's below. Windows keeps Microsoft's linker.
  ([ADR-0221](../../adr/0221-compiling-within-its-budgets.md))
- **Everything is compiled for [the oldest processor supported](tiers.md#the-processor),** by `.cargo/config.toml`, for the engine's workspace and
  whatever is built in it. A flag for one system alone goes in `CARGO_TARGET_<triple>_RUSTFLAGS`, which cargo joins to it.
- **An editor and the game that its *Play* button builds share one set of features,** so that a change of an engine crate is compiled
  once. A game and its editor, each a package of its own, do so already. The examples' editor builds its game, `world`, with `--workspace`,
  as `cargo run --example editor` builds the editor. ([ADR-0221](../../adr/0221-compiling-within-its-budgets.md))

## A game shipped

- **It is built with `cargo build --profile shipping -p <game> --no-default-features`:** release's profile, each program optimised whole,
  across its crates (`lto = "fat"`, `codegen-units = 1`), its panics naming no folder of the machine that built it (`trim-paths = "object"`). The programs that CI publishes stay release builds.
  ([ADR-0221](../../adr/0221-compiling-within-its-budgets.md))
- **A game outside the workspace writes these profiles in its own manifest,** `dev`'s settings and `shipping`, as the
  [`README`](../../../README.md#using-slimeengine-in-a-game) shows. The engine's crates are dependencies there, optimised with the
  others. ([ADR-0221](../../adr/0221-compiling-within-its-budgets.md),
  [ADR-0385](../../adr/0385-debug-builds-with-line-tables-only-a-profile-for-the-debugger.md))

## Not built yet

- **One set of features for the whole workspace,** by a line of cargo's configuration, once cargo's `resolver.feature-unification` is
  stable. Until then, `cargo build --workspace`, a game with its editor, and the examples with the tests each keep a set: the first build
  of one after another compiles the engine again ([known debt](../../debt.md)).
  ([ADR-0221](../../adr/0221-compiling-within-its-budgets.md))

## See also

- [Checks and CI](ci.md)
- [How times and resources are measured](measures.md)
- [The toolchain and the dependencies](dependencies.md)
