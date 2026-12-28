# 0345. The engine's runtime beside uwui's stages, its design and a trial first

- Status: Accepted; supersedes
  [0287](0287-the-simulations-contract-designed-at-stage-7-its-questions-written-now.md) and
  [0301](0301-the-engine-ported-at-the-end-of-each-of-uwuis-stages-its-wait-weighed-again-at-m6d10b.md);
  supersedes in part [0190](0190-uwuis-requirements.md) (Stages 6c and 7 waiting for uwui's 1.0) and
  [0220](0220-the-roadmap-reshaped-by-the-market.md) (when Stage 6e, the rest of Stage 6c and Stage 7
  run); superseded in part by
  [0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md) (which stage of uwui's each part of the engine waits for),
  [0368](0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md) (what a recording holds),
  [0373](0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md) (the order of the systems after uwui's move, and input's devices last) and
  [0399](0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md) (when the engine is ported to uwui's stages)
- Date: 2026-12-24

## Context

Physics, animation, sound and the simulation on every core waited for uwui's 1.0, then for
Stage 6e and the rest of Stage 6c. uwui's road to its 1.0 has no bound.

- Since 2026-12-24 as many tracks as can advance at once may run, against two at most when ADR-0301
  rejected the design of Stage 7 brought forward.
- A survey of what each kind of game asks (2026-12-24) found needs that the present step cannot
  hold: `slime-app` runs one rate for the whole world, a press belongs to a frame and not to a step,
  and animation comes after physics. A car is simulated 400 to 1 000 times a second.
- What costs dearly to redo is not a crate but the first file that names a bone, a body or a curve:
  before 1.0 any API may break, the user's data never
  ([ADR-0207](0207-what-slimeengine-is-to-become.md)).
- `Simulation::fixed_step` takes `&mut World`; `World::new_id` draws identities from the system's
  randomness; queries walk in no promised order; the engine gives no randomness of its own.

## Decision

The owner's decision of 2026-12-24. **The engine's runtime no longer waits for uwui's 1.0.** It
opens now, as Track D, in steps; [`stage-7.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-7.md) holds its milestones:

1. **Stage 7's design session,** which answers the questions below on a trial thrown away, before
   any system.
2. **The foundations that meet the other tracks least,** the few files that they share agreed
   first: a registry of the kinds of assets, and Stage 6c's M6c.6a, levels of several files.
3. **The simulation's host out of `slime-app`,** once M6d.9a3b and F1 are merged and before M6d.10a.
   If it is not merged when M6d.10a is ready, M6d.10a goes first and the host follows the move:
   Track D never holds back another track.
4. **From M6d.10a to M6d.12, which run alone,** new crates only, on their branch, nothing merged.
5. **After uwui's move,** `games/open-world` takes *Hunna Wood*'s place first, moved here from
   Stage 6e; then the step, physics with a car, cameras, animation with a walk, sound.
6. **Last,** input's devices, the systems' panels, games' interfaces, and Stage 6e's tools and
   figures, which Stage 7's criteria are judged by.

**What draws an interface waits for a stage of uwui's, never for its 1.0.** Games' interfaces, the
systems' panels and Stage 6c's milestones that add panels wait for the stage that delivers the
element's contract ([ADR-0294](0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md)),
focus driven by gamepads and drawing in the host's pass: none is written twice. Stage 6c's other
milestones run beside Stage 7. A test game's HUD and pause menu, driven by a gamepad, run before
uwui's 1.0 freezes its API.

**At the end of each of uwui's stages, a milestone of the engine moves its commit of uwui** to that
stage's last, ports the editor, the games and the examples to it, and takes the versions of wgpu,
accesskit and rmcp that uwui then uses. Between two stages' ends, the engine moves its commit only
for a fix that it needs. A port that outgrows a milestone is reported to the owner before it goes on.

**The simulation's contract answers,** before a system is written:

- how threads reach the world beside `fixed_step(&mut World)`; the queue of deferred changes; the
  order of iteration that queries promise; the rule of floating-point arithmetic; randomness seeded by
  the engine, identities included;
- the host without a window or a GPU, for the replay check in CI;
- several rates in one step: a group of systems that runs a fixed number of times within a step and
  meets the world at numbered points; slower work spread over steps, chosen by the simulation's
  state, never by the time measured;
- inputs as the engine's named actions, each with its step and its place in it;
- a copy of the world, taken and restored exactly, cheap enough to run several steps again within a
  frame, what is heard and seen keyed by step so that a step run again repeats neither;
- animation that moves bodies within the step; "down" set by the place; the world in `f64`;
- what a recording holds: inputs for tests, on one build; states for what players keep across versions.

**What files hold is settled with it:** identities, the skeleton, the names of curves, units. No
file holds a physics library's own snapshot.

**Until then, a simulation reads time from its context alone, never a clock, and no randomness of
the system,** as the rustdoc of `slime_app::Simulation` says.

## Alternatives considered

- **The order kept:** nothing to coordinate, but contracts open and no character moving for a time
  that nobody can bound.
- **The runtime begun after uwui's move:** no collision, but the questions that cost most answered
  last.
- **Every system begun at once:** something seen sooner, but the same files as two running tracks,
  and systems put in a game that leaves.
- **uwui paused:** two things half built.

## Consequences

- A fourth track to coordinate: it writes to a track before it touches its crates. Its plan has a
  file of its own, since [`PLAN.md`](../PLAN.md) is the file most sessions change.
- Timed trials run while the other tracks measure nothing.
- 0.7 ships when Stage 6c ends, 0.8 when Stage 7 does, never before 0.7; a system unfinished at 0.7
  stays marked experimental.
- D1, which writes the ADRs again by topics, finds these whole; if the design session ends after it,
  its ADRs follow D1's topics.

## Validation and reconsideration

Read in the code: the one rate and its eight steps a frame at most, `fixed_step`'s signature,
`World::new_id`. Read in published sources: the rates of driving simulations. Assumed: that a port at
a stage's end fits a milestone, and that the foundations' shared files can be agreed with the other
tracks.
Another decision is justified if the trial shows that one step cannot hold a fast group, if ports
outgrow a milestone twice, or if Track D holds back another track's milestone.
