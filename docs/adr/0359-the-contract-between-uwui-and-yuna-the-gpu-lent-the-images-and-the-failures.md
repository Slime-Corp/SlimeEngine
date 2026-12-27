# 0359. The contract between uwui and Yuna: the GPU lent, the images and the failures

- Status: Accepted; superseded in part by
  [0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md) (how uwui reaches the GPU that Yuna lends);
  superseded in part by [0405](0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md) (a panic while dropping, and whether a move of an interactive box is known)
- Date: 2026-12-25

## Context

Yuna, the owner's Wayland compositor, draws its own interfaces with uwui, the choice of what to
share first
([ADR-0266](0266-uwui-targets-the-owners-shell-its-lock-and-login-screens-and-what-yuna-draws.md)).
[ADR-0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md) has what
each gives the other written before Yuna builds its side, its milestone M2.11.

Fixed before this ADR: uwui runs in Yuna's process, on Yuna's Vulkan device; Yuna owns the loop, the
images, the clock and the focus; uwui never waits, says when it next wants a frame, and a fault of
its own leaves Yuna standing; no maker of GPUs is assumed. The engine's way stays as it is, uwui
recording into its host's encoder
([ADR-0244](0244-the-engine-lends-its-device-through-a-guarded-door.md)).

What makes it hard, read in wgpu 30.0.2 and seen on the owner's machines:

- Mesa's driver for AMD gives **one** graphics queue, which one thread at a time may use. uwui's
  renderer reaches it through wgpu, which waits for the whole queue when it is dropped, and submits
  in places that do not say so.
- A submission of uwui's delays any frame of Yuna's sent after it by its whole length.
- wgpu's `submit` returns nothing when the device refuses the work.

A trial, thrown away, ran on 2026-12-25 on an RX 9070 XT, an integrated Raphael GPU and llvmpipe,
**on a loaded machine, so that only its large gaps count**: wgpu took a device lent by another
renderer, drew the same image to the byte, and was dropped and made again after a panic, a
submission refused and memory refused. With the queue's lock held around wgpu's calls, dropping
uwui kept the host from submitting for some 12 ms; through the door below, for less than 0.1 ms.

## Decision

The owner's decisions of 2026-12-25. *Host* is Yuna, *guest* is uwui, a *target* is an interface on
one output, and the *GPU half* is all that the guest holds on the device.

**One small crate, in uwui's repository,** holds this contract: its types, a stand-in for each side
and the cases below, with no dependency on uwui, wgpu or `ash`. Yuna's M2.11 is cut in two: the
crate first, then Yuna's side. It is the one code that uwui's repository takes before the move.
Events, answers, questions, preferences and meaning stay uwui's API for hosts
([ADR-0248](0248-the-hosts-api-cut-in-five-built-where-it-is-read.md)).

**The guest is passive.** The host calls, it answers: no thread, no clock, no file read but in
`prepare`. The same calls run on a task of the host's, or inline under a manual clock. The task's
scheduling priority is never below that of the host's own thread. A wait remains: a guest that the
scheduler stops with the door's lock in hand keeps the host waiting, up to 5 ms in the trial, at
equal priority on a loaded machine. Before a first interface opens, there is neither task nor GPU
half.

**The device** is lent as raw Vulkan handles, with the versions, extensions and features turned on.
No type of `ash` or wgpu crosses. The guest publishes the names that it requires, and those to turn
on wherever the GPU offers them: wgpu trusts what the GPU offers, and drops its own checks for it.
It publishes too what its images need: usages, view formats and flags. Anything lacking is refused
by its name, and the host goes on without hosted interfaces.

**The queue is reached through the host's door,** which gives `submit`, the last number accepted,
and whether a number is reached. The guest puts it in the table of functions that it gives wgpu, in
place of the four that submit or wait for idle.

- Its lock is held during the driver's call alone. It never holds work back, and never panics.
- After each submission it signals the next number on a timeline semaphore of its own. It may put
  batches of its own before and after the guest's, to time them, and signal there what wakes the
  host's loop, which polls nothing at rest.
