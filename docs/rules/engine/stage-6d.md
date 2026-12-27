# Stage 6d: uwui leaves the engine

What is left of the stage that moves uwui, the user-interface library, out of this repository into its own: in which order, what
each milestone may decide, and what goes back to the owner. For whoever takes or plans one of them. The stage's
[sheet](../../stage-6d.md) holds each milestone whole.

## In force

### The stage

- **It ends once uwui's code is in its own repository,** its CI green on Linux, Windows and macOS, its builds for the web and Android
  too; the engine depends on it, the editor's and the game's checks and budgets unchanged; and uwui's Stage 1, the first of
  [its own stages](../uwui/stages.md), is cut into milestones. The [roadmap](../../ROADMAP.md#stage-6d--uwui-leaves-the-engine) holds
  the whole criterion. ([ADR-0194](../../adr/0194-stage-6d-uwui-leaving-the-engine.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **The editor and *Hunna Wood*, the sample game, keep their checks and their budgets** at each push of this repository, after the
  move as before it: from then on, with the commit of uwui that [the engine takes](following.md).
  ([ADR-0194](../../adr/0194-stage-6d-uwui-leaving-the-engine.md))
- **Each milestone follows the rules that open [the stage's plan](../../stage-6d.md#stage-6d--uwui-leaves-the-engine).** Among them: a
  dependency is added only by the milestone that first uses it, put to the owner first, and a milestone may be cut in two at its start.

### The order

- **D1, M6d.11, M6d.10b, then M6d.12, each alone.** D1 writes the rules in force on [these pages](../README.md), M6d.11 is the move, M6d.10b plans
  uwui's Stage 1, M6d.12 is the stage's audit. Meanwhile nothing else is merged: beside them,
  [Stage 7 writes new crates alone](stages.md), on their branch.
  ([ADR-0390](../../adr/0390-m6d10a-cut-in-two-what-e1-cannot-change-decided-beside-it-the-crates-names-after.md),
  [ADR-0345](../../adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md))
- **One exception, the owner's:** [T1](../../stage-6d.md#t1--the-tools-ready-for-agents-that-write-scripts), the tools made ready for
  agents that write scripts, runs after the move beside any other milestone, and holds up none.
- **Two milestones do not hold the stage back:** the rest of macOS for uwui's desktop host,
  [M6d.7d3](../../stage-6d.md#m6d7d3--macoss-keyboard-and-a-windows-life) and
  [M6d.7d4](../../stage-6d.md#m6d7d4--macoss-bar-in-uwuis-layout), waits until after uwui's 1.0.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))

### What the stage leaves behind

- **The branch of a prototype thrown away stays** while the measurements link to its code, never merged. Its deletion waits for the
  owner's go: [the plan](../../PLAN.md#current) lists those that wait.
  ([ADR-0242](../../adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md),
  [ADR-0294](../../adr/0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md))
- **An older text that says "uwui's first stage"** means the stage where
  [uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages) puts that work, and Stage 1 where it says
  nothing. ([ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))

## Decided, not built

### The move

- **[M6d.11](../../stage-6d.md#m6d11--the-move) carries out what other decisions ask of it,** and its sheet lists it all, each with its
  decision. Its size is judged on that list as it starts: it is cut, with the owner, if one session cannot hold it. What it leaves on
  each side: [how the engine follows uwui](following.md), and [what uwui's repository holds](../uwui/repository.md).

### uwui's Stage 1, planned after the move

- **[M6d.10b](../../stage-6d.md#m6d10b--uwuis-first-stage-planned) builds nothing.** In uwui's repository, where its ADRs are written, it
  cuts uwui's Stage 1 into milestones, on the figures of the prototype that tried what an element of uwui is, and decides the rules of
  uwui's code. ([ADR-0300](../../adr/0300-m6d10-cut-in-two-what-the-move-needs-before-it-uwuis-first-stage-planned-after.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **It does not change alone what left:** which crates, their names, uwui's CI. A decision that would goes back to the owner before
  M6d.10b goes on, and is made as a change of uwui's repository.
  ([ADR-0300](../../adr/0300-m6d10-cut-in-two-what-the-move-needs-before-it-uwuis-first-stage-planned-after.md))
- **In its plan, the contract of [uwui's elements](../uwui/widgets.md) is built before the library of components,** and uwui's own widgets
  then move onto it. ([ADR-0294](../../adr/0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md),
  [ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **It settles what the decisions left to it:** the list in its sheet, and what the web changes to the rules on
  [uwui's tasks and threads](../uwui/state.md).
  ([ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md))

### The audit

- **[M6d.12](../../stage-6d.md#m6d12--the-audit-of-stage-6d) examines both repositories,** as [a stage's audit](audits.md) does, before
  the stage closes. ([ADR-0194](../../adr/0194-stage-6d-uwui-leaving-the-engine.md))

## See also

- [How the engine follows uwui, and when it is ported](following.md)
- [The engine's stages and releases still to come](stages.md): what comes after, and the release that this stage goes out with
- [uwui's stages to its 1.0](../uwui/stages.md)
- [uwui's repository, licence, launch and names](../uwui/public.md): the crates that leave
