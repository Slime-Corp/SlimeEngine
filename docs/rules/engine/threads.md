# Threads, and what may cross them

Concerns: `crates/slime-app`, `crates/slime-render`, `crates/slime-gfx`, `crates/slime-world`, `crates/slime-channel`,
`crates/slime-platform`

Which threads an engine's program has, what each does, and which types may go from one to another. What computes in the
background is on [the task pool's page](tasks.md).

## The threads

- **The main thread runs the game.** `run` drives the simulation and the presentation there, and the renderer records and submits
  its passes on the thread that calls it.
- **Every other thread waits rather than computes,** the pool's apart: the renderer's uploader, which submits the copies of what the
  loads bring; the channel's, one that accepts and two for each connection; the handler of termination signals and the one that
  logs for it; a dialog of the system while it is open; the adapter of screen readers, whose questions the event loop answers.
  ([ADR-0107](../../adr/0107-the-execution-model.md), [ADR-0118](../../adr/0118-the-task-pool-and-the-copies-to-the-gpu.md),
  [ADR-0157](../../adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md))
- **Submissions wait while a window's surface is configured.** wgpu fails to configure one when another thread submits work
  meanwhile, as the uploader does, so the `Gpu` holds them back, from any thread. [The engine's own Vulkan](gpu-windows.md)
  holds them back only to show an image, and as the images of a window are destroyed.

## What may cross

- **A public type says whether it is `Send` and `Sync`,** in a test where one can hold it, a module `threads` in the crate's
  `lib.rs`, else in its rustdoc. A change that takes either away breaks the plan for a render thread and for systems run at once: it
  is a decision, not a detail.
- **Shared between threads:** the `Gpu`, whose clones share its device, and all that it creates; loads, handles and the asset cache;
  worlds, scenes, reflected values; the simulation's host and its `Control`; the channel's messages and its `Listener`; a display list,
  fonts, canvases; the editor's core.
- **Moved, but used by one thread at a time** (`Send` alone): a `GpuTimer`, and so the `View` that holds it; a `Readback`; a request in
  flight, `Pending`.
- **Kept on the thread that made it:** an interface, `Ui`, and so the dev overlay that holds one.
- **A frame owns what it draws:** scenes, their instances and `slime-world-render`'s frames are `'static`, so that a frame built on one
  thread is drawn on another. ([ADR-0120](../../adr/0120-a-frame-that-owns-what-it-draws.md))

## See also

- [How the engine computes](tasks.md)
- [What the GPU layer gives](gpu-resources.md)
