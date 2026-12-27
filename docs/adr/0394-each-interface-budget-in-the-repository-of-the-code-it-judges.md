# 0394. Each budget of the interface in the repository of the code that it judges

- Status: Accepted; superseded in part by
  [0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md) (what judges uwui's GPU time before its Stage 2)
- Date: 2026-12-26

## Context

Applications' budgets are in uwui's quality bar, the interface's others in the engine's
([ADR-0197](0197-uwuis-repository-public-from-now.md)), until M6d.10a decides their home. Once the code has
left, a session of uwui's that slows a list would not see it: the engine takes a new commit of uwui at the
end of each of its stages
([ADR-0345](0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)).

Two benchmarks that judge the interface's GPU time, `render.canvas` and `ui.draw.menu`, draw it over a view
that the engine's renderer draws, as
[ADR-0245](0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md) defines it. uwui names no
crate of the engine's, and has a scene of its own at its Stage 2 alone.

## Decision

The owner's decision of 2026-12-26. No figure changes.

**A budget lives in the repository whose code it judges;** the other links to it, without its figure.

| Budget | Its home |
|---|---|
| The interface's GPU time, on each tier | uwui |
| A frame of uwui's list of 100,000 rows | uwui |
| An answer of the channel for agents | uwui |
| An application: input to present, start, size, power, rest | uwui, as today |
| The editor's interface; the frame of its hierarchy and of the dev overlay's panel | the engine |
| The editor and games: input to present, start, memory, rest | the engine, as today |

**A benchmark follows its budget once it can.** At M6d.11, those that need uwui's crates alone leave with
their counters. Those that draw through the engine stay: `render.canvas`, `render.frame` and the `ui.draw` ones
judge uwui's GPU time from the engine until uwui's Stage 2 has its scene. Until then, uwui's own tests
hold the canvas's draws and passes, not its time.

**One that mixes both is split.** `ui.tree.look` holds uwui's targets of allocations on a change of theme, a
transition and the size of text
([ADR-0232](0232-transitions-read-the-derives-colours-and-share-what-they-show.md)), on the editor's look: its
tree and those targets leave, on the small style sheet of uwui's tests; the reading of the editor's own
documents stays.

**The engine measures its own budgets again each time it moves its commit of uwui.**

**Each repository names its own machines.** uwui's quality bar states its budgets on machines that it
describes itself. The engine's tiers stay the engine's.

**The scenarios of architecture and stability follow the same rule,** each at M6d.11 with the code that it
judges.

## Alternatives considered

- **All of them in uwui's:** one page, but budgets of the editor's that uwui can neither measure nor mend.
- **All of them in the engine's:** nothing to move, but a slower uwui found weeks later, at a port.
- **uwui's own scene for the GPU's benchmarks now:** its GPU time judged at home at once, but a scene built
  twice, a stage early.

## Consequences

- Until uwui's Stage 2, a change of uwui's canvas has its GPU time judged by hand, from the engine.
- The benchmarks' harness is needed in both repositories.
- Two budgets keep one figure, 0.25 ms: uwui's list, and the engine's panels built on it.

## Validation and reconsideration

Read: the engine's quality bar and uwui's, the benchmarks' sources and what each depends on. E1 adds a
bound on the items sent to the GPU: uwui's. Another decision is justified if a port finds that a budget of
uwui's was missed unseen.
