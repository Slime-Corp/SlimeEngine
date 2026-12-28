# Physics

Concerns: `docs/minutes-of-play.md`, `games/hunnawood`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

How bodies will fall, collide and carry each other: the library that the engine uses, what it writes itself, and what a
game may ask. Nothing of it is built: today a game works out its own collisions. It comes in a crate of its own,
`slime-physics`: first [the layer over the library](../../plan/m7.5a.md), M7.5a, then
[physics in a game](../../plan/m7.6.md), M7.8.

## Not built yet

### The library

- **It is Jolt,** a physics library in C++, under the MIT licence, for every game, 2D ones included. A second one is never
  kept beside it. ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md))
- **`slime-physics` alone sees it,** through a thin layer of C++ of the engine's own, not a published binding. No type of
  Jolt's leaves the crate, and no file holds its state. It runs on the engine's [pool of tasks](tasks.md). The crate's
  `unsafe` code stays in that layer. ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md))
- **Its version is exact, and holds two corrections:** rays lost far from the origin, and a result that could change from
  run to run. That is commit `cdd8a157201f`, or the release that follows 5.7.0. Its sources are checked, and their licence
  kept. ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md))
- **There is one build of it:** positions in double precision, [the same bits on every
  system](tasks.md#the-same-bits-on-every-system), the same options everywhere, and one floor of processor on x86-64, which
  M7.5a names. ([ADR-0366](../../adr/0366-the-same-bits-on-every-system-by-default.md),
  [ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md))
- **What the engine expects of physics is written as its own tests,** on `slime-physics`. They judge each new version of
  Jolt, and would judge another library.
  ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md))

### What the engine writes itself

- **What gives a game its character is the engine's own code, not Jolt's,** in the engine or in an official module, an
  optional crate:
  - the car, its tyres and its engine, on *rays*, lines cast to find what they meet;
  - the person who walks, by *casts*, shapes moved through the world to see what they would meet;
  - [one body's own time and pull](time.md#faster-slower-alone), and blows between two bodies of unlike times;
  - zones;
  - the order in which contacts and answers are given;
  - what is saved of motion;
  - in 2D, the hero's box, on whole pixels.

  ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md))
- **The car is swept along its way, or checked at each of its sub-steps,** so that a wall stops it. In [the trial
  of physics libraries](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-7.md#m70b--the-trial), it entered one by 20 cm, where the quality bar lets nothing pass
  through a wall of 10 cm.
  ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md))

### What a game may ask

- **A simulation uses the exact queries, and sorts their answers.** Jolt's search by boxes alone may give other answers
  from one run to the next, not another order alone: the boxes widen as bodies move.
  ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md))
- **Shapes that bodies strike can be made, changed and removed** while a game runs.
  ([ADR-0352](../../adr/0352-the-needs-that-no-stage-served-found-by-the-minutes-of-play.md))
- **A game has the same count of bodies on every machine,** that of the lowest [hardware tier](tiers.md) it supports: no
  step reads the tier. ([ADR-0372](../../adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md))
- **Bodies for the image alone,** casings and rubble, live in a second world of physics, against the same walls. No rule
  of the game reads them, so their number, and theirs alone, follows the tier.
  ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md),
  [ADR-0372](../../adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md))
- **Past 10 million kilometres from the origin,** which nothing has tried, a game gives each place an origin of its own.
  ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md))

### Its figures

- **They are in the [quality bar](../../quality-bar.md#budgets).** M7.5a measures them again, and [may tighten one, never
  loosen it](promises.md#every-system). The trial held the count of bodies of the handheld tier alone: what is still missed
  is worked on, then put to the owner.
  ([ADR-0372](../../adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md))

## See also

- [The task pool](tasks.md): physics' place among the systems of a step
- [What a save holds](saves.md#not-built-yet): a loose body's place and speed
- [Characters](characters.md): the units, and what a surface is made of
