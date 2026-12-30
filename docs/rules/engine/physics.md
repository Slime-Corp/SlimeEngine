# Physics

Concerns: `crates/slime-physics`, `docs/minutes-of-play.md`, `games/hunnawood`

How bodies fall, collide and carry each other: the engine's own library, [`slime-physics`](../../../crates/slime-physics/README.md), what
judges it, and what a game may ask. It is written in [five steps](../../plan/m7.5a.md), M7.5a, and enters games with
[M7.8](../../plan/m7.8.md): until then a game works out its own collisions.

## The library

- **The engine writes it (owner, 2026-12-29),** for every game, 2D ones included. Refused: Jolt, a library in C++
  chosen on 2026-12-25 ([ADR-0369](../../adr/0369-jolt-for-physics-behind-the-engines-own-layer.md)), which was recommended again,
  its large step to be measured once more; and Jolt first, ours later, since cars, walkers and blows would then be tuned twice.
- **It stands on the engine's mathematics and its [pool of tasks](tasks.md) alone:** it knows neither the world, nor the
  renderer. A server and a test run it.
- **Others' code may be read, and is not copied.** Jolt and Box3D are under the MIT licence: a method learnt there is named in a comment; a line
  copied would keep its licence.

## The same bits, put back too

- **A step gives [the same bits on every system](tasks.md#the-same-bits-on-every-system)** and in every build.
  Checked by `tests/golden.rs`.
- **A world is a state and a scratch.** The state is all that the next step depends on, what holds the contacts included; a copy takes it
  whole. No step reads what another left in the scratch. A field forgotten by the copy or by the hash does not compile;
  one put in the scratch by mistake fails `tests/copies.rs`.
- **Contacts are taken in the order of their bodies' slots,** the places that last as long as a body, never in that of a tree. Each point keeps its place
  from one step to the next: a pile whose points change order shakes.
- **No file holds a state.** ([ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))

## Where bodies are

- **Positions are in double precision, on a grid of 2⁻¹⁹ m, some 2 µm.** The difference of two is then exact, and a heap falls to the same
  bits 100 km away. What the grid leaves of a move is kept for the next, or a slow body would never leave its place. Refused:
  positions left free, whose roundings differ from place to place.
- **Walls are apart from worlds,** given to each step: several worlds share them, held once, and a copy leaves them out.
- **A contact holds its own idea of the masses that it parts:** a time of a body's own will change them there. A "down" of its own will replace
  the world's in `src/step.rs` and `src/near.rs`, which take for granted that two bodies are pulled alike.

## On every core

- **The count of threads changes no bit.** A step is cut in blocks whose size never follows it; a block writes what no other of its time reads or writes;
  what several found is put together in the blocks' order, or sorted. Checked by `tests/threads.rs`, on 1, 2, 4, 8 and 16 threads.
- **The solver is cut by colours,** groups of contacts that share no body, solved one group after the other, each on every core. Refused: by islands, the heaps that
  nothing links, each on one thread: a single great heap would then be solved by one thread alone.
- **What a heap does follows nothing that falls elsewhere,** even when eight contacts that have nothing in common are solved at once: each of the eight keeps to its own passes. A body run
  again alone will rest on it. Checked by `tests/calculated.rs`.

## What holds a pile

- **Contacts are damped springs, solved once in each of eight sub-steps.** The loss that this gives to pushes is what stills a pile. Refused, each tried:
  hard contacts, under which a pile of five never rests; four sub-steps of two passes, which cost as much and shake sooner; contacts taken one way
  then the other, which throws a pile down.
- **A pile sinks a little for it:** 0.04 mm for each crate borne, twice that between two crates; the top of ten goes down by 3.9 mm.
- **Friction goes back slowly to what it usually is,** or a pile sways for minutes; faster, a crate creeps down slopes.
- **A blow is given back at the speed foreseen for the whole contact,** never corner by corner, which would turn a crate that lands almost flat.

- **A body turns by steps that keep its energy,** touched or not, and its momentum when nothing touches it (`Turning`, `src/step.rs`). Refused: one spin for the whole step, which threw long beams away. Checked by `tests/long.rs`.
- **Two boxes that overlap by less than 2 mm along two directions do not touch:** a crate slides over the next slab of its floor, [nearly always](../../debt.md#physics).

## Not built yet

- **What no library tried can do is designed in from the first step:** a time and a "down" of a body's own, blows between bodies of
  unlike times.

### What judges it

No official suite of tests was found for physics. So, all four (owner):

- **What calculation gives exactly:** a fall, a bounce, a slope, a spinning body whose axis turns, momentum and energy kept.
- **The questions of [the trial of 2026-12-25](../../measurements.md#the-questions),** with its limits, those included that Jolt and Rapier missed.
- **Jolt beside it, as a reference that enters no program:** the same scenes, in a workspace apart, `crates/slime-physics/reference`, for steadiness and for time. The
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
