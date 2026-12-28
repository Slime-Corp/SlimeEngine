# 0335. Budgets kept on the RX 6900 XT, checked on the measuring machine through ratios measured on the engine's own benchmarks

- Status: Accepted; supersedes in part [0114](0114-hardware-tiers-and-the-gpus-limits.md) (where
  budgets are checked); superseded in part by
  [0358](0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md) (the GPU's clock setting, and the reference commit)
- Date: 2026-12-18

## Context

[ADR-0114](0114-hardware-tiers-and-the-gpus-limits.md) checks every budget on the owner's RX 6900
XT, multiplied by its tier's ratio to it. The quality bar ([`ROADMAP.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/ROADMAP.md#hardware))
states its CPU budgets on the same machine's Ryzen 7 5800X. Every figure in
[`measurements.md`](../measurements.md) up to 2026-12-14 comes from that pair.

On 2026-12-18, the owner's desktop became an AMD Radeon RX 9070 XT (RDNA 4, 16 GB) and a Ryzen 7
7800X3D (8 cores, 16 threads, a large cache stacked on its cores), with 32 GB of memory. The owner no
longer has the RX 6900 XT, so the figures that `measurements.md` holds for it can never be taken
again or extended. The new pair is faster:

- Public benchmarks put the RX 9070 XT some 30 to 40 % ahead of the RX 6900 XT at 3840 × 2160, and
  further ahead with ray tracing (assumed, not measured here).
- Public benchmarks put the Ryzen 7 7800X3D some 30 to 50 % ahead of the Ryzen 7 5800X in games. Its
  cache helps work that misses the cache much more than work that fits it (assumed).
- The RX 9070 XT lets the CPU map all 16 GiB of its memory: a BAR of 16 384 MiB, read on
  2026-12-18. The RX 6900 XT mapped a window of 256 MiB, which is where
  [ADR-0041](0041-render-graph.md)'s stall in [`debt.md`](../debt.md) comes from (measured).

A budget checked against the new pair as it stands would pass with a margin that no machine of the
high tier has. The engine's promise is about the tier's class, an RX 6900 XT, an RTX 4070 Ti or an
RX 7800 XT, not about the owner's machine.

## Decision

**The budgets keep their reference.** Each tier's reference machine and its ratio to the RX 6900 XT
stay as [ADR-0114](0114-hardware-tiers-and-the-gpus-limits.md) and
[ADR-0138](0138-the-high-tier-at-3840-2160.md) set them. A GPU budget is stated against the RX 6900
XT; a CPU or compiling budget stated against the Ryzen 7 5800X keeps that figure. The *reference
pair* is the RX 6900 XT and the Ryzen 7 5800X.

**One machine measures.** The *measuring machine* is the owner's desktop, an RX 9070 XT and a Ryzen
7 7800X3D since 2026-12-18. Its figures check a budget only through a calibration.

**A calibration measures the ratios on the engine's own work.**

- A commit whose benchmarks and compiling steps [`measurements.md`](../measurements.md) holds on the
  reference pair is built again on the measuring machine, in the same profile and with the same
  settings: resolution, offscreen or windowed, the GPU's clock at `high`.
- Each benchmark gives its own *calibration ratio*: its median on the reference pair over its median
  on the measuring machine. The GPU's time and the CPU's time each give their own ratio. Compiling's
  steps give theirs.
- The reference side is never run again: it is the figures already recorded, so a calibration needs
  the measuring machine alone.
- `measurements.md` keeps the calibration as a section of its own: the reference commit, the
  measuring machine's driver, kernel and firmware settings, and each ratio.

**A figure is checked against its budget once multiplied by its ratio.** A figure taken on the
measuring machine passes when the figure times its ratio stays within the budget. Equivalently, the
budget divided by the ratio bounds the figure.

- A benchmark that has no ratio of its own, because it is newer than the reference figures, takes
  the largest ratio of its kind: the GPU's time, the CPU's time or compiling.
- A ratio below 1, the measuring machine slower than the reference pair on some work, counts as 1.
  The measuring machine never makes a budget looser.
- Figures that do not scale with speed keep their budget unchanged: counters, bytes, memory, video
  memory, frames at rest, own wake-ups.

**The calibration is redone at the same reference commit** when a change on the measuring machine
moves its speed: a new minor version of Mesa, a new kernel, the GPU's clock setting, or a firmware
setting that changes speed, such as resizable BAR. The reference figures never change. Only the
measuring machine's side is run again.

**What ratios cannot carry stays checked apart.** The measuring machine maps all of its GPU's memory,
so ADR-0041's stall does not show on it. A budget that this stall crosses stays debt, until it is
checked with resizable BAR off in the firmware, or the stall is removed.

The Steam Deck measures its own tier on its own hardware ([ADR-0190](0190-uwuis-requirements.md)), so no
ratio applies there. CI keeps checking counters and ratios of times, which no machine changes
([ADR-0175](0175-the-quality-bar.md)).

## Alternatives considered

- **The RX 9070 XT becomes the reference.** This is the simplest option. But it loosens every GPU
  budget by the new card's lead without anyone deciding it. The high tier would then ask for a card
  about a third faster than its class, and a game would miss its 60 frames a second at 3840 × 2160
  on an RX 6900 XT or an RTX 4070 Ti.
- **Ratios from public benchmarks.** This is no work, and it is how the other tiers' ratios were set.
  But games of the market are not the engine's work. A cache-bound benchmark, such as the world's
  transforms over 100 000 entities, may gain far more from the 7800X3D's cache than a game does, and a
  ratio off by 10 to 20 % would let a budget pass that the tier's class misses.
- **One ratio for the whole machine.** This is simpler to keep. But it is wrong in both directions,
  benchmark by benchmark, for the same reason as public benchmarks.
- **The old pair kept as the measuring machine.** Its figures would need no ratio. But the owner no
  longer has the RX 6900 XT.

## Consequences

- Until the first calibration, figures taken on the measuring machine are recorded as uncalibrated
  and check no budget. A milestone that touches a budget in the meantime reports its figures raw and
  says so ([`debt.md`](../debt.md)).
- The first calibration takes a session of the measuring machine at rest, on the owner's go: the
  reference commit built again, its benchmarks run, then the ratios written.
- Every figure after it compares with a budget through a ratio that the engine's own work measured.
  The budgets stay those of the tier's class, and the stricter side wins wherever a ratio is unsure.
- The image tests' tolerances, measured on the RX 6900 XT ([ADR-0030](0030-image-tests-strict-on-the-reference-driver.md)),
  are not budgets. A difference on the RX 9070 XT is read as a difference between drivers, not
  calibrated.
- Reversing this costs a new ADR. The reference figures stay in `measurements.md` either way.

## Validation and reconsideration

- The figures of the reference pair are measured. The new pair's lead and the cache's effect are
  assumed until the first calibration measures them.
- Reconsidered if a reference machine of the high tier becomes available to measure on directly, or
  if the ratios of one kind spread so widely that the largest one, used for new benchmarks, blocks
  work that the tier's class runs within its budget.
