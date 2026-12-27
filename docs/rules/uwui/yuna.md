# The contract between uwui and Yuna, the owner's compositor

Yuna, the owner's compositor on Wayland, puts every program's windows on the screen. It will draw [its own
interfaces](scope.md#whom-it-serves) with uwui, within its process and on its Vulkan device, where a fault of uwui's could end the
person's whole session. Below, the *host* is Yuna, the *guest* uwui, a *target* an interface on one screen, the *GPU half* all that
the guest holds on the device.

## In force

- **An interface, a `Ui`, holds nothing of the GPU's:** its renderer is made again, or replaced, without touching it.
  ([ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))

## Decided, not built

Nothing of the contract is written yet. What ADR-0359 says of wgpu, which uwui has left, no longer holds
([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).

### Yuna's three rules

- **A failure of uwui never takes Yuna down:** the interface is dropped and built again. [What fails](#what-fails) names what cannot
  be contained.
  ([ADR-0266](../../adr/0266-uwui-targets-the-owners-shell-its-lock-and-login-screens-and-what-yuna-draws.md))
- **uwui's time in each of Yuna's frames** is counted, and checked in CI.
  ([ADR-0266](../../adr/0266-uwui-targets-the-owners-shell-its-lock-and-login-screens-and-what-yuna-draws.md))
- **Over a game in full screen,** uwui draws nothing unless the person opens an interface.
  ([ADR-0266](../../adr/0266-uwui-targets-the-owners-shell-its-lock-and-login-screens-and-what-yuna-draws.md))

### The crate that holds it

- **One small crate in uwui's repository:** the types, a stand-in for each side, and the cases of the test. It depends neither on uwui
  nor on a binding to Vulkan. No other code enters that repository before [the move](../../stage-6d.md#m6d11--the-move). The milestone
  that creates it names it.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **It comes first;** the code that draws in Yuna waits until Pluto, the owner's client for driving agents, runs on uwui on its three
  platforms.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **Events, answers, questions, preferences and meaning** stay in [uwui's API for hosts](host-api.md).
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **Yuna names one exact commit of uwui,** which holds the contract and the guest: two versions never meet, and nothing is read at run
  time. A change of what a side must *do*, which no compiler sees, is a new version, with a case that fails before it.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **[The cases](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md#the-cases-of-the-test)
  try each side against the other's stand-in, then both together,** on a software device in CI, on a GPU in an agent's run, and at
  each change of Yuna's commit of uwui. None is judged by a duration.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))

### The calls

- **The guest is passive:** the host calls, it answers. It has no thread and no clock, and reads no file but in the call `prepare`.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **The same calls run on a task of the host's, or inline** under a clock moved by hand. The task's scheduling priority is never below
  that of the host's own thread. Before a first interface opens, there is neither task nor GPU half.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **`next` says when to draw:** now, at a time, or never. It is asked again after each call. Times are on the host's clock, the time
  asleep added.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **`draw` takes the image, the time at which it will show and a level of effects.** It answers *drawn*, with the number of its
  submission and that of its layout; *unchanged*; or a fault, which it also is if no submission was accepted.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))

### The GPU

- **The device is lent as raw Vulkan handles,** with the versions, extensions and features turned on. The guest publishes the names
  that it requires, those to turn on wherever the GPU offers them, and what its images need. Anything lacking is refused by its name,
  and the host goes on without these interfaces.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **uwui submits its own work, through the host's *door* alone:** `submit`, the last number accepted, whether a number is reached. The
  door signals each submission's number on a semaphore of its own. To wait there for idle waits for the guest's work, never the
  host's.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **The door's lock is held during the driver's call alone.** The door never holds work back and never panics. Closed, it refuses
  everything: a guest that was given up cannot come back and draw.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **The host makes the images,** two or three for each target, and new ones for a new size or scale. Version 1 has 8 bits a channel,
  RGBA or BGRA, sRGB-encoded *then* multiplied by alpha; other colours stay possible, as values of the contract.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **An image is handed over once nothing reads it any more:** *undefined* the first time and after any fault, else in the layout for
  sampling, in which it comes back. It shows once its number is reached; until then, the one before stays.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **Too costly, an interface loses effects first, then its rate.** The host times uwui's work on the GPU and asks for fewer effects,
  so uwui draws at several levels of them; then for a whole division of the screen's rate, kept a second at least.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **Each submission has a budget,** set on the first real interface. Atlases and pipelines are made in `prepare`, in pieces.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **Each `Ui` has its fonts,** and what is drawn names those that it is of, so that one renderer serves several interfaces: at
  [uwui's Stage 1](stages.md).
  ([ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))

### A press that grants something

- **It counts only if it began once the layout shown had stood 500 ms,** uwui's `PERSON_ROOT_DELAY`. The delay starts again when an
  interactive box moves, comes, goes, is enabled or not, or when a root or a layer comes over it or leaves it, which the `Ui` tells by
  a number that changes. What only draws over a box, in its own root, is not told. Refusing works at once.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md),
  [ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))
- **The keyboard's choice follows the item,** never its rank in a list that moves.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **A session that locks refuses the question that is open.** So does any fault, closing it, or the end of the program that asked:
  never a grant.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))

### What fails

- **`release` drops the GPU half without waiting.** The host calls it once the guest's last number is reached, or the device is lost.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **Each fault has its answer:**
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md),
  [ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))

| What fails | What happens |
|---|---|
| A panic in uwui or an interface | Caught inside the call, inline too. That interface closes, the GPU half is made again, the others keep their state |
| A panic as an interface is dropped | uwui [still drops the rest](errors.md#decided-not-built), and tells how many panicked |
| The device lost or replaced, a submission refused, memory lacking | `release`, then lent again; states kept. A second lack of memory in a row closes the interface |
| A call past its limit, which the host sets, longer for `prepare` and on a software device | On a task: the door and the interfaces close, the session goes on, the person is told. They open again if the call returns, else once Yuna restarts. A device lost meanwhile is leaked with its images, a new one made beside. Inline: *not contained* |
| The guest stuck inside the driver; a second panic while the first unwinds, an abort, a stack overflow, undefined behaviour | *Not contained:* Yuna's keeper, which comes with its Stage 2b, restarts it |
| GPU work without end | *Not contained:* the screen stops until the driver resets; then the device is lost, as above |

### Left out of version 1

- **Live windows inside an interface,** designed with Yuna's overview; blur; what changed between two images; HDR; a second GPU,
  though each target names its GPU half.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))

## See also

- [How uwui reaches the GPU, and what a host lends it](gpu.md): the other way, uwui recording into its host's commands
- [Errors, open enumerations, panics and crash reports](errors.md)
- [Who lets an agent in](agent-rights.md): the same delay, in uwui today
