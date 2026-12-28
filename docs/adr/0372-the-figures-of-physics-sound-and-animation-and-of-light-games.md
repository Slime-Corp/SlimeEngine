# 0372. The figures of physics, sound and animation, and of light games

- Status: Accepted
- Date: 2026-12-25

## Context

[ADR-0215](0215-the-engine-measured-against-the-market.md) asks that each system's figures be set at
its stage's start, then judged against Unreal's on the scenes rebuilt alike. The survey of 2026-12-25
found no published figure of Unreal's physics or sound that can be compared. The quality bar sets no
frame for a 2D or a stylised game.

## Decision

The owner's decision of 2026-12-25. The [quality bar](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/ROADMAP.md#4-quality-bar) holds the figures;
in short:

- **Physics:** 1.1 ms of a large world's step, half of what the step may take, for some 900 bodies in
  motion on the handheld tier, 1,500 on the modest one and 2,000 on the high one, on four cores for the
  first and eight threads for the others; a small world's step and its copy in 0.3 ms; stacks that hold
  still awake; walls that nothing passes through; a person who walks on a truck without sliding.
- **Sound:** 64 voices placed among 500 for 5 % of a core, 20 ms from a step to the engine's output, no
  gap in an hour.
- **Animation:** 100 characters in 1 ms of a core, a planted foot that slides by less than 1 cm.
- **Light games:** 2D at 60 images a second on the minimal tier; stylised 3D at 60 on the handheld tier,
  120 on the modest one, 120 at 3840 × 2160 on the high one.
- **Hair, cloth and faces have no figure yet:** nothing found or measured stands under one. The milestone
  that builds each measures first, then puts one to the owner.

**A game holds the same count on every machine,** that of the lowest tier it supports: no step reads the
tier ([ADR-0364](0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)). Only the
bodies made for the image alone follow it.

Each is confirmed by its system's first milestone. It may be tightened then without asking; only the
owner loosens it. The lead over Unreal, four times less processor on the same scenes, stands beside
them (ADR-0215).

*Settled by the design session,* from the trial and the surveys:

- eight steps run again and the present one in 2.9 ms, which leaves room for the step run ahead
  ([ADR-0367](0367-the-time-of-a-game-its-fast-groups-one-bodys-and-what-is-drawn-between-two-steps.md));
  one body again alone, 0.09 ms a step; a car's sub-step, 13 µs alone and 7 among thirty others;
- loose bodies for the image alone: 250, 500 and 1,000 by tier, in a tenth of a frame, on every core;
- a sound never more than 45 ms before its image nor 60 ms after;
- a cooked clip within 0.1 mm of its source at the skin.

## Alternatives considered

- **Measure first, then set:** truer figures. But the temptation to call a target what is already had.
- **Twice the bodies:** more ambitious. But the trial already misses the counts kept, below, and a
  promise so far from any measure would rest on nothing.

## Consequences

- The counts of bodies are proportions of the trial's scene, not measures of a tier's machine. **The
  trial holds the first alone:** with 2,000 bodies, its step is over by 1.8 times usually and 2.2 at
  worst on four cores, by 1.3 and 1.5 on eight threads; by proportion, 908 and 1,350 bodies pass at
  worst. Those figures were taken on a quiet machine, before corrections that can only make Jolt faster.
  M7.5a measures again, on six cores too, which are the modest tier's; what is still missed is worked
  on, then put to the owner.
- 1,000 loose bodies are over at worst too, on eight threads, on a busy machine; 500 pass.
- The figure of sound depends on the codec: from one to another, 64 voices cost 1.6 to 6.9 % of a
  2009 processor's time in the manual of FMOD 2.03.16, a library of sound. The milestone of sound names it.
- A clip's error depends on its movement: the milestone of clips names the clips judged.
