# How the engine reaches the GPU

Concerns: `crates/slime-gfx`

Who may name wgpu, the library through which the engine calls Vulkan and Direct3D 12; how the engine opens the GPU; and
what compiles its shaders on Windows. The crate is `slime-gfx`. uwui's own programs follow [uwui's page](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/gpu.md).

## wgpu behind one crate

- **`slime-gfx` alone depends on wgpu.** Its public API uses types of its own: every other crate and every game draws with
  those, and wgpu's leave the crate by the door below alone. ([ADR-0016](../../adr/0016-gpu-layer-with-wgpu.md),
  [ADR-0406](../../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md))
- **It needs no windowing system.** It depends on no engine crate but `slime-color`, and a window reaches it through the
  traits of `raw-window-handle`, so that the engine draws into an image without a window.
  ([ADR-0016](../../adr/0016-gpu-layer-with-wgpu.md), [ADR-0084](../../adr/0084-what-the-world-draws.md))
- **wgpu is built for Vulkan, Direct3D 12 and Metal,** the last on Apple's systems alone. WebGPU stays out, and so does
  OpenGL but for some tests (below).
  ([ADR-0338](../../adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md))
- **A feature of the GPU that wgpu blocks** is reached through wgpu's own access to the interface underneath, until the
  engine calls the GPU itself (below). ([ADR-0098](../../adr/0098-the-games-the-engine-aims-at.md))

## The door

- **One door lends wgpu's device,** `Gpu::with_wgpu`, behind the feature `wgpu`. `slime-app` opens it, to draw uwui in its
  private module `drawing`; so may the engine's own tests, and nobody else. The feature is on in every game: the check of
  `scripts/check.sh`, not the feature, keeps the door shut.
  ([ADR-0244](../../adr/0244-the-engine-lends-its-device-through-a-guarded-door.md),
  [ADR-0406](../../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md))
