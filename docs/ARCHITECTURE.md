# Architecture

One page for who has never seen the code. The rules and their reasons are in [`rules/`](rules/README.md); the contracts, in the
code's documentation; each crate's role, dependencies and entry points, in its README.

## Parts

A Rust workspace holds the engine (crates `slime-*`), its tools, and games, examples and benchmarks that use the engine as any client
would. uwui, the library of user interfaces that all of them draw with, comes from [its own
repository](https://github.com/Slime-Corp/uwui), at [one exact commit](rules/engine/following.md). From the bottom up:

- **Vocabulary, depending on nothing:** `slime-color` (the engine's one colour type), `slime-tasks` (the
  thread pool), `slime-files` (the user's files kept safe), `slime-math` (functions, vectors and rotations, the same bits on every
  system).
- **Physics:** `slime-physics`, bodies that fall, strike and pile, and what a line meets among them, on `slime-math` and `slime-tasks` alone. It knows neither the world nor a screen, and
  nothing uses it yet.
- **Data, without a screen:** `slime-reflect` describes types at run time, by the macros of `slime-reflect-derive`; `slime-serialize` writes and reads their values;
  `slime-assets` reads cooked data by ID; `slime-world` keeps a game's entities, components and hierarchy.
- **uwui, of which the engine uses:** `uwui` (elements, layout, styles, text), `uwui-render` (its Vulkan renderer, which
  `slime-gfx` lends the engine's own device to, and the canvas's shader and parts, with which `slime-app` draws on wgpu's), `uwui-accesskit` (screen readers), `uwui-agent`, `uwui-agent-channel` and `uwui-mcp` (agents),
  `uwui-kdl` (documents) and `uwui-types` (colour, and the input and the times that a host gives). The engine is a host of uwui's; uwui's own
  host for the desktop, and the layer below it, it does not build.
- **Drawing:** `slime-shader`, a [shader compiled ahead](rules/engine/shaders.md) and its file; `slime-gfx`, the only engine crate that uses wgpu; `slime-render`, the renderer, on its types; `slime-world-render`, the
  bridge that builds each frame from a world.
- **The window:** `slime-platform`, the only engine crate that uses winit.
- **Running a game:** `slime-sim` hosts the *simulation*, a game's rules stepped at a fixed rate on the world, without a screen;
  `slime-app` drives it with a *presentation*, what the player sees. It owns the main loop, draws uwui's interfaces on the engine's
  device, and serves tools through `slime-channel`. `slime-presentation` is the presentation that the engine gives: it shows a world from the
  camera that a game says ([its rules](rules/engine/presentation.md)).
- **Tools, which no game links:** `slime-cook` turns source assets into cooked data; `slime-shader-compiler` compiles shaders, and is in a game's
  development build to reload them; `slime-editor` edits levels; `slime-devui` is the
  overlay of a running program, and `slime-look` the look that both draw in; `slime-mcp` lets an AI agent drive one.
- **Clients:** `games/`, `examples/`, `benches/`, through the public API only.

## Who may depend on whom

Dependencies point one way, down the list above, without a cycle. `cargo tree -p <crate> --depth 1` gives those of a crate.
`scripts/check.sh lint` holds what matters most:

- No crate depends on uwui's desktop host, `uwui-desktop`, nor on its layer, `uwui-windowing`.
- The data layer, `slime-sim` and the rules of `games/open-world` build without the GPU, a window or uwui.
- `slime-gfx` alone depends on wgpu, and `slime-platform` alone on winit. `slime-app`'s bridge and the engine's tests alone reach wgpu's
  types, through `slime-gfx`'s door.
- `slime-platform` and `slime-gfx` do not know each other: a window reaches the GPU as `raw-window-handle`'s traits.

## Main flows

- **Assets.** `slime-cook` reads a folder of sources, each with a metadata file that holds its ID, and writes cooked files and a manifest.
  A game opens the manifest and loads by ID, in the background; `slime-render`'s asset cache copies what comes to the GPU within a budget
  a frame, and drops what nothing holds.
- **A frame.** `slime-app` gives the window's events to the interface, then to the simulation, which runs the steps that are due, each
  changing the world by its rules and commands. The presentation, most often `slime-presentation`'s, reads the world; `slime-world-render` makes the list of what is seen,
  `slime-render` draws it, and the interface is drawn over. Nothing changed: no frame.
- **A save.** The world written as a document, `slime-world` and `slime-serialize`, by the IDs that last; the game writes it whole through
  `slime-files`. Loading spawns the scenes again, then puts back what changed.
- **Editing.** An operation, a person's or an agent's, becomes a step: commands on the world, kept in the history and in a journal that a
  crash does not lose. Saving writes the level's scene files, all or none. Play runs the game in a process of its own.
- **A tool.** It attaches to a program with the person's consent, or starts it, and sends requests by families: `play`, `world`,
  `editing`, and uwui's two. The program answers them between frames, within a share of each.

Rules that cross the crates: [who owns what, and what is bounded](rules/engine/ownership.md); [threads](rules/engine/threads.md).

## Where to start reading

1. The [`README.md`](../README.md), then `examples/` ([what each shows](../examples/README.md)): `window`, then `scene`, then `overlook` and `world`.
2. `crates/slime-app/src/lib.rs`: a game's program, from its start to its end.
3. `crates/slime-world/src/lib.rs`: what a game's things are.
4. The README of the crate that you are about to change, and the pages that `scripts/rules.py <path>` names.
