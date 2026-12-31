# What the GPU layer gives: resources, bindings, passes, submissions

Concerns: `crates/slime-gfx`

How the engine makes objects on the GPU, hands them to shaders, draws and reads back: the rules of `slime-gfx`, the
*GPU layer*, for who uses it or extends it. It stands on wgpu, the library that calls the graphics drivers, under
[rules of its own](gpu-layer.md).

## Objects

- **Each kind of GPU object is a type of the engine's,** made by a method of `Gpu`, as `RenderTarget` or
  `RenderPipeline`. Its clones share the object, freed with the last of them: no table of identifiers, nothing to
  destroy by hand. Each takes a label, which names it in errors and in the tools that capture a frame.
  ([ADR-0017](../../adr/0017-gpu-resource-types.md))
- **The layer grows by pieces, each with its first user.** What it lacks, a format or a kind of binding, enters as a
  type or a method of its own once something needs it. It stays thin: wgpu's groups of bindings show through on purpose.
  ([ADR-0115](../../adr/0115-what-the-gpu-layer-gives-the-editor.md),
  [ADR-0026](../../adr/0026-resource-binding-and-depth.md))
- **One type for each use of a buffer:** vertices, indices, uniform values, storage. A buffer used as another then does
  not compile. ([ADR-0026](../../adr/0026-resource-binding-and-depth.md),
  [ADR-0117](../../adr/0117-frustum-culling-and-instancing.md))
- **Vertices and uniform values are given as bytes,** which the caller packs (`to_le_bytes`). No crate that casts
  structures to bytes comes in until a structure needs one. ([ADR-0017](../../adr/0017-gpu-resource-types.md),
  [ADR-0026](../../adr/0026-resource-binding-and-depth.md))
- **An object belongs to its device,** which threads share through clones of its `Gpu`. Each device opened, one that
  replaces a lost device too, has an identity that its objects carry. Every use of an object checks it, in every build,
  and panics at the line of the caller that mixed two devices: wgpu would act on another object without a word.
  ([ADR-0073](../../adr/0073-loading-scenes-in-the-background.md),
  [ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))

## What fails, and how

- **Every method that makes a GPU object returns a `Result`.** When the GPU's memory cannot hold the object itself, the
  error is `GfxError::OutOfMemory`, with the label: nothing is made, the device still works, and the program frees
  memory or asks for less. It is `GfxError::DeviceLost` on a device already lost, or that the creation loses, as when
  memory lacks to carry the object's data ([what follows](gpu-loss.md)).
  ([ADR-0044](../../adr/0044-running-out-of-gpu-memory.md))
- **A shader or a pipeline refused is an error,** `GfxError::Shader`, with the message of the compiler of WGSL, or
  `GfxError::Pipeline`, whose message says what does not fit: a file changed while a program runs brings them. So
  is one that the driver of Direct3D 12 refuses; on Vulkan, wgpu takes a driver's refusal for a lost device.
  ([ADR-0017](../../adr/0017-gpu-resource-types.md))