- **The door keeps the engine's rules on errors.** On a lost device it runs nothing. Each object that it lends is checked
  to be of this device, and each target to be among those that the caller declares, as [a pass
  does](gpu-resources.md#drawing-and-reading-back). It submits what was recorded, then asks whether the device is still valid: a loss is returned
  first, then memory that ran out; any other error is a bug, and panics.
  ([ADR-0244](../../adr/0244-the-engine-lends-its-device-through-a-guarded-door.md))
- **What draws through it** records into the *encoder* that it is lent, a list of commands, and leaves the door to submit
  it. It sets no callback nor handler on the device, does not poll it, calls none of wgpu's helpers that panic on a lost
  one, and keeps neither a clone of it nor a view of a target from one draw to the next. It catches the errors of a shader
  itself: a broken one is an error returned, and the pipeline before stays.
  ([ADR-0244](../../adr/0244-the-engine-lends-its-device-through-a-guarded-door.md))

## Opening the GPU

- **Vulkan on Linux, Direct3D 12 on Windows.** `WGPU_BACKEND` chooses another that the build holds, such as Vulkan on
  Windows, to compare drivers. ([ADR-0016](../../adr/0016-gpu-layer-with-wgpu.md))
- **The most capable GPU draws:** a discrete one first, then an integrated one, then a virtual one. One that draws on the
  processor is taken only when nothing else is there. The log names the one in use.
  ([ADR-0016](../../adr/0016-gpu-layer-with-wgpu.md))
- **What the machine causes is an error, a wrong use is a bug.** No GPU, a device refused or a wait that fails is returned
  as a `GfxError`. [A wrong use panics](gpu-resources.md#what-fails-and-how), in a release build too. Where the machine
  could cause one, the engine avoids it where it can: a window larger than the device's largest image is
  drawn at that size, and [a shader or a pipeline that the driver refuses](gpu-resources.md) is an error, as are
  [a lost device and memory that runs out](gpu-loss.md). ([ADR-0016](../../adr/0016-gpu-layer-with-wgpu.md))
- **The validation layers of Vulkan and Direct3D 12 stay off,** in debug builds too, unless `WGPU_VALIDATION=1`: they are
  slow, not always installed, and `slime-gfx` checks by itself [what the engine asks of it](gpu-resources.md#what-fails-and-how).
  ([ADR-0016](../../adr/0016-gpu-layer-with-wgpu.md))

## The compiler of shaders on Windows

- **DXC when `dxcompiler.dll` lies beside the program, FXC otherwise.** DXC is Microsoft's current compiler; FXC, the old
  one, is part of Windows, and its code draws the scene about twice as slowly: a warning in the log says that it is used.
  ([ADR-0066](../../adr/0066-shipping-dxc-beside-the-programs.md))
- **Never a DXC found by chance.** The engine gives wgpu the full path of the library beside the program. wgpu's `Auto`
  would take any that Windows finds, of any version: the same game would compile its shaders differently, or not start,
  from one machine to the next. Only a developer who compares asks otherwise, by `WGPU_DX12_COMPILER`: `fxc`, or `dxc`
  (`dynamicdxc`) for whichever DXC Windows finds; its other values are ignored.
  ([ADR-0036](../../adr/0036-direct3d-12-shader-compiler.md),
  [ADR-0066](../../adr/0066-shipping-dxc-beside-the-programs.md))
- **The engine's programs ship DXC,** at the version and with the checksum written in `scripts/fetch-dxc.sh`, its licence
  beside it. A newer one is taken by changing both there. CI puts it beside the tests, the samples and the programs it
  publishes; a game made elsewhere puts it beside its own program.
  ([ADR-0066](../../adr/0066-shipping-dxc-beside-the-programs.md))

## OpenGL, for tests alone

- **`slime-app`'s feature `gles` turns on wgpu's OpenGL,** to test there how uwui is drawn. It is off by default, and
  `scripts/check.sh gles` and its job of CI alone turn it on: a check fails if the workspace builds OpenGL otherwise.
  ([ADR-0247](../../adr/0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md),
  [ADR-0406](../../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md))

## Not built yet

- **The engine's own backends replace wgpu:** Vulkan, then Direct3D 12, behind `slime-gfx`'s own types, [by these rules](gpu-backends.md), before
  [the engine is ported onto uwui](following.md). Metal comes with the engine's support of macOS. Until then, the engine
  keeps wgpu and the door. ([ADR-0400](../../adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md))
- **The engine then lends uwui its device as any host does** ([what a host lends](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/gpu.md)).
  ([ADR-0406](../../adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md))
- **The path on OpenGL goes** once uwui draws on the engine's own Vulkan ([N9](../../plan/n.md#the-steps)), and in any case before [uwui's Stage 2](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/stages.md) draws its effects, each of which would be written
  and tested twice. CI's part `gles` goes with it, and so does the canvas's second store, a texture from which it reads
  its items there.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))

- **Shaders are compiled ahead (owner, 2026-12-29),** with these backends: from WGSL, naga makes SPIR-V for Vulkan, and DXC the signed code that Direct3D 12
  reads. The cooker does it for a game's shaders; the engine's own are kept compiled in the repository, where a test compiles them again (owner, 2026-12-31). A shipped game holds no compiler: `dxcompiler.dll` leaves it, FXC is no longer a way out, and
  a driver without shader model 6 gives an error at the start. The editor and a development build keep both compilers, to reload a shader. Tried on
  2026-12-29: the renderer's seven shaders, compiled so on Linux. Refused: compiling as a game starts, which keeps two libraries in each game. A mod cannot bring a shader
  that the engine's tools have not compiled.
- **`ash` and `windows` name the systems' functions** for these backends, until uwui's own names take their place
  ([what the engine takes from uwui](independence.md#the-boundary)).

## See also

- [What `slime-gfx` gives](gpu-resources.md): images, buffers, passes, submissions
- [Hardware tiers and the GPU's floor](tiers.md): what a GPU must offer for a program to start
- [The engine, a host of uwui](engine-host.md)
