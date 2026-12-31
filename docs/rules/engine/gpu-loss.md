# A GPU device, a window's surface or GPU memory lost

Concerns: `crates/slime-gfx/src/gpu.rs`, `crates/slime-gfx/src/surface.rs`, `crates/slime-app/src/windowed.rs`

What a run does when it loses the GPU's *device* (its driver crashed or was reset, the GPU was removed) or the window's
*surface* (the images that the window shows), or when the GPU's memory runs out. `slime-gfx` finds the loss; the windowed
run of `slime-app` decides what follows. A headless run opens no GPU. Programs on uwui alone follow
[uwui's page](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/gpu-loss.md).

## A lost device

- **It stops the run, unless the program chose to go on.** The frame in progress finishes without drawing, the `stop` methods
  are called, and `run` returns `RunError::Gfx` with `GfxError::DeviceLost`, which says why (`LossKind`).
  ([ADR-0022](../../adr/0022-losing-the-gpu-device.md),
  [ADR-0075](../../adr/0075-recovering-from-a-lost-gpu-device.md))
- **A presentation says that it goes on with a new device** (`Presentation::restores_lost_device`), and does not by default. It then
  makes its GPU objects again itself: the engine keeps no copy of what it sent to the GPU. [The engine's own](presentation.md) does.
  ([ADR-0072](../../adr/0072-stage-4b-live-assets.md), [ADR-0075](../../adr/0075-recovering-from-a-lost-gpu-device.md))
- **It does so in two calls, between frames.** `Presentation::gpu_lost` drops every object of the lost device and every clone
  of its `Gpu`, the loads included, whatever their state. The run releases its own, opens the new device and makes the
  window's surface again. `Presentation::gpu_restored` then makes the objects again.
  ([ADR-0075](../../adr/0075-recovering-from-a-lost-gpu-device.md))
- **Nothing holds the lost device when the new one opens:** Direct3D 12 would not open it on the same GPU. By wgpu,
  it opens through the same instance, which then refuses an object of the lost device instead of taking it for a new one.
  ([ADR-0075](../../adr/0075-recovering-from-a-lost-gpu-device.md))
- **Two losses have no new device:** memory that ran out where no caller could be told, and the loss of a GPU when only the
  CPU is left to draw. The run stops with `GfxError::CannotRestore`.
  ([ADR-0075](../../adr/0075-recovering-from-a-lost-gpu-device.md))
- **Where no device opens, the run stops** with the error of the attempt. Then, as after the two losses above, `stop` finds
  no device. Waiting for a driver to come back is the rule of uwui's desktop host alone, as long as the engine does not
  draw as uwui does.
  ([ADR-0075](../../adr/0075-recovering-from-a-lost-gpu-device.md),
  [ADR-0409](../../adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md))
- **After three new devices within five minutes, the next loss stops the run,** whether frames were shown in between or not.
  ([ADR-0103](../../adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md))
- **No device is opened while the run is stopping anyway,** nor while the window's surface is given up (below).
  ([ADR-0075](../../adr/0075-recovering-from-a-lost-gpu-device.md))

## A loss, wherever it is found

- **A loss is an error, never a panic,** whichever thread finds it, in a creation, an upload, a readback or a wait: the call
  returns `GfxError::DeviceLost`. On a lost device, nothing is created.
  ([ADR-0044](../../adr/0044-running-out-of-gpu-memory.md),
  [ADR-0103](../../adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md))
- **A creation returns only objects that can be used.** wgpu holds a device invalid before it reports the loss, so
  `slime-gfx` asks, after each creation of a GPU object, whether the device is still valid.
  ([ADR-0103](../../adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md))
- **The engine never polls the device:** wgpu's `Device::poll` panics on a lost one. What waits for the GPU submits empty
  work, and sleeps in between. ([ADR-0103](../../adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md))
- **After the loss, wgpu's errors are logged at the `debug` level and ignored:** they only repeat that the device is gone.
  Before it, [a wrong use panics](gpu-resources.md#what-fails-and-how).
  ([ADR-0022](../../adr/0022-losing-the-gpu-device.md))
- **An error that the loss causes does not stop the run by itself:** the run handles the loss, as one that it found. This
  holds, once the device is lost, for an error that is `GfxError::DeviceLost` or has it among its causes, passed to
  `Context::exit_with_error` or returned by `gpu_restored`. A presentation thus passes on a failed frame's error without
  looking for a loss, but keeps its cause, which a mere message would hide.
  ([ADR-0103](../../adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md))

## A lost surface

- **It is made again at once,** and the frame is not drawn. A surface that the graphics API refuses to configure counts as
  lost: the window or the display causes it, not a bug.
  ([ADR-0020](../../adr/0020-rendering-in-the-main-loop.md), [ADR-0025](../../adr/0025-giving-up-a-lost-surface.md))
- **It is given up** when it cannot be made again, or when it is lost more than three times in a row without an image in
  between. The log says it once. ([ADR-0025](../../adr/0025-giving-up-a-lost-surface.md))
- **The run goes on without it.** The window [holds its frames](frames.md), and the run makes the surface again, never at
  every frame: at the next event that may change it (the window resized, its scale changed, the focus given, a redraw that
  the system asks), or after a second. Once an attempt failed, only a wait that doubles brings the next.
  ([ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))
- **The fourth within five minutes stops the run,** with `GfxError::SurfaceLost`: each surface given up counts, and each
  attempt that failed, apart from the lost devices.
  ([ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))
- **The last image goes before its surface.** `Surface` destroys the texture of the last image that it gave before it is
  configured again, made again, restored or dropped. An image still held would make wgpu panic on Vulkan, and Direct3D 12
  refuse to resize.
  ([ADR-0103](../../adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md))

## Memory that runs out

- **Where a caller can be told,** its creation returns `GfxError::OutOfMemory` and the device goes on
  ([what `slime-gfx` gives](gpu-resources.md)). wgpu itself loses the device when the memory lacks for some of its needs, such
  as carrying an object's data to the GPU: the creation then returns `GfxError::DeviceLost`. Where no caller can be told, as
  in a creation made by a library built on wgpu, the device is given up as if it were lost, so that the run stops cleanly
  instead of panicking.
  ([ADR-0044](../../adr/0044-running-out-of-gpu-memory.md))

## Losses on purpose

- **Tests and tools lose a device by `Gpu::lose`, a surface by `Context::lose_surface`.** A test goes through wgpu for one
  thing alone: to make the device invalid before the engine is told, as a driver does.
  ([ADR-0075](../../adr/0075-recovering-from-a-lost-gpu-device.md),
  [ADR-0103](../../adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md),
  [ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))

## See also

- [Assets asked for, loaded, copied and dropped](loading.md): what a game's assets become on the new device
- [The run: how it starts, stops and fails](main-loop.md): which error it returns when it has several
- [What the engine's own backends do with a window and a loss](gpu-windows.md)
- [How the engine reaches the GPU](gpu-layer.md): wgpu's other errors, and the door through which uwui is drawn
- [The engine's stages](stages.md): a game suspended, or without its surface, as a normal state from Stage 7