- **A misuse is a bug, and panics,** as the rustdoc says under `# Panics`: at the call that is wrong, with the names of the
  pass and of the objects, in every build. `slime-gfx` finds by itself each one that would reach the driver, since [the
  engine's own backends](gpu-backends.md) have no wgpu to find it; one [goes unreported](../../debt.md), a window's
  frame dropped. Whatever enters the API brings its checks: a
  message that begins with `wgpu error` means that one is missing.
  `crates/slime-gfx/tests/misuses.rs` lists what is refused, each with its test.
- **A draw checks without allocating:** a pass compares what it has set at the first draw after it.

## What shaders read

- **A pipeline declares all that its shaders read.** A binding that no layout holds is refused as the pipeline is made,
  never inferred. ([ADR-0026](../../adr/0026-resource-binding-and-depth.md))
- **A uniform binding declares its size,** that of the buffer that its code writes. A shader that reads more is then
  refused as its pipeline is made, not by a panic at a draw. ([ADR-0077](../../adr/0077-hot-reload-of-shaders.md))
- **Later passes can read every offscreen target of color or of depth,** without a flag at its creation. One of several
  samples per pixel is read sample by sample, never through a sampler nor back to the CPU. A window's image cannot be
  bound. ([ADR-0033](../../adr/0033-gpu-layer-for-multi-pass-rendering.md),
  [ADR-0060](../../adr/0060-resolving-the-samples-weighed-by-their-brightness.md),
  [ADR-0159](../../adr/0159-picking-and-the-selection.md))

## Targets and textures

- **Depth is reversed,** as [the renderer](renderer.md) has it: no pipeline compares with *less*, which would never
  pass, and a negative `DepthBias` pushes a surface away. Depth is a 32-bit float without stencil, whose precision is
  the same on every driver.
  ([ADR-0047](../../adr/0047-reversed-depth-with-an-infinite-far-plane.md),
  [ADR-0026](../../adr/0026-resource-binding-and-depth.md))
- **A target has one sample per pixel, or four** (`MULTISAMPLE_COUNT`): four are guaranteed without an optional feature,
  eight are not. ([ADR-0059](../../adr/0059-multisampling-in-the-gpu-layer.md))
- **Every target of an sRGB format can be seen without its encoding,** as [the interface](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/colour.md) needs to
  mix its colors. A window that does not allow it is refused (`GfxError::SurfaceWithoutEncoding`), not drawn otherwise.
  ([ADR-0137](../../adr/0137-the-canvas.md))
- **`Gpu::create_texture` computes every mipmap,** the smaller copies read when a texture is drawn small, down to one
  pixel: on the CPU, on the calling thread. A caller that has them gives them to `Gpu::create_texture_with_levels`, as
  [cooked textures](cooking.md) do. ([ADR-0032](../../adr/0032-mipmaps-computed-at-texture-creation.md),
  [ADR-0039](../../adr/0039-image-based-lighting-computed-on-the-cpu.md))
- **`slime-gfx` never writes texels with wgpu's `write_texture`,** which copies them under a lock that every submission
  takes, and holds up frames. It writes them into mapped buffers, outside any lock of wgpu's, then submits their
  copies, at once or [within a budget for each frame](loading.md).
  ([ADR-0074](../../adr/0074-uploading-textures-without-holding-up-frames.md))

## Drawing and reading back

- **Drawing is recorded in closures,** such as `Gpu::submit`'s, which takes the passes of one submission. A pass never
  outlives its closure, so that wgpu's lifetimes stay inside. [The render graph](render-graph.md) says how many passes
  share a submission. ([ADR-0017](../../adr/0017-gpu-resource-types.md),
  [ADR-0041](../../adr/0041-render-graph.md))
- **One thread at a time submits work, shows a window's image, or configures or drops the window's surface,** under one
  lock, in `crates/slime-gfx/src/queue.rs` or [the own backend's](gpu-order.md): Vulkan forbids two threads on one queue, and any while a swap chain goes.
  A window's image is refused there once its window took it back.
- **A pass declares all that it uses.** What it draws into, then, in any number, every other target that the groups it
  binds hold, read by its shaders or not, drawn before or not: [the engine's own backends](gpu-backends.md) place their
  barriers from that list alone. A group that holds a target left out panics as it is bound, in every build. Textures and
  buffers are not listed: no pass writes them. A pass has one color target, in a list, since a pipeline writes one. Checked
  by `crates/slime-gfx/tests/passes.rs`; what the renderer declares, by `crates/slime-render/tests/shadows.rs`, and the
  interface, by the tests of `crates/slime-app/src/drawing.rs`.
- **`Gpu::read_render_target_later` reads a target back without holding up a frame.** Its `Readback` never waits for the
  GPU, nor [polls](gpu-loss.md) it: the texels come a frame or more later, and only if more work is submitted meanwhile,
  which is when wgpu sees the copy done. On a lost device, it gives the loss. The other methods that read back wait.
  ([ADR-0130](../../adr/0130-picking.md))
- **A window's image is read back only where the window's system allows it;** elsewhere the read returns an error.
  ([ADR-0122](../../adr/0122-the-development-channel.md))
- **An optional feature of a GPU is asked for only where it is offered.** On a GPU that cannot time its work,
  `Gpu::create_timer` gives no timer, and all else works; one that cannot read block-compressed textures refuses them
  with an error. ([ADR-0031](../../adr/0031-dev-overlay-with-egui.md),
  [ADR-0069](../../adr/0069-the-asset-pipeline.md))

## Not built yet

- **Compute shaders, and draws whose counts the GPU writes** (*indirect*), come with their first users, from
  [Stage 9a](../../ROADMAP.md#stage-9a--production-renderer--010). Until then shaders only read storage buffers. A
  buffer whose caller declares its uses waits for one that needs two kinds of binding,
  storage and indirect draws.
  ([ADR-0115](../../adr/0115-what-the-gpu-layer-gives-the-editor.md),
  [ADR-0117](../../adr/0117-frustum-culling-and-instancing.md))

## See also

- [Hardware tiers and the GPU's floor](tiers.md): the limits that every GPU must reach