- Waiting for idle waits for the guest's own work, never the host's.
- Closed, it refuses everything: a guest that was given up cannot come back and draw.
- The guest opens no wgpu surface. wgpu's crates are pinned to exact versions.

**Images.** The host makes two or three for each target: 8 bits a channel, RGBA or BGRA,
sRGB-encoded and **then** multiplied by alpha. An image is handed over when nothing reads it any
more, *undefined* the first time and after any fault, else in the layout for sampling, in which it
comes back. It is shown once its number is reached; until then the one before stays. Format,
encoding, primaries, reference white and whether alpha multiplies encoded or linear values are open
values, for Yuna's colours to come; version 1 has the one above.

**A frame.** `next` answers now, at a time, or never, and is asked again after each call. `draw`
takes the image, the time at which it will show and the level of effects. It answers drawn, with
its number and its layout's; unchanged; or a fault. If the door's number did not move, it is a
fault, whatever wgpu said. Times are the host's clock plus the time asleep. A new size or scale is
a new set of images.

**Cost.** The host times the guest's work on the GPU, once what precedes it has ended, which costs
a little itself. When an image costs too much, **the host asks for fewer effects first, then for a
whole division of the output's rate**, kept a second at least. Each submission has a budget;
atlases and pipelines are made in `prepare`, in pieces. The figures are set on the first real
interface: the trial's stood at 0.05 ms on the RX 9070 XT and 1.4 ms on the integrated GPU.

**A press that grants something** counts only if it began once the layout shown had stood 500 ms,
uwui's `PERSON_ROOT_DELAY`; the delay starts again when an interactive box moves, comes or goes.
Refusing works at once. The keyboard's choice follows the item, never its rank. **A session that
locks refuses the question that is open.** So does any fault, closing, or the asker's end: never a
grant.

**Failures.** `release` drops the GPU half without waiting; the host calls it once the guest's last
number is reached, or the device is lost.

| What fails | What happens |
|---|---|
| A panic in uwui or an interface | Caught inside the call. That interface closes, the GPU half is made again, the other interfaces keep their state. Inline too: the host marks its thread for the call alone, and its panic hook then lets it unwind |
| The device lost or replaced, a submission refused, memory lacking | `release`, then lent again; states kept. A second lack of memory in a row closes the interface |
| A call past its limit, the host's to set, longer for `prepare` and on a software device | On a task: the door and the interfaces close, the session goes on. Interfaces open again if the call returns, else once Yuna restarts; the person is told, since the thread, detached, may keep a core busy. If the device is lost meanwhile, it is leaked with its images, and a new one made beside. Inline: **not contained**, the host's thread is the one stuck |
| A panic while dropping, once the first was caught | What is left is leaked, and the host counts it |
| The guest stuck inside the driver; a second panic while the first unwinds, an abort, a stack overflow, undefined behaviour | **Not contained**: Yuna's keeper, which comes with its Stage 2b, restarts it |
| GPU work without end | **Not contained**: the screen stops until the driver resets, then the device is lost, as above |

**Versions.** Yuna names one exact commit of uwui, which holds the contract and the guest: two
versions never meet, and nothing is read at run time. The compiler does not see a change of what a
side must *do*: it is a new version, with a case that fails before it, and Yuna runs the cases at
each change of that commit or of wgpu's version.

**Left out of version 1:** live windows inside an interface, designed with Yuna's overview; blur;
what changed between two images; HDR; a second GPU, though each target names its GPU half.

**What it asks of E1**, the element's contract, without designing it: a `Ui` can be dropped after a
panic at any point, without panicking; nothing shared, fonts or themes, is left half changed; the
renderer is made again without touching a `Ui`; a layout's change is known, for the delay above.

### The cases of the test

Each side runs them against the other's stand-in, then the two together; on a software device in CI,
on a GPU in an agent's run. None is judged by a duration.

1. The device made with the guest's names is accepted; the validation layer is silent, but for
   faults of wgpu's listed by name.
