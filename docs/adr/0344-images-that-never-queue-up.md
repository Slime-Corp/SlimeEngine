# 0344. Images that never queue up: two at most for the GPU to finish, the wait in the loop

- Status: Accepted; supersedes in part [0187](0187-a-hidden-window-at-rest.md) (what a frame asked
  from outside draws while the GPU is behind)
- Date: 2026-12-24

## Context

On a GPU slower than the frames asked of it, the engine's images queued up
([issue 38](https://github.com/Slime-Corp/SlimeEngine/issues/38)): on GitHub's hosted
`windows-2025`, where Direct3D 12 runs on WARP, Microsoft's driver on the processor, the editor's
image was ten seconds and more behind the person, a minimized window drew on for 17 s, and a game
that Play stops was ended by the editor, whose limit is 10 s, as if it had failed.

The surface asks wgpu for two images at most (`desired_maximum_frame_latency`). The cause was sought
by counting, at each present, the images that the GPU had not finished, and how long acquiring the
image had waited, on 2026-12-24:

- **wgpu waits for one second, then gives the image anyway.** On Direct3D 12, wgpu 30 waits on the
  swap chain's *latency object*, which Windows signals as an image leaves the queue; past a second,
  it takes the wait's end for a success. Each image acquired so is one more in the queue: it grew
  by one at each wait of a second, and at no other time.
- **Only images that take the GPU more than a second meet it.** `widgets` in a small window, 0.5 to
  0.7 s an image, never had more than two waiting; at 1920 × 1080, 1.3 s an image, they came to
  15, and it took 19 s to close. Mailbox and Fifo did the same. uwui's desktop host asks the
  same of wgpu, and its example's images took 0.2 s.
- **Each frame acquires one image**, and submits twice: the engine submits nothing besides.
- **Vulkan holds.** There wgpu answers that no image came in time, and the frame is not drawn.
  Lavapipe finishes each image as it is presented: none ever waited.

While wgpu waits, the main thread is held: the window's events and a stop wait too, up to a second,
and as long as the GPU takes if the wait had no end.

With two images at most, *Hunna Wood* still did not stop in time there: one image of its zone took
WARP 14 s, and 32 s beside the editor's own. Two waits were left:

- **A tool's request is answered within a frame** (ADR-0187), the one to stop included: a frame
  that waits for the GPU held it back.
- **wgpu waits for the GPU as it lets the surface and the device go**, until every image given to it
  is finished: 25 s. So it does before it configures the surface again, after a resize.

[ADR-0021](0021-frame-pacing.md) paces the frames by a schedule, and
[ADR-0187](0187-a-hidden-window-at-rest.md) by the compositor's signal; neither looks at the GPU, for
which this decision adds a third wait. The owner chose the bound and its place on 2026-12-24.

## Decision

**Two images at most.** A frame starts only once the GPU has at most one image left to finish: with
the frame's own, one that it draws and one ready behind it. A GPU that keeps up then never waits for
the processor. An input shows within three images' time, whatever the GPU's speed.

**The surface counts them.** `Surface::has_room` tells whether a frame may start, from what wgpu
tells of the work submitted (`Queue::on_submitted_work_done`), the same on every graphics API. It
never blocks. wgpu learns what the GPU finished as work is submitted, so each question asked while
the GPU is behind submits an empty piece of work. A lost device, whose images are never finished, has
room: the frame finds the loss.

**The loop waits, not the frame.** While there is no room, the windowed run starts no frame and goes
back to its loop, which hands on the window's events and stops at once when asked. It asks again
after a sixteenth of the time already waited, between 1 and 16 ms: the image ready behind keeps the
GPU busy meanwhile. The frame then starts with the latest input. Every frame waits so, those that
something outside the loop asks for while the window is hidden included. At rest, nothing asks.

**While the person resizes a window on Windows**, the system runs a loop of its own, where only a
redraw runs a frame (`slime_platform::EventHandler`): a redraw that finds no room waits as long as
the loop would, 16 ms at most, and asks for another, so that the window's last size is drawn.

**What waits for a frame gets one, undrawn.** While there is no room, a wake of the run's `Waker`,
which a thread and the development channel give, or a request of the channel's that waits for more
frames, runs a frame without an image, every 100 ms at most, as a window that holds its frames does.
The next frame with room draws what it could not. An event of the window runs none: it reaches the
game at once, and shows with the next image.

**A resize waits for the images before**, in the loop as well: the surface is configured again only
once the GPU has finished them all, so that wgpu has nothing left to wait for.

**A run ends without the GPU.** Its end waits for the images presented for one second at most
(`Surface::close`). Past it, the surface and the device are never dropped, and the system takes them
back as the process ends, just after.

**An image is counted until wgpu forgets it**, not only until wgpu tells that it is finished: when
the graphics API refuses to configure the surface, wgpu 30 drops what would have told
(`wgpu-core`'s `Device::configure_surface`). An image counted for ever would leave no room again.

**Checked in CI.** `slime-app`'s test `gpu_behind` runs on the Windows runner, its images calibrated
to take more than a second: an input shows, and a minimized window's GPU rests and stays so, within
four images' time; the pointer's moves are heard within half a second, the window resized meanwhile; and with
images of 4 s, the process of a run that a thread asks to stop ends within 2.5 s. It fails without
these decisions.

## Alternatives considered

- **wgpu's wait without its limit of a second**, in the acquisition: the smallest change, but the
  main thread is held for as long as an image takes, 2.6 s measured: neither events nor a stop, and
  a frame that shows inputs already old.
- **A thread of its own for drawing**: the simulation would go on at its pace while the GPU is
  behind; a large change of the engine's frame, which this one leaves possible.
- **A longer limit for Play's stop**: the editor would wait for a game that saved its run long ago.
- **One image**: the shortest delay, but the GPU rests while the processor prepares the next image.
- **Three images**: one more image of delay, and a stop too close to the editor's limit for images of
  2.5 s, for no gain measured.
- **A thread that waits for the GPU and wakes the loop**: no question asked again and again, but
  wgpu's blocking wait panics once the device is lost
  ([ADR-0103](0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md)).

## Consequences

- A fast GPU loses no frame: on an RX 9070 XT, kept busy by images of 4 ms, and at 240 frames a
  second with images of 2 ms, as many frames came with the bound as without
  ([`measurements.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#f1-images-that-never-queue-up)).
- While the GPU is behind, the loop wakes up to a thousand times a second, less as it waits longer.
- The simulation runs with the frames: on such a GPU, it slows down once frames are further apart
  than `AppConfig::max_frame_delta`, as before.
- The main thread still waits for the GPU, for the two images at most, in three rare places: a run
  that ends with a device given up while it works, a surface made again after its loss, and a device
  replaced ([`debt.md`](../debt.md)).
- A program that goes on after such a run keeps in memory what the GPU held, and on Linux its window
  stays on the screen; the engine's programs end with their run.
- While the GPU is far behind and a tool or a thread wakes the run, the simulation advances in frames
  that nobody sees, ten a second at most.
- uwui's desktop host keeps wgpu's limit alone, and its images would queue up past a second each
  ([`debt.md`](../debt.md)).
- A program that calls `Surface::acquire` without asking `has_room` has wgpu's limit alone.
