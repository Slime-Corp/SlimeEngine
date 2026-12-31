# What a change of file does to a running program

Concerns: `crates/slime-cook`, `crates/slime-assets/src/cooked.rs`, `crates/slime-render/src/cache.rs`,
`crates/slime-render/src/shaders.rs`, `crates/slime-world`

What a program takes again while it runs when files change on disk, and what becomes of its *run*, one play of a game
from its start. The sample game *Hunna Wood* does it, as do the examples `scene`, `world` and, for its theme, `interface`.
The crates concerned are `slime-cook`, `slime-assets`, `slime-render` and `slime-world`.

## How a change is seen

- **Off by default,** in debug and release builds alike: a program takes changes only when started with `--watch`.
  ([ADR-0072](../../adr/0072-stage-4b-live-assets.md))
- **The cooker runs beside the program.** `slime-cook watch` cooks again what changes in a directory of sources, into
  *cooked data*, the files that a game loads. The game never cooks: it watches its cooked data.
  ([ADR-0072](../../adr/0072-stage-4b-live-assets.md))
- **The manifest gives the signal.** The cooker writes this list of the cooked files last, and only when its content
  changes: a cook that changed nothing reloads nothing. ([ADR-0076](../../adr/0076-hot-reload-of-cooked-data.md))
- **A game polls** its manifest and the shaders' files, one file or a few, rather than have the system tell it.
  ([ADR-0155](../../adr/0155-the-editors-design.md))
- **Two cooks at once** of a source that has no metadata file (`.meta`) yet give it two identities, and one is lost: run
  `slime-cook scan` before them, or a single watch. ([ADR-0076](../../adr/0076-hot-reload-of-cooked-data.md))

## What is loaded again

- **What did not change is kept:** a mesh or a texture whose cooked file the new manifest still names is neither read nor
  sent to the GPU again. The cooker names a file by a hash of all that made it: the same name means the same data.
  ([ADR-0076](../../adr/0076-hot-reload-of-cooked-data.md))
- **Every material is made again,** with the values of the cooked data. A game that changes a material's values finds the
  new material, and sets them again. ([ADR-0076](../../adr/0076-hot-reload-of-cooked-data.md))
- **The rest loads in the background:** what was drawn is drawn until the reload ends, then replaced at once, between two
  frames. ([ADR-0072](../../adr/0072-stage-4b-live-assets.md), [ADR-0084](../../adr/0084-what-the-world-draws.md))
- **The [presentation](presentation.md),** the part of a game that draws, looks for a change only once its scene is shown and no reload goes
  on: a new reload would stop the one under way. ([ADR-0076](../../adr/0076-hot-reload-of-cooked-data.md))
- **A reload that fails** keeps what the program had, and the log says why.
  ([ADR-0072](../../adr/0072-stage-4b-live-assets.md), [ADR-0089](../../adr/0089-scenes-and-prefabs.md))

## The run

- **The rules and the image follow the cooked data apart.** The simulation, a game's rules, takes the scenes that changed;
  the presentation loads again what it draws. Scenes that cannot be played leave the run as it is, and the meshes,
  materials and textures that changed load all the same. A level therefore changes in parts
  ([known debt](../../debt.md)).
  ([ADR-0121](../../adr/0121-a-game-as-a-simulation-and-a-presentation.md))
- **The world takes the change by a [command](simulation.md)** of the game's, between two steps.
  ([ADR-0364](../../adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md))
- **The run goes on through a save.** The game makes the start of a run from the scenes as they are now and
  [settles](saves.md) it; `World::carry` saves the run and loads it there. The game passes it a callback, which prepares
  each scene that the load spawns. ([ADR-0125](../../adr/0125-saves-per-scene.md))
- **The result is what saving and loading would give.** What the run changed stays, and so does what a scene sets on a
  *prefab*, a scene that it places. The rest follows the files: a prefab that changed changes wherever it is placed.
  ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **Handles to entities change,** as when a save is loaded: what kept one finds its entity again by its [persistent
  identity](identities.md). ([ADR-0089](../../adr/0089-scenes-and-prefabs.md),
  [ADR-0109](../../adr/0109-stable-references-and-undo.md))
- **Scenes refused leave the run as it is.** The game then gives its `SceneLibrary` back the cooked data that the run was
  spawned from, so that the next change is carried from it. ([ADR-0095](../../adr/0095-cooked-scene-files.md))
- ***Hunna Wood* starts its run again when the layout of its level changed,** as its restart key does: the colliders, the
  start, the key, the door, the campfire, the terrace or the bounds. Else the hero could stand in a new wall. When only the
  looks changed, the run goes on. ([ADR-0072](../../adr/0072-stage-4b-live-assets.md))

## The renderer's shaders

- **They are WGSL files, [compiled ahead](shaders.md) and embedded in the program,** beside the renderer's Rust code. With `--watch`, *Hunna Wood* and the
  examples `scene` and `world` read them from `crates/slime-render/src` while they run. Where that directory is not, as beside a shipped
  game, the program says so once and draws with the embedded ones. A game built without its feature `development` holds no compiler, and does not look.
  ([ADR-0077](../../adr/0077-hot-reload-of-shaders.md))
- **All the pipelines are made again, or none:** a shader that does not compile, or does not fit its data, keeps the old
  ones. The error of one that does not compile names its file, line and column.
  ([ADR-0077](../../adr/0077-hot-reload-of-shaders.md))

## Checking a change here

- **By hand, on Linux,** with `--watch` beside `slime-cook watch`: CI tests the watches and the reloads, not the programs'
  `--watch`. ([ADR-0076](../../adr/0076-hot-reload-of-cooked-data.md))

## Not built yet

- **The tools are told by the system,** through the crate `notify`: `slime-cook watch` and the editor's asset browser, at
  [M6c.7](../../plan/m6c.7.md), once polling is measured on Windows. They scan again when the system's
  queue overflows, and poll where its notifications fail. Until then, `slime-cook watch` polls.
  ([ADR-0155](../../adr/0155-the-editors-design.md))
- **The editor follows the prefabs that change on disk,** at
  [M6c.6a3](../../plan/m6c.6a3.md). Until then, it keeps them as it opened them.
- **A reload ends a recording** of the run, at [M7.2b3](../../plan/m7.2b3.md).
  ([ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))
- **The world updated in place,** its handles kept, at Stage 8, with the reload of scripts. It must give the world that a
  save and a load give. ([ADR-0155](../../adr/0155-the-editors-design.md),
  [ADR-0089](../../adr/0089-scenes-and-prefabs.md))

## See also

- [What a save holds](saves.md)
- [Assets asked for, loaded, copied and dropped](loading.md): what a reload does to an asset that is held
- [Play](editor-play.md): the editor's changes reach the game that it plays as commands, without a reload
- [What the engine's systems promise](promises.md): how soon a change must show; a game's Rust code reloaded
- [Code and files reloaded in development](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/reload.md), in uwui
