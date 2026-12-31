//! Compiles the engine's shaders ahead: reads WGSL, refuses what the engine never gives a shader,
//! and makes the [`ShaderPackage`] that the GPU layer takes, with the SPIR-V of Vulkan, by naga, or
//! the DXIL of Direct3D 12, by naga then [DXC](Dxc), Microsoft's compiler.
//!
//! A tool: no game made to be shipped holds it. The program of the same name writes the packages
//! that the repository keeps (`scripts/shaders.sh`); an editor and a development build compile
//! through this library a shader that changes while they run. `docs/rules/engine/shaders.md` holds
//! the rules, what the compiled code freezes among them.

mod direct3d12;
mod interface;
mod vulkan;

pub use direct3d12::Dxc;
pub use slime_shader::ShaderPackage;

use std::borrow::Cow;

use slime_shader::{Code, EntryPoint, MAX_BIND_GROUPS};

/// Why a shader was not compiled.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CompileError {
    /// The source is wrong, or asks for what the engine never gives: the message says where.
    #[error("{0}")]
    Source(String),
    /// An entry point could not be written in the language of a system.
    #[error("{entry_point} cannot be written as {language}: {message}")]
    Write {
        /// The entry point.
        entry_point: String,
        /// The language: SPIR-V, HLSL or DXIL.
        language: &'static str,
        /// The compiler's message.
        message: String,
    },
    /// DXC could not be run.
    #[error("DXC cannot be run: {0}")]
    Dxc(#[source] std::io::Error),
}

/// What the engine lets a shader ask for, beyond what every GPU does: nothing yet. What a shader
/// needs is added here with its first user, once every GPU that the engine takes has it.
const CAPABILITIES: naga::valid::Capabilities = naga::valid::Capabilities::empty();

/// A shader read and checked, ready to be compiled for each system.
#[derive(Debug)]
pub struct Shader<'s> {
    wgsl: &'s str,
    module: naga::Module,
    info: naga::valid::ModuleInfo,
    entry_points: Vec<EntryPoint>,
}

impl<'s> Shader<'s> {
    /// Reads `wgsl` and checks it.
    ///
    /// # Errors
    ///
    /// [`CompileError::Source`] if it does not compile, with the line and column of the error, or if
    /// it asks for what the engine never gives: an optional feature of GPUs, a `@group` of
    /// [`MAX_BIND_GROUPS`] or more, the value of an `override`, an entry point of another stage than
    /// a vertex or a fragment shader, or a resource of a kind that no binding of the engine's holds,
    /// such as a buffer that a shader writes.
    pub fn read(wgsl: &'s str) -> Result<Self, CompileError> {
        let mut options = naga::front::wgsl::Options::new();
        options.capabilities = CAPABILITIES;
        let module = naga::front::wgsl::Frontend::new_with_options(options)
            .parse(wgsl)
            .map_err(|error| CompileError::Source(error.emit_to_string(wgsl)))?;
        asks_for_what_is_given(&module)?;
        let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), CAPABILITIES)
            .validate(&module)
            .map_err(|error| CompileError::Source(error.emit_to_string(wgsl)))?;
        let entry_points = module
            .entry_points
            .iter()
            .enumerate()
            .map(|(index, entry_point)| {
                interface::read(&module, entry_point, info.get_entry_point(index))
            })
            .collect::<Result<_, _>>()
            .map_err(CompileError::Source)?;
        Ok(Self {
            wgsl,
            module,
            info,
            entry_points,
        })
    }

    /// The package of this shader for Vulkan.
    ///
    /// # Errors
    ///
    /// [`CompileError::Write`] if naga cannot write an entry point.
    pub fn for_vulkan(&self) -> Result<ShaderPackage, CompileError> {
        self.each(|entry_point| vulkan::spirv(&self.module, &self.info, entry_point))
            .map(|modules| self.packed(Code::SpirV(modules)))
    }

    /// The package of this shader for Direct3D 12, by `dxc`.
    ///
    /// # Errors
    ///
    /// [`CompileError::Write`] if naga or DXC refuses an entry point, [`CompileError::Dxc`] if DXC
    /// cannot be run.
    pub fn for_direct3d12(&self, dxc: &Dxc) -> Result<ShaderPackage, CompileError> {
        self.each(|entry_point| {
            let hlsl = direct3d12::hlsl(&self.module, &self.info, entry_point)?;
            dxc.compile(entry_point, &hlsl)
        })
        .map(|containers| self.packed(Code::Dxil(containers)))
    }

    /// What `compile` makes of each entry point, in their order.
    fn each<T>(
        &self,
        compile: impl FnMut(&EntryPoint) -> Result<T, CompileError>,
    ) -> Result<Vec<T>, CompileError> {
        self.entry_points.iter().map(compile).collect()
    }

    fn packed(&self, code: Code) -> ShaderPackage {
        ShaderPackage {
            source_hash: *blake3::hash(self.wgsl.as_bytes()).as_bytes(),
            wgsl: self.wgsl.to_owned(),
            entry_points: self.entry_points.clone(),
            code,
        }
    }
}

/// The package of the shader `wgsl` for the machine that runs this: for a shader read while a program
/// runs, and in tests. It holds the code for Vulkan, and none on Windows, where wgpu compiles the source.
///
/// # Errors
///
/// As [`Shader::read`] and [`Shader::for_vulkan`].
pub fn package(wgsl: &str) -> Result<ShaderPackage, CompileError> {
    let shader = Shader::read(wgsl)?;
    if cfg!(windows) {
        Ok(shader.packed(Code::None))
    } else {
        shader.for_vulkan()
    }
}

/// `module` and its `info` with `entry_point` alone and what it calls, each `override` replaced by its
/// value, as naga's writers ask.
///
/// # Errors
///
/// naga's message.
fn alone<'m>(
    module: &'m naga::Module,
    info: &'m naga::valid::ModuleInfo,
    entry_point: &EntryPoint,
) -> Result<(Cow<'m, naga::Module>, Cow<'m, naga::valid::ModuleInfo>), String> {
    naga::back::pipeline_constants::process_overrides(
        module,
        info,
        Some((interface::stage(entry_point), &entry_point.name)),
        &Default::default(),
    )
    .map_err(|error| error.to_string())
}

/// Checks that `module` asks for nothing that the engine never gives a shader, read by an entry
/// point or not.
fn asks_for_what_is_given(module: &naga::Module) -> Result<(), CompileError> {
    for (_, variable) in module.global_variables.iter() {
        if let Some(at) = variable.binding
            && at.group >= MAX_BIND_GROUPS
        {
            return Err(CompileError::Source(format!(
                "`{}` is at @group({}), where the engine numbers them below {MAX_BIND_GROUPS}",
                variable.name.as_deref().unwrap_or_default(),
                at.group,
            )));
        }
    }
    for (_, constant) in module.overrides.iter() {
        if constant.init.is_none() {
            return Err(CompileError::Source(format!(
                "the override `{}` has no value, and the engine gives it none",
                constant.name.as_deref().unwrap_or_default()
            )));
        }
    }
    Ok(())
}
