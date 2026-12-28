# Identities and references

Concerns: `crates/slime-world/src/identity.rs`, `crates/slime-world/src/library.rs`,
`crates/slime-world/src/write_back.rs`

How files, saves and tools name an entity of `slime-world`, and what happens when that name changes.

## How an entity is named

- **A handle never goes into a file.** `Entity` is valid in one world, during one run: a load or a hot reload gives new
  ones. Files, saves and the editor's journal name an entity by its *persistent identity*, `PersistentId`, a readable
  text. ([ADR-0079](../../adr/0079-the-engines-own-world.md), [ADR-0109](../../adr/0109-stable-references-and-undo.md))
- **An identity is a path:** the *key* that the game spawned a scene under, then the IDs of the [prefabs](scenes.md)
  placed one inside another, then the entity's own ID. `zone/lantern 3/light` is the `light` of the prefab placed as
  `lantern 3` in the scene spawned as `zone`. ([ADR-0089](../../adr/0089-scenes-and-prefabs.md),
  [ADR-0112](../../adr/0112-levels-saves-and-worlds-for-open-worlds.md))
- **What keeps an identity:** a change of the entity's displayed `Name`, of its parent, of its place in the world, or of
  the level's file that holds it. ([ADR-0089](../../adr/0089-scenes-and-prefabs.md),
  [ADR-0112](../../adr/0112-levels-saves-and-worlds-for-open-worlds.md),
  [ADR-0362](../../adr/0362-levels-of-several-files.md))
- **One identity, one entity.** What would give an identity already taken is refused, and nothing is spawned; but a
  scene spawned under another's key [replaces it](scenes.md). An ID is of one entity in all the files of a level.
  ([ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md), [ADR-0362](../../adr/0362-levels-of-several-files.md))
- **A command names its entities by their identities** (`slime_world::Command`). A handle kept beside is a cache, found
  again after a load or a hot reload. ([ADR-0109](../../adr/0109-stable-references-and-undo.md))
- **A file names no entity outside itself,** the files of one level counting as one. Its references are paths from its
  own root, made whole when it is placed. A game links scenes together in its code.
  ([ADR-0089](../../adr/0089-scenes-and-prefabs.md), [ADR-0362](../../adr/0362-levels-of-several-files.md))

## Who gives the name

- **In a scene file,** a person who writes it chooses the IDs. What the editor creates in a level has at once the
  identity that the file will give it: a name and six random letters or digits, `torch-0rdxk3` (`World::new_id`), so
  that two branches seldom give one twice. ([ADR-0109](../../adr/0109-stable-references-and-undo.md),
  [ADR-0362](../../adr/0362-levels-of-several-files.md))
- **A node of a glTF file** has its name as its ID; or its index, `#12`, with a warning, when the name is missing,
  repeated, or cannot be an ID. An export that reorders the nodes changes an index: so the scripts that export scenes
  give every node a name of its own, and fail when Blender numbers one, `oak.001`.
  ([ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md), [ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **What a game creates in code at its start** has a key that the game chooses (`World::spawn_keyed`), or is marked
  `Unsaved`: [saving refuses](saves.md) the rest. A key names one scene or one entity; it is not empty, holds no `/`,
  and is not `created`. ([ADR-0101](../../adr/0101-saves-and-identities-that-never-mislead.md),
  [ADR-0109](../../adr/0109-stable-references-and-undo.md))
- **What a run creates in code** without a key is `created/<n>`, numbered in the order of creation, so that the same
  code numbers it alike; a prefab's entities are under it, `created/7/light`. A world gives no number twice. A load
  numbers the run's entities again, after the world's own. ([ADR-0087](../../adr/0087-the-worlds-documents.md),
  [ADR-0109](../../adr/0109-stable-references-and-undo.md))

## When an identity changes

- **The scene file keeps the former ones:** an entity whose ID changed, or that went into a prefab or out of one, lists
  under `former` the paths that it had. They stay as long as the entity, for the saves of shipped versions. A glTF file
  cannot say them ([known debt](../../debt.md)). ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **What named the entity follows them,** through any number of changes, prefabs' included: the files' references,
  parents and overrides, saves, what a world keeps of a scene unloaded, entities adopted.
  ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **Two entities of a level's files never claim one path:** one that has it and one that had it are refused, both named,
  by the cooker too. ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **A prefab that gains an entity never closes a level,** even where an entity of the level had that path before. This
  is reported: a save that names the path now names the prefab's entity, while the level's own files still name theirs
  by it. ([ADR-0362](../../adr/0362-levels-of-several-files.md))

## An entity that outlives its scene

- **The game adopts it** (`World::adopt`): an entity below its scene's root, or of a prefab placed, takes a key of its
  own, `companion`, with the descendants whose identities are under its own, `companion/light`. Any other child stays of
  its scene, unless adopted too. ([ADR-0125](../../adr/0125-saves-per-scene.md))
- **Its former identity is kept,** by the world and by saves: what named it finds it. Its scene holds it as gone,
  whatever the scene's `Persistence`. When that scene is spawned again, what refers to the entity there, or is under it,
  goes to the one adopted. ([ADR-0125](../../adr/0125-saves-per-scene.md))
- **Its key stays its own,** alive or not: nothing else takes it. ([ADR-0125](../../adr/0125-saves-per-scene.md))

## Not built yet

The first three come with [M6c.6b](../../plan/m6c.6a2b.md).

- **`EntityRef`,** a reference to an entity of any scene, holds its target's identity and finds its handle when the
  target is loaded. A missing target never clears it: it waits, and a game asks whether the target is there. `Entity`
  stays for links within a scene and while a game runs.
  ([ADR-0112](../../adr/0112-levels-saves-and-worlds-for-open-worlds.md))
- **A link to another level,** in a file, is `/` and the target's whole identity, `/village/guard`. Without the `/`, a
  path starts at the root of the level or prefab. ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **The editor writes `former`** for an entity that it moves out of its level, as into a prefab. Until then, a person
  writes it. ([ADR-0112](../../adr/0112-levels-saves-and-worlds-for-open-worlds.md))
- **A compact form in memory,** at [M7.6](../../plan/m7.6.md), stays private: the API and
  the files see `PersistentId`. ([ADR-0109](../../adr/0109-stable-references-and-undo.md))
- **In large worlds,** at [Stage 10a](../../ROADMAP.md#stage-10a--large-worlds--012), cells, which cooking computes from
  a level, are never part of an identity. What is generated is named by its generator, the generator's version, its seed
  and its region. ([ADR-0112](../../adr/0112-levels-saves-and-worlds-for-open-worlds.md),
  [ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))
- **Across machines,** at [Stage 10b](../../ROADMAP.md#stage-10b--networking--013), what a scene places and what has a
  key bear the same identity on every machine, since all load the same files. The server numbers what a run creates;
  several servers of one world number in spaces of their own. Each other machine keeps a table from these identities to
  its handles, and names provisionally what its player creates ahead, until the server confirms it.
  ([ADR-0109](../../adr/0109-stable-references-and-undo.md))
- **`slime:id` in Blender,** an ID apart from the name, comes when artists edit the Blender files by hand, and changes
  no file without it. ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))

## See also

- [The editor's core](editor-core.md) and [its level](editor-level.md): a deletion undone, a copy pasted
- [A simulation](simulation.md): no step draws an identity at random
