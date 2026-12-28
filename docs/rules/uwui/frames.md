# When uwui's desktop host draws

Concerns: `crates/uwui-desktop/src/pacing.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

When an application on uwui's desktop host, the crate `uwui-desktop`, runs a frame, and when it runs none. Its module `pacing`
decides, for every platform; the layer below, `uwui-windowing`, gives it each platform's *signal*, which paces the frames. The
engine's runs follow [their own page](../engine/frames.md).

## At rest

- **A frame needs a reason:** the interface asks for one (`Ui::needs_frame`, `Ui::next_frame_due`), an event changes it, or a
  wake changes what shows. Otherwise the host waits, with no deadline but the interface's next.
  ([ADR-0271](../../adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md))
- **A program at rest** draws no frame, and in 10 seconds none of its threads wakes, runs, starts or ends, those of its
  libraries, of the GPU's driver and of the system included: a dependency that polls fails CI's test. macOS itself wakes
  programs, which the test there allows for ([known debt](../../debt.md)). ([ADR-0185](../../adr/0185-rest-checked-in-ci.md))
- **On Windows, that test watches again,** three times at most, where nothing ran or started and all that ended were workers of
  the system's thread pool, which lets idle ones go. One watch where nothing at all runs, starts or ends is still asked.
  ([ADR-0329](../../adr/0329-the-hosts-windows-job-made-reliable-a-pools-release-watched-again-turns-within-a-drag-yield-to-input.md))

## While frames run

- **One frame for each refresh of the display that holds the window,** on its platform's signal: on Wayland, the compositor's
  *frame callback*; on [X11](linux.md), the notices of refreshes that the server's extension Present gives, or without them a
  timer at the display's rate, 60 a second where it tells none; on [Windows](windows.md), the display's vertical blank; on
  macOS, the *display link* of the window's view.
  ([ADR-0271](../../adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md),
  [ADR-0317](../../adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md))
- **The rate and the signal are read again** when the window moves to another display, when its scale changes, and when the
  system reports a change of displays. A display of variable refresh paces at its highest rate.
  ([ADR-0271](../../adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md))
- **A new image replaces the one that waits to be shown** where the window's surface offers it (*Mailbox*); elsewhere, as on
  macOS, each is shown in turn (*Fifo*).
  ([ADR-0271](../../adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md))
- **Each window has its own pacing.** One turn of the loop runs one step of the application, then draws each window whose frame
  is due; a wake asks a frame only of those that need one.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))

## Drawn just in time

- **A frame starts as late as its work allows,** where the platform tells when images show: at the signal's time plus the
  display's period, less the frame's work, the longest of the latest ones', and a margin; or at once if that time has passed. An
  input that comes before the start is then in the next image. Where the platform tells nothing, the frame starts on the signal.
  ([ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md))
- **After a rest longer than a period, the first frame starts at once.** After a shorter one, it starts just in time: it reaches
  the same refresh, with the inputs that came meanwhile.
  ([ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md))
- **A frame that misses its refresh widens the margin,** never past a period; frames on time in a row narrow it back. It missed
  if it waited for its start and its image's signal came half a period or more after the refresh aimed at. A frame that did not
  wait, a signal much later, as a hidden window's, and an image shown later than predicted say nothing of the margin.
  ([ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md))
- **A platform that tells nothing of eight images in a row** is no longer believed: frames start on the signal until it has told
  enough anew.
  ([ADR-0341](../../adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md))

## Just in time on Windows

- **Frames start on the signal there by default,** until a measure on a graphics card, which [waits for the
  owner](../../checks-by-hand.md), says which is better. `UWUI_JUST_IN_TIME`, set neither empty nor
  `0`, has them drawn just in time.
  ([ADR-0341](../../adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md))
- **When images showed is read from the statistics of DXGI,** the library through which Windows shows them, only for frames just
  in time or for the trace that `UWUI_TRACE` asks for. Nothing wakes to read them.
  ([ADR-0341](../../adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md))
- **They tell a frame that missed, not the signal,** which comes there whatever became of the image. Images whose frame started
  at its signal, and which were ready half a period or more early, tell how many refreshes Windows takes to show one; a frame
  drawn just in time whose image took more missed.
  ([ADR-0341](../../adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md))
- **The display's period is read from them too,** never from the gaps between signals: those follow the frames, and would
  confirm a period believed too long.
  ([ADR-0341](../../adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md))

## A window that no one can see

- **It holds its frames:** what changes in its interface draws nothing. This is so on Wayland until the compositor's signal
  comes; on X11 while the window is unmapped, or while the server says that it is covered whole; on Windows while it is [hidden
  or covered](windows.md); on macOS from a frame that finds it hidden until some of it shows again; everywhere while its device
  or its surface [waits to be made again](gpu-loss.md). ([ADR-0187](../../adr/0187-a-hidden-window-at-rest.md),
  [ADR-0271](../../adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md),
  [ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md),
  [M6d.7b1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7b1--x11s-window-frames-and-pointer))
- **What asks from outside still gets its frame,** where the interface needs one, once the signal is 100 ms late: an event of
  the window, an input, a wake, an agent's request. 100 ms is longer than any display's refresh, so that a visible window stays
  in step with it. On macOS, and while the device or the surface is lost, nothing is drawn even then.
  ([ADR-0187](../../adr/0187-a-hidden-window-at-rest.md),
  [ADR-0271](../../adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md),
  [ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **The first frame wanted once the signal is that late runs too,** whatever asks for it: had the last image gone to a lost
  device, the signal would never come. ([ADR-0187](../../adr/0187-a-hidden-window-at-rest.md))
- **While a screen reader reads it,** each ask from outside is worth up to three frames, 100 ms apart, while the interface needs
  one, and the times that the interface waits for, as a notification's end, wake it. Then it rests, even if something in it
  moves without end.
  ([ADR-0397](../../adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md))

## Not built yet

- **Frames just in time on macOS** come once the host reads when images show there, at
  [M6d.7d3](../../plan/m6d.7d3.md), after uwui's 1.0.
  ([ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))

## See also

- [The time that motion reads](time.md): the time that a frame is given
- [Motion and effects at their lowest cost](motion.md): how often a motion asks for a frame
- [Windows](windows.md) and [macOS](macos.md)
- [uwui's budgets](budgets.md): input to present, at rest and in motion
