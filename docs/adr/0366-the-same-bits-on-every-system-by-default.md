# 0366. The same bits on every system, by default

- Status: Accepted; supersedes in part [0208](0208-the-engines-promises-and-systems.md) (one
  simulation, parallel and deterministic: its three levels)
- Date: 2026-12-25

## Context

[ADR-0208](0208-the-engines-promises-and-systems.md) promises the same bits on one build and one
platform, and makes them across platforms an option, for fear of its cost.

M7.0c ran the trial's six scenes on GitHub's machines, on Windows, on macOS on ARM, and on Linux on
x86-64 and on ARM ([figures](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#m70c-the-same-bits-on-four-systems-hosted-machines)):

- with each system's functions of mathematics, no two systems agree;
- with one crate's functions, and vectors by plain arithmetic, every hash is the same on the four, on
  one thread and on four, by Jolt as by Rapier;
- with the vector instructions of `glam`, ARM parts from x86-64.

## Decision

The owner's decision of 2026-12-25; the means are the design session's.

**One version of a game gives the same bits on every system, for every game, without its asking.**
There is no option: one mode to write, to test and to replay. Work whose order is free runs in the phases of the
image alone, never in the simulation.

**The engine keeps its own functions of mathematics** for a simulation, sine to power, in its
repository, with golden hashes that CI compares on each system. Its vectors and rotations use plain
arithmetic, or instructions whose results those hashes prove equal. No multiply and add is contracted
into one operation unless written so.

**What would break it is refused:**

- by a lint, in a simulation's code: the system's functions of mathematics, `glam`'s that call them,
  a loop over a `HashMap`, a clock, the system's randomness;
- by the pool: its threads all run under the same floating-point flags;
- by the build: one set of the physics library's options for every system, and one floor of
  processor on x86-64, named by the milestone that binds the library.

**CI proves it:** one recording, one hash a step, compared between Linux and Windows at each push that
touches it, and with macOS once a game runs there.

**Randomness is a function, never a shared generator.** A draw is made from the run's seed and a key
that the game gives, by default the use's name, the step, the entity's identity and the draw's rank in
that use, never its handle: a blow and a drop drawn for one entity in one step are two draws. A street
uses its place, a try among thousands its number. The order of threads cannot matter. Online, a draw
whose result a player must not foresee uses a second seed, which the server alone holds.

**An identity drawn at random is drawn outside the run,** by who sends the command that holds it, as the
editor does for what a person creates; so that a run again finds the same. What a step creates is
numbered ([ADR-0365](0365-systems-in-the-order-written-each-loop-on-every-core.md)).

**Before anything rests on it, its cost is measured on a quiet machine:** the engine's functions
against the system's, plain arithmetic against `glam`'s instructions, on a step of the trial's large
world. The owner decides again if it is too high.

## Alternatives considered

- **An option, off by default,** as ADR-0208 had it: a game without the need pays nothing. But two
  ways of computing to keep and to test, and a game that asks late finds months of code to correct.
- **One system alone:** the fastest. But no play by inputs alone between Windows and macOS, and a
  player's fault that cannot always be replayed.
- **The system's functions, with results rounded:** a rounding only moves the place where two results
  part.

## Consequences

- A fault recorded on a player's machine replays on a developer's, whatever the two systems.
- Fighting games, strategy in lockstep, proven times and grounds made from a seed need nothing more.
- The rules of a game use the engine's functions too.
- Physics runs in its deterministic mode: 2 to 5 % of a large step with Jolt in the trial, some 8 %
  by its authors.

## Validation and reconsideration

Verified: the hashes, on hosted machines, over 600 steps of six scenes. Not verified: the cost of the
engine's mathematics; a processor without AVX2; an ARM machine beside those two. Reconsidered if that
cost exceeds a tenth of a large step.
