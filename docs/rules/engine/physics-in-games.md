# Physics in games

Concerns: `crates/slime-physics`, `docs/minutes-of-play.md`, `games/hunnawood`

What stands above [the engine's physics](physics.md), and what a game may ask of it.

## Not built yet

[M7.8](../../plan/m7.8.md) puts physics in games; until then a game works out its own collisions.

### What stands above it

- **What gives a game its character is written above `slime-physics`,** in the engine or in an official module, an
  optional crate, so that a game can change it:
  - the car, its tyres and its engine, on *rays*, lines cast to find what they meet;
  - the person who walks, by *casts*, shapes moved through the world to see what they would meet;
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

- **The same question gets the same answers in the same order,** from one run to the next and on every system, as [a ray's do already](physics-questions.md). A search by boxes alone,
  whose answers follow how the boxes were widened, is not offered to a simulation.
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

## See also

- [Physics](physics.md): the library itself, what holds a pile, what judges it
- [Questions to physics](physics-questions.md): what a ray meets
- [Characters](characters.md): the units, and what a surface is made of
