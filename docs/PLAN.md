# Plan

What is in progress, then what follows, in order. Each milestone to come has its file in [`plan/`](plan/), read alone, and deleted once it is done: what it alone says then goes to a
[page of rules](rules/README.md) or to [`debt.md`](debt.md) first. Direction beyond is in [`ROADMAP.md`](ROADMAP.md); the checks that wait for the owner, in
[`checks-by-hand.md`](checks-by-hand.md).

## In progress

- **M6d.11a, [what the move of uwui needs](plan/m6d.11a.md),** taken on 2026-12-28, branch `m6d11a`, in three merges: `uwui-types` with input and times, and the
  agents' channel renamed; uwui's own colour; the editor's look out of uwui, the copies for the tests, and the check that builds uwui's crates alone.

A session that takes a milestone writes it here, with its branch; one that stops half-way writes where it stands.

## What follows

One after the other, the owner's order of 2026-12-28:

1. [M6d.11b](plan/m6d.11b.md): uwui's code moved to its own repository.
2. [M6d.10b](plan/m6d.10b.md): uwui's first stage cut into milestones, in its repository.
3. [M6d.12](plan/m6d.12.md): the audit that closes Stage 6d.

Then two tracks side by side, a session each:

- The editor and its tools: [O1](plan/o1.md), the editor's state cut by owner; [O2](plan/o2.md), the development channel, a file for each family.
- The runtime: [K1](plan/k1.md), a presentation given by the engine; [M7.4](plan/m7.4.md), `games/open-world` in *Hunna Wood*'s place; [M7.2b2](plan/m7.2b2.md), the same bits on every
  system; [M7.2b3](plan/m7.2b3.md), recordings; [M7.3](plan/m7.3.md), what agents compare; then Stage 7's systems, [M7.6](plan/m7.6.md) the step, [M7.7](plan/m7.7.md) actions and
  gamepads, [M7.8](plan/m7.8.md) physics, [M7.9](plan/m7.9.md) cameras, [M7.10](plan/m7.10.md) animation, [M7.11](plan/m7.11.md) sound.

Beside any of these, each when a session is free:

- Now, on their branches, nothing merged before the move ends: [M7.5a](plan/m7.5a.md) the layer over Jolt, [M7.5b](plan/m7.5b.md) clips, [M7.5c](plan/m7.5c.md) sound's importer and
  mixer. [M7.5d](plan/m7.5d.md), the shader's three layers, is a design session.
- Levels: [M6c.6a2b](plan/m6c.6a2b.md), some of a level's files; [M6c.6a3](plan/m6c.6a3.md), what the editor does not know; [M6c.M](plan/m6c.m.md), the merge tool.
- After the move: [T1](plan/t1.md), the tools ready for agents that write scripts; [M6c.Q3](plan/m6c.q3.md), the hierarchy's search; [M6c.Q4](plan/m6c.q4.md), fuzzing and crash reports.

## What waits for uwui

Each milestone of the editor's panels ends with an agent's session in `scripts/check.sh`, in a headless Yuna, and with image tests of the panels that it adds.

- **After the editor's port onto uwui,** itself after Pluto on its three platforms
  ([ADR-0399](adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)): [M6c.Q2f](plan/m6c.q2f.md), unless its start decides otherwise, [M6c.L](plan/m6c.l.md), [M6c.5f](plan/m6c.5f.md),
  [M6c.6b](plan/m6c.6b.md), [M6c.7](plan/m6c.7.md), [Checkpoint B](plan/checkpoint-b.md), [M6c.8](plan/m6c.8.md), [M6c.Q5](plan/m6c.q5.md), then [M6c.9](plan/m6c.9.md), the release of 0.7;
  [M7.12](plan/m7.12.md), previews.
- **After uwui's Stage 2:** [M7.13](plan/m7.13.md), interfaces of games.
- **To end Stage 7:** [M7.14](plan/m7.14.md) devices, [M7.15](plan/m7.15.md) agents play, [M7.16](plan/m7.16.md) the stage judged. [M7.17](plan/m7.17.md), an agent in the editor, comes beside them, after 0.7.
- **After uwui's 1.0:** [M6d.7d3](plan/m6d.7d3.md) and [M6d.7d4](plan/m6d.7d4.md), the rest of macOS.

## Rules between sessions

- A track writes to the other's session before it touches a crate that the other works in, and one session at a time edits this file, `docs/ARCHITECTURE.md` and the workspace's `Cargo.toml`.
- One timed measure at a time, while no other session builds.
- The radar, what is new outside the project, is read next before 2027-02-13, or before [M6d.12](plan/m6d.12.md) updates the dependencies; last, on [2026-12-13](radar/2026-12-13.md).

## Waiting for the owner

- Deleting the branches `m6d1b-bench`, `m6d4a-prototype` and `m6d5a-prototype`, the last two linked by measurements; `e1b-prototype`, run by the laptop. `e1c-prototype` goes with uwui.
- The [decisions left open](debt.md#decisions-left-open), each put when a milestone needs it.
- The [checks by hand](checks-by-hand.md).