2. A name lacking is refused by that name; the host goes on.
3. Every call on the queue is counted below the door, and none missed it.
4. A control: without the lock, the validation layer reports the queue used by two threads.
5. The image lent equals, to the byte, the one that uwui draws alone.
6. A submission that wgpu swallowed is a fault, never an image.
7. The door closed refuses a thread that comes back.
8. An image held back by a semaphore: the one before stays, the host's frames go on.
9. No image free: nothing is drawn, and drawing starts again when one is.
10. At rest: no call, no submission, no wake.
11. Under a manual clock, times given and asked are kept, the time asleep counted.
12. The size and the scale change with an image in flight; everything old is freed.
13. Two targets on outputs of different rates and scales.
14. A panic in an event, in a draw, before and after a submission, and while dropping; on a task,
    and inline with Yuna's own hook.
15. A fault on the first image; the next is whole.
16. The device lost at rest, in a draw and with an image in flight, through a replaced function.
17. Memory refused at each allocation in turn.
18. A call past its limit that returns, and one that never does, the device lost meanwhile, on a
    thread and a real clock.
19. Closing with an image in flight; the asker gone; the session locked: the question is refused.
20. A press or Enter begun too early, at the opening and after a move, grants nothing; the
    keyboard's choice follows its item when the list moves.
21. Too costly: effects go first, then the rate, which does not swing back at once.
22. The host's timing of a known work of the guest's leaves its own out, but for the timing's cost;
    the end of that work wakes a host at rest.
23. The tree of meaning names what is shown; unread, nothing is computed.
24. By a person, on a GPU: work without end, the driver's reset, the interface back.

## Alternatives considered

- **The queue's lock lent to uwui**, held around wgpu's calls: the simplest to read. But a call
  forgotten is undefined behaviour, and dropping uwui stops the host, as measured.
- **The driver's own lock**, `VK_KHR_internally_synchronized_queues`, which the draft's challenge
  preferred: no lock of ours, and as good in the trial. But it needs Mesa 26.1, leaves out machines
  that Yuna could serve, and the host can no longer refuse a guest given up. It is the way to look
  at again when every driver served has it.
- **Both**: two paths to test for no gain seen.
- **uwui on a device or in a process of its own**: refused by Yuna's
  [ADR-0106](https://github.com/Slime-Corp/Yuna/blob/main/docs/adr/0106-vulkan-alone-and-uwui-hosted-for-what-yuna-draws.md).
- **Effects lowered alone**: always fluid, but an interface still too costly makes the whole screen
  miss frames. **The rate alone**: simpler, but less fluid on modest machines, which Yuna refuses.
- **A delay at the opening alone**: a list that moves later still shares the wrong window. **A
  second press to confirm**: a gesture more each time, and an Enter already on its way still
  confirms.
- **The question suspended while locked**: nothing to ask again, but an asker that may be gone.
- **Live windows in version 1**: designed before the overview that needs them.
- **The crate in Yuna's repository, moved later**, or **everything after uwui's Stage 1**: a
  contract shaped by one side, or Yuna's faults found late.

## Consequences

- `uwui-render` still takes a wgpu device: nothing changes for the engine. The code over wgpu that
  makes this device is new, about 3 milestones with its interface (estimated,
  [ADR-0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)).
- uwui must draw at several levels of effects.
- Yuna changes parts of its ADR-0080 (a guest that hangs no longer restarts it), 0106 (the guest
  submits through the door, whose semaphore it is; several images a target) and 0135 (one queue
  where the driver gives one) in its own repository.
- A lock is shared between Yuna's thread and uwui's task, and each change of wgpu's version costs a
  run of the cases.

## Validation and reconsideration

Not verified: a real loss of the device or a real hang of the GPU; a driver other than Mesa's for
AMD and llvmpipe; any time on a quiet machine, measured again at M2.11.

What wgpu asks of the whole device, `robustBufferAccess` and `VK_EXT_robustness2`, was measured on
Yuna's own drawing, its example `compose` with and without them, twice each: 0.5 % at most by case
on the RX 9070 XT; on the integrated GPU, nothing beyond the runs' own spread of some 10 %.

The door is looked at again if a version of wgpu reaches the queue around it, or if the lock is seen
to make Yuna miss frames.
