# Plan

What is in progress, then what follows, in order. Each milestone to come has its file in [`plan/`](plan/), read alone, and deleted once it is done: what it alone says then goes to a
[page of rules](rules/README.md) or to [`debt.md`](debt.md) first. Direction beyond is in [`ROADMAP.md`](ROADMAP.md); the checks that wait for the owner, in
[`checks-by-hand.md`](checks-by-hand.md).

## The engine is paused

**No milestone of the engine is taken until it is planned again with the owner (owner, 2027-01-01).** The place modelled for the test game becomes part of a far larger one, which will ask more of the engine than this plan gives.

- M7.5a stops after M7.5a6, N after N9, and the rest of [what follows](#what-follows) waits. That a track's milestones follow one another without the owner is suspended.
- It is planned again once one finished piece of each kind exists: an object, a vehicle, a building, a ground, a plant. Their measured weight says what the engine must hold.
- The modelling, M7.4b and M7.4c, goes on outside the repository. A red `main` is still repaired, and a security advisory answered. uwui follows its own plan.

## In progress

[M7.5a](plan/m7.5a.md), the engine's physics: boxes that pile, then 2,000 of them on every core beside Jolt, are done since 2026-12-30:
[`slime-physics`](../crates/slime-physics/README.md). Its step 1, shapes and queries, is cut in eight milestones. The first five, M7.5a3, balls and capsules, M7.5a3b, [bodies of several shapes](rules/engine/physics-contacts.md#bodies-of-several-shapes), M7.5a4, [rays](rules/engine/physics-questions.md), M7.5a5, [grounds](rules/engine/physics-grounds.md), and M7.5a6, [hulls](rules/engine/physics-hulls.md), are done since 2027-01-01;
the sixth, M7.5a7, shapes moved and overlaps, is next once the pause ends.

M7.4a is done since 2026-12-30: [the first test game](rules/engine/test-game-open-world.md), [`games/open-world`](../games/open-world/README.md), is played in a whole place, whose look the owner accepted. M7.4b,
[one corner near to a photograph](plan/m7.4.md), was modelled that day, outside the repository, and accepted by the owner; the rest of the place follows in the same Blender file, all of it before the engine takes any (owner, 2026-12-31). **The other milestones no longer wait for it (owner, 2026-12-31).** What the place itself needs of the engine, as
[the surface's layers](plan/m7.5d1.md), is put to the owner once the place is modelled.

[N](plan/n.md), the engine's own GPU backends in wgpu's place, goes on beside it. Its fifteen steps have the owner's go since 2026-12-31, one after another. N1 is done since 2026-12-31: [a pass declares all that it uses](rules/engine/gpu-resources.md#drawing-and-reading-back). N2 is done that day too: [`slime-gfx` finds each misuse by itself](rules/engine/gpu-resources.md#what-fails-and-how), and one lock covers the submissions. N3 is done that day as well: [the shaders are compiled ahead](rules/engine/shaders.md), and wgpu draws from their WGSL. N4 is done that day too: [the order, the lifetimes and the memory](rules/engine/gpu-order.md), tested without a driver. N5 is done that day as well: [the engine's own Vulkan draws the sun's shadows](rules/engine/gpu-backends.md#vulkan-beside-wgpu), wgpu's bit for bit. N6 is done that day too: [textures, uploads and timers by the engine's own Vulkan](rules/engine/gpu-order.md), and [each of its calls on an open instance made to fail](rules/engine/gpu-backends.md#vulkan-beside-wgpu). N7 is done that day too: [all that is drawn without a window, by the engine's own Vulkan](rules/engine/gpu-backends.md#vulkan-beside-wgpu), alike to the bit on lavapipe. N8 is done that day as well: [windows, and a lost device put back, by the engine's own Vulkan](rules/engine/gpu-windows.md); a thousand losses in a row leave nothing. N9 is done that day too: [uwui draws on the engine's own Vulkan](rules/engine/gpu-backends.md#uwui-on-the-engines-vulkan), so that the editor and both games do, alike to the bit on lavapipe, and the tests on OpenGL are gone. **N10, which judges it on graphics cards, [waits for the owner](plan/n.md#the-steps):** their PC cool and quiet, their card, the Steam Deck.

K1 is done since 2026-12-30: [the engine shows a world](rules/engine/presentation.md), and a game says where it is seen from.

O1 is done since 2026-12-30: [each part of the editor's state has one owner](rules/engine/editor-state.md).

O2 is done since 2026-12-30: [each family of an agent's requests is answered in a file of its own](rules/engine/engine-families.md#every-request).

O3 is done since 2026-12-31: a windowed run's calls to its development channel are [tested in a compositor](rules/engine/compositors.md#the-checks-of-every-change).

M6c.Q4, fuzzing and crash reports, is done since 2027-01-01: [the readers of files are fuzzed](rules/engine/fuzzing.md), [the editor's journal loses no work](rules/engine/editor-recovery.md), and [a crash leaves a report, the hours of use counted](rules/engine/crash-reports.md).

I1, the engine's own small parts, is done since 2026-12-31, in three milestones: [the engine writes KTX2 files, makes the identifiers of assets, computes tangents and reads TOML](rules/engine/independence.md). What comes after it is in [the roadmap](ROADMAP.md#the-engines-own-parts).

M7.2b2a, the engine's mathematics, is done since 2026-12-29: [`slime-math`](../crates/slime-math/README.md) everywhere, glam gone.

Stage 6d is closed since 2026-12-29, by [its audit](audits/2026-12-29-stage-6d.md): uwui's Stage 1 may begin.

A session that takes a milestone writes it here, with its branch; one that stops half-way writes where it stands.

## What follows

The order from before the pause, which the new plan may change.

**The milestones of a track follow one another without the owner starting them (owner, 2026-12-31; suspended by [the pause](#the-engine-is-paused)):** the session that ends one marks the next as taken here, then launches it in a session of its own, and tells it this rule.
What waits for a decision of the owner's still waits, alone.

Two tracks side by side, a session each, and beside them [the GPU backends](plan/n.md), under way:

- The editor and its tools: nothing before [what waits for uwui](#what-waits-for-uwui); then what follows below.
- The runtime, [physics before the rest of Stage 7](rules/engine/stages.md#the-order-up-to-08), the owner's order of 2026-12-29:
  1. [M7.5a](plan/m7.5a.md), the engine's physics, in five steps, each put in games by [M7.8](plan/m7.8.md).
  2. Beside physics' first steps, what a game needs to receive it: [M7.2b2](plan/m7.2b2.md), the same bits
     on every system, on `games/open-world`; [M7.5d1](plan/m7.5d1.md), the surface's layers, which begins with a framing; then the rest of [M7.4](plan/m7.4.md), the place within budgets of its own and *Hunna Wood* gone.
     Meanwhile the whole place is modelled in Blender, before M7.5d1 and the rest of M7.4.
  3. Then [M7.2b3](plan/m7.2b3.md), recordings; [M7.3](plan/m7.3.md), what agents compare; [M7.6](plan/m7.6.md), the step; [M7.7](plan/m7.7.md), actions and gamepads; [M7.9](plan/m7.9.md),
     cameras; [M7.5b](plan/m7.5b.md), clips; [M7.5d](plan/m7.5d.md), the shader's three layers, a design session; [M7.10](plan/m7.10.md), animation; [M7.5c](plan/m7.5c.md), sound's
     importer and mixer; [M7.11](plan/m7.11.md), sound.

Beside any of these, each when a session is free and the owner starts it:

- [G1](plan/g1.md), the GPU measured by the owner's machine while it rests: before the large work on the image.
- Levels: [M6c.6a2b](plan/m6c.6a2b.md), some of a level's files; [M6c.6a3](plan/m6c.6a3.md), what the editor does not know; [M6c.M](plan/m6c.m.md), the merge tool.
- [T1](plan/t1.md), the tools ready for agents that write scripts; [M6c.Q3](plan/m6c.q3.md), the hierarchy's search.

## What waits for uwui

Each milestone of the editor's panels ends with an agent's session in `scripts/check.sh`, in a headless Yuna, and with image tests of the panels that it adds.

- **After the editor's port onto uwui,** itself after Pluto on its three platforms
  ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)): [M6c.Q2f](plan/m6c.q2f.md), unless its start decides otherwise, [M6c.L](plan/m6c.l.md), [M6c.5f](plan/m6c.5f.md),
  [M6c.6b](plan/m6c.6b.md), [M6c.7](plan/m6c.7.md), [Checkpoint B](plan/checkpoint-b.md), [M6c.8](plan/m6c.8.md), [M6c.Q5](plan/m6c.q5.md), then [M6c.9](plan/m6c.9.md), the release of 0.7;
  [M7.12](plan/m7.12.md), previews.
- **After uwui's Stage 2:** [M7.13](plan/m7.13.md), interfaces of games.
- **To end Stage 7:** [M7.14](plan/m7.14.md) devices, [M7.15](plan/m7.15.md) agents play, [M7.16](plan/m7.16.md) the stage judged. [M7.17](plan/m7.17.md), an agent in the editor, comes beside them, after 0.7.
- **After uwui's 1.0:** [M6d.7d3](https://github.com/Slime-Corp/uwui/blob/main/docs/plan/m6d.7d3.md) and [M6d.7d4](https://github.com/Slime-Corp/uwui/blob/main/docs/plan/m6d.7d4.md), the rest of macOS.

## Rules between sessions

- A track writes to the other's session before it touches a crate that the other works in, and one session at a time edits this file, `docs/ARCHITECTURE.md` and the workspace's `Cargo.toml`.
- One timed measure at a time, while no other session builds.
- The radar, what is new outside the project, is read next before 2027-02-28, or at the next stage's audit; last, on [2026-12-29](radar/2026-12-29.md), for uwui too.

## Waiting for the owner

- The [decisions left open](debt.md#decisions-left-open), each put when a milestone needs it.
- The [checks by hand](checks-by-hand.md).
