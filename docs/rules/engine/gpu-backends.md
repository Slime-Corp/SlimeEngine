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
- **A pass gives the list of what it uses,** each a resource and an access: today the images that it draws into and samples, in any number. The renderer's groups hold images that the graph does
  not declare, such as a shadow atlas that no pass drew. An image used and not declared panics.
- **What this lets in at Stage 9a without a new boundary:** compute, indirect draws, mesh shaders, several images drawn at once. **What it does not:** tables of all materials, memory that images share, and
  passes recorded on several threads each change a type, there.
- **`slime-gfx` checks by itself each misuse that would reach the driver,** in every build, since its API is safe over `unsafe` code. Each has a test.

### Vulkan, Direct3D 12, shaders

- **Vulkan 1.3,** with `VK_EXT_mesh_shader` and `robustBufferAccess2`, always on, so that what a shader reads out of a buffer is zeros. `robustBufferAccess` alone may give any bytes of that buffer's memory, its padding included. N3 reads
  which cards with mesh shaders lack it: if any counts, naga writes the checks into the shaders, for every card, by `ReadZeroSkipWrite`.
- **A range past the index buffer is refused by `slime-gfx`.** In Direct3D 12, no buffer is bound by a *root descriptor*, whose bounds nothing checks.
- **Direct3D 12 on [Windows 11 alone](platforms.md#not-built-yet),** with mesh shaders, shader model 6.6 and the *enhanced* barriers, made like Vulkan's. A device that lacks one gives an error at the start.
- **SPIR-V is written as version 1.4:** naga's 1.6 is refused by Khronos's validator.
- **What is compiled ahead** holds its code by kind (SPIR-V, DXIL), its bindings and the hash of its source, and does not depend on WGSL: another language may come at Stage 9b. While wgpu draws, it carries the WGSL too, the only thing that wgpu takes on every system.
- **On Windows, Vulkan is no longer offered** to compare drivers: one backend for each system is one to test. A proposal, put to the owner with the go. The layers that check the calls are turned on by a variable of the engine's, in `WGPU_VALIDATION`'s place.

### Order and lifetimes

- **One lock, held by one thread at a time,** covers the end of a submission: the state of each image resolved, its number taken, the commands sent; and the showing of a window's image. Vulkan forbids two threads on one queue, and
  states must be resolved in the order of the submissions.
- **Each recording keeps its own first and last uses;** at the submission, a short list of barriers goes before it. No caller writes a barrier.
- **A write takes its place among the submissions,** under the same lock, and goes with the next one. The memory that carries it is free once that submission's number has passed, never by counting frames: loads and programs without a window have none.
- **A write to a buffer in use waits for what reads it:** a barrier before the copy and one after. A copy of the buffer for each frame on its way replaces the first where it is measured faster.
- **A dropped object lives until every recording open at that moment, and every submission sent, has ended.** Nothing is counted at each draw.
- **A wait reads the fence, then asks whether the device is lost:** the fence of a removed Direct3D 12 device reads as the highest number, so that all would seem finished.

### Memory and bindings

- **The engine's own allocator,** pure arithmetic shared by the two backends: blocks that start small, large images alone, limits given as values, so that CI also runs with the narrowest that known cards have. Refused: gpu-allocator, since
  [bindings alone](independence.md#the-boundary) come from outside.
- **Memory reads as zeros until written,** reused memory and an image whose data is still on its way included.
- **Vulkan's classic descriptor sets; in Direct3D 12, one heap, a range for each group,** freed by the submission's number. One sampler for each distinct description: a heap holds 2,048. A heap that is full makes the creation fail with an error, as memory does. `VK_EXT_descriptor_heap`, of 2026, is weighed again at Stage 9a.
- **One queue.** A number is written as a queue and a value, so that Stage 9c adds others.

### uwui

- **uwui draws with its own Vulkan and Direct3D 12 renderers,** on the device that the engine lends. wgpu's bridge, `crates/slime-app/src/drawing`, leaves with wgpu, never rewritten.
- **The engine keeps what uwui asks of a host,** in the rustdoc of `uwui-render`'s modules `vulkan` and `d3d12`, each point with a test, since one missed is undefined behaviour: its draws are submitted in the order in which they were recorded; a
  frame never submitted is told to it, after a panic too; its renderer is dropped only once the GPU has finished its frames; after a draw in Direct3D 12, the engine binds its heap and its tables again. uwui numbers its frames as it
  records, the engine as it submits: it has a count of its own.

### What judges them

- **wgpu, until each system's backend equals it:** the same tests and images pass on both, and time, memory and start are at least as good, on a graphics card. Windows keeps wgpu until Direct3D 12 has been judged on one: WARP, which draws on the processor, tells neither speed nor a driver's faults.
- **No message from the validation layers,** in every test: Vulkan's with synchronization and `syncval_shader_accesses_heuristic`, without which some missing barriers go unseen; Direct3D 12's debug layer with
  its checks on the GPU. A test makes such a fault on purpose and expects the message.
- **The order of threads, lifetimes, states and memory are tested without a driver,** by random sequences: a run on lavapipe seldom meets the bad ones.
- **What no test here sees is said** in the release notes: cards of NVIDIA and Intel (owner: none is rented).
- **wgpu then stays as a reference in a workspace apart,** by the last commit of the engine that drew with it.

## See also

- [How the engine reaches the GPU](gpu-layer.md): what holds today
- [What `slime-gfx` gives](gpu-resources.md), [the loss of the GPU](gpu-loss.md)
