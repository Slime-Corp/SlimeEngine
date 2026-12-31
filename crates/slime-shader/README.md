# slime-shader

A shader compiled ahead: what a program embeds, and what `slime-gfx` draws from.

## Role

- `ShaderPackage` holds a shader for one system: its compiled code (`Code`), what each of its entry
  points asks for (`EntryPoint`), the hash of its source, and its WGSL while wgpu draws. `to_bytes`
  and `read` are its file, and `compiled_shader!` embeds the file of the system that the program is
  built for.
- What an entry point asks for is told in the engine's words, without a type of the compiler's:
  `slime-gfx` checks a pipeline against it.

`slime-shader-compiler` makes the packages. [The rules](../../docs/rules/engine/shaders.md) say where
they are kept, and what their code fixes.

## Dependencies

- `thiserror`: derives `PackageError`'s `Display` and `Error` implementations.

## Must not

- Depend on a compiler of shaders, or on the GPU: every game holds this crate.
