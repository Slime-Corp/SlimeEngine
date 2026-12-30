# When the engine draws

Concerns: `crates/slime-app/src/windowed.rs`, `crates/slime-gfx/src/surface.rs`

When the engine runs a frame, and when it runs none. The loop is in `slime-app`, the window's images in `slime-gfx`.
Programs on uwui alone follow [uwui's page](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/frames.md).

## The pace

- **Frames run on redraws.** When a frame is due, the loop asks the window for a redraw, which runs it. A redraw that
  the system asks for runs one too: while a person resizes a window on Windows, nothing else would. A frame without an
  image to draw into still runs its fixed steps and its updates.
  ([ADR-0020](../../adr/0020-rendering-in-the-main-loop.md))
- **The schedule.** On every platform, the loop asks for at most `AppConfig::max_frame_rate` frames a second on average,
  60 by default, whatever the display's rate. ([ADR-0021](../../adr/0021-frame-pacing.md))
- **Presenting does not wait for the display.** `AppConfig::present_mode` is `Mailbox` by default: a new image replaces
  the one that waits to be shown. A window that does not offer it gets `Fifo`, which shows every image and may hold the
  loop; the log says so. ([ADR-0021](../../adr/0021-frame-pacing.md))
- **On Wayland, a frame also waits for the compositor's signal** that the window can show a new image, its *frame
  callback*. A display slower than the schedule then sets the pace.
  ([ADR-0187](../../adr/0187-a-hidden-window-at-rest.md))

## At rest

- **A program at rest** draws no frame, and for 10 seconds none of its threads wakes, runs, starts or ends, those of its
  libraries and of the GPU's driver included. CI checks it on Linux, on the editor left alone, on a game paused, and on
  one minimized while its time runs: a dependency that polls fails it.
  ([ADR-0185](../../adr/0185-rest-checked-in-ci.md), [ADR-0187](../../adr/0187-a-hidden-window-at-rest.md))
- **Frames on demand.** With `AppConfig::on_demand`, as in the editor, with a window or without, a frame runs only when
  something asks for one: an event of the window, a tool's request on the [development channel](engine-channel.md), the
  interface while it moves or at its next change, the program. The schedule still caps them.
  ([ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md))
- **A program on demand asks for the frames that its own work needs:** `Context::request_frame`,
  `Context::request_frame_at` for a given time, or a `Waker` from another thread.
  ([ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md), [ADR-0158](../../adr/0158-the-viewport.md))
- **A game keeps its schedule, and rests by its own choice,** through `Context::set_on_demand`, as while it is paused.
  The run never decides it: what a paused game still moves in real time would freeze without a word. The engine's
  [presentation](presentation.md) rests a paused game by default, and a game that moves something then says so
  (`Show::moves_while_paused`).
  ([ADR-0185](../../adr/0185-rest-checked-in-ci.md))
- **The frame that ends a rest** represents the time since what asked for it, not the whole wait; else what moves in
  real time would jump. ([ADR-0185](../../adr/0185-rest-checked-in-ci.md))
- **One frame more after a change.** On demand, a frame in which a command or a tool changed something is followed by
  another, since its updates ran before; for a tool's change, in a hidden window too.
  ([ADR-0381](../../adr/0381-an-input-a-named-value-placed-in-its-step-a-games-own-commands-and-the-frame-after-a-change.md))

## A window that no one can see

- **It holds its frames:** neither the schedule nor the program's requests run any, and the loop wakes on no schedule,
  but to make a lost surface again. This is so on Wayland until the compositor's signal comes; on Windows while the
  window is minimized; on X11 and macOS while the system says that it is covered whole; everywhere while its lost
  surface [waits to be made again](gpu-loss.md). A window covered on Windows, or on X11 under a compositing manager,
  keeps drawing: the engine is not told ([known debt](../../debt.md)).
  ([ADR-0187](../../adr/0187-a-hidden-window-at-rest.md),
  [ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))
- **What asks from outside still gets a frame,** once the compositor's signal is 100 ms late, and at most one every
  100 ms: an event, a `Waker`, a tool's request, a GPU device made again. 100 ms is longer than any display's refresh, so
  that a visible window stays in step with it.
  ([ADR-0187](../../adr/0187-a-hidden-window-at-rest.md))
- **One frame checks each wait for the compositor's signal,** after 100 ms, even if nothing asks: had the last image
  gone to a lost GPU device, the signal would never come. ([ADR-0187](../../adr/0187-a-hidden-window-at-rest.md))
- **Time barely moves meanwhile.** Each frame run while the window holds its frames, and the one that ends the hold,
  represents one period of the schedule at most. A game that must go on while hidden is not supported yet.
  ([ADR-0187](../../adr/0187-a-hidden-window-at-rest.md))

## A GPU slower than the frames

- **Two images at most are left to the GPU.** A frame draws only once the GPU has one image at most to finish, so that
  images never queue up and an input shows within three images' time.
  ([ADR-0344](../../adr/0344-images-that-never-queue-up.md))
- **The loop waits, not the frame,** so that events and a stop are heard meanwhile.
  ([ADR-0344](../../adr/0344-images-that-never-queue-up.md))
- **A `Waker` or a tool's request gets a frame without an image** meanwhile, at most one every 100 ms. A window's event
  runs none: the game receives it at once, and it shows in the next image.
  ([ADR-0344](../../adr/0344-images-that-never-queue-up.md))
- **A run's end waits one second at most for the GPU.** Past it, the surface and the device are never dropped, since
  that would wait. ([ADR-0344](../../adr/0344-images-that-never-queue-up.md))

## Not built yet

- **The display's rate,** at [M6c.Q2f](../../plan/m6c.q2f.md): while frames
  run, one for each refresh of the display that holds the window, on the compositor's signal on Wayland, elsewhere at
  the monitor's rate, read again when the window moves to another. `AppConfig::max_frame_rate` becomes a cap that a
  program may set, as a game that saves power.
  ([ADR-0191](../../adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md),
  [ADR-0271](../../adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md))
- **Frames drawn just in time,** at the same milestone: where the system tells when images show, the engine reads it
  and starts each frame as late as its work allows, as uwui's desktop host does; elsewhere, a frame starts on the signal.
  ([ADR-0309](../../adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md))
- **A wake that draws nothing** comes with uwui's executor of tasks: the loop wakes for them, in a hidden window too,
  and a frame follows only if what they change shows. Until then, each wake asks for a frame.
  ([ADR-0227](../../adr/0227-the-time-that-motion-reads.md))

## See also

- [The time of a frame and of a game](time.md)
- [The quality bar](quality-bar.md): the budgets of rest and of input
