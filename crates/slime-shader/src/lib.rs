//! Compiled shaders, as the engine's GPU layer takes them: a [`ShaderPackage`] holds a shader's code
//! for one system, and what each of its [entry points](EntryPoint) asks of a pipeline, so that
//! neither a compiler nor the shader's language is needed to use it.
//!
//! `slime-shader-compiler` makes packages; `docs/rules/engine/shaders.md` holds the rules.

mod interface;
mod package;

pub use interface::{
    EntryPoint, Interpolation, NumberKind, Resource, ResourceType, Stage, ValueType, Variable,
};
pub use package::{Code, PackageError, ShaderPackage};

/// How many `@group`s a shader may number, from 0: as many as every GPU that the engine takes
/// offers.
pub const MAX_BIND_GROUPS: u32 = 4;

/// The bytes of the package of `$name.wgsl` for the system that the program is built for, which lies
/// in the directory `compiled` beside the calling file: Direct3D 12's on Windows, Vulkan's
/// elsewhere. `scripts/shaders.sh` writes these files.
#[macro_export]
macro_rules! compiled_shader {
    ($name:literal) => {{
        #[cfg(windows)]
        let bytes: &'static [u8] = include_bytes!(concat!("compiled/", $name, ".direct3d12"));
        #[cfg(not(windows))]
        let bytes: &'static [u8] = include_bytes!(concat!("compiled/", $name, ".vulkan"));
        bytes
    }};
}
