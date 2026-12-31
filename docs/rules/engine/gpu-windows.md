# How the engine's own backends draw into a window, and lose their device

Concerns: `crates/slime-gfx/src/native/vulkan/window.rs`, `crates/slime-gfx/src/native/vulkan/window`, `crates/slime-gfx/src/native/vulkan/fault.rs`, `crates/slime-gfx/src/surface.rs`

What [the engine's own Vulkan](gpu-backends.md) does with the images of a window, and with a device that is lost. What a run decides then is the same as by wgpu, and is told [on its page](gpu-loss.md); so is [the pace of frames](frames.md).

A *surface* is a window as Vulkan knows it, and a *swapchain* its images of one size. The window *lends* an image for a frame, and takes it back to show it. A *semaphore* orders what the GPU and the window do.

## The images

- **`surface.rs` decides, each backend obeys:** when the images are made again, how many losses in a row give a surface up, when a frame has room, are written once, for wgpu and for the engine's own.
- **Three images,** or what the window allows: [the two that the GPU may have to finish](frames.md), and the one shown.
- **Each loan has a name of its own,** which the state of the image and the recordings carry: the driver gives the same image again, and a clone of a target kept too long would draw into the next frame. A use after the window took the image back panics, whichever thread makes it, before anything reaches the driver.
- **The first submission that uses an image waits for the window, and each that uses it signals a semaphore of its own,** for all of which the window waits: several submissions may draw one frame, from several threads.
- **An image that nothing drew is shown black,** cleared by a submission of its own.
- **A frame dropped without being shown costs all the images:** Vulkan 1.3 takes one back only by showing it. They are made again at the next frame, once the GPU has finished with them.
- **The images are destroyed once a wait for the whole device says that its work is over,** by a thread alone in the queue: Vulkan 1.3 has no other way to tell when the window has done with their semaphores. If the device cannot be waited for, they stay until the program ends, and the log says it.
- **The size is the one last told of the window.** It may have changed since, which the validation layers would call a fault: that message alone is silenced, with its reason, in `crates/slime-gfx/src/native/vulkan/instance.rs`.
- **Wayland and X11 only.** Windows is [Direct3D 12's](gpu-backends.md#vulkan-direct3d-12-shaders).

## The loss

- **A loss is recorded by the call that meets it,** on whichever thread, and every later call sees it: no driver tells it behind the engine's back, as wgpu does.
- **The new device opens by a new instance of Vulkan,** so that nothing of a driver that failed is kept. An object of the lost device is refused by its identity, as [any other device's](gpu-resources.md#what-fails-and-how).
- **A thousand losses in a row leave nothing:** no thread nor file, no object of the engine's, and memory that settles: the last 800 add 4 MiB at most, for what the driver's allocator moves. `a_thousand_losses_leave_nothing` loses the device at each moment of a frame in turn, alone in its process, since the system counts for the whole of one: `scripts/check.sh vulkan` runs it.
- **`SLIME_GPU_FAULT_REPORT=1` adds to the reason of a loss what the GPU was doing,** by `VK_EXT_device_fault`: the addresses that failed, and the driver's own words. Off otherwise, since a driver may keep, for it, what it would not.

## What checks it

- **Without a compositor,** on `VK_EXT_headless_surface`, a window that nobody sees, which lavapipe has: `crates/slime-gfx/src/native/vulkan/tests/windows.rs`. Each call of a window is made to fail there too, for lack of memory, by a lost device, a lost surface and images out of date.
- **In a headless Yuna,** every windowed test, example and session of agents runs by both ways: `scripts/check.sh windowed`, then `windowed-vulkan`. In `game-vulkan`, each game draws the same image by both and comes back from a lost device, and an agent drives *Hunna Wood*; its night, the open world's day and a run resumed at the start are wgpu's alone.

## See also

- [A GPU device, a window's surface or GPU memory lost](gpu-loss.md)
- [In which order the GPU works, and in what memory](gpu-order.md)
