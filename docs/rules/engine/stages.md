# The engine's stages and releases still to come

Concerns: `docs/ROADMAP.md`, `docs/PLAN.md`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

In which order the engine's stages run, what each waits for, which release each gives, and how something new enters one. The
[roadmap](../../ROADMAP.md#stages) holds each stage's goal, contents and end; [`plan/`](../../plan), a file for each milestone to
come. A *stage* ends with a release or an exit that is judged; a *milestone* is a change of a stage, checked whole. uwui has [stages of its own](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/stages.md), numbered apart: one is
always called "uwui's" here.

## Changing the roadmap

- **A stage keeps its number,** which documents and ADRs cite. One that is added, or cut out of another, takes a letter; the
  number alone then means all its parts: Stage 10 is 10a and 10b. ([ADR-0052](../../adr/0052-amend-roadmap-before-0-1.md))
- **The roadmap holds needs, not designs.** A need is written into the stage that builds the system it extends; that stage's
  design session chooses how. No list of techniques is kept: it would be out of date before its stage.
  ([ADR-0330](../../adr/0330-reflections-materials-models-motion-vectors-and-haptics-written-into-the-roadmap.md),
  [ADR-0331](../../adr/0331-local-play-2d-levels-cameras-video-and-what-a-shipped-game-needs-written-into-the-roadmap.md))
- **A stage builds nothing ahead for another,** and blocks nothing that the roadmap's [horizon](../../ROADMAP.md#horizon) holds.
  A need moves when one of the [games that lead the stages](aims.md) asks for it sooner.
  ([ADR-0350](../../adr/0350-what-the-genres-ask-written-into-the-roadmap.md),
  [ADR-0352](../../adr/0352-the-needs-that-no-stage-served-found-by-the-minutes-of-play.md))
- **The branch of a prototype thrown away stays** while the measurements link to its code, never merged. Its deletion waits for the owner's go:
  [the plan](../../PLAN.md#waiting-for-the-owner) lists those that wait.
  ([ADR-0242](../../adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md))
- **An older text that says "uwui's first stage"** means the stage where [uwui's
  roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages) puts that work, and Stage 1 where it says nothing.
  ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **Configuration files and a virtual filesystem** belong to no stage: each comes when one needs it. Meanwhile a game reads its
  cooked data from a directory. ([ADR-0068](../../adr/0068-stage-4-in-two-halves.md))
- **Stage 7's milestones are cut when each begins,** since what is cut far ahead is cut again. Until then, its file
  in [`plan/`](../../plan) gives its goal, its test game and its parts.
  ([ADR-0373](../../adr/0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md))
- **Planning Stage 8, or a later one up to 10b, weighs what the audit of version 0.4 left to it:** the list that ends ADR-0097,
  none of it decided. ([ADR-0097](../../adr/0097-an-audit-pass-and-a-foundations-pass-before-stage-6.md))

## Releases

- **What each release holds:** 0.7, Stages 6c and 6d; 0.8, Stage 7; 0.9, Stages 7b and 8; 0.10, Stage 9a; 0.11, Stage 9b; 0.12,
  Stages 9c and 10a; 0.13, Stage 10b; 0.14, then 1.0, Stage 11. Stage 6e has none.
  ([ADR-0131](../../adr/0131-stage-6b-and-stage-6c.md), [ADR-0194](../../adr/0194-stage-6d-uwui-leaving-the-engine.md),
  [ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md), [the release map](../../ROADMAP.md#release-map))
- **0.7 comes out when Stage 6c ends, 0.8 when Stage 7 does, never before 0.7.** A system unfinished at 0.7 stays marked
  experimental. ([ADR-0345](../../adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md))

## Not built yet

### The order, up to 0.8

- **The [shader's three layers](materials.md) are designed after physics,** before anything is skinned, but for the surface's (owner, 2026-12-30): its layers of matter
  come beside physics, at [M7.5d1](../../plan/m7.5d1.md), before [the test game](test-game-open-world-art.md)'s pieces wear each in its own way.
  ([ADR-0373](../../adr/0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md))
- **Physics comes before the rest of Stage 7 (owner, 2026-12-29):** the engine's mathematics, then [physics written here](physics.md), step by step, and in
  a game as each step allows. Clips, sound, gamepads, cameras, recordings and the trace wait for it; the editor's track does not, nor does what gives games their
  place, below. Refused: physics on a track of its own beside them, which brings 0.8 sooner; and 0.8 without joints.
- **Beside its first steps, the test game `games/open-world` takes the place of *Hunna Wood*, the sample game (2026-12-29).** It is the first item of Stage 6e,
  which measures the market, and comes before Stage 7's systems: none is written in a game that leaves.
  [Its rules and its place](test-game-open-world.md), there since 2026-12-30, are enough to receive them; *Hunna Wood* leaves once the place is finished (owner, 2026-12-30). After physics, they follow in this order:
  the trace, which shows where time goes; the step on every core, the save's file, copies of a run; named actions and gamepads;
  cameras; animation; sound; then what draws an interface, several players, steering wheels, the comparison with Unreal
  and the audit.
  ([ADR-0373](../../adr/0373-stage-7s-order-its-beginning-cut-the-rest-when-it-starts.md))
- **[The engine's own GPU backends](../../plan/n.md) go beside physics (owner, 2026-12-31).** Best before [the step](../../plan/m7.6.md), which touches the same code: the agents' advice.
- **The editor's new look and its panels still to come, those of the engine's systems among them, wait for [the engine's
  port](following.md)** onto a later uwui, and so does 0.7. The port waits for Pluto, the owner's client for driving agents, to
  run on uwui on the desktop, on Android phones and on the web, and for [the engine's own GPU backends](gpu-backends.md). The rest
  of Stages 6c and 7 goes on meanwhile.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **Games' interfaces wait for uwui's Stage 2,** which follows that port, and so does the end of Stage 7. The engine never waits
  for uwui's 1.0: a test game's HUD and pause menu, driven by a gamepad, run before it freezes uwui's API.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md),
  [ADR-0345](../../adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md))

### Stage 6c, the editor

- **It ends when a level of the game is built, saved and reloaded entirely in the editor,** with undo and redo on every operation,
  and the editor uses no private API of the engine. This is judged as the owner rehearses it by hand at [Checkpoint
  B](../../plan/checkpoint-b.md), on the game's real level, moved onto a kit of prefabs.
  ([ADR-0131](../../adr/0131-stage-6b-and-stage-6c.md), [ADR-0155](../../adr/0155-the-editors-design.md))
- **Panels dragged to dock** come last, and may move to Stage 11 if the stage runs long, on the owner's decision.
  ([ADR-0155](../../adr/0155-the-editors-design.md))

### What Stage 7's designs leave room for

- **Several players on one machine,** from the start of the design of input and views; and output to devices, as a gamepad's
  vibrations.
  ([ADR-0331](../../adr/0331-local-play-2d-levels-cameras-video-and-what-a-shipped-game-needs-written-into-the-roadmap.md),
  [ADR-0330](../../adr/0330-reflections-materials-models-motion-vectors-and-haptics-written-into-the-roadmap.md))
- **A car whose bodywork will bend,** at Stage 10a. Until then, a car stays whole.
  ([ADR-0352](../../adr/0352-the-needs-that-no-stage-served-found-by-the-minutes-of-play.md))
- **Rays and segments tested against the world** come with physics: what stops a line of sight is a collision shape, not what is
  drawn. Until then, a game tests its own shapes. ([ADR-0057](../../adr/0057-what-the-first-game-asks-of-the-next-stages.md))

### After Stage 7

- **Stage 7b comes right after it, before Stage 8:** a free public demo of [the 2D test game](aims.md), short, finished, installed
  and updated as a game sold is. Its tools come forward from Stages 9a and 9b.
  ([ADR-0346](../../adr/0346-three-games-lead-realistic-in-two-views-stylised-action-2d-a-minute-of-play-for-the-others.md))
- **Stages 9a, 9b, 10a and 10b are split when they are planned,** the first three as the roadmap says, 10b in two halves. 9b
  begins with the chain of production, so that the first game sold does not wait for the rest.
  ([ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md), [ADR-0098](../../adr/0098-the-games-the-engine-aims-at.md))
- **Packages and updates, at Stage 9b, are one tool for games and applications:** patches that download only what changed,
  expansions as packages added to an installed game. ([ADR-0100](../../adr/0100-updates-of-shipped-games.md),
  [ADR-0173](../../adr/0173-the-platforms-of-applications.md))
- **Stage 9c keeps what the engine's own GPU backends open,** as several queues and upscalers. The backends come
  sooner, before the port. ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **The C ABI and the C++ SDK wait for Stage 11,** derived from an API that the editor and the game will have proven.
  ([ADR-0097](../../adr/0097-an-audit-pass-and-a-foundations-pass-before-stage-6.md))

## See also

- [What SlimeEngine is for, and the games that lead it](aims.md): what each stage is planned against; why networking waits
- [Audits, releases and the radar](audits.md): how a stage ends
- [The engine measured against the market](market.md): Stage 6e's tools, which come before Stage 7's criteria are judged; what
  ends a stage that touches rendering
