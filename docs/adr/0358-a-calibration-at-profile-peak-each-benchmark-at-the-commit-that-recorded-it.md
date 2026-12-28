# 0358. A calibration at `profile_peak`, each benchmark at the commit that recorded it

- Status: Accepted; supersedes in part
  [0335](0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)
  (the GPU's clock setting, and the reference commit)
- Date: 2026-12-25

## Context

[ADR-0335](0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)
calibrates the measuring machine on one reference commit, the GPU's clock at `high`. The first
calibration, on 2026-12-25 ([`measurements.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#calibration-rx-9070-xt-and-ryzen-7-7800x3d)),
found neither possible:

- No commit holds every benchmark's figures on the reference pair: each milestone recorded those it
  touched.
- On the RX 9070 XT, `high` does not hold the clock. Within one second of the engine's benchmarks,
  whose frames are short and wait for each other, it went from 2,353 to 1,096 MHz (measured). `auto`
  gives those frames about 1,200 MHz, and a continuous load 3,200 to 3,380 MHz (measured).
- `profile_peak`, which the kernel's documentation recommends for profiling, held 2,343 to 2,377 MHz
  through twenty runs, idle included (measured).

## Decision

- **The GPU's clock is at `profile_peak`** for every figure of the GPU's time on the measuring
  machine, a calibration's and those checked through it. The owner sets it, as it needs root. A figure
  taken at another setting is recorded with it, and checks no budget.
- **Each benchmark is calibrated at the commit that recorded it** on the reference pair, built again
  there. Where two commits did, both ratios are kept and the larger one counts. The calibration's
  section names the commit of each row, and a calibration made again uses the same ones.
- **A frame timed until the GPU finished it** mixes both processors: its ratio serves that figure
  alone, and never stands for a kind.

The rest of ADR-0335 stays in force, among it: a ratio below 1 counts as 1, and a benchmark without a
ratio takes the largest of its kind.

## Alternatives considered

- **`high`, as decided:** no setting to change by hand on the owner's desktop, but a clock that
  halves within a run, and rounds that differ by a third.
- **`auto`:** what a player has, but the engine's short frames run there at half the clock that a
  game gets, so that a figure says nothing of a game either.
- **One recent commit, its benchmarks alone:** one build, but no ratio for the renderer's scenes,
  the loads and most of the world's paths, which it never recorded on the reference pair.

## Consequences

- `profile_peak` stays about 30 % under what the card gives a heavy, continuous load: a figure of the
  GPU's work bound by the clock is on the strict side.
- The card takes about 140 W at rest at that setting, so that it is left after a measure.
- Seven commits are built for the benchmarks and one for compiling, some ten minutes.

## Validation and reconsideration

The clock was sampled during each run. Reconsidered if a driver holds the clock at `high`, or if a
run's samples at `profile_peak` move.
