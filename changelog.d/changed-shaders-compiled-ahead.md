- **Breaking:** the engine's shaders are compiled ahead, and kept in the repository for Vulkan and
  Direct3D 12 ([the rules](../docs/rules/engine/shaders.md)); wgpu still draws from their WGSL.
  `Gpu::create_shader_module` takes a `ShaderPackage`, embedded by `compiled_shader!` or made from
  WGSL by the new crate `slime-shader-compiler`, which no shipped game holds. `Renderer::set_shaders`
  takes `Shaders`, compiled, which `ShaderSources::compiled` gives. A game that reloads shaders turns
  on `slime-presentation`'s feature `development`.
- **Breaking:** a fragment shader leaves only the last of what its vertex shader passes to it: the
  locations, `@builtin(position)`, then what the GPU gives it, with the same types. A pipeline that
  differs is an error, on every system, where wgpu let it through. Shading or masking each sample by
  itself is refused.
