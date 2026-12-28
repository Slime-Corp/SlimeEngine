# What a save holds

Concerns: `crates/slime-world/src/document.rs`, `crates/slime-world/src/base.rs`, `crates/slime-world/src/unload.rs`

What a save keeps of a *run*, one play of a game from its start; what becomes of a level that the player leaves; what
happens when a save meets scenes changed since. It concerns `slime-world`, which writes and loads saves, and the rules
of every game that has them.

## What is saved

- **A save is a difference:** what the run changed in the world, never a copy of the world. So a scene corrected by an
  update of the game reaches the saves made before, except where the run changed it.
  ([ADR-0079](../../adr/0079-the-engines-own-world.md), [ADR-0087](../../adr/0087-the-worlds-documents.md))
- **The base** is what a save is compared with: the world as the game *settled* it (`World::settle`), its scenes and
  what the game added to them. A game settles its world once the start of a run is made, and again each time it has
  prepared a scene that it spawns later. ([ADR-0125](../../adr/0125-saves-per-scene.md))
- **Saving costs what changed,** not what the world holds: the world copies a value at its first change.
  ([ADR-0125](../../adr/0125-saves-per-scene.md))
- **What the run creates** is saved whole, unless marked `Unsaved`: a mark forgotten costs a larger save, never a lost
  entity. So is what a game *adopts*: takes out of its scene, under a name of its own, a *key*, to outlive it.
  ([ADR-0087](../../adr/0087-the-worlds-documents.md), [ADR-0125](../../adr/0125-saves-per-scene.md))
- **A prefab or a level that the run spawns** is saved as that scene and what differs from it: a correction of the
  prefab reaches it too. ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **What the start of a run creates in code** has a key (`World::spawn_keyed`; for a prefab, `World::spawn_scene`), or
  is marked `Unsaved`. Saving refuses anything else: a later version could create it in another order, and the save
  would change the wrong entity. ([ADR-0124](../../adr/0124-driven-components-keys-and-created-entities-in-levels.md))
- **The state of a game's progress,** its flags, lives in entities that have a key.
  ([ADR-0112](../../adr/0112-levels-saves-and-worlds-for-open-worlds.md))
- **A component that changed** is saved as the fields that changed; a list or a rotation, whole. The upgrade of a type
  therefore takes a part of a value as well as a whole one. ([ADR-0087](../../adr/0087-the-worlds-documents.md),
  [ADR-0092](../../adr/0092-a-world-written-back-as-a-scene.md))
- **A reference to an entity that is gone,** or left out of the save, is saved as no entity, and never makes a save
  fail. ([ADR-0087](../../adr/0087-the-worlds-documents.md))
- **The same world gives the same bytes.** ([ADR-0087](../../adr/0087-the-worlds-documents.md))

## What is left out

- **The `Unsaved` component** leaves out its entity and all that is under it: what a game makes for a moment, an effect
  or a projectile. ([ADR-0087](../../adr/0087-the-worlds-documents.md))
- **A field marked transient** is never saved. ([ADR-0087](../../adr/0087-the-worlds-documents.md))
- **A driven component,** one that a system computes again, is named in its entity's `Driven` component, in the scene
  file or as the game spawns the entity. A save leaves it as its author wrote it; the game does not put it back before
  saving. ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md),
  [ADR-0124](../../adr/0124-driven-components-keys-and-created-entities-in-levels.md))
- **The driven mark hides nothing else.** Descendants do not inherit it. A component that only the run marks, or no
  longer marks, is saved; so is one that no author wrote. What a player changes, a lamp switched off, lives in another
  component than what the game drives, its flicker. ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md),
  [ADR-0124](../../adr/0124-driven-components-keys-and-created-entities-in-levels.md))

## A level left, then found again

- **A scene unloaded keeps what the run changed of it.** Saves hold it, and it is applied once the game spawns the same
  scene under the same key and settles it: a door broken open stays open.
  ([ADR-0125](../../adr/0125-saves-per-scene.md))
- **What persists is authored,** by the `Persistence` component, on a scene's root for the scene, on an entity for
  itself, whatever its scene's. `Persistent`, the default, keeps the changes; `Reset` forgets them when the scene is
  unloaded, for enemies that come back. While the scene is loaded, a save holds both.
  ([ADR-0125](../../adr/0125-saves-per-scene.md))

## Loading

- **A load starts from the scenes as they are now:** the game makes the start of a run and settles it, then the save's
  changes are applied. The game prepares the scenes that only the save names in the callback of `World::load`, which
  changes the entities of its scene and creates none: what it made would count as the run's.
  ([ADR-0125](../../adr/0125-saves-per-scene.md))
- **A save refused leaves the world as it was:** all that can refuse it is read before the world changes.
  ([ADR-0093](../../adr/0093-saves-and-hot-reload-with-placements.md))
- **What no longer fits is set aside:** a change whose scene, entity or component is gone, or whose value its type
  refuses, is reported with its reason (`Loaded::set_aside`), and the rest is applied. The next save no longer holds it;
  [the new file](save-files.md#not-built-yet) will keep what it cannot place.
  ([ADR-0087](../../adr/0087-the-worlds-documents.md))
- **An entity that the run created and that was since written into its level** is loaded once, as the file's entity with
  the run's values: the save says the identity that the file gives it.
  ([ADR-0124](../../adr/0124-driven-components-keys-and-created-entities-in-levels.md))
- **A load may change the order** in which queries visit entities, and that of children. Nothing that must go on the
  same way may depend on it. ([ADR-0087](../../adr/0087-the-worlds-documents.md))

## Not built yet

- **For the same version of a game,** a save also holds the order of the stored components, and the numbers that the
  engine gives to physics' bodies and joints: a machine that joins a game goes on as the others, all of them forgetting
  physics' contacts at that step. With the new file, at
  [M7.6](../../plan/m7.6.md).
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **A loose body,** which physics alone moves, has its place and speed saved like any component, never marked driven:
  nothing works them out again. Of the physics library's own memory, a save holds nothing. With physics in a game, at
  M7.8. ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **A skeleton's pose** is never saved. What hangs on a bone names it in a component, saved as any reference. With
  animation, at M7.10. ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md))

## See also

- [A save's file, and what an update keeps](save-files.md)
- [Identities and references](identities.md): keys, adoption, an entity renamed since a save
- [What a change of file does to a running program](hot-reload.md): a run carried through a save
- [Worlds by density](worlds-content.md): what a save keeps of a generated world
