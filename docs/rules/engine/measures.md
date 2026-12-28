# How times and resources are measured

Concerns: `benches`, `scripts/measure.sh`, `scripts/resources.sh`, `scripts/start-times.sh`,
`scripts/input-to-present.sh`, `crates/slime-app/src/trace.rs`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

How a figure is taken before it judges a [budget](quality-bar.md) or proves a gain: the benchmarks, a start, an input,
rest, memory and power. The tools are `slime-benches`, the trace of `slime-app`, and the scripts that
[`CONTRIBUTING.md`](../../../CONTRIBUTING.md#measuring) lists. Programs that are not ours, and uwui's, have [a page of
uwui's](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/measures.md).

## The record

- **A change that claims a gain shows the figures before it and after it,** in
  [`docs/measurements.md`](../../measurements.md), which holds a section for each milestone or machine. A milestone that
  changes what the benchmarks measure adds its section. ([ADR-0104](../../adr/0104-the-build-ci-and-measurements.md))
- **A figure compares only with those of the same machine, driver and build,** which its section names; one taken in a
  window, only with those of the same compositor. A figure that [`debt.md`](../../debt.md) gives is corrected there when
  a measure contradicts it. ([ADR-0104](../../adr/0104-the-build-ci-and-measurements.md),
  [ADR-0337](../../adr/0337-yuna-in-westons-place.md))
- **The engine's benchmarks are one program,** `slime-benches`, in `benches/`: scenarios of the size that the engine
  aims at. It depends on the engine's crates as a game does, through their public API, and opens the sample's zone
  through the library of its editor, the only game package that it depends on.
  ([ADR-0104](../../adr/0104-the-build-ci-and-measurements.md), [ADR-0186](../../adr/0186-counters-and-ratios-in-ci.md))
- **The spans of `tracing` are the marks that a profiler reads;** there is no second set. The environment variable
  `SLIME_TRACE` names a file into which a program writes them all, for Perfetto to open; unset, nothing is written.
  ([ADR-0104](../../adr/0104-the-build-ci-and-measurements.md))

## Where a program is measured

- **Off the desktop:** the editor and the game run in a headless [compositor](compositors.md) of their own, Yuna, on
  copies of the levels, with a state of their own, on a machine at rest. They draw on lavapipe, a Vulkan driver that
  runs on the CPU, or, with `--gpu`, on the machine's GPU. ([ADR-0189](../../adr/0189-first-measures-of-time.md),
  [ADR-0193](../../adr/0193-first-measures-of-resources.md), [ADR-0337](../../adr/0337-yuna-in-westons-place.md))
- **A person's input** reaches the program through that compositor, never the desktop's session, on an output at 240 Hz,
  the high tier's display. One virtual pointer is held for the whole run: one made for each command is gone before the
  window knows it, and its events are lost.
  ([ADR-0191](../../adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md),
  [ADR-0200](../../adr/0200-applications-measured-from-outside.md))

## A start

- **From the process's launch to the first useful frame,** without the exit. For the editor and applications, it is the
  first image presented: the window, its panels and menus, the level's hierarchy; the viewport may still load its
  meshes. ([ADR-0189](../../adr/0189-first-measures-of-time.md))
- **Its figure adds two times:** the one that the program logs at its first image, counted from when the engine first
  runs, and the launch alone, timed from outside by `hyperfine`. ([ADR-0189](../../adr/0189-first-measures-of-time.md))
- **Two more are timed apart,** from the launch too: *a level opened*, until the editor's viewports draw it whole, every
  mesh loaded, its textures perhaps still arriving at their full resolution; and *a game to control*, until the first
  frame that gives the player control. ([ADR-0189](../../adr/0189-first-measures-of-time.md),
  [ADR-0191](../../adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md))
- **Warm or cold.** A *warm* start follows runs that filled the system's caches. A *cold* one follows these caches
  dropped, which needs root: a person runs it, never a check. ([ADR-0189](../../adr/0189-first-measures-of-time.md),
  [ADR-0192](../../adr/0192-the-budget-of-a-cold-start.md))

## An input

- **Input to present** goes from the arrival of the oldest input that no image has followed yet to the end of the
  present of the next image, whether or not that image shows the input's effect. It is measured inside the program and
  written in its trace. The compositor and the display add time that is stated as not measured.
  ([ADR-0189](../../adr/0189-first-measures-of-time.md),
  [ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md))
- **Inputs at rest and in motion are measured apart:** those that find no frame running, and those that come while
  frames run. The editor's budgets differ.
  ([ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md))

## A program at rest

- **Rest is read from outside,** in `/proc`: the switches off its core and the CPU time of every thread, over 10
  seconds. The test asks the program nothing meanwhile, since each request would wake it, and starts once the program
  has been still for a second, within a limit that the test gives. No thread is excused, a library's or a driver's
  included: [its cost is the program's](frames.md#at-rest). ([ADR-0185](../../adr/0185-rest-checked-in-ci.md))

## Memory and power

- **Memory is read once the program is at rest:** its resident size, and the video memory that it asked of the GPU's
  driver, whether the driver keeps it there or not, since the card must find it.
  ([ADR-0193](../../adr/0193-first-measures-of-resources.md))
- **Growth is judged on the heap,** by `heaptrack`: the resident size also counts what the allocator keeps after the
  program freed it. The heap grows when it rises with the count of undos and redos, or of runs of Play: after the
  budget's series, it stands above its figure before them by more than it varies between phases, and a longer series
  raises it further. A pool that fills once and holds does not grow.
  ([ADR-0193](../../adr/0193-first-measures-of-resources.md))
- **Power is the GPU's,** read from its driver's sensor over 30 seconds, and compared with the desktop's at rest, before
  and after. It includes the compositor's work, as on a desktop.
  ([ADR-0193](../../adr/0193-first-measures-of-resources.md))

## Not built yet

- **Input to photon,** from [Stage 6e](../../ROADMAP.md#stage-6e--the-market-measured): a light sensor on the screen
  times the whole path, so that games of the market compare from outside. The trace stays.
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **Input to shown,** for the editor at [M6c.Q2f](../../plan/m6c.q2f.md): from the
  same input to when its image showed, where the platform tells it, beside input to present, which stays the budget's
  figure. uwui's desktop host has it already.
  ([ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md))
- **Displays of variable refresh rate,** at the same milestone: supported or not is said from a rate of frames that does
  not divide the display's refresh; at one that does, a display that does not follow the frames looks the same.
  ([ADR-0191](../../adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md))

## See also

- [The quality bar](quality-bar.md): what a figure is compared with, and what CI checks
- [When the engine draws](frames.md)
- [The engine measured against the market](market.md)
