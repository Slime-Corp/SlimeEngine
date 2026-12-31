# Worlds by density, and how content is made

Concerns: `crates/slime-world`, `crates/slime-cook`, `crates/slime-editor`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

How the engine will hold worlds far larger than a level, generate them and let them be destroyed; and where what a game
shows is made, in the editor, in Blender or elsewhere. It concerns `slime-world`, `slime-cook` and the editor.

- **glTF is the native format** of what comes from other tools. Any other is an importer added to
  [the cooker](cooking.md). ([ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md))
- **Blender makes the pieces:** models, sculpts, rigs, animation made by hand. The editor does not. Other tools, such as
  Houdini or a terrain generator, reach the engine through files.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md),
  [ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md))
- **What is beyond the engine stays the games':** people scanned and actors, under contract and with their consent; external
  optical capture studios; and libraries of assets and sounds, the licence checked for each asset. Multi-take solo capture
  sessions moved into the editor on 2026-12-30 ([solo capture](capture.md), owner).
  ([ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md))

## Not built yet

### Large worlds

At [Stage 10a](../../ROADMAP.md#stage-10a--large-worlds--012).

- **No limit of area: the ambition is density,** and each game chooses its size. It is measured on *test worlds*, apart
  from any game: a city's district and a forest, each as dense as the best rival's; 1,000 km² that mix both, crossed at
  300 km/h without a hitch on every [tier](tiers.md), the Steam Deck with less detail and the same density; and a sparse
  world at the scale of a planet. The tools of generation make most of
  their content.
  ([ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))
- **A world is cut into *cells*,** which cooking computes from the level, and which are
  [never part of an identity](identities.md). A cell's address and its source suppose neither a flat grid nor a local file.
  The level itself keeps a file for each cell, and for each part placed by hand where that helps, so that two people's edits
  can be merged. Which of the two decides a cell is not settled.
  ([ADR-0112](../../adr/0112-levels-saves-and-worlds-for-open-worlds.md),
  [ADR-0208](../../adr/0208-the-engines-promises-and-systems.md),
  [ADR-0350](../../adr/0350-what-the-genres-ask-written-into-the-roadmap.md))
- **Dense content is stored densely:** in compact typed arrays for each cell, its edits as differences. An object becomes an
  entity only when something acts on it: a tree felled, a wall destroyed.
  ([ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))
- **What is placed in bulk,** vegetation and scattered objects, is kept in a binary format, with a merge of its own.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **Scenes are loaded and unloaded in one world** within a region, with what refers to each other loaded together. A whole
  other region is prepared in the background, in a second world, its copies to the GPU within the budget of each frame. The
  game then moves there what follows the player, the entities
  [adopted](identities.md#an-entity-that-outlives-its-scene), which keep their identities, and switches to it.
  ([ADR-0112](../../adr/0112-levels-saves-and-worlds-for-open-worlds.md))
- **Cooking has a budget of time per km²,** and spreads over several machines.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md),
  [ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md))

### Generated and destroyed

At Stage 10a too.

- **While a world is made,** graphs of rules generate terrain, rivers, roads, vegetation, villages, buildings and their
  interiors (interiors added: owner, 2026-12-30). Their result is written in files, then changed by hand.
  ([ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))
- **A graph runs again without losing what was changed by hand (owner, 2026-12-30).** Those changes are kept apart from its result, and laid over the new one. One that no longer fits, a tree set where the new road
  passes, is shown to the person, who decides: none is dropped in silence. Refused: a result frozen for good, which a second run wiped, and zones locked by hand, which get no better and whose edges show.
- **While a game runs,** the GPU adds small details from a seed, the same each time. A game may also generate levels or
  whole worlds from a seed, the same on every machine and in replays; online, the seed is sent, not the data. This runs in
  the background, within the budgets of frames.
  ([ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))
- **A save keeps the seed and the changes:** what was generated is generated again when it loads. The format of saves gains
  this before any game ships, so that no shipped save is converted for it.
  ([ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))
- **A world keeps the generator that began it.** A generator's code, its mathematics and its randomness are frozen by
  version and stay in the game, or an update would leave changes without what they changed.
  ([ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md),
  [ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **Destruction** is what an artist cut beforehand, and what breaks where it is struck, on the engine's
  [physics](physics.md). It runs the same everywhere, online too, is kept in saves, and updates the light and the paths of
  characters. No world is made of voxels, small cubes of matter.
  ([ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))

### Making content

- **Maps are made in the editor, never in Blender,** at Stage 10a: a relief generated by a graph, or imported; rivers, roads
  and cliffs drawn as curves; zones painted, each with what grows or stands there; graphs that fill them with Blender's
  pieces, [run again when need be](#generated-and-destroyed); then places made by hand, every placement still open to change. Agents drive each step
  through the engine's MCP server. ([ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md))
- **An importer comes with the stage whose system reads its files.** Each reader, a crate, a library bound or the engine's
  own, is chosen then. ([ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md))

  | Stage | Files |
  |---|---|
  | 7 | animation clips, from FBX and BVH |
  | 9a | images of high range, from OpenEXR |
  | 9b | scenes from OpenUSD, caches of simulations from Alembic |
  | 10a | reliefs from 16-bit PNG, OpenEXR and elevation data; placements from OpenUSD |

- **Blender linked live,** at [Stage 9b](../../ROADMAP.md#stage-9b--content-production--011): a change there shows in the
  editor and in the running game within a second.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md),
  [ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md))
- **Sources of terabytes,** at Stage 9b, are kept in versions, by Git with LFS, Lore or Perforce, measured first on a game's
  sources. A shared cache of cooked data spares each person what another has cooked. Locks on assets and distributed builds
  have no stage. ([ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md))
- **Tools for those who write and design,** at Stage 9b: trees of lines, and the *world's bible*, the characters, places and
  facts that lines and quests name; a level blocked out in simple shapes before its art; a camera held by hand for
  cinematics. ([ADR-0239](../../adr/0239-content-made-outside-and-maps-in-the-editor.md))

## See also

- [Characters](characters.md) and [solo capture](capture.md): who makes characters, and solo multi-take capture
- [Solo production](solo-production.md): provenance manifests, editorial status, three-tier checks and what stays outside
- [Scenes, prefabs and levels of several files](scenes.md): a level's files, and their merge
- [Assets asked for, loaded, copied and dropped](loading.md): the share of a frame that loads may take
