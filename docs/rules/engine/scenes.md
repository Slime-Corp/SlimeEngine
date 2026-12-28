# Scenes, prefabs and levels of several files

Concerns: `crates/slime-world/src/scene.rs`, `crates/slime-world/src/scene_file.rs`,
`crates/slime-world/src/library.rs`, `crates/slime-world/src/parts.rs`, `crates/slime-world/src/write_back.rs`

How `slime-world` spawns a world from files, `.scene`, and writes it back. Their keys are in the rustdoc of
`slime_world::SceneLibrary`; an example is `examples/assets/yard.scene`.

## Scenes and prefabs

- **One concept, the scene:** a group of entities with one root, from a scene file or [from Blender](cooking.md), as a
  glTF scene. A world spawns it under a name, its *key*, as a level; or another scene places it, as a *prefab*: a
  role, not a kind of file. Prefabs may place prefabs, to a limited depth, never in a cycle.
  ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **An override** is what the placing file changes of its prefab: values, components added or removed, entities
  removed with their descendants. The rest follows the prefab. The outermost scene wins. A list is overridden whole,
  until [reflection](reflection.md) has maps. An entity that the file adds under one of the prefab's is the file's
  own. ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **An override stays when the prefab comes to hold the same value:** what an author set follows the prefab no more.
  ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **What the prefab no longer has is no error.** An override of it, or one that no longer fits, is *set aside*: kept,
  not applied, reported. A reference to an entity gone names none, and an entity of the file whose parent is gone goes
  under the root, both reported. ([ADR-0091](../../adr/0091-scene-documents-and-placements.md))
- **A prefab's entity keeps its place in it,** its parent and its rank: the file that places the prefab cannot change
  them. ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **Prefabs are put into a scene as it is loaded, not as it is cooked:** the cooker knows no game's types, and a
  prefab that changes is cooked again alone. ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **One scene under a key.** Spawning another there unloads the first, once it is checked that the new one spawns, whole
  or not at all. What must outlive its scene, the game first [adopts](identities.md).
  ([ADR-0091](../../adr/0091-scene-documents-and-placements.md), [ADR-0125](../../adr/0125-saves-per-scene.md))

## A scene file

- **It is text, TOML,** and stays so, for people to merge; [what is placed in bulk](worlds-content.md) will be binary.
  ([ADR-0089](../../adr/0089-scenes-and-prefabs.md), [ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **It is read strictly.** An unknown component or field, or a value out of its range, refuses the whole scene, naming
  the file, the entity, the component and the field. The cooker cannot find these errors: a game's tests spawn each of
  its scenes. ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **All that it says of an entity is in one block,** `[entities.<ID>]`, its overrides, the versions of its types and
  its [former identities](identities.md) included: apart, a merge would join halves of two edits.
  ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **Its table of assets gives each asset that it uses a short name,** with its ID, which decides, and its path, a
  hint. Values use these names alone: the table is exactly what the scene needs.
  ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **It says its layout,** `layout = 2`; a later one is refused. A file that says none is of layout 1, still read by
  games and the cooker, but refused if it holds a key of layout 2: a merge lost the line. The layout may still change
  until [M6c.6a3](../../plan/m6c.6a2b.md) ends.
  ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **Nothing converts a file unasked.** `slime-cook upgrade <directory>` does, comments kept, the new text compared
  with the old, each old file kept beside it. The editor refuses a level of layout 1 and names the command, until it
  proposes to convert it, at M6c.6a2b. ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **Its size is bounded,** counted before any prefab is copied: small files that place a large one many times must not
  fill the memory. ([ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))

## A level of several files

- **A part is storage,** so that several people change one level at once. The level's file names its other files, its
  *parts*, `[parts.north]`, which hold entities, neither root nor parts. An entity keeps its
  [identity](identities.md) in another file of its level; one that a merge leaves in two is refused, both files named.
  A file is of one level: what several share is a prefab. ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **An entity is in the file of its parent,** and names any other of the level as its own file's. The root's children
  come in the order of the files; no file says another. ([ADR-0362](../../adr/0362-levels-of-several-files.md))

## Written back

`World::write_scene` writes a world, or a part of it, as scene files.

- **A prefab placed stays placed,** with what differs from it. The file's overrides are kept, one equal to the
  prefab's value too, and one set aside unless the world changed the value since. What the world removed is written as
  removed. ([ADR-0092](../../adr/0092-a-world-written-back-as-a-scene.md))
- **The same world gives the same bytes,** and one edit changes the lines of one entity: a block keeps its place
  unless the order of siblings asks another. An ID that it makes holds random letters, and a short name that it makes,
  part of the asset's ID, unless a prefab gives it a free name: two branches seldom make the same.
  ([ADR-0092](../../adr/0092-a-world-written-back-as-a-scene.md),
  [ADR-0362](../../adr/0362-levels-of-several-files.md))
- **A [driven component](saves.md#what-is-left-out)** is written as its author wrote it, never with its value of the
  moment, in overrides too; one that no author wrote, as it is.
  ([ADR-0124](../../adr/0124-driven-components-keys-and-created-entities-in-levels.md))
- **`Unsaved` leaves an entity out of saves, not of its level,** where it is written as any component. What a
  [run](saves.md) created is left out if it holds `Unsaved`, or is under an entity other than the root that does; so
  is what has a key of its own. ([ADR-0101](../../adr/0101-saves-and-identities-that-never-mislead.md))
- **What a file cannot hold is reported** (`Written::left_out`), and written as near to the world as it can be. The
  comments go unreported: the editor [puts them back](serialization.md#one-way-to-write-a-file).
  ([ADR-0092](../../adr/0092-a-world-written-back-as-a-scene.md), [ADR-0134](../../adr/0134-the-editors-core.md))

## Not built yet

- **The editor refuses every move of a prefab's entity out of its place, and says why.** Today its operations refuse,
  most without a reason, and an agent's command passes. ([ADR-0362](../../adr/0362-levels-of-several-files.md))
- **What the program does not know, in a level,** at
  [M6c.6a3](../../plan/m6c.6a2b.md): the editor opens the level, shows it as
  unknown, and writes its text back byte for byte, by the means that
  [saves will use](serialization.md#not-built-yet). A reference or a parent into what is missing is kept as text
  too: today, writing back loses it. ([ADR-0155](../../adr/0155-the-editors-design.md))
- **A prefab opened in place,** from a level, at M6c.6a3, is written to its own file.
  ([ADR-0155](../../adr/0155-the-editors-design.md))
- **A merge tool,** at [M6c.M](../../plan/m6c.6a2b.md): called by Git, it merges
  two edits of a level by entity and component. Until then, a merge can go wrong where two branches add at one place.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md),
  [ADR-0362](../../adr/0362-levels-of-several-files.md))
- **Layers that follow the story,** at Stage 9b: parts whose table holds a condition on the
  [story's state](saves.md#what-is-saved), of one player or of a step that all share, "after the quest X". The editor
  shows or hides each. ([ADR-0112](../../adr/0112-levels-saves-and-worlds-for-open-worlds.md),
  [ADR-0362](../../adr/0362-levels-of-several-files.md))

## See also

- [Identities and references](identities.md): links to another level
- [The editor's core](editor-core.md): the files of a level saved together, all or none
