# Hardware tiers, the processor's floor and the GPU's

Concerns: `crates/slime-gfx/src/gpu.rs`, `crates/slime-app/src/processor.rs`, `.cargo/config.toml`, `benches`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

Which machines the engine is designed and measured for, and what a processor and a GPU must offer for a program to start. A *hardware
tier* is a class of machines, with the budgets that a game holds on it. No part of the engine reads a tier yet.
The GPU's floor is in `slime-gfx`, the measures in `slime-benches`.

## The tiers

- **Three tiers:** *handheld*, the Steam Deck, shown at 1280 × 800; *modest*, the class of an RTX 3060 or an RX 6600, at
  1920 × 1080; *high*, the class of an RX 6900 XT, an RTX 4070 Ti or an RX 7800 XT, at 3840 × 2160. The frame rates and
  the memory that a game has on each are in [the quality bar](../../quality-bar.md#hardware), their one home.
  ([ADR-0114](../../adr/0114-hardware-tiers-and-the-gpus-limits.md),
  [ADR-0138](../../adr/0138-the-high-tier-at-3840-2160.md),
  [ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **A game picks the lowest tier that it supports.** ([ADR-0098](../../adr/0098-the-games-the-engine-aims-at.md))
- **The size shown counts; the size drawn is free.** A frame may be drawn smaller, then enlarged to the tier's screen: its
  image is judged by measure, for its stability and against the *reference path tracer*, the slow and exact renderer that
  Stage 9a brings. ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **A technique of the renderer says from which tier it is available, and what replaces it below.** It is measured against
  the tiers' budgets. Today's are drawn on every tier.
  ([ADR-0114](../../adr/0114-hardware-tiers-and-the-gpus-limits.md))

## Their budgets

- **The GPU takes at most about 85 % of a frame's time, the main thread about 70 %.** The two work at the same time; the
  rest is a margin. ([ADR-0114](../../adr/0114-hardware-tiers-and-the-gpus-limits.md))
- **A GPU budget is stated against the RX 6900 XT,** whichever machine measures. Each tier has a ratio to that card, for
  rendering without ray tracing: a tenth, a half, one. A tier's budget times its ratio is what the RX 6900 XT may take at
  the tier's screen. The ratios come from public benchmarks: they are estimates until the tiers' machines are measured
  ([known debt](../../debt.md)). [Another card's figures](quality-bar.md) compare through ratios of their own.
  ([ADR-0114](../../adr/0114-hardware-tiers-and-the-gpus-limits.md),
  [ADR-0335](../../adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md))
- **For the interface, the ratio scales the work of its passes alone.** Between two passes the GPU waits a few
  microseconds, which do not shrink as a GPU gets faster. A tier's budget adds them at their cost on the tier's own
  machine; CI counts the passes. Until that cost is measured on a Steam Deck, the handheld budget of an interface of
  several passes is not judged. ([ADR-0245](../../adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md))
- **The renderer's benchmarks draw at the three tiers' screens.** What they compare with the GPU's budget is the sum
  of the times of a frame's passes, without the gaps between its submissions.
  ([ADR-0117](../../adr/0117-frustum-culling-and-instancing.md),
  [ADR-0138](../../adr/0138-the-high-tier-at-3840-2160.md))

## The floor

- **The *floor* is the least that a GPU's limits must reach,** such as how many textures a shader reads or how large a
  buffer is: today, WebGPU's default limits. A GPU below it is refused as the program starts, with an error that names the
  limit and the value needed, rather than failing during a game.
  ([ADR-0114](../../adr/0114-hardware-tiers-and-the-gpus-limits.md),
  [ADR-0120](../../adr/0120-a-frame-that-owns-what-it-draws.md))
- **The device opens with every limit that its GPU offers,** not the floor's, so that what the engine sizes by the device
  grows with it. ([ADR-0114](../../adr/0114-hardware-tiers-and-the-gpus-limits.md),
  [ADR-0120](../../adr/0120-a-frame-that-owns-what-it-draws.md))
- **All that the engine draws holds within the floor.** The first technique that needs more raises it, or enters a tier,
  measured on Direct3D 12 too. The floor stays within what the tiers' GPUs offer, and lavapipe and WARP, which draw on the
  processor in the checks. What they offer is read, never assumed: a test of `slime-gfx` prints it in CI's log.
  ([ADR-0114](../../adr/0114-hardware-tiers-and-the-gpus-limits.md),
  [ADR-0120](../../adr/0120-a-frame-that-owns-what-it-draws.md))
- **One floor for every tier,** and Vulkan, Direct3D 12 or Metal required. No renderer on OpenGL: it would be a second path
  to keep alike, for hardware that is going. ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))

## The processor

- **On `x86-64`, it has AVX2 and FMA (owner, 2026-12-29):** compilers' level `x86-64-v3`, most of Intel's Core since 2013, every Ryzen.
  `.cargo/config.toml` compiles everything for it. Refused: the first `x86-64`, of 2003, for the 5 % of Steam's machines of
  November 2026 without FMA, some Pentium and Celeron of 2020 among them. On ARM64, every processor has FMA.
- **A program says so plainly on a processor that lacks it,** and stops, by a check of `slime-app`'s before `main`, where such an instruction would end it
  without a word.

## Not built yet

- **A GPU has *mesh shaders* (owner, 2026-12-29),** which make a mesh's triangles by groups, so that a group out of sight costs little:
  NVIDIA's from the GTX 16, AMD's from the RX 6000, the Steam Deck's, Intel's Arc. One way of drawing geometry is then written and
  tested. A GPU without them is refused once [the engine's own backends](gpu-backends.md) draw alone ([N10, then N15](../../plan/n.md#the-steps)): wgpu holds them as
  experimental. Lavapipe has them, and so has WARP on CI's Windows machines, `windows-2025`. Refused:
  an Intel HD 520 of 2015, promised until then for light games; and Stage 9a's measures first, though about one machine of Steam's
  in six lacks them.
- **The floor rises for every tier** as [Stage 9a](../../ROADMAP.md#stage-9a--production-renderer--010) starts: materials in
  a table read by index, textures in arrays, meshes readable as storage buffers, 16-bit floats and subgroups in shaders. It
  is measured on the Steam Deck, on RADV, the driver of AMD's GPUs on Linux, on WARP and on lavapipe.
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **A *minimal* tier, for 2D and light games,** below the handheld one, which stays the floor of realistic 3D. Its machine, its
  memory and its power are named at Stage 9a, among those whose small GPU has mesh shaders.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **Light games have rates of their own,** judged on their test games: in 2D, 60 frames a second on the minimal tier; in
  stylised 3D, 60 on the handheld one, 120 on the modest one, and 120 at 3840 × 2160 on the high one.
  ([ADR-0372](../../adr/0372-the-figures-of-physics-sound-and-animation-and-of-light-games.md))
- **An *enthusiast* tier,** the class of an RTX 4090, at 3840 × 2160. It comes with its top rung, path tracing
  in real time, at Stage 9a or [Stage 9c](../../ROADMAP.md#stage-9c--what-the-native-gpu-backends-open).
  ([ADR-0114](../../adr/0114-hardware-tiers-and-the-gpus-limits.md),
  [ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **A realistic game offers two modes,** at Stage 9a: one of quality, and one of performance at 120 frames a second, on the
  modest tier at 1920 × 1080 and on the high one at 3840 × 2160, drawn smaller then enlarged. What the main thread may take
  there, about 5.8 ms, is measured once Stage 7's render thread exists.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md),
  [ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **Quality is set for each tier,** at Stage 9a. The tier is detected as a game first starts, and games show a menu of
  settings. [The simulation never reads a tier's settings](simulation.md).
  ([ADR-0098](../../adr/0098-the-games-the-engine-aims-at.md),
  [ADR-0331](../../adr/0331-local-play-2d-levels-cameras-video-and-what-a-shipped-game-needs-written-into-the-roadmap.md))
- **The Steam Deck loses detail, never density nor distance:** as many characters, as dense a world, as far a horizon, from
  [Stage 10a](../../ROADMAP.md#stage-10a--large-worlds--012).
  ([ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md),
  [ADR-0217](../../adr/0217-worlds-by-density-generated-and-destroyed.md))
- **The editor's lowest machine is the modest tier,** and it is comfortable there: its 3D views lighten, its interface
  never. No milestone holds the lighter views yet. ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))

## See also

- [The quality bar](quality-bar.md): the budgets, the machine that measures them, what CI checks
- [How the engine reaches the GPU](gpu-layer.md)
- [Light, geometry and learned models from Stage 9a](light-ahead.md): how each tier is lit
- [uwui's budgets](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/budgets.md): the interface's, on each tier
