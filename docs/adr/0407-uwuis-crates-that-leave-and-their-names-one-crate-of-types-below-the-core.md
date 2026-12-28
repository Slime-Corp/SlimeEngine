# 0407. uwui's crates that leave, and their names; one crate of types below the core

- Status: Accepted; supersedes in part
  [0296](0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md) (which
  crates leave with uwui, and as what) and [0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)
  (which crates the 1.0 freezes)
- Date: 2026-12-27

## Context

uwui's code leaves this repository at M6d.11, free of the engine's crates. Its crates' names were
provisional. [E1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#e1--the-elements-contract) is done: its contract adds no crate and removes
none.

Read in the manifests on 2026-12-27:

- uwui's crates use two of the engine's: `slime-input`, the vocabulary of keys and pointers, and
  `slime-color`, which stays in the engine while uwui gets a colour of its own
  ([ADR-0392](0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md)). None uses
  `slime-channel`, `slime-files` or `slime-reflect`.
- Five families of types are shared by uwui's core and by what must be built without it, its windowing layer or the
  engine's `slime-platform`. *Input* and *times* have a crate each today. *Colour* gets its type at the move; the
  colours that a system forces and the description of a window's colours
  ([ADR-0234](0234-uwuis-colour-model-before-its-api-is-stable.md)) will need it there. The *window's words*, a
  frame's margins and edges among them, are written twice, in `uwui` and in `uwui-windowing`. The *preferences* are
  the core's, though the reader of the system's
  ([ADR-0226](0226-an-application-started-in-one-call-each-root-given-its-look.md)), which `slime-platform` will
  call, needs their types.
- uwui's Stage 1 gives programs a *channel*, by which other threads reach the interface
  ([ADR-0211](0211-the-executor-and-other-threads-through-channels.md)). `uwui-channel` is something else: the
  link between a program and the tools of an AI agent.
- Track G ([ADR-0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)) adds no crate, and
  removes `uwui-blank-winit` as it ends.

## Decision

The owner's decisions of 2026-12-27, taken one at a time.

**These crates leave with uwui at M6d.11,** under MIT OR Apache-2.0. Every other `slime-*` crate stays.

| Today | From M6d.11 on |
|---|---|
| `uwui` | `uwui`, the core ([ADR-0408](0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md)) |
| `slime-input`, `uwui-time`, uwui's own colour | `uwui-types` |
| `uwui-channel` | `uwui-agent-channel` |
| `uwui-render`, `uwui-desktop`, `uwui-windowing`, `uwui-accesskit`, `uwui-agent`, `uwui-mcp`, `uwui-kdl`, `uwui-macros` | the same name |
| `uwui-blank-winit` | none: Track G deletes it. If the move comes first, it leaves too, never published, and is deleted there |

**`uwui-types` holds the types that the core shares with what stands beside or below it,** and nothing else. It
depends on the standard library alone; its errors are written by hand.

- Its modules at the move: `input`, `time` and `color`. In uwui's Stage 1: `window`, which ends the double, and
  `preferences`.
- `uwui` gives each again under the same name, `uwui::input`, `uwui::time`, `uwui::color`, so that a component's
  crate names `uwui` alone, as
  [ADR-0401](0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md)
  asks.
- The windowing layer and `slime-platform` name it without building the interface.
- **uwui's 1.0 freezes `uwui` and `uwui-types`,** what
  [ADR-0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md) calls the core: the types that
  the core gives again are part of its promise. The two go to 1.0 together. The renderer, the hosts and the
  components keep versions of their own, as that ADR has it.

**The reader of the system's preferences is `uwui-system-preferences`,** built in uwui's Stage 1. uwui's hosts and
`slime-platform` name it, never an application. `uwui::preferences` stays what the person chose, which comes before
the system's.

**The rest of ADR-0296 stands:** `slime-color` stays in the engine, and the engine converts at its bridge.

**The new names are kept on crates.io now,** as
[ADR-0290](0290-uwuis-crate-names-kept-on-crates-io-once-m6d10-names-them.md) has it, by a version 0.0.0 each that
holds no code and says so. The owner gave the go for these twelve alone: `uwui-app`, `uwui-types`, `uwui-render`,
`uwui-desktop`, `uwui-windowing`, `uwui-accesskit`, `uwui-agent`, `uwui-agent-channel`, `uwui-mcp`, `uwui-kdl`,
`uwui-macros` and `uwui-system-preferences`. The first real versions come with uwui's public launch
([ADR-0353](0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).

**uwui's families of messages for agents stay in `uwui-agent`,** where the interface's and the actions' are.

**Not named here,** each by the milestone that creates it: the crate of the contract with Yuna
([ADR-0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)), the hosts of the
web and of Android, the components, the tests of agents' rules, and the engine's crate for the editor's look.

## Alternatives considered

- **`uwui-kdl` kept in the engine,** since the cooker reads themes with it too: the cooker would not follow uwui's
  repository, but uwui would depend on the engine to read its own documents.
- **A crate for each family,** `uwui-input`, `uwui-time`, `uwui-color`: each name says what it holds, but three
  crates now and five in Stage 1, for types that the core gives again and that freeze together.
- **The colour in the core,** `uwui-input` and `uwui-time` beside it: the fewest crates today, but the colour to
  take out again in Stage 1.
- **`uwui-channel` kept:** nothing to rename, but one word for two unrelated things in uwui's documentation.
- **`uwui-preferences`:** shorter, but it reads as what stores an application's settings.
- **The names kept on crates.io after the move,** once the repository holds the code: closer to crates.io's policy
  against names held without development, but free meanwhile, while public documents give them. **Only the names
  whose code exists:** it leaves out `uwui-app`, the one that applications type.

## Consequences

- `uwui-types` is a vague name, which may draw in what has no other place: its README holds the rule above.
- Until M6d.11, the code keeps today's names. M6d.11 makes the renames.
- In the engine, `slime-platform`, `slime-devui` and `slime-channel` change the names they use, and so do
  `scripts/check.sh`'s lists of dependencies.
- The cooker, a tool, follows uwui's commit through `uwui-kdl`; the engine's data layer still follows nothing of
  uwui's.
- The core shows types of `uwui-kdl`, in its errors, and of `uwui-agent`, behind a feature: before the 1.0, each is
  hidden or frozen too, which M6d.10b places.
- Two names, `uwui-app` and `uwui-system-preferences`, are kept before their code exists. crates.io forbids a name
  held for long without development behind it; the owner may still delete a crate that is little downloaded and that
  no other depends on.

## Validation and reconsideration

Read: every manifest of uwui's crates; the types written twice; crates.io's policy, and that each name was free.
Attacked by a reviewer before the owner decided: the draft had three small crates below the core. Assumed: that the
window's words and the preferences move below the core at a small cost. Another decision is justified if `uwui-types`
comes to need a dependency, or if one of its families must change its version apart from the core's.
