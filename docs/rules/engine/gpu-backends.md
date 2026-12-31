# How the engine's own backends call the GPU

Concerns: `crates/slime-gfx`, `crates/slime-render/src/graph.rs`

How `slime-gfx` will call Vulkan and Direct3D 12 itself, in wgpu's place. The steps are in [their plan](../../plan/n.md); until they are done, [wgpu's rules](gpu-layer.md) hold.

A *backend* is the part that speaks to one of the two. *SPIR-V* and *DXIL* are the compiled shaders that Vulkan and Direct3D 12 read. A *barrier* tells the GPU to end some work before other work starts; a *fence*, how far it
has come. A *descriptor* tells a shader where a resource is. *WARP* and *lavapipe* draw on the processor, by Direct3D 12 and by Vulkan.

## Not built yet

Framed on 2026-12-30, [on trials](../../plan/n.md#what-the-framing-tried).

### The boundary

- **`slime-gfx` keeps its public shape:** a type for each object, groups of bindings, closures for passes. Each system compiles one backend, behind one private interface, which a console's would fill from outside.
  Refused: a layer drawn now around one table of all resources, which would guess what Stage 9a needs.
- **The barriers come from what each pass declares,** which [holds since wgpu draws](gpu-resources.md#drawing-and-reading-back): a use is one entry of `PassUse`, a resource and an access. A new access, as a buffer that the GPU writes, is a new entry.
- **What this lets in at Stage 9a without a new boundary:** compute, indirect draws, mesh shaders, several images drawn at once. **What it does not:** tables of all materials, memory that images share, and
  passes recorded on several threads each change a type, there.
- **`slime-gfx` checks by itself each misuse that would reach the driver,** which [holds since wgpu draws](gpu-resources.md#what-fails-and-how): its API is safe over `unsafe` code.

### Vulkan, Direct3D 12, shaders

- **Vulkan 1.3,** with `VK_EXT_mesh_shader`, `robustBufferAccess2` and `robustImageAccess2`, always on, so that what a shader reads out of a buffer or an image is zeros, but for the few bytes by which the GPU rounds a buffer's range up. `robustBufferAccess` alone may give any bytes of that buffer's memory, its padding included. Every card
  with mesh shaders has the two, 399 on Windows and 368 on Linux in Khronos's base of reports (vulkan.gpuinfo.org, read on 2026-12-31): naga writes no check into the shaders.
- **A range past the index buffer is refused by `slime-gfx`.** In Direct3D 12, no buffer is bound by a *root descriptor*, whose bounds nothing checks.
- **Direct3D 12 on [Windows 11 alone](platforms.md#not-built-yet),** with mesh shaders, shader model 6.6 and the *enhanced* barriers, made like Vulkan's. A device that lacks one gives an error at the start.
- **Shaders are compiled ahead,** which [holds since wgpu draws](shaders.md): that page gives the registers and the sets that their code fixes. Their package does not depend on WGSL: another language may come at Stage 9b.
- **On Windows, Vulkan is no longer offered (owner, 2026-12-31)** to compare drivers: one backend for each system is one to test. The layers that check the calls are turned on by a variable of the engine's, in `WGPU_VALIDATION`'s place.

### Order, lifetimes, memory

[On a page of their own](gpu-order.md): one lock orders the submissions, a dropped object waits for what may use it, and the engine shares the memory itself.

### uwui

- **uwui draws with its own Vulkan and Direct3D 12 renderers,** on the device that the engine lends. wgpu's bridge, `crates/slime-app/src/drawing`, leaves with wgpu, never rewritten.
- **The engine keeps what uwui asks of a host,** in the rustdoc of `uwui-render`'s modules `vulkan` and `d3d12`, each point with a test, since one missed is undefined behaviour: its draws are submitted in the order in which they were recorded; a
  frame never submitted is told to it, after a panic too; its renderer is dropped only once the GPU has finished its frames; after a draw in Direct3D 12, the engine binds its heap and its tables again. uwui numbers its frames as it
  records, the engine as it submits: it has a count of its own.

### What judges them

- **wgpu, until each system's backend equals it:** the same tests and images pass on both, and time, memory and start are at least as good, on a graphics card. Windows keeps wgpu until Direct3D 12 has been judged on one: WARP tells neither speed nor a driver's faults.
- **No message from the validation layers,** in every test: Vulkan's with synchronization and `syncval_shader_accesses_heuristic`, without which some missing barriers go unseen; Direct3D 12's debug layer with
  its checks on the GPU. A test makes such a fault on purpose.
- **The order of threads, lifetimes, states and memory are tested without a driver,** by random sequences against a simulated GPU, which runs late and refuses what a driver would leave undefined. Refused: `loom`, a library
  that tries the orders of the machine's memory, since all that threads share is behind locks.
- **What no test here sees is said** in the release notes: cards of NVIDIA and Intel (owner: none is rented), and all others not run.
- **wgpu then stays as a reference in a workspace apart,** by the last commit of the engine that drew with it.

## See also

- [How the engine reaches the GPU](gpu-layer.md): what holds today
- [In which order the GPU works, and in what memory](gpu-order.md)
- [What `slime-gfx` gives](gpu-resources.md), [the loss of the GPU](gpu-loss.md)
