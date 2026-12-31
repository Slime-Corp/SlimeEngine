# N — The engine's own GPU backends

Vulkan, then Direct3D 12, in wgpu's place. [The rules](../rules/engine/gpu-backends.md), framed on 2026-12-30, are read first.

- **Goal.** The engine draws the same images by its own code, at least as fast, on Linux and Windows; wgpu is gone.
- **Why now.** The owner brought this work forward on 2026-12-30: Stage 9a is built on it, and so is what the place of `games/open-world` gains then. The place itself [does not wait for it](../rules/engine/test-game-open-world.md).
- **Not here.** Every feature of Stage 9a: compute, indirect draws, drawing by mesh shaders, tables of materials, rays. HDR output, several windows, several queues. Metal.
- **What it will not do by itself:** make the place fast. [Its time goes to its pixels and lamps](../debt.md#the-first-test-games-street).
- **Crates.** `slime-gfx`; `slime-render`'s graph; `slime-app`'s `drawing`; `slime-shader-compiler`.

## Decided by the owner on 2026-12-31

- **[Windows 11 alone](../rules/engine/platforms.md#not-built-yet).** In practice from its version 24H2, which the virtual machine of N11 needs too: GitHub's `windows-2025`, on the same base, has all that is asked without the Agility SDK.
- **Judged on the owner's machines alone:** the PC on Linux and the Steam Deck, for N10; the PC's AMD card on Windows, in the virtual machine that the owner starts, for N11 and N14. No machine is rented: NVIDIA's cards and Intel's stay untried, and the release notes say so.
- **`unsafe` in `slime-gfx`,** [in its backends alone](../rules/engine/lints.md#unsafe).
- **The go to build,** for all the steps below, from now, beside M7.4. [Their place](../rules/engine/stages.md#the-order-up-to-08) is beside physics.
- **Vulkan withdrawn on Windows,** and the engine's own shaders kept compiled in the repository.

## The steps

Fifteen, an estimate of 13 to 18 milestones. The true cost was told at N5, not after two milestones as [the proof](../rules/engine/independence.md#the-proof) asks: the first four prepare, and draw nothing new. Each of the five took a session an hour to an hour and a half, and N5 added 6,300 lines; the owner had the steps go on (2026-12-31). The program works after each step, on wgpu until N10 on Linux, until N14 on Windows.
Each closes with `scripts/check.sh`, and with its images alike. *Both ways* are wgpu and the engine's own.

| Step | What it brings | Done when |
|---|---|---|
| N1 | a pass declares all that it uses, on wgpu | **done** on 2026-12-31: [the rule](../rules/engine/gpu-resources.md#drawing-and-reading-back) |
| N2 | `slime-gfx`'s own checks, and one lock for submissions, on wgpu | **done** on 2026-12-31: [the rule](../rules/engine/gpu-resources.md#what-fails-and-how), and the list, in `crates/slime-gfx/tests/misuses.rs` |
| N3 | shaders compiled ahead | **done** on 2026-12-31: [the rules](../rules/engine/shaders.md), with the sets and the registers that N5 and N11 bind by |
| N4 | states, numbers, lifetimes, writes and memory, without a driver | **done** on 2026-12-31: [the rules](../rules/engine/gpu-order.md), and the code that N5 calls, `crates/slime-gfx/src/native` |
| N5 | Vulkan: a first pass of the scene, with the least of uploads, reading back and timers that it asks | **done** on 2026-12-31, but for the time on the owner's card, [which waits for a PC that does not overheat](../debt.md): the sun's shadows, four cascades by the renderer's own shader, are wgpu's bit for bit, on lavapipe and on the owner's RX 9070 XT. [The rules](../rules/engine/gpu-backends.md#vulkan-beside-wgpu) |
| N6 | Vulkan: copies, uploads, zeros, reading back, timers | **done** on 2026-12-31, on lavapipe alone: `slime-gfx`'s tests of these pass on both ways, and [each call on an open instance is made to fail](../rules/engine/gpu-backends.md#vulkan-beside-wgpu) |
| N7 | Vulkan: all that is drawn without a window | **done** on 2026-12-31, on lavapipe alone: the suites of `slime-gfx` and of the renderer, the images of the examples and the editor's view [pass by each way](../rules/engine/gpu-backends.md#vulkan-beside-wgpu), and the examples' yard is alike to the bit. Left: what draws uwui, to N9 |
| N8 | Vulkan: windows, their pace, the loss and the restore | **done** on 2026-12-31, on lavapipe alone: the windowed tests and examples that draw no uwui pass by each way in a headless Yuna, and 1,000 losses in a row leave nothing behind. [The rules](../rules/engine/gpu-windows.md) |
| N9 | uwui on the lent device; OpenGL's tests gone | **done** on 2026-12-31, on lavapipe alone: [each point of uwui's contract](../rules/engine/gpu-backends.md#uwui-on-the-engines-vulkan) is held by a test or by the types; [the windowed runs](../rules/engine/gpu-windows.md#what-checks-it) pass by both ways in a headless Yuna; what uwui draws and both games' windows are alike to the bit, and so was the editor's, compared by hand |
| N10 | Vulkan judged | the figures below hold on the owner's card and on the Steam Deck; Linux builds no wgpu, and asks for mesh shaders at the start |
| N11 | Direct3D 12: a first pass, then copies and memory | as N5 and N6, on WARP; then a run on a graphics card |
| N12 | Direct3D 12: all that is drawn without a window | as N7, on WARP |
| N13 | Direct3D 12: windows, the loss, uwui | as N8 and N9, on a hosted Windows |
| N14 | Direct3D 12 judged | the figures below hold on the owner's AMD card, in the virtual machine; the release notes say which cards were never tried |
| N15 | wgpu gone | no wgpu, bridge, door, FXC nor `dxcompiler.dll` in a game; [mesh shaders asked for at the start](../rules/engine/tiers.md#not-built-yet) on Windows too; the rules' pages say what holds; the reference builds apart |

- **The figures,** wgpu beside, on one commit and one day, the machine quiet: median and 99th percentile of the processor's and the GPU's time, on the benches and on `open-world` by night; video memory; the start, with the driver's cache empty and full. None worse than the noise. The images: [the tolerances of their page](../rules/engine/image-tests.md).
- **While the owner's PC overheats** (it shut down so on 2026-12-30), the sessions build there on two cores at most, once they have read the processor's temperature, and take no figure: a chip that slows itself judges nothing.
- **Names in captures** (RenderDoc) come with each object, from N5. **What the GPU did when it was lost,** by `VK_EXT_device_fault` and Direct3D 12's DRED, came with N8, by `SLIME_GPU_FAULT_REPORT=1`, and comes with N13.
- **From N9 to N10.** By `SLIME_GPU_BACKEND=own`, every program of the engine's draws by its own Vulkan; the door alone is missing, and panics in `Backed::wgpu`, for the tests of wgpu.
  N10 changes the default in [`choice.rs`](../../crates/slime-gfx/src/choice.rs), on Linux alone, once the figures hold; wgpu then leaves Linux's build. What goes with it there: the parts `windowed-vulkan`, `game-vulkan` and `vulkan` of `scripts/check.sh`, which join `windowed`, `game` and `headless`, and the tests that set the two ways side by side,
  until the reference apart of N15.
  The tests that name wgpu by `Gpu::new_by` say why: the door, wgpu's own errors and limits, and the stand-in for its window's image. Their twins by the engine's own are in `crates/slime-gfx/src/native/vulkan/tests`.
  Left to later steps: [`queue.rs`](../../crates/slime-gfx/src/queue.rs) and its lock, and `surface/by_wgpu.rs`, which go with wgpu; Direct3D 12's ranges of descriptors and its state of a resolved image.
- **What N10 asks of the owner:** the PC cool and quiet, with no other work on its graphics card, since a loss of the card would end what others draw on it; the Steam Deck; and the time of the renderer on the card, owed since N5.
- **The narrowest memory of known cards,** in Khronos's base (vulkan.gpuinfo.org, 2,941 reports on Windows and 3,005 on Linux, read on 2026-12-31): 4,096 blocks at once; a block of 1 GiB at most, and of 0.92 in one report; up to 64 KiB between a buffer and an image; offsets of buffers in multiples of 256.
- **The faults of drivers that wgpu avoids** were read in its source at N5 for Vulkan, and [copied](../rules/engine/gpu-backends.md#vulkan-beside-wgpu), then at N8 for windows: an image's number out of range, by Intel's drivers for a minimized window. The hang of old Mesas on laptops with two cards is not: Vulkan 1.3 leaves out those Mesas. At N11, those of Direct3D 12.
- **CI:** the engine's own way has three jobs, `vulkan` for what draws without a window and `windowed-vulkan` for the rest, which draw what `headless` and `windowed` draw by wgpu, but for the examples' images written to a file and the benchmarks; `game-vulkan` compares each game's window by both.

## Beside M7.4, the place of `games/open-world`

- **Does not wait,** and is kept as it is afterwards: compressed textures; levels of detail made ahead, chosen by the processor; lists of the lamps that light each part of the image, made by the processor; shadows kept while nothing moves; [the surface's layers](m7.5d1.md); a cheaper `prepare`, the part of `slime-render` that sorts and gathers what a frame draws.
- **Waits for N15,** then Stage 9a: what is drawn chosen by the GPU, virtual geometry by mesh shaders, tables of materials, rays, learned upscaling.
- **Not at the same time:** [M7.6](m7.6.md)'s parts 2, 7 and 8 touch the code of the backends.

## What the framing tried

On 2026-12-30, nothing of it kept in the repository:

- **On the processor, wgpu and the driver took about 2 %** of `Renderer::render`'s instructions, for 10,000 cubes in 11 draws (callgrind, lavapipe); the renderer's own `prepare` took the rest. A frame of thousands of draws was not measured.
- **The 29 entry points of the engine's shaders** compile by naga 30.0.2 and DXC 1.10.2611 on Linux, at shader models 6.5 and 6.6. As SPIR-V 1.4 all are valid; as 1.6, 14 files are not. Trial shaders of a table of textures, rays, subgroups and 16-bit floats pass too.
- **naga's mesh shaders do not:** its SPIR-V is refused by the validator, and its HLSL by DXC when a stage takes two of some inputs. To mend before Stage 9a, in naga or by another language.
- **What draws in the checks has all that is needed:** lavapipe, and WARP on `windows-2025`: mesh shaders, rays, shader model 6.8, the newer barriers. `windows-2022` has no mesh shaders.
