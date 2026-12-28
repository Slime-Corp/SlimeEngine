# The quality bar: budgets, machines, what CI checks

Concerns: `docs/quality-bar.md`, `docs/measurements.md`, `benches`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

Where the budgets of the engine, its editor and its games are, on which machine each is judged, and what CI checks. The
figures themselves are in the [quality bar](../../quality-bar.md); how they are taken is [another page](measures.md).

## The budgets

- **One home for the figures.** The quality bar holds the hardware tiers and every budget: its figure,
  what measures it, where it is checked, whether it is met. An ADR says why a budget is what it is; where their figures
  differ, the bar's is current. [`measurements.md`](../../measurements.md) holds what was measured,
  [`debt.md`](../../debt.md) what is missed. ([ADR-0175](../../adr/0175-the-quality-bar.md))
- **A budget is what a user or a player feels or pays:** time, memory, power, a start, a program at rest, and the time
  of CI's jobs. The limits of formats and the sizes of caches are contracts: they stay in rustdoc and their ADRs.
  ([ADR-0175](../../adr/0175-the-quality-bar.md))
- **A milestone measures or checks each budget that it touches.** A budget missed is debt until it is met.
  ([ADR-0175](../../adr/0175-the-quality-bar.md))
- **A test that checks a budget** holds its figure, and names the bar.
  ([ADR-0175](../../adr/0175-the-quality-bar.md))
- **A budget lives in the repository whose code it judges;** the other links to it, without its figure. [uwui's quality
  bar](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#2-quality-bar) has the GPU time of the interface,
  the frame of uwui's long list, the answer of the channel for agents, and applications. The engine's has the interface
  of the editor, the frame of its hierarchy and of the dev overlay's panel, and the input, start, memory and rest of the
  editor and of games. Each repository names its own machines.
  ([ADR-0394](../../adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md))
- **A budget of input counted in frames** counts the frames of the hardware tier, whatever the display. One case
  differs: while the editor's frames run, an input reaches the next image, within one refresh of the display plus the
  frame's work, since one that comes just after a frame starts waits for the next.
  ([ADR-0189](../../adr/0189-first-measures-of-time.md),
  [ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md))
- **A caret that blinks** stops after 10 seconds without input, so that the program still comes to
  [rest](frames.md#at-rest). None blinks today. ([ADR-0175](../../adr/0175-the-quality-bar.md))

## What CI checks

- **Exact counters and ratios of times,** which its shared machines keep steady. A time is checked there only against a
  bound far above it. Absolute times and the GPU's are measured by hand on the owner's machine, at each milestone that
  touches them. ([ADR-0175](../../adr/0175-the-quality-bar.md))
- **A counter equals the one recorded** in [`benches/counters.txt`](../../../benches/counters.txt): draws, elements,
  bytes, allocations. Any difference fails, a rise as a fall, a counter new or gone. A change that changes one on
  purpose writes the file again in the same commit, with `slime-benches --write-counters`, and says why.
  ([ADR-0186](../../adr/0186-counters-and-ratios-in-ci.md))
- **A ratio above its budget fails:** how much more the editor's interface costs on a level of 100,000 entities than on
  one of 10,000. The two levels' frames run in turn, so that what slows the machine slows both.
  ([ADR-0186](../../adr/0186-counters-and-ratios-in-ci.md))
- **Where:** `scripts/check.sh game`, on Linux alone, in a debug build on lavapipe, a Vulkan driver for the CPU.
  ([ADR-0186](../../adr/0186-counters-and-ratios-in-ci.md))

## The machines

- **Budgets are stated against the reference pair:** an RX 6900 XT for the GPU, times each [hardware tier](tiers.md)'s
  ratio to it, and a Ryzen 7 5800X for the CPU and compiling. They stay so when the owner's machine changes: the promise
  is about a class of machines.
  ([ADR-0335](../../adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md))
- **A time taken on the measuring machine,** the owner's desktop, an RX 9070 XT and a Ryzen 7 7800X3D, is multiplied by
  its *calibration ratio* before it is compared with a budget: the benchmark's median on the reference pair over its
  median on the measuring machine. The GPU's time, the CPU's and each step of compiling have their own.
  ([ADR-0335](../../adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md))
- **The stricter side wins.** A ratio below 1 counts as 1. A benchmark without a ratio takes the largest of its kind:
  the GPU's time, the CPU's or compiling.
  ([ADR-0335](../../adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md))
- **A frame timed until the GPU finished it** mixes both processors: its ratio serves that figure alone, and never
  stands for a kind.
  ([ADR-0358](../../adr/0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md))
- **What does not scale with speed takes no ratio:** counters, bytes, memory, video memory, frames and wake-ups at rest.
  ([ADR-0335](../../adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md))
- **The GPU's time is taken with its clock at the driver's setting "profile_peak"** on the measuring machine, which
  holds it steady. The owner sets it, as it needs root, and leaves it after a measure. A figure taken at another setting
  is recorded with it, and checks no budget.
  ([ADR-0358](../../adr/0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md))
- **The [calibration](../../measurements.md#calibration-rx-9070-xt-and-ryzen-7-7800x3d) is made again** when the
  measuring machine's speed moves: a new minor version of Mesa, a new kernel, another setting of the GPU's clock or of
  the firmware. Each benchmark is built again at the commit that recorded it on the reference pair, with the same
  profile and settings; where two commits did, both ratios are kept and the larger counts. The reference figures never
  change.
  ([ADR-0335](../../adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md),
  [ADR-0358](../../adr/0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md))
- **One stall does not show on the measuring machine:** the RX 6900 XT let the CPU map only a small part of the GPU's
  memory, which other programs filled. A budget missed for it stays debt until it is checked with resizable BAR off, the
  firmware's setting that maps it all, or the stall is removed.
  ([ADR-0335](../../adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md))
- **The handheld tier has a stand-in** until its own machine, the Steam Deck, is measured: CPU benchmarks also run
  pinned to 4 cores (`taskset`). Its GPU stays unmeasured. The Deck's own figures will take no ratio.
  ([ADR-0175](../../adr/0175-the-quality-bar.md),
  [ADR-0335](../../adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md))

## Not built yet

- **Runners of CI at the owner's,** on the Steam Deck and on a desktop GPU, measure what is measured by hand today,
  before [Stage 7](../../PLAN.md)'s criteria are judged (M7.16).
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md),
  [ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md))
- **When uwui's code leaves,** at [M6d.11b](../../plan/m6d.11b.md), the benchmarks that need its crates alone
  leave with their counters; one that mixes both sides is split; those that draw through the engine stay, and judge the
  engine's own interface. The [scenarios of architecture and stability](../../quality-bar.md#architecture-and-stability)
  follow the code that they judge. From then on, the engine measures its own budgets again each time it takes a new
  commit of uwui. ([ADR-0394](../../adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))

## See also

- [How times and resources are measured](measures.md)
- [Hardware tiers](tiers.md), and [the engine measured against the market](market.md)
- [Checks and CI](ci.md)
