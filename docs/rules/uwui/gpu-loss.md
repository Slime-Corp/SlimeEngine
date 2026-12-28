# A GPU device or a window's surface lost in uwui's desktop host

Concerns: `crates/uwui-desktop/src/recovery.rs`, `crates/uwui-desktop/src/gpu`

What becomes of an application on uwui's desktop host, the crate `uwui-desktop`, when it loses the GPU's *device* (its driver
crashed, was reset or is being updated, the GPU was removed) or a window's *surface* (the images that the window shows).
The engine's runs follow [their own page](../engine/gpu-loss.md).

## A lost device

- **The host replaces it, always, and tells the application nothing:** the application holds no object of the device.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md))
- **It asks for a new one at once, then after waits that double:** 1, 3, 7, 15, 31 and 63 seconds after the loss. The run then
  ends with `EXIT_HOST_FAILED` and the reason of the last attempt, the application stopped (`App::stop`). This is written
  once, in the module `recovery`, for Vulkan, Direct3D 12 and Metal.
  ([ADR-0409](../../adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md))
- **The program lives meanwhile.** Its windows draw nothing and rest, their last image left to the system: the host wakes for
  each attempt, and for nothing else of its own. It still takes the person's input and the program's requests, opens
  windows, and closes when asked.
  ([ADR-0409](../../adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md))
- **Three losses are recovered from within five minutes; the fourth ends the run** in the same way. A loss counts once,
  however many attempts it takes.
  ([ADR-0409](../../adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md))
- **Without a window that has a size, the host waits for no device.** Nothing wakes it, and the attempts start again with the
  next window.
  ([ADR-0409](../../adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md))
- **Which GPU draws is asked anew,** chosen as at the start. From the second attempt on, the host opens the graphics API
  again, which then sees the GPUs of that moment. Another GPU may take the place, and the host does not come back to the
  first by itself. Drawing on the processor itself never takes the place of a card.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md),
  [ADR-0409](../../adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md))
- **One device draws every window, and holds no window's handles.** Once it is lost, every surface and every other object of it
  goes first, as Direct3D 12 needs; then the new device opens for a window that lives, and each window's surface is made
  again.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md),
  [ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))

## A lost surface

- **It is made again at once,** as is one that the graphics API refuses to configure. It is given up when it cannot be made
  again, or at its fourth loss in a row without an image in between.
  ([ADR-0025](../../adr/0025-giving-up-a-lost-surface.md),
  [ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md))
- **Given up, it is made again a second later,** or at once when the window is configured, as by a resize, or its scale
  changes. Once an attempt failed, only a wait that doubles brings the next. The window [holds its frames](frames.md)
  meanwhile.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md))
- **The fourth within five minutes ends the run,** with `EXIT_HOST_FAILED`, the application stopped: each surface given up
  counts, and each attempt that failed. Each window's surface has a budget of its own; past it, the whole run ends.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md),
  [ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **uwui is told nothing of it:** its renderer keeps nothing of a surface, and each frame draws the whole display list.
  ([ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))

## The frames around a loss

- **A device lost at rest is found at the next frame:** nothing polls the device at rest.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md))
- **Once the device or a surface given up is made again, the next frame runs even while the window holds its frames.** The
  image that the lost device presented may never reach the compositor, whose signal would then never come.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md))
- **An image drawn in part is not presented,** as when the GPU's memory runs short: the window keeps the image before. The
  frame is drawn again after a wait that doubles from 100 ms to 1.6 s, reset by an image presented. When the device is lost
  during the draw, its image is dropped too.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md))

## Losses on purpose

- **Tests and tools use the host's own doors,** `Window::lose_device`, which takes how many attempts fail, and
  `Window::lose_surface`. They are public and documented as such, as the engine's are.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md),
  [ADR-0409](../../adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md))

## Not built yet

- **A program's images are made again by the host, from their source,** once a milestone lets the host take images; it takes
  none today. The program gives each with its source, a file or its encoded bytes. The host decodes it, gives it to the
  device, and makes it again after a lost device, the program told nothing. It keeps the source, not the decoded pixels.
  ([ADR-0305](../../adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md))
- **uwui told that a target is lost, then made again,** waits for a host whose platform takes the surface away while the
  window lives, as Android does.
  ([ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))

## See also

- [When uwui's desktop host draws](frames.md)
- [How uwui reaches the GPU, and what a host lends it](gpu.md)
- [The contract between uwui and Yuna](yuna.md): a device lost while a compositor draws uwui's interfaces
- [Errors, open enumerations, panics and crash reports](errors.md)
