# slime-shader-compiler

Compiles the engine's shaders ahead, from WGSL to SPIR-V and DXIL.

## Role

- The program writes the packages that the repository keeps, or compares them with what it compiles:
  `scripts/shaders.sh` runs it on every shader, in the Nix shell, which gives it DXC and
  `spirv-val`.
- The library's `package` compiles a shader read while a program runs, without its SPIR-V nor DXIL:
  wgpu draws from its WGSL.
- `Shader::read` refuses what the engine never gives a shader, whichever system it is for.

[The rules](../../docs/rules/engine/shaders.md) say what a shader may ask for, and what the compiled
code fixes.

## Dependencies

- `slime-shader`: the package that it makes.
- `naga`: reads WGSL, checks it, and writes SPIR-V and HLSL.
- `blake3`: the hash of a source.
- `thiserror`: derives `CompileError`'s `Display` and `Error` implementations.

## Must not

- Enter a game made to be shipped, which `scripts/check.sh` checks.
