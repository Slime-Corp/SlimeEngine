# 0369. Jolt for physics, behind the engine's own layer

- Status: Accepted
- Date: 2026-12-25

## Context

The physics library was to be chosen against vehicles, walking in a moving vehicle, 2D, bodies driven
by physics, worlds in double precision and a simulation that runs the same way twice
([ADR-0098](0098-the-games-the-engine-aims-at.md)), on a trial
([ADR-0345](0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)).

M7.0b's trial asked the same questions of Rapier 0.36.1 and Jolt 5.7.0
([figures](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#m70b-the-trial-of-physics-and-of-the-worlds-copies-ryzen-7-7800x3d)).
Most of its times were taken on a busy machine; the choice does not turn on them.

| | Jolt | Rapier |
|---|---|---|
| Language, licence | C++, MIT | Rust, Apache-2.0 |
| Three metres walked on a truck that turns, off by | 0.8 cm | 3.5 cm; 16 cm in double precision |
| A large step, one thread; four, at worst; the limit 1,330 µs | 3,189; 1,460 | 1,887; 1,286 |
| A small step and its copy | 51 µs | 77 µs |
| A copy's memory, small and large | 15 kB, 1.4 MB | 118 kB, 30 MB |
| Double precision costs a large step | nothing that shows | 21 % |
| A step in 2D | 219 µs | 69 µs |
| A car that strikes at 68 m/s enters a wall 1 m thick by | 0.20 m; 0.02 m simulated by the library | 0.01 m; 0.02 m |
| Commits of a year by one person | 80 % | 91 % |

- Each car struck the wall turned another way, in one run: the row tells no lead, but that the engine's
  own car needs care on Jolt.
- Jolt ships in large 3D games, and is the default of a widely used open engine for new 3D projects. No
  list of large games shipped with Rapier was found; the goals that its authors publish for 2026 are
  robotics and the GPU, and they name known faults of its jointed bodies.
- In double precision, Jolt 5.7.0 loses rays far from the origin: on M7.0c's run, none up to 1,000 km,
  5 % of slanted ones from 10,000 km, three in four at 10 million km. At commit `cdd8a157201f` of
  2026-12-24, none is lost. That commit also corrects a result that could change from run to run.

## Decision

The owner's decision of 2026-12-25: **Jolt.**

- **At a commit that holds those corrections,** or at the release that follows 5.7.0. Its sources are
  taken at an exact version, checked, their licence kept.
- **One build of it:** positions in double precision, its mode of the same bits on every system, one
  floor of processor, for every game, 2D ones included
  ([ADR-0366](0366-the-same-bits-on-every-system-by-default.md)).
- **Seen by one crate alone, `slime-physics`,** through a thin layer of C++ of the engine's own. The
  bindings published are weeks or months old. No type of Jolt's leaves the crate, no file holds its
  state. It runs on the engine's pool.
- **What gives a game its character is our own code, not Jolt's,** in the engine or in an official
  module ([ADR-0348](0348-the-engine-its-official-modules-and-the-game.md)): the car, its tyres and
  engine, on rays; the person who walks, by casts; one body's own time and pull; blows between two
  times; zones; the order in which contacts and answers are given; what is saved of motion; in 2D, the
  hero's box, on whole pixels.
- **Bodies for the image alone,** casings and rubble, live in a second world of physics against the
  same walls, their number by tier; no rule reads them. Shapes are shared, but the second world holds its
  own record of each wall: 8.9 MB for 18,000.
- **Jolt's search by boxes alone may give other answers from one run to the next,** not another order
  alone, since the boxes widen as bodies move: a simulation uses its exact queries, sorted.
- **What the engine expects of physics is written as its own tests,** on `slime-physics`. They judge a
  new version of Jolt, and would judge another library. A second one is never kept beside.

## Alternatives considered

- **Rapier:** Rust alone, simpler to build and to debug, faster on one thread and in 2D, and its copy
  forgets nothing. It loses on the hard cases above, on its copies' weight and on its users.
- **A library of the engine's own:** one language, data shared with the world, a body's own time inside
  the solver. But a player would see little of it: the methods would be the same, Jolt is hard to beat
  on speed, and the strange cases already corrected in shipped games would all be met again, then kept
  for ever. The parts named above, and tests of the engine's own, leave the door open for a piece that
  a game outgrows.
- **Box3D:** its author calls it an alpha. **PhysX:** the same bits on one platform alone.

## Consequences

- C++ enters every build: 14 to 32 s on five threads from nothing, measured on a loaded machine. The
  job `windows` of CI is already near its 20 minutes; Clippy for Windows, run on Linux, compiles no
  C++. Both are answered by the milestone that binds the library, which puts the dependencies of the
  build to the owner.
- `slime-physics` calls C++, hence holds `unsafe` code, kept to that layer: foreign interfaces are what
  [ADR-0005](0005-lints-and-unsafe-policy.md) allows it for.
- The trial's large step, at 2,000 bodies in motion, is over the engine's figure on four cores and on
  eight threads, hence 900 for a game that supports the handheld tier
  ([ADR-0372](0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md)).
- The engine's own car entered a wall by 0.20 m, where the quality bar has nothing pass through 10 cm:
  it is swept, or checked at each of its sub-steps, by the milestone that builds it.
- One person holds most of Jolt: its licence lets the engine keep and correct a copy.
- Its API changes at each release; one crate follows.

## Validation and reconsideration

Verified: both libraries' answers on one machine, their hashes on four systems, the rays. Not verified:
the large step on a quiet machine; double precision timed on several threads; ten crates piled awake; a
wall of 10 cm; a build of Jolt for a console; any place past 10 million km from the origin, beyond which
a game gives each place an origin of its own. Reconsidered if Jolt is no longer kept up, or if a leading
game's step misses its figure once the engine's own work is measured.
