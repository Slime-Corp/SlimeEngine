# N — The engine's own GPU backends

Vulkan, then Direct3D 12, in wgpu's place. [The rules](../rules/engine/gpu-backends.md), framed on 2026-12-30, are read first.

- **Goal.** The engine draws the same images by its own code, at least as fast, on Linux and Windows; wgpu is gone.
- **Why now.** The owner's exception of 2026-12-30 to [the pause](../PLAN.md#in-progress), for this work alone: Stage 9a is built on it, and so is what the place of `games/open-world` gains then. The place itself [does not wait for it](../rules/engine/test-game-open-world.md).
- **Not here.** Every feature of Stage 9a: compute, indirect draws, drawing by mesh shaders, tables of materials, rays. HDR output, several windows, several queues. Metal.
- **What it will not do by itself:** make the place fast. [Its time goes to its pixels and lamps](../debt.md#the-first-test-games-street).
- **Crates.** `slime-gfx`; `slime-render`'s graph; `slime-app`'s `drawing`; a tool that compiles shaders.

## Waiting for the owner

1. **Windows 10, and Microsoft's Agility SDK.** Shader model 6.6 and the newer barriers are in Windows 11, or in that library, shipped beside each game. Recommended: ship it; `dxcompiler.dll` leaves the same games. Or shader model 6.5 with the old barriers, which
   Stage 9a would likely replace; or Windows 11 alone, when 20 % of Steam's machines run Windows 10. Needed by N3, which compiles for one model.
2. **Graphics cards:** the owner's Steam Deck, for N10; the owner's AMD card on Windows, in the virtual machine that the owner starts, for N11 and N14; an hour of a rented machine with an NVIDIA card, for N14. Without a card, wgpu stays on Windows.
3. **The first [`unsafe`](../rules/engine/lints.md#unsafe) of `slime-gfx`,** for N5. `ash`, `windows`, naga and DXC are [agreed already](../rules/engine/dependencies.md).
4. **The go to build,** for all the steps below, and their place once the pause ends. Recommended: beside physics, a session each, as they share no crate; before [M7.6](m7.6.md), which touches the same code. With it, two proposals: Vulkan withdrawn on Windows; and the engine's own shaders kept compiled in the repository (N3), where [the owner's rule](../rules/engine/gpu-layer.md#not-built-yet) has the build compile them,
   which would ask each contributor for DXC.

## The steps

Fifteen, an estimate of 13 to 18 milestones. The true cost comes at N5, not after two milestones as [the proof](../rules/engine/independence.md#the-proof) asks: the first four prepare, and draw nothing new. The program works after each step, on wgpu until N10 on Linux, until N14 on Windows.
Each closes with `scripts/check.sh`, and with its images alike. *Both ways* are wgpu and the engine's own.

| Step | What it brings | Done when |
|---|---|---|
| N1 | a pass declares all that it uses, on wgpu | a frame without shadows, a pick and the interface declare what their groups hold; an image left out panics, in a test |
| N2 | `slime-gfx`'s own checks, and one lock for submissions | the list of what wgpu refuses today at a draw, a pass, a copy and a creation is written, each with a test that fails with `slime-gfx`'s words |
| N3 | shaders compiled ahead | every shader of the engine has its SPIR-V, checked by Khronos's validator, and its DXIL, kept as files in the repository, so that building the engine asks for no DXC; a test compiles again, with one version of DXC, and finds the same; a reload still works; wgpu draws from the package's WGSL |
| N4 | states, numbers, lifetimes, writes and memory, without a driver | random sequences on several threads break no rule; the narrowest limits of known cards are among them |
| N5 | Vulkan: a first pass of the scene, with the least of uploads, reading back and timers that it asks | its image is wgpu's; its time on the owner's card, and the true cost of the step, are told to the owner |
| N6 | Vulkan: copies, uploads, zeros, reading back, timers | `slime-gfx`'s tests of these pass on both ways; an error injected at each call ends in a loss told |
| N7 | Vulkan: all that is drawn without a window | every test and image passes on both ways, without a message of the validation layers, but those that draw uwui, which N9 brings, and those of wgpu's door |
| N8 | Vulkan: windows, their pace, the loss and the restore | the windowed tests that draw no uwui pass; 1,000 losses in a row leak nothing |
| N9 | uwui on the lent device; OpenGL's tests gone | each point of uwui's contract has its test; the tests left aside at N7 and N8 pass; the editor and both games run on Vulkan in a headless Yuna, their images alike |
| N10 | Vulkan judged | the figures below hold on the owner's card and on the Steam Deck; Linux builds no wgpu, and asks for mesh shaders at the start |
| N11 | Direct3D 12: a first pass, then copies and memory | as N5 and N6, on WARP; then a run on a graphics card |
| N12 | Direct3D 12: all that is drawn without a window | as N7, on WARP |
| N13 | Direct3D 12: windows, the loss, uwui | as N8 and N9, on a hosted Windows |
| N14 | Direct3D 12 judged | the figures below hold on an AMD card, and an NVIDIA one has drawn every test image |
| N15 | wgpu gone | no wgpu, bridge, door, FXC nor `dxcompiler.dll` in a game; [mesh shaders asked for at the start](../rules/engine/tiers.md#not-built-yet) on Windows too; the rules' pages say what holds; the reference builds apart |

- **The figures,** wgpu beside, on one commit and one day, the machine quiet: median and 99th percentile of the processor's and the GPU's time, on the benches and on `open-world` by night; video memory; the start, with the driver's cache empty and full. None worse than the noise. The images: [the tolerances of their page](../rules/engine/image-tests.md).
- **Names in captures** (RenderDoc) come with each object, from N5. **What the GPU did when it was lost,** by `VK_EXT_device_fault` and Direct3D 12's DRED, comes with N8 and N13, behind a switch.
- **The faults of drivers that wgpu avoids** are read in its source at N5 and N11: each one that concerns us is copied with its origin and its test. A known one: NVIDIA fills the wrong bytes when a fill of over 4,096 starts off a multiple of 16.
- **CI:** the engine's own way has jobs of its own; those of today are near their 20 minutes.

## Beside M7.4, the place of `games/open-world`

- **Does not wait,** and is kept as it is afterwards: compressed textures; levels of detail made ahead, chosen by the processor; lists of the lamps that light each part of the image, made by the processor; shadows kept while nothing moves; [the surface's layers](m7.5d1.md); a cheaper `prepare`, the part of `slime-render` that sorts and gathers what a frame draws.
- **Waits for N15,** then Stage 9a: what is drawn chosen by the GPU, virtual geometry by mesh shaders, tables of materials, rays, learned upscaling.
- **Not at the same time:** N1 and N3 touch `slime-render`'s graph and shaders, so whoever changes either is told first. [M7.6](m7.6.md)'s parts 2, 7 and 8 touch the same code.

## What the framing tried

On 2026-12-30, nothing of it kept in the repository:

- **On the processor, wgpu and the driver took about 2 %** of `Renderer::render`'s instructions, for 10,000 cubes in 11 draws (callgrind, lavapipe); the renderer's own `prepare` took the rest. A frame of thousands of draws was not measured.
- **The 29 entry points of the engine's shaders** compile by naga 30.0.2 and DXC 1.10.2611 on Linux, at shader models 6.5 and 6.6. As SPIR-V 1.4 all are valid; as 1.6, 14 files are not. Trial shaders of a table of textures, rays, subgroups and 16-bit floats pass too.
- **naga's mesh shaders do not:** its SPIR-V is refused by the validator, and its HLSL by DXC when a stage takes two of some inputs. To mend before Stage 9a, in naga or by another language.
- **What draws in the checks has all that is needed:** lavapipe, and WARP on `windows-2025`: mesh shaders, rays, shader model 6.8, the newer barriers. `windows-2022` has no mesh shaders.
