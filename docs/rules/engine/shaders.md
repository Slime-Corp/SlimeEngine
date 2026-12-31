# How shaders are compiled ahead

Concerns: `crates/slime-shader`, `crates/slime-shader-compiler`, `scripts/shaders.sh`, `crates/slime-render/src/shaders.rs`

What becomes of a shader of the engine between its source and the GPU, and what its compiled code fixes for whoever binds its resources.

A shader is written in *WGSL*. *SPIR-V* and *DXIL* are the compiled forms that Vulkan and Direct3D 12 read. *naga* reads WGSL and writes SPIR-V, or *HLSL*, Microsoft's language, from which *DXC*, its compiler, makes DXIL. A *package* is a
shader compiled for one system, in a file. An *entry point* is a function that a pipeline names: a vertex shader or a fragment shader. A *register* and its *space* are the two numbers by which HLSL finds a resource.

## The packages

- **A package holds the code by kind, what each entry point asks for, and the hash of its source.** `slime-gfx` checks a pipeline against what the package says, and reads no WGSL. It carries the WGSL too while wgpu draws, since wgpu takes nothing else.
  One compiled as a program runs, by `slime_shader_compiler::package`, holds the SPIR-V too, but on Windows.
- **The repository keeps them,** beside each shader in `compiled/`, one file for each system (owner): building the engine asks for no DXC, and a program embeds those of its system alone, by `compiled_shader!`. `scripts/shaders.sh` writes them, on Linux, after each change
  of a shader, of naga or of DXC.
- **`scripts/shaders.sh --check` compiles each again and finds the same bytes,** in `scripts/check.sh headless`, and Khronos's validator reads each module of SPIR-V. DXC is the one of the Nix shell, which `flake.lock` fixes; without it, the check fails rather than pass over DXIL.
- **No game made to be shipped holds `slime-shader-compiler`** (owner), which enters a development build alone, by `slime-presentation`'s feature `development`; `scripts/check.sh` looks for it in the two games. wgpu's own compiler stays in them until N15. `slime-render` does not depend on it: whoever
  reloads a shader gives it the function that compiles.

## What a shader may ask for

- **What the engine never gives is refused as the shader is compiled,** not as it is drawn: an optional feature of GPUs, shading or masking each sample by itself, a `@group` of 4 or more, an `override` without a value, a compute shader, a buffer that a shader writes. The first user of one adds it, once every GPU that the engine
  takes has it. Checked by `crates/slime-shader-compiler/tests/reading.rs`.
- **A fragment shader leaves only the last of what its vertex shader passes to it,** in this order: the locations, `@builtin(position)`, then what the GPU gives it, as `@builtin(front_facing)`; types and `@interpolate` are equal. Direct3D 12 finds these values by their order, and each entry point is compiled without the other. `slime-gfx`
  refuses the pipeline otherwise, on every system, so that a shader written on Linux works on Windows. Refused: vertex shaders compiled once for each fragment shader that follows, more files for a case that nothing needs.

## What the compiled code fixes

The [engine's own backends](gpu-backends.md) bind by these numbers. A change here compiles every shader again.

- **SPIR-V 1.4, for Vulkan 1.3:** one module for each entry point, under its own name; `@group` and `@binding` are the set and the binding. naga's 1.6 is refused by Khronos's validator. Clip space keeps `y` up: the viewport is given a negative height.
- **DXIL of shader model 6.6, signed.** `@group(g) @binding(b)` is register `b` of space `g`. Space 4 is the engine's: `b0` holds three numbers of 32 bits, the first vertex and the first instance of a draw, which Direct3D 12 does not add to the indices that shaders read, and a third that no shader of the engine reads; `s0`, the heap of all samplers; `t0` to `t3`, for each group,
  the places of its samplers in that heap, by `@binding`. Space 5 sees the same heap as comparison samplers, at `s0`.
- **What a shader reads out of a buffer or an image is not checked in its code.** [The device does it](gpu-backends.md#vulkan-direct3d-12-shaders). An index into an array of the shader's own is brought within it, and a loop without end is cut.

## Not built yet

- **Direct3D 12 draws from the DXIL** at [N11](../../plan/n.md#the-steps): until then DXC alone judged it. The engine's own Vulkan draws from the SPIR-V, and wgpu from the WGSL until it goes. The packages lose their WGSL at N15.
- **The cooker compiles a game's own shaders** when games first write some, and a mod cannot bring one that the engine's tools have not compiled. Those packages are files that may be damaged: they get a checksum
  before a driver reads their code. Today's are in the program.
- **The editor and a development build keep DXC on Windows,** to reload a shader there, from N11: today wgpu compiles what is reloaded.

## See also

- [A shader changed while a program runs](hot-reload.md#the-renderers-shaders)
- [How the engine reaches the GPU](gpu-layer.md), and [what compiles shaders on Windows](gpu-layer.md#the-compiler-of-shaders-on-windows) until then
