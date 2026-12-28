# How uwui reaches the GPU, and what a host lends it

Concerns: `crates/uwui-render`, `crates/uwui-desktop/src/gpu`

Which graphics interface draws uwui on each system, what compiles its shader, and what passes between its renderer, the
crate `uwui-render`, and its *host*: the program that runs uwui and opens the GPU's device, as uwui's desktop host does.

## Each system's own interface

- **uwui calls each system's graphics interface itself:** Vulkan on Linux, Direct3D 12 on Windows, and no other there,
  Metal on macOS, the browser's WebGPU on the web. All four draw its *canvas*, the boxes, texts and images of an
  interface; the first three draw its desktop host's windows.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **No crate of uwui's names wgpu,** the library through which the engine still draws: not in its code, its features or
  its tree of dependencies, tests included. `scripts/check.sh` checks it.
  ([ADR-0406](../../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md))
- **To reach the GPU, uwui depends on bindings alone:** thin crates that name a system's functions, `ash`, `windows` and
  `objc2-metal`. For the web, `wasm-bindgen` and a small JavaScript module of uwui's own, not `web-sys`, whose WebGPU asks
  an unstable option of every program that builds uwui.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **No general layer over the GPU.** One boundary, inside the renderer, holds the few things that the canvas asks:
  buffers, images, passes and a small set of pipelines.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **No maker of GPUs is aimed at,** by uwui nor by an application on it: each asks the device what it can do. A workaround
  for one driver's bug is named, kept to the case that shows it, and never needed elsewhere. The documents name the GPUs
  on which uwui was really run.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **The canvas uses neither threads nor files,** which the web lacks. ([ADR-0181](../../adr/0181-uwuis-scope.md))

## What a host lends

- **The host opens the device and submits; the renderer records.** `uwui-render` writes its passes into the list of
  commands that the host gives, so that an interface over a game is never a frame behind it. On the web alone, it submits
  one thing of its own, the copy of a page of its glyphs.
  ([ADR-0244](../../adr/0244-the-engine-lends-its-device-through-a-guarded-door.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **Only the system's own handles cross,** never a type of a binding: a host sees nothing of the renderer's boundary but
  what it lends, and needs neither the same binding nor the same version of it.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **The renderer leaves the device to its host:** it sets no callback nor handler of errors on it, and never waits for the
  GPU. Memory that runs out and a shader that is refused are errors that it returns.
  ([ADR-0244](../../adr/0244-the-engine-lends-its-device-through-a-guarded-door.md))
- **It knows no engine crate** but `slime-color`, until uwui has a colour of its own, before it leaves this repository.
  ([ADR-0244](../../adr/0244-the-engine-lends-its-device-through-a-guarded-door.md),
  [ADR-0296](../../adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md))
- **The feature `parts` is the engine's alone.** The engine draws uwui with wgpu until it has its own backends, and
  `parts` opens to `slime-app` the half of the canvas that knows no GPU. It is no contract, and it is off by default;
  nobody else turns it on, which `scripts/check.sh` checks. It keeps in step with the canvas: `slime-app`'s tests tell
  when it falls behind. ([ADR-0406](../../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md))

## Shaders

- **Each effect is written once, in WGSL,** the language of WebGPU's shaders, which the browser takes as it is, and is
  checked on all four interfaces. ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **No program ships a compiler of shaders, nor compiles a shader as it starts.** For Vulkan, `naga`, a translator of
  shaders, turns the WGSL into what Vulkan reads while uwui is built.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **For Direct3D 12 and Metal, the compiled shader is kept in the repository,** beside what `naga` wrote, since their
  compilers do not run where uwui is built from Linux: Windows' FXC, whose code every GPU of Direct3D 12 takes, and
  Apple's `metal`. CI compiles again on Windows and macOS, and fails if what is kept is stale.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))

## What uwui checks itself

- **No library over the GPU checks uwui's calls: its tests do.** CI draws under each interface's own validation, and any
  message fails; Metal's leaves out what a virtual Mac cannot check ([known debt](../../debt.md)). A
  [lost device, a lost surface](gpu-loss.md) and memory refused each have their test.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **The same reference images hold every interface,** the engine's wgpu among them. They are kept in the repository, as
  lavapipe, Mesa's renderer on the processor, draws them. The gap allowed is what drivers were seen to differ by, whoever
  draws; the tests hold the figures.
  ([ADR-0406](../../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md))

## Not built yet

- **More systems:** Vulkan's window on Android at [uwui's Stage 5](stages.md), the page around WebGPU's drawing at its
  Stage 5b, Metal on iOS and tvOS after the 1.0.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **A second way to be lent a GPU, for a compositor,** beside the first: uwui submits its own work, through a door that
  the host holds. It comes with the interfaces of [Yuna](yuna.md), the owner's compositor.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md),
  [ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **`parts` goes** once the engine draws with its own Vulkan and Direct3D 12: it then lends its device as any host does.
  ([ADR-0406](../../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md))
- **The canvas measured on Direct3D 12 with FXC and with DXC,** Microsoft's newer compiler, before FXC is kept for good.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **A development build may hold `naga`,** to reload the canvas's shader; until then, who changes it builds the program
  again. ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **How a program gives a shader of its own** is put to the owner before the first that asks it.
  ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))

## See also

- [A device or a surface lost](gpu-loss.md)
- [The canvas and its display list](canvas.md): what is drawn, and how colours mix
- [How the engine reaches the GPU](../engine/gpu-layer.md)
