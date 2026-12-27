# The world: entities, components, what changed

How a game's things are kept in the world, read and changed, and how other code learns what changed. It concerns a game's
code and `slime-world`. How files name an entity, where it stands and how a step runs have [pages of their own](#see-also).

## In force

### Worlds and entities

- **A world depends on no GPU and no window:** tests, servers and tools hold one too. A program holds as many as it needs.
  ([ADR-0079](../../adr/0079-the-engines-own-world.md))
- **An entity is a handle,** `Entity`: the number of a slot, a place that the world gives again once it is free, and a
  generation that grows each time. A destroyed entity's handle is refused, and no two entities of a world ever share one.
  ([ADR-0082](../../adr/0082-the-worlds-storage-and-handles.md))
- **A handle means something only in the world that gave it,** while the program runs: another world may take it for an
  entity of its own. Files name an entity by its [persistent identity](identities.md) instead.
  ([ADR-0082](../../adr/0082-the-worlds-storage-and-handles.md))
- **An entity that is gone:** attaching a component to it panics, since the component would be lost, which only a bug
  does. Reading, changing or detaching a component, or destroying the entity, gives nothing.
  ([ADR-0082](../../adr/0082-the-worlds-storage-and-handles.md))

### Components

- **A component** is a value of a type that threads can share and that says it is one, `impl Component for Position {}`:
  a tuple attached by mistake does not compile. An entity holds at most one of each type.
  ([ADR-0079](../../adr/0079-the-engines-own-world.md), [ADR-0082](../../adr/0082-the-worlds-storage-and-handles.md))
- **[Reflection](reflection.md) describes every component,** or it does not compile: tools list it and saves hold it, none
  forgotten without a word. ([ADR-0085](../../adr/0085-reflection.md))
- **Every component can be cloned,** so that a world can be copied. What cannot be, a physics world, an object of the
  GPU, an open file, lives beside the world, and a component holds a handle to it.
  ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md))
- **Each world keeps the registry of its types.** `World::new` registers the engine's components. The first component of any
  other type that the world stores registers the type. A game registers ahead, with `World::register`, those that it must
  find by name before an entity holds one, as those of a save.
  ([ADR-0085](../../adr/0085-reflection.md))
- **The storage is private,** in safe code, and changes only for a measured need. It finds a type by a *component ID* of
  the world's own, not by its Rust type alone, so that Stage 8 can add components without a Rust type. These IDs never
  leave the process: files and tools name types through reflection. ([ADR-0079](../../adr/0079-the-engines-own-world.md),
  [ADR-0082](../../adr/0082-the-worlds-storage-and-handles.md))

### Reading and changing

- **A query** visits the entities that hold every component that it names. No code may rely on their order: attaching or
  detaching a component changes it. ([ADR-0082](../../adr/0082-the-worlds-storage-and-handles.md))
- **Writing marks a value as changed; reaching it does not.** `World::get_mut` and the `&mut T` of a query give a *guard*,
  `Mut`, whose first write marks the value, even if it writes what it held. Code that changes only some values reads first,
  or writes with `Mut::set_if_differs`. ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md),
  [ADR-0119](../../adr/0119-the-worlds-ticks-blocks-and-log.md))

### What changed since

- **Every change is stamped** with the world's *tick*, a number that grows at each operation that may change the world. It
  has 64 bits, and so never wraps. A value keeps two: when it was added, and when it last changed.
  ([ADR-0119](../../adr/0119-the-worlds-ticks-blocks-and-log.md))
- **The reader remembers, the world does not.** Who follows changes keeps `World::tick` as it reads, then asks what came,
  changed or left since (`World::changed`, `World::removed`, `World::destroyed`). Each reads at its own pace, sees each
  write once, and shares nothing with the others. ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md),
  [ADR-0119](../../adr/0119-the-worlds-ticks-blocks-and-log.md))
- **A reader too late reads all again.** The logs of what left are bounded: one that forgot some of what a reader missed
  gives `None`, and the reader reads the whole world. ([ADR-0119](../../adr/0119-the-worlds-ticks-blocks-and-log.md))
- **A list of the entities** is made again only when `World::structure` moves: an entity spawned, destroyed or given
  another parent. A rename moves `World::names` alone, and the list then reads again the names that changed.
  ([ADR-0167](../../adr/0167-the-hierarchy.md))

### A world copied, or read by pages

- **`World::copy`** gives another world that holds all that this one does, under the same handles, identities and ticks,
  without going through a save. A field added to `World` without saying how it is copied does not compile.
  ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md),
  [ADR-0377](../../adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md))
- **Each world has a number,** `World::number`, that the process never gives twice. A list read by pages holds it: once
  another world took the first one's place, as when a level is opened, the next page is refused and the list
  [starts again](../uwui/agent-protocol.md), rather than mix the two.
  ([ADR-0260](../../adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md))
- **A page of entities starts after a slot's number.** `World::entities_after` gives the empty slots too: the page costs
  what it reads, the empty ones counted in its bound, and the next does not read them again.
  ([ADR-0263](../../adr/0263-the-cursor-of-elements-anchored-on-its-next-sibling-what-a-list-may-skip-the-slots-read.md))

## Decided, not built

- **A query's order** will be that of one storage, of the first type that it names, at
  [M7.2b2](../../stage-7.md#m72b2--the-same-bits-on-every-system). It becomes part of the world's state: a copy keeps it,
  and nothing changes it while a [system](tasks.md#a-steps-systems) runs.
  ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **A system on several threads** will stamp all that it writes with one tick, given as it starts, at
  [M7.6](../../stage-7.md#what-follows-cut-when-it-begins). Deferred changes and single writes keep a tick each,
  and a reader still sees each write once. The transforms to compute again are listed for each block of the system's loop,
  the lists joined in the blocks' order.
  ([ADR-0365](../../adr/0365-systems-in-the-order-written-each-loop-on-every-core.md))
- **Hooks and messages,** at M7.6, designed with their first users: physics, sound, the events of games. A hook belongs to
  a component type, and is called when a component is added or removed and when an entity is destroyed; it changes the
  world through the [deferred changes](tasks.md#a-steps-systems) alone. Messages are kept, then read at fixed phases of a
  frame. Nothing of them is public before.
  ([ADR-0108](../../adr/0108-what-the-world-knows-of-its-changes.md))

## See also

- [Transforms and the hierarchy](transforms.md)
- [What the world draws](world-draws.md): assets by their IDs, never the GPU's objects
- [What a save holds](saves.md)
- [A simulation and a presentation](simulation.md): when the world may change, a run copied and put back
