# Screen readers

Concerns: `crates/uwui-accesskit`, `crates/uwui-windowing/src/readers.rs`, `crates/uwui-windowing/src/readers`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How a program that reads the screen aloud, as Orca on Linux or Narrator on Windows, follows an interface of uwui's and acts in it.
uwui says in its own words what its elements mean; the crate `uwui-accesskit` translates that into the tree of AccessKit, a
library. AccessKit's *adapter* gives the tree to the system's service: AT-SPI on Linux, UI Automation on Windows. The *host* is
what runs the interface, as uwui's desktop host; a *target*, a window or an image that it draws into.

## Who does what

- **AccessKit's types stay out of `uwui`.** It tells what changed in types of its own (`MeaningChanges`), which serve
  [agents](agent-interface.md), screen readers and, later, a game that reads its menus aloud.
  ([ADR-0146](../../adr/0146-screen-readers.md))
- **`uwui-accesskit` alone translates, for every host,** and reads `uwui` through its public API. It gives `accesskit` again, so
  that a host builds with the same version. It names no crate of the engine's, but for `slime-color` in its tests, which
  `scripts/check.sh` checks.
  ([ADR-0248](../../adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md),
  [ADR-0261](../../adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md),
  [ADR-0262](../../adr/0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md))
- **The host keeps the adapter and the window's own node,** the root of the tree, with its name and its bounds. It makes that
  node only when an update holds it, not at each frame.
  ([ADR-0262](../../adr/0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md))
- **In uwui's desktop host, the adapters are always there,** without a cargo feature: an application is readable without its author
  asking for it. They live in the windowing layer, `uwui-windowing`; `uwui-desktop` names none, which `scripts/check.sh` checks.
  [The engine's host](../engine/engine-host.md) has a feature, which games leave out.
  ([ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md))

## What they are told

- **One tree for each window:** the elements of its target alone, and that target's focus, taken after that target's frame, which
  lays them out.
  ([ADR-0261](../../adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md),
  [ADR-0262](../../adr/0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md))
- **What changes an element's meaning marks it:** its role, its name, its value, its states, its actions, its bounds, its path or
  its children. A change that marks nothing is not told.
  ([ADR-0146](../../adr/0146-screen-readers.md),
  [ADR-0312](../../adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md))
- **Each reader follows its own changes.** A *reader of meaning* is registered on one target (`Ui::add_meaning_reader`); what it
  takes is still there for the others. Its first changes hold the whole tree. So do the next ones after a modal root, one that
  blocks those below it, opened or closed on its target, or once more marks wait than a bound. An interface holds 64 readers at
  most. The waits of agents have [readers of another kind](agent-interface.md).
  ([ADR-0261](../../adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md),
  [ADR-0312](../../adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md))
- **Nothing is marked nor sent while nobody reads:** a host registers its reader once a screen reader asks for the tree, and
  removes it when none reads any more. Windows never tells that: a window read once is given its updates until it closes.
  ([ADR-0146](../../adr/0146-screen-readers.md),
  [ADR-0261](../../adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md))
- **A number names one element, or one run of a field's text, for ever:** the interface never gives it again.
  ([ADR-0146](../../adr/0146-screen-readers.md))
- **A field gives its text by *runs*,** pieces of a line in one direction, with the place of each character, the start of each word
  and the selection. Without them, a screen reader names the field and reads nothing that it holds.
  [A secret field](fields.md) gives none. ([ADR-0146](../../adr/0146-screen-readers.md))
- **An update taken must reach the adapter:** the next one names nodes that it alone gave, and AccessKit panics on a node that it
  does not know.
  ([ADR-0262](../../adr/0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md))
- **What the person uses is never announced for having changed.** A notification is, and [the question about an agent](agent-rights.md):
  a role decides it, never what an element takes at that moment, or a dialog that opens would have the buttons below it said.
  ([M6d.8d](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d8d--screen-readers-on-linux-and-windows))

## What they do

- **What a screen reader does is the person's act.** It goes through the interface's calls, as the person's input does, after the
  rest of the turn's input and before the agents' requests: so an answer to the question about an agent, or a *Detach*, holds for
  what an agent asks at the same turn. It carries the host's time: at rest, no frame has told it, and a button that refuses the
  first half second after it shows, as that question's, would refuse for ever.
  ([ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md))
- **An action is done only** if it names the window's tree, an element of the window's target, and what that element takes now.
  Nothing tells which update it was asked on, since no platform does: a screen reader may still act on an element that changed
  since the person heard it ([known debt](../../debt.md)).
  ([ADR-0261](../../adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md))

## In uwui's desktop host

- **An adapter is made before its window shows, and goes before the window is destroyed:** Windows may ask at any time between.
  ([ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md))
- **The layer answers alone, the host at its next turn.** What is asked is kept, and the loop woken. Until the host gives the tree,
  the adapter shows a window that holds nothing on Windows, and no window on Linux. No lock nor borrow of the layer's is held
  while an adapter is called.
  ([ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md))
- **A panic of AccessKit's does not end the program,** and the log tells it once: from any call on Linux, from the announcement of an
  event on Windows. There, an update that the host made wrong still ends the run.
  ([ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md))

## Not built yet

- **macOS:** its adapter in the layer, for VoiceOver, at [M6d.7d3](../../plan/m6d.7d3.md),
  after uwui's 1.0. Until then no screen reader reads uwui there.
  ([ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **The web,** at [uwui's Stage 5b](stages.md): an AccessKit adapter written in uwui. It keeps a hidden tree of the page's elements
  with ARIA roles, for what is in view; the fields that the system's keyboard needs live in the same tree. Once proven, it is
  offered to AccessKit, with the owner's agreement. ([ADR-0181](../../adr/0181-uwuis-scope.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **WCAG 2.2 at level AA, checked:** screen readers on every platform, TalkBack on Android and the web's among them; the whole
  application by the keyboard; contrasts checked in CI; touch targets of 48 dp at least. uwui's
  [roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages) checks it before the 1.0. Today, CI checks the
  contrasts of what the agents' prompt and mark show, no others. ([ADR-0190](../../adr/0190-uwuis-requirements.md))

## See also

- [What agents see of an interface](agent-interface.md): what an element's meaning holds
- [When uwui's desktop host draws](frames.md): a hidden window that a screen reader reads
- [Checks and CI](../engine/ci.md): the check that reads a program as a screen reader does
