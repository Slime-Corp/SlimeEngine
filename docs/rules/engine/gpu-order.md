# In which order the GPU works, and in what memory

Concerns: `crates/slime-gfx/src/native.rs`, `crates/slime-gfx/src/native`

What the engine's [own backends](gpu-backends.md) decide by themselves, before any call of Vulkan or Direct3D 12: the order of the submissions, the barriers, how long a dropped object lives, and which memory each gets.

A *barrier* tells the GPU to end some work before other work starts; a *fence*, how far it has come. A *descriptor* tells a shader where a resource is. A *block* is memory that the driver gives at once, which objects share.

The engine's own Vulkan holds to it for [what it draws](../../plan/n.md#the-steps); programs still draw by wgpu, which has its own ways. The decisions are tested without a driver, by `crates/slime-gfx/src/native/tests.rs`.

## Order and lifetimes

- **The one lock of submissions,** which [holds since wgpu draws](gpu-resources.md#drawing-and-reading-back), covers besides the state of each image resolved and the submission's number taken: states must be resolved in the order of the submissions.
  A second lock, taken for a few instants under it or alone, guards the states, the writes and the drops: who writes or drops does not wait for a window's image to be shown, but to submit what waited too long (below).
- **Each recording keeps its own first and last uses;** at the submission, a short list of barriers goes before it. No caller writes a barrier.
- **A write takes its place among the submissions,** under that second lock, and goes with the next one. The memory that carries it is free once that submission's number has passed, never by counting frames: loads and programs without a window have none.
  Past 16 MiB, written or dropped since the first of them, the writes that wait are submitted by themselves: they hold what is dropped after them.
  The memory that carried them serves again; it is destroyed once 64 submissions did without it, and past 64 MiB at once. A write of more than 1 MiB has its own, which no small one takes.
- **No pass declares a buffer or a texture:** only writes change them, each between two barriers of its own. An image is followed whole, never by level.
- **A write to a buffer in use waits for what reads it:** a barrier before the copy and one after. A copy of the buffer for each frame on its way replaces the first where it is measured faster.
- **A dropped object lives until every recording open at that moment, and every submission sent, has ended.** Nothing is counted at each draw.
- **A wait reads the fence, then asks whether the device is lost:** the fence of a removed Direct3D 12 device reads as the highest number, so that all would seem finished.
- **A submission that the driver refuses, for any reason, loses the device,** even if the driver says that it works: its number would never come. Nothing dropped is given back until the loss is declared. What a lost device held is given back to destroy under the lock of submissions, once a wait for all its work has returned: no other thread is then sending it.

## Memory and bindings

- **The engine's own allocator,** pure arithmetic shared by the two backends: blocks from 1 to 64 MiB, each doubling what its pool holds; alone, an image that passes draw into, and what exceeds half of the largest block; limits given as values, so that CI also runs with the narrowest that known cards have. Refused: gpu-allocator, since
  [bindings alone](independence.md#the-boundary) come from outside.
- **A buffer and an image never share a block:** some cards ask up to 64 KiB between the two, and Direct3D 12 forbids it on others.
- **When memory lacks,** the writes that wait are submitted, the GPU waited for, what is over, the memory that no write uses and the empty blocks given back, then the creation tried once more.
- **Memory reads as zeros until written,** reused memory included.
- **Vulkan's classic descriptor sets,** from pools of 64, one more made when none has room. A group keeps what it holds alive, and a pipeline its layouts.
- **A group set in a pass is bound at the next draw,** and again after a pipeline whose layouts let it go, so that it stays set as in wgpu.
- **Contents of more than 1 MiB given to a new buffer** are copied outside of the locks, which other threads would wait for.
- **One queue.** A number is a type of its own, to which Stage 9c adds the queue's name.

## Not built yet

- **An image whose data is still on its way reads as zeros,** with textures, at N6; one sampler for each distinct description, at N7.
- **`VK_EXT_descriptor_heap`,** of 2026, is weighed again at Stage 9a, in place of the sets.
- **In Direct3D 12, one heap, a range for each group,** freed by the submission's number: a heap holds 2,048 samplers. One that is full makes the creation fail with an error, as memory does.

## See also

- [How the engine's own backends call the GPU](gpu-backends.md), and [what judges them](gpu-backends.md#what-judges-them)
- [Threads, and what may cross them](threads.md)
