# Physics

Concerns: `docs/minutes-of-play.md`, `games/hunnawood`

How bodies will fall, collide and carry each other: the engine's own library, `slime-physics`, what judges it, and what a
game may ask. Nothing of it is built: today a game works out its own collisions. It is written in [five steps](../../plan/m7.5a.md),
M7.5a, and enters games with [M7.8](../../plan/m7.8.md).

## Not built yet

### The library

- **The engine writes it, from now on (owner, 2026-12-29),** for every game, 2D ones included. Refused: Jolt, a library in C++
  chosen on 2026-12-25 ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md)), which was recommended again,
  its large step to be measured once more; and Jolt first, ours later, since cars, walkers and blows would then be tuned twice.
- **`slime-physics` holds it,** on the engine's mathematics and its [pool of tasks](tasks.md) alone: it knows neither the world, nor the
  renderer. A server and a test run it.
- **Positions are in double precision, and [the bits the same on every system](tasks.md#the-same-bits-on-every-system),** on one
  thread as on sixteen. [One floor of processor](tiers.md#not-built-yet) on `x86-64`.
  ([ADR-0366](../../adr/0366-the-same-bits-on-every-system-by-default.md))
- **Its state can be copied, put back and run on to the same bits,** contacts included. No file holds that state.
  ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **What no library tried can do is designed in from the first step:** a time and a "down" of a body's own, blows between bodies of
  unlike times, walls shared with a second world and held once.
- **Others' code may be read, and is not copied.** Jolt and Box3D are under the MIT licence: a method learnt there is named in a comment; a line
  copied would keep its licence.

### What judges it

No official suite of tests was found for physics. So, all four (owner):

- **What calculation gives exactly:** a fall, a bounce, a slope, a spinning body whose axis turns, momentum and energy kept.
- **The questions of [the trial of 2026-12-25](../../measurements.md#the-questions),** with its limits, those included that Jolt and Rapier missed.
- **Jolt beside it, as a reference that enters no program:** the same scenes, in a workspace apart, for steadiness and for time. The
  owner sees the figures at the end of each step.
- **The faults that Jolt and others have corrected,** read in their notes and their issues, each made a test here: the rare cases that only
  years of games find, the main risk of this choice.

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

- **The same question gets the same answers in the same order,** from one run to the next and on every system. A search by boxes alone,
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

### Its figures

- **They are in the [quality bar](../../quality-bar.md#budgets).** M7.5a measures them, and [may tighten one, never
  loosen it](promises.md#every-system). In the trial, Jolt held the count of bodies of the handheld tier alone: what ours still
  misses is worked on, then put to the owner.
  ([ADR-0372](../../adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md))

## See also

- [What the engine writes itself](independence.md), and what proves it
- [The task pool](tasks.md): physics' place among the systems of a step
- [What a save holds](saves.md#not-built-yet): a loose body's place and speed
- [Characters](characters.md): the units, and what a surface is made of
