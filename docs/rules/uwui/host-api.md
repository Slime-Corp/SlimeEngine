# The host's API: what a host gives uwui, asks it and does for it

Concerns: `crates/uwui/src/host.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

uwui's core, the crate `uwui`, owns neither a window nor a loop. The program that does, its *host*, drives it: uwui's own [desktop
host](desktop.md), [the engine](../engine/engine-host.md), and one day an activity on Android or a web page. This page says how a
host and uwui speak, in the module `uwui::host` and the methods of `Ui`. The windows that they speak of are
[*targets*](targets.md).

## Its shape

- **Three channels and one callback.** The host gives *events*, asks *questions*, and reads *outputs*, which say what uwui asks of
  it. uwui calls its host through the *waker* alone: no trait of the host's is called in the middle of an event.
  ([ADR-0248](../../adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md))
- **The waker only asks the host for a step:** the events that came, then a frame if one is due. Any thread may call it. uwui has
  one, its host's (`Ui::set_waker`), which the sessions of [agents](agent-protocol.md) use too.
  ([ADR-0248](../../adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md),
  [ADR-0249](../../adr/0249-the-hosts-api-its-items-and-their-table.md))
- **uwui's core runs on one thread,** the one that the platform keeps for the interface.
  ([ADR-0248](../../adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md),
  [ADR-0249](../../adr/0249-the-hosts-api-its-items-and-their-table.md))
- **Nothing is built before the code that reads it.** ADR-0249 describes the rest, so that the API can carry it, and its table
  says how each item maps on Linux, Windows, macOS, Android, the web and iOS. Who builds one reads its row again, and confirms
  what the ADR lists as unconfirmed.
  ([ADR-0248](../../adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md),
  [ADR-0249](../../adr/0249-the-hosts-api-its-items-and-their-table.md))
- **What nothing in the interface takes or leaves is given by a method,** not as an event: a target's [size](targets.md) and
  [time](time.md), the user's [preferences](preferences.md), a window's [frame](frame-bar.md).
  ([ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))
- **The system's resume** is given so too, by `Ui::resumed`. It reaches the program as an action of no element,
  `ActionKind::Resumed`, and changes nothing in the interface. Only a host tells it: sent by the program or an agent, it is left
  out. When a host learns it: [resume](resume.md).
  ([ADR-0315](../../adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md))
- **Positions and boxes are in the target's physical pixels,** both ways. A host whose platform counts in logical pixels, as
  Wayland, Apple's systems and the web do, multiplies by the scale.
  ([ADR-0249](../../adr/0249-the-hosts-api-its-items-and-their-table.md))

## Events

- **One way to give input,** `Ui::event`. Each event names its target, its time on [the host's clock](time.md) and where that time
  comes from. Tests and benchmarks alone may leave the time out, through `host::Person`, behind the feature `test-input`, which no
  program shipped turns on.
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))
- **uwui handles each at once,** never later nor in a batch: what is read next sees its effect.
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))
- **Each is answered at once,** within the platform's own handler, which may need the answer: *not taken*, and the program has it;
  *taken*, and the program leaves it; or *taken and left to the platform*, and the host lets the platform go on.
  ([ADR-0249](../../adr/0249-the-hosts-api-its-items-and-their-table.md),
  [ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))
- **The third answer serves the web:** a field takes the keys of copy, cut and paste, but the browser makes its own events of
  them, which the host then gives. uwui answers so once the host said that its platform does this (`Ui::set_clipboard_events`).
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **The host gathers the pointer's moves,** uwui does not. It gives those of a frame as one, the last, at its own time, before any
  other event that follows and before the frame: each move given costs a walk of the tree. A host of several windows holds one for
  each window and pointer.
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md),
  [ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md),
  [ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **No event says that a pointer enters:** its first move does.
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))

## Questions

- **Answered from the interface as it is,** the edits of the same step included, since an input method asks in the middle of a
  key. A question changes nothing that the person sees, though it may lay a field's text out. A field whose box grows with its
  text answers from the box of its last frame until the next one.
  ([ADR-0249](../../adr/0249-the-hosts-api-its-items-and-their-table.md))
- **About the field in focus:** the text around its caret, the box of a range, the character at a point (`Ui::text_around`,
  `Ui::range_box`, `Ui::character_at`). The host names the unit in which its platform counts, bytes of UTF-8, units of UTF-16 or
  code points, and uwui, which counts in UTF-8, converts. For the text around the caret, the host also says how much it wants, and
  whether what an input method composes is part of it.
  ([ADR-0249](../../adr/0249-the-hosts-api-its-items-and-their-table.md),
  [ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **What a point is,** `Ui::point_kind`: one question for a window's bar and edges, a click let through and a drop. The first that
  holds is the answer: a layer's box is the interface's, but a tooltip's; the window's frame gives its caption, a button or an
  edge; the interface has what a press there would reach, so every point under a modal root; the host lets the rest through.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md),
  [ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))

## Outputs

- **When the host reads them** (`Ui::outputs`): after each frame, and after each event that the interface took, still within the
  platform's handler of that event, as the web lets a page write the clipboard only there. After each step, it reads those of
  every target: one target's frame may change another's.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md),
  [ADR-0258](../../adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md))
- **Only what changed, told once.** The outputs are the host's alone: what another reader takes, the host is never told.
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))
- **What uwui asks for comes back as an event:** a read of [the clipboard](clipboard.md) has a number, which its answer names.
  ([ADR-0248](../../adr/0248-the-hosts-api-cut-in-five-built-where-it-is-read.md),
  [ADR-0249](../../adr/0249-the-hosts-api-its-items-and-their-table.md))
- **An input method is told on each time a field's input starts,** `InputMethod::On`, the same field's too if it lost the focus
  and took it back since the last reading. The host then ends what was composed, and turns the method on anew. It is told off once
  no field has the focus. The box to place its window beside comes with each start, and whenever it moves. More in [input
  methods](input-methods.md).
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md))

## Not built yet

- **What waits for the first code that reads it:**
  - the pointer's moves between two frames: a pen's stroke;
  - the phase of a turn of the wheel: a scroll that ends with inertia;
  - what a field is for, beyond a secret and several lines: a host whose platform asks it, Android's or the web's;
  - whether the pointer shows: a component that hides it;
  - the program suspended, and memory running short: a host on a phone;
  - the parts of a target that the system covers, files and addresses to open, a second start, a change of language, a system's
    bar of menus, the right to read the clipboard: no reader named.

  ([ADR-0249](../../adr/0249-the-hosts-api-its-items-and-their-table.md),
  [ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md),
  [ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))

## See also

- [Targets](targets.md): which window an event, a question or an output is about
- [Input and focus](input.md): what the interface takes, and the pointers' identities
- [The time that motion reads](time.md): a wake without a frame, the time of day
- [Accessibility](accessibility.md): what a screen reader asks and is told
- [How uwui reaches the GPU, and what a host lends it](gpu.md)
- [Content from outside the tree](outside.md): the layers of the platform to come
