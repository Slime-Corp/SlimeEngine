# Transforms and the hierarchy

Concerns: `crates/slime-world/src/transform.rs`, `crates/slime-world/src/hierarchy.rs`,
`crates/slime-cook/src/gltf_import.rs`

Where a thing stands, and under which other: what a game's code, an importer and any change to `slime-world` must respect.
What is drawn between two steps is on [the page of time](time.md).

## Where a thing stands

- **Translations are `f64`;** rotations, scales, velocities, meshes and all that the GPU reads are `f32`. At 100 km from the
  origin, an `f32` position moves by steps of 8 mm: too coarse for what walks there. ([ADR-0079](../../adr/0079-the-engines-own-world.md))
- **A `Transform` is relative to the parent.** Children inherit its translation, its rotation and its scale, one number for
  the three axes. ([ADR-0079](../../adr/0079-the-engines-own-world.md))
- **A *stretch* scales along the entity's own axes,** for its own meshes and shapes: a wall longer than it is tall.
  Children never inherit it. One that turned under it would be sheared, and a place in the world would no longer split
  into a translation, a rotation and a scale, which physics and the drawing between two steps need.
  ([ADR-0079](../../adr/0079-the-engines-own-world.md))
- **A place in the world is worked out, never written.** `World::global_transform` gives it, without the stretch. It is
  not a component, so that no game changes it by mistake. ([ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md))
- **It is current whenever it is read,** and only what changed is computed again. The first write to a `Transform`,
  attaching or detaching one, and a new parent mark the entity and all that is under it; reaching a `Transform` without
  writing it marks nothing. ([ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md),
  [ADR-0119](../../adr/0119-the-worlds-ticks-blocks-and-log.md))
- **An entity without a `Transform`** has no place in the world, and its children stand as if it were not there.
  ([ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md))
- **What a file leaves out of a `Transform`** is the identity's: a translation alone is enough.
  ([ADR-0091](../../adr/0091-scene-documents-and-placements.md))
- **Between two places, what is the same in both stays exactly the same** (`GlobalTransform::lerp`), which floating-point
  numbers do not give by themselves. A thing at rest does not tremble, and a sun that did not turn does not have its sky
  made again. ([ADR-0106](../../adr/0106-the-measured-quick-wins.md))
- **Far from the centre of something that turns,** what is placed on it would jump, since rotations are `f32`: a planet
  turns by its sky.
  ([ADR-0367](../../adr/0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md))

## Parents and children

- **The world keeps each entity's parent, and its children in an order,** that in which they became its children, but where
  `World::set_parent_at` put one at a rank. A child that leaves does not change the order of the others, on which saves
  and scene files written back rely. ([ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md),
  [ADR-0106](../../adr/0106-the-measured-quick-wins.md), [ADR-0134](../../adr/0134-the-editors-core.md))
- **Destroying an entity destroys all that is under it.** ([ADR-0079](../../adr/0079-the-engines-own-world.md))
- **A child given another parent keeps its `Transform`,** now relative to the new one: it moves in the world, unless the
  caller writes the `Transform` that keeps it in place. `World::set_parent` refuses an entity that is not alive, and a
  parent that is the child itself or is under it. ([ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md))
- **A child leaves its parent at a cost that does not follow the number of its siblings:** each is linked to the next, and
  `World::children` is an iterator, not a slice. ([ADR-0106](../../adr/0106-the-measured-quick-wins.md))

## Nodes of a glTF file

- **A scale that is the same on the three axes,** but for a tolerance, becomes the scale; any other, a mirror's too, the
  stretch. Blender's even scales differ in their last digits.
  ([ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md))
- **A node with children, scaled unevenly or mirrored,** takes its scale as a stretch too, with a warning in the log. What is
  under it is placed from where the file puts it in the world. ([ADR-0079](../../adr/0079-the-engines-own-world.md),
  [ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md))
- **A shear is dropped.** The rotation keeps the direction of the node's first axis whose scale is not zero, and the others
  are made square to it. ([ADR-0083](../../adr/0083-transforms-and-the-hierarchy.md))

## Not built yet

- **A skeleton is not made of entities,** at [M7.10](../../plan/m7.10.md). Its pose is one
  component of flat arrays, [never saved](saves.md#not-built-yet), and the importer keeps the skeleton with the entity
  of its mesh: an entity for each bone would cost a crowd hundreds of megabytes of memory. Until then, the importer warns
  that it leaves a file's skins out, and each node stays an entity.
  ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md))
- **What hangs on a bone,** a sword in a hand, holds an *attachment*: a component that names a bone of an entity, and that
  saves and scene files hold as any reference. At M7.10 too.
  ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md))

## See also

- [The world](world.md): entities, components, what changed
- [The time of a frame and of a game](time.md): what is drawn between two steps
- [What the renderer draws](renderer.md): positions relative to the camera
- [Creating, placing and arranging in a level](editor-level.md): what the editor keeps in place under a new parent
- [Characters](characters.md): units, axes, the names of bones
