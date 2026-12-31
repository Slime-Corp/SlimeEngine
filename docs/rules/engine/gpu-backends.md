# How the engine's own backends call the GPU

Concerns: `crates/slime-gfx`, `crates/slime-render/src/graph.rs`

How `slime-gfx` calls Vulkan and Direct3D 12 itself. Until [the steps](../../plan/n.md) are done, wgpu draws every program, by [its rules](gpu-layer.md).

A *backend* is the part that speaks to one of the two. *SPIR-V* and *DXIL* are the compiled shaders that Vulkan and Direct3D 12 read. A *barrier* tells the GPU to end some work before other work starts; a *fence*, how far it
has come. A *descriptor* tells a shader where a resource is. *WARP* and *lavapipe* draw on the processor, by Direct3D 12 and by Vulkan.

## Vulkan, beside wgpu

- **Two ways live side by side,** until Vulkan takes wgpu's place on Linux at N10: a `Gpu` is wgpu's or the engine's own for as long as it lives, and so is each object that it creates, a `Backed`. The checks of misuse are shared, before either. The environment variable `SLIME_GPU_BACKEND`, at `own`, has `Gpu::new`
  open the engine's own, where [the door](gpu-layer.md) alone panics. [Its windows and its losses](gpu-windows.md) have a page. Refused: a choice when the crate is compiled, which could not set the two images side by side; a second crate, with the public API written twice.
- **Each suite runs by both:** by wgpu in `scripts/check.sh headless`, by the engine's own in `vulkan`; what needs a window in `windowed` and `windowed-vulkan`; with the same references and tolerances. A test names its way, by `Gpu::new_by`, only to compare the two or for what one alone does, and says why. On lavapipe all is alike to the bit: the examples' yard (`examples/tests/world.rs`), uwui (`crates/slime-app/tests/interface_by_both.rs`), and the window of each game (`crates/slime-mcp/tests/by_both.rs`).
- **All that the engine needs of a card is asked as the device opens,** or `GfxError::Lacks` names what is missing: Vulkan 1.3, `VK_EXT_robustness2` with `robustBufferAccess2` and `robustImageAccess2`, always on, and 32-bit depths read through a filter, as shadows are.
- **`SLIME_GPU_VALIDATION=1` turns on Khronos's validation layers,** with synchronization and `syncval_shader_accesses_heuristic`, without which some missing barriers go unseen. At their first message the program panics, and the test fails; `scripts/check.sh` sets it for all. `a_barrier_left_out_is_seen` makes such a fault on purpose.
- **Each call that may fail, once the instance is open, is made to fail in turn,** on the test's own thread, by `crates/slime-gfx/src/native/vulkan/tests/failures.rs`: once for lack of memory, once with the device lost, then for lack of memory from that call on. An error is told, or the work is right; nothing hangs, leaks or is destroyed in use. Programs carry nothing of it: the tests take the
  place of the driver's functions as Vulkan finds them, by name. A call that they do not know ends them with its name: it is added to their list. On lavapipe alone, since a graphics card might hang.
- **A driver's fault that wgpu avoids is copied with its origin,** beside the code that avoids it, with a test where one can show it: `crates/slime-gfx/src/native/vulkan/adapter.rs` holds those of the limits.
- **Every object and each group of commands has its name in captures.**

## uwui, on the engine's Vulkan

- **uwui draws with its own renderer, on the device that the engine lends:** `slime_gfx::InterfacePainter`, which [the bridge](engine-host.md#drawing) takes where the engine's own backend draws. wgpu's half of the bridge leaves with wgpu, never rewritten.
- **The engine keeps what uwui asks of a host,** in the rustdoc of `uwui_render::vulkan`, each point with a test in `crates/slime-gfx/src/native/vulkan/tests/interface.rs`, since one missed is undefined behaviour: its draws are submitted in the order in which they were recorded; a frame never submitted is told to it, after a panic too;
  its renderer is destroyed only once the GPU has finished its frames. uwui numbers its frames as it records, the engine as it submits: the painter counts by itself.
- **What lacks memory is asked again, once,** after the engine gave back all that nothing uses.

## Not built yet

Framed on 2026-12-30, [on trials](../../plan/n.md#what-the-framing-tried).

### The boundary

- **`slime-gfx` keeps its public shape:** a type for each object, groups of bindings, closures for passes. Each system compiles one backend, behind one private interface, which a console's would fill from outside.
  Refused: a layer drawn now around one table of all resources, which would guess what Stage 9a needs.
- **The barriers come from what each pass declares,** which [holds already](gpu-resources.md#drawing-and-reading-back). A new access, as a buffer that the GPU writes, is a new entry of `PassUse`.
- **What this lets in at Stage 9a without a new boundary:** compute, indirect draws, mesh shaders, several images drawn at once. **What it does not:** tables of all materials, memory that images share, and
  passes recorded on several threads each change a type, there.

### Vulkan, Direct3D 12, shaders

- **`VK_EXT_mesh_shader` is asked for** at N10: every card that has it has robustness too, 399 on Windows and 368 on Linux in Khronos's base of reports (vulkan.gpuinfo.org, read on 2026-12-31), so that naga writes no check into the shaders. What a shader reads out of a buffer is zeros, but for the few bytes by
  which the GPU rounds its range up; `robustBufferAccess` alone may give any bytes of that memory.
- **A range past the index buffer is refused by `slime-gfx`.** In Direct3D 12, no buffer is bound by a *root descriptor*, whose bounds nothing checks.
- **Direct3D 12 on [Windows 11 alone](platforms.md#not-built-yet),** with mesh shaders, shader model 6.6 and the *enhanced* barriers, made like Vulkan's. A device that lacks one gives an error at the start.
- **Shaders are compiled ahead,** which [holds since wgpu draws](shaders.md): that page gives the registers and the sets that their code fixes. Their package does not depend on WGSL: another language may come at Stage 9b.
- **On Windows, Vulkan is no longer offered (owner, 2026-12-31)** to compare drivers: one backend for each system is one to test.

### uwui

- **By Direct3D 12 as by Vulkan,** with what `uwui_render::d3d12` asks besides: after a draw, the engine binds its heap and its tables again.

### What judges them

- **wgpu, until each system's backend equals it:** beside the tests and images, time, memory and start are at least as good, on a graphics card. Windows keeps wgpu until Direct3D 12 has been judged on one: WARP tells neither speed nor a driver's faults.
- **No message from Direct3D 12's debug layer** either, with its checks on the GPU.
- **The order of threads, lifetimes, states and memory are tested without a driver,** by random sequences against a simulated GPU, which runs late and refuses what a driver would leave undefined. Refused: `loom`, a library
  that tries the orders of the machine's memory, since all that threads share is behind locks.
- **What no test here sees is said** in the release notes: cards of NVIDIA and Intel (owner: none is rented), and all others not run.
- **wgpu then stays as a reference in a workspace apart,** by the last commit of the engine that drew with it.

## See also

- [How the engine reaches the GPU](gpu-layer.md): what holds today
- [In which order the GPU works, and in what memory](gpu-order.md)
- [What `slime-gfx` gives](gpu-resources.md), [the loss of the GPU](gpu-loss.md), [windows](gpu-windows.md)
