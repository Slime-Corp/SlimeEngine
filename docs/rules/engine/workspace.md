# The workspace: crates, games and their names

Concerns: `Cargo.toml`, `crates`, `games`, `examples`, `benches`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

Where new code goes in this repository, under which name, and what a game may use of the engine. The crates that exist, and [what
each may depend on](../../ARCHITECTURE.md#who-may-depend-on-whom), are in [`ARCHITECTURE.md`](../../ARCHITECTURE.md).

## Directories and crates

- **The repository is one Cargo workspace, without a package at its root.** The engine's crates are in `crates/`; those
  of uwui, the user-interface library, in [its own repository](following.md); games are in `games/`. The runnable examples
  are one package, `examples/`; so are the benchmarks, `benches/`. ([ADR-0004](../../adr/0004-workspace-layout-and-crate-naming.md),
  [ADR-0055](../../adr/0055-games-in-the-workspace.md), [ADR-0104](../../adr/0104-the-build-ci-and-measurements.md))
- **A crate is created only when code needs it,** with its `README.md` in the same change, and another top-level directory only
  with its first content: a crate made before its code draws a boundary without knowing what crosses it.
  ([ADR-0004](../../adr/0004-workspace-layout-and-crate-naming.md))
- **An engine crate's package is named `slime-<role>`,** its library `slime_<role>`, its directory after its package. ([ADR-0004](../../adr/0004-workspace-layout-and-crate-naming.md))
- **What the crates share is declared once,** in the root `Cargo.toml`, and inherited: version, edition, `rust-version`,
  licence, [lints](lints.md), [versions of the dependencies](dependencies.md). Only [a crate under another
  licence](licence.md) declares its own licence. ([ADR-0004](../../adr/0004-workspace-layout-and-crate-naming.md),
  [ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **All crates have one version and are released together,** by a git tag. None is published on crates.io (`publish = false`)
  until the owner decides otherwise. ([ADR-0004](../../adr/0004-workspace-layout-and-crate-naming.md))
- **No single crate stands for the engine:** a game names each engine crate that it uses. One that gives them all again waits for
  a second use. ([ADR-0004](../../adr/0004-workspace-layout-and-crate-naming.md))

## Games

- **A game is a client of the engine, not a part of it.** Its package, `games/<name>/`, has a name of its own, without `slime-`, and
  is not published. It uses the engine's public API alone: neither [wgpu](gpu-layer.md) nor a copy of the examples' code.
  ([ADR-0055](../../adr/0055-games-in-the-workspace.md))
- **What a game cannot do through that API** is recorded as a finding of the stage, never worked around inside the engine.
  ([ADR-0055](../../adr/0055-games-in-the-workspace.md))
- **No engine crate depends on a game.** ([ADR-0055](../../adr/0055-games-in-the-workspace.md))
- **A game is a library and a thin program that runs it.** The library holds its components, the [registry](reflection.md) that
  describes them, its rules, and its [presentation](simulation.md), what the player sees.
  ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md),
  [ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md))
- **A test game's rules are a package of their own, `games/<name>-rules/`,** which builds without a window, a GPU, sound or uwui:
  [`open-world`](test-game-open-world.md#its-code) is the first. *Hunna Wood* keeps its rules with its view until it leaves.
- **Its editor is a package beside it, `games/<name>-editor/`,** not published, on the engine's public API too: a thin program that
  links [the engine's editor](editor-program.md) and the game's library. That of *Hunna Wood*, the sample game, is also a library,
  which gives the description of that program, for the benchmarks to open. The game never depends on its editor.
  ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md),
  [ADR-0186](../../adr/0186-counters-and-ratios-in-ci.md))
- **The checks build, test and lint the games and their editors** with the rest of the workspace. They also run each game for some
  frames in [a headless compositor](compositors.md), and build it for Windows.
  ([ADR-0055](../../adr/0055-games-in-the-workspace.md), [ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md))
- **A change of the engine's public API updates the games in the same change,** as it updates the examples.
  ([ADR-0055](../../adr/0055-games-in-the-workspace.md))

## Public structs that games meet

These keep a field added later from breaking every game. Not every struct follows them yet: `slime_editor::Program` and
`slime_world_render::Hit` do not.

- **A struct that games fill in has a `Default`.** Where some of its fields have none, it is `#[non_exhaustive]` instead, with a
  constructor that takes those, as `Instance::new`; the others start at a neutral value, which each one's documentation
  states. ([ADR-0046](../../adr/0046-constructors-for-the-structs-a-game-fills-in.md))
- **Its fields stay public:** a game sets the others by assigning them, `scene.exposure = 0.5`, not through builder methods, which
  would be a second way. ([ADR-0046](../../adr/0046-constructors-for-the-structs-a-game-fills-in.md))
- **A struct that the engine fills in and games read,** as `RenderStats`, is `#[non_exhaustive]`, without a constructor.
  ([ADR-0046](../../adr/0046-constructors-for-the-structs-a-game-fills-in.md))

## Where a new system belongs

- **Each new system is asked which of three levels it belongs to,** and which second game needs it.
  ([ADR-0348](../../adr/0348-the-engine-its-official-modules-and-the-game.md))
  1. *The engine* holds what touches the contract of [the simulation](simulation.md), saves, loading or the image: cameras, a
     "down" set by the place, elements that react to each other, tables of data, facts of the story, navigation.
  2. *An official module* holds what several genres share and others do not need: attributes, effects and abilities;
     inventories; traversal; roads' lanes and traffic; quests; lobbies; a car simulated finely; flight.
  3. *The game* holds what makes it itself: its laws, its bonds between characters, the rules of its fights.

## Not built yet

- **An official module is an optional crate,** on the engine's public API alone, which costs nothing to a game that does not name
  it. It is written in a test game or a game sold, and leaves it once a second game needs it, or a second
  [profile](aims.md), a kind of game; one that only the game that bore it uses goes back to that game. None exists yet: the
  roadmap plans the first at [Stage 9b](../../ROADMAP.md#stage-9b--content-production--011).
  ([ADR-0348](../../adr/0348-the-engine-its-official-modules-and-the-game.md))
- **Worlds made of blocks get no module.** The engine will let a game build one: shapes and colliders made while it runs, and
  saves of what changed alone. ([ADR-0348](../../adr/0348-the-engine-its-official-modules-and-the-game.md))
- **The test games** stand in `games/` too: `open-world`, `stylised`, `metroidvania`, `arena`. [What each is for, and when it
  comes](aims.md#not-built-yet). The test worlds, and the scenes rebuilt in Unreal to
  [measure the engine against it](market.md), sit beside them. ([ADR-0219](../../adr/0219-test-games-in-place-of-hunna-wood.md),
  [ADR-0346](../../adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md))

## See also

- [Lints, `unsafe` and panics](lints.md)
- [The toolchain, dependencies and their licences](dependencies.md)
- [Building within budgets](build.md)
- [How decisions and documents are kept](documentation.md): what a crate's README says
