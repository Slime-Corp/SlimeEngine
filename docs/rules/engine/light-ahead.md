# Light, geometry and learned models from Stage 9a

Concerns: `crates/slime-render`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

How the engine will light a scene without long computations beforehand, draw meshes of any detail, and use learned
models while a game runs. None of it is built. It comes to `slime-render` with
[Stage 9a](../../ROADMAP.md#stage-9a--production-renderer--010), the production renderer, unless a rule names another
stage. What is drawn today is on the pages of [light](lights.md), [shadows](shadows.md) and [the renderer](renderer.md).

*Tracing* follows rays of light through a scene. *Path tracing* follows each one from surface to surface, as light goes.

## Not built yet

### Before any technique is chosen

- **A reference path tracer comes first,** with a measure of how close an image is to its own. Image tests are judged
  against it, and so are the reference images that a game sets for its look.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md),
  [ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **Tracing in software is built first,** without the GPU's hardware for rays. It serves the reference path tracer,
  which CI runs on drivers that draw with the processor, the modest tier, and the probes below. Rays traced by the
  hardware then accelerate the same tracing. ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))

### Light

- **One architecture of dynamic light serves every [hardware tier](tiers.md).** Only the way of tracing changes: rays
  traced by the hardware; tracing in software; *probes*, points that keep the light that reaches them, updated over
  several frames; or probes cooked. Artists light once, whatever the tier.
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **Each tier uses the way whose image is closest to the reference path tracer's,** at equal GPU time. Ray tracing is
  never required. ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **Reflections, sharp and glossy,** are part of this architecture: the same measure chooses each tier's way.
  ([ADR-0330](../../adr/0330-reflections-materials-models-motion-vectors-and-haptics-written-into-the-roadmap.md))
- **No step of hours, anywhere:** what an artist changes in the light shows at once. Probes are cooked in seconds.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))
- **Rays start on [the engine's own GPU backends](gpu-layer.md),** not on wgpu. When they start is Stage 9a's question,
  answered by measures on RADV, the open Vulkan driver of AMD's GPUs, on the Steam Deck and on Direct3D 12.
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **Path tracing in real time** is the highest setting of the [enthusiast tier](tiers.md#not-built-yet). It shares its
  code with the reference path tracer; the surface and the light that a ray meets are computed by the same code as for
  triangles drawn the usual way.
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **A render of film quality,** without a limit of time, waits until a game asks for it.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))

### Geometry

- **Virtual geometry is the base of all geometry:** meshes as clusters of triangles in a hierarchy of detail, those not
  seen left out by the GPU, small triangles drawn by shaders rather than by the GPU's fixed hardware. Its design is
  decided at the start of Stage 9a, with the architecture of light. So is the way of applying materials that goes with
  it: a *visibility buffer*, an image that says which triangle shows at each pixel, if it is measured better.
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **Foliage is measured apart,** against Unreal's. ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **Meshes cooked in clusters** come with the new form of cooked archives, at
  [Stage 9b](../../ROADMAP.md#stage-9b--content-production--011).
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))

### Learned models

- **While a game runs, a model runs on the engine's own compute shaders,** on every vendor's GPU, without a vendor's
  kit. The [upscaler](hdr-image.md#not-built-yet) and the denoiser, which cleans the noise that few rays leave, come
  first, then faces. All this is settled as Stage 9a starts.
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **Models in tools,** for capture and voice, are decided at the start of Stage 9b.
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **The vendors' accelerations** come at [Stage 9c](../../ROADMAP.md#stage-9c--what-the-native-gpu-backends-open). NVIDIA's
  DLSS and Intel's XeSS, whose kits are closed, are optional crates.
  ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md),
  [ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **A model and its training data have licences that fit the engine's,** checked at each choice.
  ([ADR-0216](../../adr/0216-light-geometry-and-the-gpus-floor.md))
- **Frames generated between two drawn frames** stay off by default in competitive games: they make the game slower to
  answer. ([ADR-0208](../../adr/0208-the-engines-promises-and-systems.md))

## See also

- [Materials](materials.md): the shader in three layers, which light and rays share
- [The render graph](render-graph.md): open to games at Stage 9a
- [What the engine's systems promise](promises.md#sound-fights-characters): language models in play
