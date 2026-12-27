# 0400. The GPU reached directly: uwui, then the engine, leave wgpu

- Status: Accepted; supersedes in part
  [0098](0098-the-games-the-engine-aims-at.md) (when the engine's native backends come, and what becomes of wgpu),
  [0173](0173-the-platforms-of-applications.md) (wgpu kept for macOS),
  [0181](0181-uwuis-scope.md) (uwui's GPU layer and its backends),
  [0353](0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)
  (macOS's window at uwui's 1.0),
  [0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md) (how uwui reaches the
  GPU that Yuna lends) and
  [0399](0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md) (the sizes of
  uwui's stages, and what comes before the engine's port)
- Date: 2026-12-27

## Context

uwui draws on wgpu, one interface over Vulkan, Direct3D 12, Metal and WebGPU. So does the engine, whose own
backends were planned at Stage 9c.

- The owner wants few dependencies.
- wgpu breaks its interface several times a year. uwui and the engine share its types, so both must move at once
  ([ADR-0276](0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md)).
- A trial on 2026-12-27 drew one image, byte for byte the same, with wgpu 30.0.2 and with Vulkan alone. On a PC
  the gap is small. On the owner's Pixel 10, wgpu takes 4.5 ms of the processor to record and submit a frame at 120
  frames a second, against 1.7: more than half of the 8.3 that a frame has. The figures are in
  [uwui's measurements](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#wgpu-beside-vulkan-alone-2026-12-27).
- There too, wgpu's wait for the GPU often ended early, though no limit was asked. Vulkan alone never did. Neither
  cause was found: a newer wgpu may mend both.

## Decision

The owner's decision of 2026-12-27. **uwui, then the engine, call each system's own graphics interface, and wgpu
leaves both:**

| Interface | Where | When, in uwui |
|---|---|---|
| Vulkan | Linux, Android | now, beside the other tracks; an Android window at Stage 5 |
| Direct3D 12 | Windows | right after Vulkan, on the same track; at the latest before Pluto's screens, at Stage 4 |
| The browser's WebGPU | the web | Stage 5b |
| Metal | macOS | after the 1.0, with the rest of macOS |

**Bindings alone stay dependencies:** thin crates that name a system's functions, as `ash` for Vulkan, which Yuna
uses already. Each of the others is put to the owner by the milestone that needs it.

**One boundary, private to uwui's renderer:** the few things that its canvas asks, buffers, images, passes and a
closed set of pipelines. It is no general layer over the GPU, and no program sees it.

**What wgpu checked, uwui checks:** Vulkan's validation and synchronisation layers and Direct3D 12's debug layer in
CI, no message allowed; the same reference images on every interface; a device lost, memory refused and a surface
lost, each with its test.

**A track of its own, from now on,** in this repository until the move, then in uwui's:

1. `uwui-render`, which no other session changes, draws its canvas with Vulkan into an image, against today's
   reference images, on lavapipe, the PC and the Pixel. Vulkan is a feature beside wgpu's path, both on one half that
   knows no GPU: nothing is written twice;
2. uwui's desktop host draws its windows with it on Linux, a lost device and a lost surface included. The engine
   does not use that host, and keeps `uwui-render` on wgpu;
3. Direct3D 12, checked on GitHub's machines.

It writes to the others before it touches a file that they change, and never holds back uwui's move: what is
unfinished by then follows it.

**Until Direct3D 12 draws, uwui keeps wgpu on Windows and macOS.** Then it leaves uwui whole. From there until
Metal, uwui opens no window on macOS; its core is still built and tested there.

**The engine leaves wgpu just before its port onto uwui,** which comes after Pluto on its three platforms: Vulkan
and Direct3D 12 behind `slime-gfx`'s own types, then the port. It lends uwui its device as Yuna does. Metal comes
with its support of macOS. Until then it keeps wgpu and the uwui of its move, and
[ADR-0244](0244-the-engine-lends-its-device-through-a-guarded-door.md)'s door. Stage 9c keeps what the native
backends open: several queues, ray tracing, mesh shaders, upscalers.

**Yuna's contract stands,** since no type of wgpu's crosses it. What it says of wgpu falls: uwui calls the lent
device and the host's door itself.

**Shaders stay written in WGSL,** which the browser takes as it is. The track begins as the trial did: `naga`, which
wgpu brings already, turns them into Vulkan's form as uwui is built, and enters no program. Whether it stays, once
wgpu has left, is put to the owner before Direct3D 12.

## Sizes

In milestones, estimated here from `uwui-render`, 2,758 lines, and `slime-gfx`, 7,246:

| Work | Size |
|---|---|
| Vulkan's drawing | 3 |
| Vulkan in uwui's windows on Linux, and a lost device | 2 |
| Direct3D 12 | 4 |
| WebGPU, within Stage 5b | 2 |
| Metal, after the 1.0 | 4 |
| The engine's Vulkan and Direct3D 12, before its port | 10, the least certain |

## Alternatives considered

- **wgpu kept in uwui:** four interfaces for the price of one, checked by others, and a small gap on a PC. It was
  recommended to the owner before the trial on the Pixel.
- **wgpu mended,** its cost and its wait on the Pixel reported or corrected: cheaper, but a dependency still, whose
  breaks and faults set uwui's pace.
- **Vulkan on Linux and Android, wgpu elsewhere, for good:** the phone's cost settled at once, but two ways to draw
  and the dependency kept.
- **After Pluto:** Pluto sooner, but tried and tuned on a renderer to be replaced.
- **Nothing before uwui's move, or the windows after it:** no file shared, but Pluto waits for it. In uwui's desktop
  host, wgpu lies almost whole in two files that no other session changes.
- **The engine at Stage 9c, as planned:** its port onto a uwui without wgpu would need a device of wgpu's lent as
  raw handles, a bridge to throw away.

## Consequences

- Pluto comes no later if the track, 9 milestones, ends before uwui's Stage 1 does; else by what is left of it. The
  editor's port, its panels and 0.7 wait for the engine's 10 milestones more.
- Every line that calls a system's interface is `unsafe`, with its reason written.
- The faults of drivers that wgpu works around are uwui's to find. Cards of NVIDIA's and Intel's, checked nowhere
  today, matter more.
- wgpu, accesskit and rmcp no longer move together: accesskit and rmcp alone do.
- The engine gains what Stage 9c promised sooner, and may use it from its production renderer on.
- `uwui-blank-winit`, the measure's reference on wgpu, goes when wgpu does.
- Yuna no longer waits for wgpu to change its version of `ash`; uwui and Yuna need no common one, since raw handles
  alone cross.

## Validation and reconsideration

Tried: both ways of drawing, off screen, on an RX 9070 XT, a processor's integrated GPU and a Pixel 10. Not tried: a
window, power, Direct3D 12, a phone with another GPU. Estimated: every size. Another decision is justified if
Vulkan's drawing passes its size by half, or if the canvas on it does not keep on the Pixel the gain
that the trial shows.
