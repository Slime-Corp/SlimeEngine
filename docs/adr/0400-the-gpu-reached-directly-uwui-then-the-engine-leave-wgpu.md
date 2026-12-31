# 0400. The GPU reached directly: uwui, then the engine, leave wgpu

- Status: Accepted; supersedes in part
  [0016](0016-gpu-layer-with-wgpu.md) (wgpu as the engine's GPU layer, once its own backends draw),
  [0098](0098-the-games-the-engine-aims-at.md) (when the engine's native backends come, and what becomes of wgpu),
  [0173](0173-the-platforms-of-applications.md) (wgpu kept for macOS),
  [0181](0181-uwuis-scope.md) (uwui's GPU layer and its backends),
  [0216](0216-light-geometry-and-the-gpus-floor.md) (rays tried on wgpu),
  [0244](0244-the-engine-lends-its-device-through-a-guarded-door.md) (what the engine lends, once wgpu has left it),
  [0276](0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md) (wgpu among the libraries that move on
  both sides together),
  [0317](0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md)
  (another graphics interface chosen on Windows),
  [0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md) (how uwui reaches the
  GPU that Yuna lends),
  [0394](0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md) (what judges uwui's GPU time before
  its Stage 2) and
  [0399](0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md) (what comes before
  the engine's port)
- Date: 2026-12-27

## Context

uwui draws on wgpu, one interface over Vulkan, Direct3D 12, Metal and WebGPU. So does the engine, whose own
backends were planned at its Stage 9c.

- The owner wants few dependencies.
- wgpu breaks its interface several times a year. uwui and the engine share its types, so both must move at once
  (ADR-0276).
- A trial on 2026-12-27 drew one image, byte for byte the same, with wgpu 30.0.2 and with Vulkan alone. On a PC
  the gap is small. On the owner's Pixel 10, wgpu takes 4.5 ms to record and submit a frame at 120 frames a second,
  against 1.7: more than half of the 8.3 that a frame has. The figures, and what makes the two programs differ, are
  in [uwui's measurements](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#wgpu-beside-vulkan-alone-2026-12-27).
- On that phone, wgpu often said that it had stopped waiting for the GPU too soon. Whether wgpu or the phone's
  driver is at fault is not known: uwui may meet it too.

Named below: *Pluto*, the owner's client for driving agents, uwui's first program; *Yuna*, the owner's compositor;
*the move*, uwui's code leaving this repository (M6d.11).

## Decision

The owner's decision of 2026-12-27. **uwui, then the engine, call each system's own graphics interface, and wgpu
leaves both.** For uwui, all four are drawn now, beside the work in progress:

| Interface | Where | When, in uwui |
|---|---|---|
| Vulkan | Linux, Android | now, first: it shapes what the others share; its Android window at uwui's Stage 5 |
| Direct3D 12 | Windows | now, once Vulkan draws the canvas |
| Metal | macOS | the same; iOS and tvOS after the 1.0, as planned |
| The browser's WebGPU | the web | its drawing, the same; the page around it at uwui's Stage 5b |

**Bindings alone stay dependencies:** thin crates that name a system's functions. All are in `Cargo.lock` already:

| Interface | Binding |
|---|---|
| Vulkan | `ash`, which Yuna chose too |
| Direct3D 12 | `windows`, Microsoft's, which uwui's hosts use already |
| Metal | `objc2-metal`, of the family that uwui's windows on macOS use |
| WebGPU | `wasm-bindgen`, and a small JavaScript module of uwui's own |

**One boundary, inside uwui's renderer:** the few things that its canvas asks, buffers, images, passes and a small
set of pipelines. It is no general layer over the GPU. A host sees one type alone for each interface: what it
lends, as the system's own handles.

**A host lends its GPU in two ways,** both kept, as today:

- uwui records into the host's list of commands, which the host submits: a game's interface, never a frame behind;
- uwui submits its own work into images of its own, through the host's door
  ([ADR-0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)): Yuna's
  interfaces. No type of wgpu's crosses that contract, so it stands; what it says of wgpu falls.

**What wgpu checked, uwui checks:** each interface's own validation in CI, no message allowed; the same reference
images on every interface; a device lost, memory refused and a surface lost, each with its test.

**uwui times its own canvas:** each interface's milestone gives its GPU time beside wgpu's. The engine's benchmarks
keep judging the engine's own interface, on wgpu until its port.

**A track of its own, from now on,** in this repository until the move, then in uwui's:

1. `uwui-render` draws its canvas with Vulkan into an image, against today's reference images, on lavapipe and a
   PC's GPU, its times taken on the Pixel too. Each interface is a feature beside wgpu's path, all on one half that
   calls no GPU: nothing is written twice. E1's prototype alone changes that crate, on a branch thrown away;
2. then side by side: Vulkan's texts and the windows of uwui's desktop host on Linux; Direct3D 12; Metal; WebGPU's
   drawing. The last three are checked on GitHub's machines and in a browser without a screen;
3. wgpu leaves uwui once the first three draw its windows.

The engine does not use uwui's desktop host, and keeps `uwui-render` on wgpu. The track writes to the others before
it touches a file that they change. While a milestone runs alone, the move among them, it merges nothing; it never
holds the move back, and what is unfinished by then follows it.

**The engine leaves wgpu just before its port onto uwui,** which comes after Pluto on its three platforms: Vulkan
and Direct3D 12 behind `slime-gfx`'s own types, then the port. Metal comes with its support of macOS. Until then
it keeps wgpu, ADR-0244's door and the uwui of its move. Its rays, at its Stage 9a, start on its own backends. Its
Stage 9c keeps what they open: several queues, mesh shaders, upscalers.

**Shaders stay written in WGSL,** which the browser takes as it is. For Vulkan, `naga`, which wgpu brings already,
translates them as uwui is built, and enters no program. A development build may hold it, to reload the canvas's
shader. On Direct3D 12 and Metal, what `naga` writes is compiled ahead by the system's own compiler, and the result
kept in the repository, since neither compiler runs where uwui is built from Linux. CI compiles again on Windows
and macOS and fails if what is kept is stale. No program ships a compiler, nor compiles a shader as it starts.

- Direct3D 12: FXC, part of Windows, whose code every GPU of Direct3D 12 takes. On the engine's scene its code took
  about twice DXC's time ([ADR-0066](0066-shipping-dxc-beside-the-programs.md)): the canvas is measured with both
  before FXC is kept.
- Metal: Apple's `metal`, on macOS.

How a program gives a shader of its own is put to the owner before the first that asks it.

**On Windows, uwui draws with Direct3D 12 alone:** `WGPU_BACKEND` goes with wgpu.

## Sizes

In milestones, estimated here from `uwui-render`, 2,758 lines, and `slime-gfx`, 7,246:

| Work | Size |
|---|---|
| Vulkan: the canvas and its texts | 3 |
| Vulkan: uwui's windows on Linux, and a lost device | 2 |
| Direct3D 12 | 4 |
| Metal | 4 |
| WebGPU's drawing | 2 |
| The engine's Vulkan and Direct3D 12, before its port | 10, the least certain |

uwui's 15 run beside its other work. Not estimated again: Vulkan's window on Android, within Stage 5; the page of
Stage 5b; Yuna's interface, which no longer needs a layer over wgpu.

## Alternatives considered

- **wgpu kept in uwui:** four interfaces for the price of one, checked by others, and a small gap on a PC. It was
  recommended to the owner before the trial on the Pixel.
- **wgpu mended,** its cost on the Pixel looked into, reported or corrected: cheaper, but a dependency still, whose
  breaks and faults set uwui's pace.
- **Vulkan on Linux and Android, wgpu elsewhere, for good:** the phone's cost settled at once, but two ways to draw
  and the dependency kept.
- **After Pluto:** Pluto sooner, but tried and tuned on a renderer to be replaced.
- **The four at once from the first day:** sooner by some milestones, but each would shape a boundary of its own,
  to reconcile after.
- **Metal after the 1.0, WebGPU with Pluto on the web:** 6 milestones less now, but no window on macOS once wgpu has
  left, and a boundary closed before the browser, which answers later and never at once, has been tried on it.
- **`web-sys` for WebGPU:** typed by Rust, but it asks an unstable option of every program that builds uwui, or some
  19,800 lines copied into uwui, as wgpu does.
- **DXC for the canvas:** faster code perhaps, but no GPU whose driver lacks shader model 6.
- **The engine at its Stage 9c, as planned:** its port onto a uwui without wgpu would need a device of wgpu's lent
  as raw handles, a bridge to throw away.

## Consequences

- Pluto on the desktop comes no later if Vulkan and Direct3D 12 are done before uwui's Stage 1 ends; else by what is
  left of them. The editor's port, its panels and 0.7 wait for the engine's 10 milestones more.
- Four ways to draw are kept, each effect written once as a shader and checked four times.
- Calls to Vulkan, Direct3D 12 and Metal are mostly `unsafe`, each block with its reason written.
- The JavaScript module is checked by no compiler: tests in a browser alone hold it.
- The faults of drivers that wgpu works around are uwui's to find. Cards of NVIDIA's and Intel's, checked nowhere
  today, matter more.
- accesskit and rmcp alone move on both sides together.
- The engine gains what its Stage 9c promised sooner, from its production renderer on.
- `uwui-blank-winit`, the measure's reference on wgpu, goes when wgpu does.
- uwui and Yuna need no common version of `ash`: raw handles alone cross.

## Validation and reconsideration

Tried: both ways of drawing, off screen, on an RX 9070 XT, a processor's integrated GPU and a Pixel 10. Not tried: a
window, power, Direct3D 12, Metal, WebGPU, a phone with another GPU. Estimated: every size. Another decision is
justified if Vulkan's drawing passes its size by half, or if the canvas on it does not keep on the Pixel the gain
that the trial shows.
