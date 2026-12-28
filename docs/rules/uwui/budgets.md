# uwui's budgets, its screens of reference and its lead

Concerns: `crates/uwui`, `benches`, `scripts/host-cost.py`, `scripts/start-times.sh`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What an interface on uwui, and an application on it, may cost; on which machines; and what it must equal or beat. The
figures are in [uwui's quality bar](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#2-quality-bar), in
uwui's repository; how they are taken is [another page](measures.md).

## The budgets

- **A budget lives in the repository whose code it judges;** the other links to it, without its figure. uwui's has an
  interface's GPU time, a frame of its list of 100,000 rows, an answer of its channel for agents, and an application's
  input to present, start, size, power and rest. The editor's and games' are in
  [the engine's](../engine/quality-bar.md).
  ([ADR-0394](../../adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md))
- **An interface's GPU time is what it adds to a frame:** the time of a frame with it, less that of the same frame
  without it, over a view that a renderer draws, the two in turn, the GPU's clock held. The waits between its passes
  count: the game loses them too. Decided frame by frame, the turns are blocks of three frames today
  ([known debt](../../debt.md)).
  ([ADR-0245](../../adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md))
- **It has the same budget on each [hardware tier](../engine/tiers.md),** on that tier's own machine. Stated against the
  RX 6900 XT, the tier's ratio scales the work of the passes alone; the waits between them are added at their cost on
  the tier's machine. ([ADR-0137](../../adr/0137-the-canvas.md),
  [ADR-0245](../../adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md))
- **A milestone that touches the canvas,** which draws the interface, also gives the interface's span, from the start of
  its first pass to the end of its last, the sum of its passes and the time of each step, to show where the time goes.
  ([ADR-0245](../../adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md))
- **uwui times its own canvas,** by hand, with `crates/uwui-render/tests/canvas_times.rs`, which draws with Vulkan
  alone. The engine's benchmarks `render.canvas` and `ui.draw.menu` judge the engine's interface, still drawn with wgpu,
  a library that uwui has left. ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **Each phase of a frame has its counters.** A milestone that touches one, such as the layout, the text or the GPU's
  work, adds to uwui's benchmarks its counters and the cases that tell designs apart: a colour changed without the text
  shaped again, a small change in a large panel, a full cache that evicts.
  [CI checks them](../engine/quality-bar.md#what-ci-checks).
  ([ADR-0199](../../adr/0199-uwuis-targets-tools-and-references-narrowed.md))
- **[Input to present](../engine/measures.md#an-input)** is judged at the 99th percentile, in a headless compositor at
  240 Hz. An input that finds no frame running has one frame of the tier. One that comes while frames run reaches the
  next image: at most one refresh of the display, plus the frame's work at its 99th percentile. *Input to shown* is
  given beside it, without a budget.
  ([ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md))
- **A typical application on the high tier** has budgets of start, warm and cold, of memory at rest, of its binary's
  size, and of the time for a change of its interface to be seen. Its frames are judged at 240 a second. No application
  runs on uwui alone yet: the example of its desktop host is measured meanwhile.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md), [ADR-0192](../../adr/0192-the-budget-of-a-cold-start.md))

## The machines

- **An application must stay smooth on the lowest of uwui's machines,** which
  [its quality bar](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#machines) names apart from the engine's
  tiers: the owner's very modest laptop, measured before anything is bought, and an entry-level Android phone, of the
  class of a Helio G99 with 4 GB of memory. Neither is measured yet. The owner's Pixel serves for phones, and the
  owner's Steam Deck measures the handheld tier. ([ADR-0181](../../adr/0181-uwuis-scope.md),
  [ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0394](../../adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md))

## The screens of reference

- **Four screens, chosen before any work on them, never tuned for, never changed after:** a "Hello, World!"; the library
  of 10,000 games of Slatty, the owner's launcher; the table of 8,500 songs of Opium, the owner's music player; the
  editor Zed scrolling a file of 100,000 lines.
  [uwui's quality bar](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#screens-of-reference) describes
  each. ([ADR-0198](../../adr/0198-screens-of-reference-and-the-rivals-measured.md),
  [ADR-0203](../../adr/0203-pilots-replaced-pluto-and-a-daw.md))
- **Each has a floor and a bar.** The *floor* is the owner's program on the framework that it has today, which its port
  must at least equal. The *bar* is the best of [the rivals](measures.md#the-rivals), criterion by criterion: a program
  on uwui must beat each line. Zed is its own reference, since uwui has no code editor before its 1.0.
  ([ADR-0198](../../adr/0198-screens-of-reference-and-the-rivals-measured.md),
  [ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md))

## Not built yet

- **The lead: uwui's own cost is at most a third of the best rival's.** A program's *own cost* is what it adds above a
  [blank window](measures.md#not-built-yet), since any window costs its driver's memory, a start and power. The lead
  holds on each machine and each screen, for memory, the start, the processor, power, a frame's time and the package's
  size, wherever the rival's own cost is larger than the noise of the measures; elsewhere, beating the line is the bar.
  At rest and from input to present, where the blank window's figure is the bar, uwui equals it. Each effect's power
  takes its figure from this rule. A figure missed is debt until it is met. Nothing is judged by it yet: the blank
  window is to be written. ([ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **A fifth screen, rich in effects:** glass over moving content, a blurred background, shapes that morph, a transition
  on springs from one screen to the next. The owner chooses it before any work on it, as [uwui's Stage 2](stages.md)
  starts: that stage's pause menu, or Opium's song playing. Its rivals are those that can draw it, Flutter, Compose,
  Electron, and SwiftUI on macOS; a table beside it says what each can draw.
  ([ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **A scene of uwui's own,** at the same stage, judges an interface's GPU time in uwui's repository.
  ([ADR-0394](../../adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md))
- **The web has budgets of its own,** which uwui's Stage 5b sets: the desktop's do not hold there. Until then one
  stands, provisional: at most 1 MB of WebAssembly compressed by brotli, fonts apart and loaded when needed. It is
  missed today ([known debt](../../debt.md)). The web is measured on the laptop, in Chrome and Firefox, and on the
  phone, in Chrome, the first load over Chrome's "slow 4G" profile. ([ADR-0181](../../adr/0181-uwuis-scope.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **On a device that gives no GPU times,** the interface's budget is judged on the same difference, of the wall time of
  a loop that the GPU bounds. ([ADR-0245](../../adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md))
- **Lower machines, after the 1.0:** a computer without Vulkan nor Direct3D 12, drawn on the processor with fewer
  effects, where uwui does not run until then; a Raspberry Pi 5, not decided; a Xiaomi TV Box S of the third generation,
  the lowest box for televisions. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0233](../../adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Applications are measured as the engine is:** input to photon by a light sensor on the screen, blind tests by
  people, the budgets of compiling, and the hours of use without a crash. The first two wait for the tools of
  [Stage 6e](../../ROADMAP.md#stage-6e--the-market-measured).
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))

## See also

- [Applications and rivals measured from outside](measures.md)
- [The engine's quality bar](../engine/quality-bar.md): how a figure of another machine is compared
- [Motion and effects at their lowest cost](motion.md)
- [uwui's platforms](platforms.md)
