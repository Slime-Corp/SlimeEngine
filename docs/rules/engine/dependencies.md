# The toolchain, dependencies and their licences

Concerns: `rust-toolchain.toml`, `Cargo.toml`, `.cargo/config.toml`, `deny.toml`, `docs/dependencies.md`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

Which Rust builds the project, what a crate, a font or a learned model must meet to enter it, and what the checks refuse. It
concerns `rust-toolchain.toml`, the root `Cargo.toml`, `.cargo/config.toml`, `deny.toml` and
[`docs/dependencies.md`](../../dependencies.md), the register of every dependency.

## The toolchain

- **[`rust-toolchain.toml`](../../../rust-toolchain.toml) alone says which Rust is used:** one exact stable version, with its
  components. The Nix shell and rustup both read it, so that everyone and CI see the same warnings. CI tests no older
  compiler. ([ADR-0003](../../adr/0003-toolchain-edition-and-msrv.md))
- **Two exceptions, Miri and the fuzz targets,** which Rust's nightly versions alone run: `flake.nix` pins one by its date, for a shell of
  each, for [`scripts/check.sh miri`](lints.md#unsafe) and [`scripts/fuzz.sh`](fuzzing.md) alone. Nothing that ships, and no
  other check, is built with it.
- **`rust-version`, the oldest Rust supported, equals that version,** and every crate uses edition 2024. The policy is to be looked
  at again when the engine is published or its API promised stable.
  ([ADR-0003](../../adr/0003-toolchain-edition-and-msrv.md))
- **The toolchain changes on purpose, in a commit of its own,** which raises `rust-toolchain.toml` and `rust-version` together and
  fixes the new warnings. ([ADR-0003](../../adr/0003-toolchain-edition-and-msrv.md))
- **A test or a script asks Cargo where a program is,** never guesses its path: Cargo changes the layout of its build directory.
  One place still guesses ([known debt](../../debt.md)).
  ([ADR-0304](../../adr/0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md))

## A new dependency

- **The owner agrees first.** One decided in advance enters only with the work that first uses it.
  ([ADR-0006](../../adr/0006-dependency-policy.md), [ADR-0155](../../adr/0155-the-editors-design.md))
- **It never does what [the engine is to write itself](independence.md) (owner, 2026-12-29).** A library already in use stays until the
  engine's part has proved itself. A new one is for what that page keeps for good, for a tool, or for a test. One exception: `ash` and
  `windows`, [for the engine's GPU backends](gpu-layer.md#not-built-yet), until uwui's names of functions.
- **A crate is then admitted only if:** ([ADR-0006](../../adr/0006-dependency-policy.md))
  - it is maintained and widely used, or small enough for us to maintain;
  - its licence is allowed, and so are those of what it brings;
  - it supports the project's Rust version;
  - its types stay out of the engine's public API, unless that is what it is for, as `raw-window-handle`;
  - the time it takes to compile is acceptable for what it brings.
- **It is recorded in [`docs/dependencies.md`](../../dependencies.md):** who uses it, why, the alternative considered, its licence. One
  that shapes the architecture, as a windowing library, is the owner's decision, told on its topic's page too. ([ADR-0006](../../adr/0006-dependency-policy.md))
- **Its version is declared once,** in `[workspace.dependencies]` of the root `Cargo.toml`, and inherited, so that the workspace uses
  one version of each. `Cargo.lock` is committed. ([ADR-0004](../../adr/0004-workspace-layout-and-crate-naming.md))
- **A version published less than three days ago is not chosen,** neither for a new crate nor by `cargo update`; those that
  `Cargo.lock` holds stay. [An urgent fix](../../../CONTRIBUTING.md#dependencies) may pass before.
  ([ADR-0304](../../adr/0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md))
- **A dependency that nothing uses fails the checks;** so does one that only an example, a test or a benchmark uses, unless it is a
  dev-dependency. Cargo does not check dev-dependencies.
  ([ADR-0304](../../adr/0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md))

## Licences

- **A dependency's licence must let the engine ship under its own licence,** and games under any.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **The licences allowed are those that [`deny.toml`](../../../deny.toml) lists;** another waits for the owner's go. GPL, LGPL and AGPL are
  refused, and what the Open Source Initiative has not approved. So is MPL-2.0: every game shipped would have to offer the
  sources of that crate's files.
  ([ADR-0006](../../adr/0006-dependency-policy.md), [ADR-0219](../../adr/0219-test-games-in-place-of-hunna-wood.md))

## What the checks refuse

- **`cargo deny` fails on** a licence not allowed; a RustSec advisory (vulnerable, unsound or unmaintained), unless `deny.toml`
  ignores it with a written reason; a source other than crates.io, but [uwui's repository](following.md), whose crates are
  named by one exact commit; a version written `*`. Several versions of
  one crate only warn. ([ADR-0006](../../adr/0006-dependency-policy.md))
- **It can turn red without any change here,** when an advisory is published. That is the moment to upgrade the crate, replace it, or
  ignore the advisory with its reason. ([ADR-0006](../../adr/0006-dependency-policy.md))
- **It checks only what is compiled for the platforms supported,** not all that `Cargo.lock` holds. A new platform
  adds its target to `deny.toml`, to `rust-toolchain.toml` and to CI.
  ([ADR-0023](../../adr/0023-dependency-checks-for-the-supported-targets.md))
- **`blocking` stays at 1.6.2** until a release corrects 1.7.0, whose idle threads would wake
  [a program at rest](frames.md#at-rest). `deny.toml` bans 1.7.0 and later.
  ([ADR-0185](../../adr/0185-rest-checked-in-ci.md))

## Fonts and learned models

- **Font files may also be under the SIL Open Font License 1.1.** Code under it stays refused, and a crate that carries a font needs
  an exception of its own in `deny.toml`. ([ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md))
- **Each font file has its licence beside it,** and so has each program that embeds or ships one, a game that keeps the editor's or
  the dev overlay's fonts included. ([ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md))
- **No tool checks a font.** It enters with the owner's agreement; the change that adds it records its source, its users and its
  licence in [`docs/dependencies.md`](../../dependencies.md#fonts), and review checks them.
  ([ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md))
- **A font cut down to some glyphs** keeps its name only if its licence reserves none; otherwise it takes another.
  ([ADR-0133](../../adr/0133-font-files-under-the-open-font-license.md))
- **A learned model is admitted only if its training data has a clear licence.**
  ([ADR-0219](../../adr/0219-test-games-in-place-of-hunna-wood.md))

## See also

- [What the engine writes itself](independence.md), and what it keeps for good
- [The engine's licence](licence.md)
- [Audits, releases and the radar](audits.md): when the dependencies are updated
- [The workspace](workspace.md)
