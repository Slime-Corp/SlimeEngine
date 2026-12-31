//! Shader modules, made from packages compiled ahead.

use std::sync::Arc;

use slime_shader::{EntryPoint, ShaderPackage};

use crate::backed::Backed;
use crate::error::GfxError;
use crate::gpu::Gpu;
use crate::native::own;

/// A shader module, holding the entry points that pipelines use.
///
/// Clones refer to the same module, which is freed when the last clone is dropped and the GPU no
/// longer uses it.
#[derive(Clone, Debug)]
pub struct ShaderModule {
    /// The identity of the device that created it, which each use checks.
    pub(crate) gpu: crate::gpu::GpuId,
    pub(crate) module: Backed<wgpu::ShaderModule, Arc<own::Shader>>,
    /// What its entry points ask of a pipeline.
    pub(crate) entry_points: Arc<[EntryPoint]>,
}

impl Gpu {
    /// Makes a shader module of `package`, which `slime-shader-compiler` compiled. `label` names it
    /// in error messages and in GPU capture tools.
    ///
    /// wgpu compiles it again, from the WGSL that the package carries; the engine's own backend reads its
    /// code.
    ///
    /// # Errors
    ///
    /// [`GfxError::Shader`] if wgpu refuses the source or, on Vulkan, cannot translate it to SPIR-V,
    /// with a generic message (wgpu's log has the cause): a fault of the engine's, whose compiler
    /// refused before what is wrong in a shader. On Direct3D 12, the translation happens when a
    /// pipeline is created, so its failure is a [`GfxError::Pipeline`] from
    /// [`Gpu::create_render_pipeline`]. The engine's own backend refuses a package
    /// without code for the system. [`GfxError::DeviceLost`] once the device is lost
    /// ([`Gpu::check`]), including when creating the module loses it: on Vulkan, wgpu treats a
    /// driver that fails to create it as a lost device.
    pub fn create_shader_module(
        &self,
        label: &str,
        package: &ShaderPackage,
    ) -> Result<ShaderModule, GfxError> {
        self.check()?;
        let refused = |message| GfxError::Shader {
            label: label.to_owned(),
            message,
        };
        let made = |module| ShaderModule {
            gpu: self.id,
            module,
            entry_points: package.entry_points.as_slice().into(),
        };
        if let Backed::Own(_) = &self.way {
            let shader = own::Shader::new(package).map_err(refused)?;
            return Ok(made(Backed::Own(Arc::new(shader))));
        }
        let (module, error) = self.catch_errors(|| {
            self.device()
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(label),
                    source: wgpu::ShaderSource::Wgsl(package.wgsl.as_str().into()),
                })
        })?;
        match error {
            None => Ok(made(Backed::Wgpu(module))),
            Some(error) => Err(refused(error.to_string().trim_end().to_owned())),
        }
    }
}
