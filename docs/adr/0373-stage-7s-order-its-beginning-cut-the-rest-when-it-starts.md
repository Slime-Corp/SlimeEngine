# 0373. Stage 7's order, its beginning cut, the rest when it starts

- Status: Accepted; supersedes in part
  [0345](0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md) (the order of
  the systems after uwui's move, and input's devices last); superseded in part by
  [0378](0378-the-simulations-host-in-a-crate-of-its-own-its-queue-bounded-an-editor-a-trait-apart.md) (M7.2b1 before uwui's move)
- Date: 2026-12-25

## Context

[ADR-0345](0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md) orders
Stage 7 in broad steps and leaves its cut to this design session. Stage 6d's six cards of 2026-11-09 had
become 54 milestones by 2026-12-25: what is cut far ahead is cut again.

## Decision

The owner's decision of 2026-12-25. **[`stage-7.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-7.md) holds the milestones.** Those that
come first are written whole; the others have their place, their goal, their test game and their parts,
and are cut when each begins.

After uwui's move, the order is:

1. `games/open-world` in *Hunna Wood*'s place;
2. the trace, which shows where time goes, then the step on every core, the save's file, copies;
3. named actions and gamepads, with `games/metroidvania` first: a hero who is a box, a room, a lift;
4. physics, then a person who walks and a car, in `games/open-world`;
5. cameras;
6. skeletons, clips, a walk, with `games/stylised` first; then performances and faces;
7. sound;
8. what draws an interface, several players, wheels, the comparison with Unreal, the audit, then 0.8.

**What stands alone is built during uwui's move,** in new crates on their branch: the layer over Jolt;
clips, their map and their blending; the importer of sound and its mixer; the engine's mathematics if
M7.2b2 has not built them, as its card says it. Beside them, the design of the shader's three layers.

**What changes from ADR-0345:** the trace comes first among the systems; gamepads leave the last part,
since a 2D game is played with one; the save's file comes before exact copies.

## Alternatives considered

- **Everything cut in detail now:** a whole view, but much of it false within months.
- **What is seen first:** physics, a person and sound before saves, cores and the trace. Something
  played sooner, but on a base taken up again.

## Consequences

- The end of the stage is less precise: some forty milestones is a guess.
- Every line of the roadmap's Stage 7 has its place in a table of `stage-7.md`, which a milestone keeps
  true when it is cut.
- A dependency for gamepads and one for sound are put to the owner by their milestones.
