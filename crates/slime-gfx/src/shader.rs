//! Shader modules compiled from WGSL.

use std::sync::Arc;

use crate::error::GfxError;
use crate::gpu::Gpu;
use crate::shader_interface::{ShaderInterface, asks_for_what_is_given, parse};

/// A compiled shader module, holding the entry points that pipelines use.
///
/// Clones refer to the same module, which is freed when the last clone is dropped and the GPU no
/// longer uses it.
#[derive(Clone, Debug)]
pub struct ShaderModule {
    /// The identity of the device that created it, which each use checks.
    pub(crate) gpu: crate::gpu::GpuId,
    pub(crate) module: wgpu::ShaderModule,
    /// What its entry points ask of a pipeline.
    pub(crate) interface: Arc<ShaderInterface>,
}

impl Gpu {
    /// Compiles WGSL source text into a shader module. `label` names it in error messages and in
    /// GPU capture tools.
    ///
    /// # Errors
    ///
    /// [`GfxError::Shader`] if the source does not compile, with the compiler's message, which
    /// shows the line and column of each error; if it asks for what the engine never gives, a
    /// `@group` number beyond the device's or the value of an `override`; or, on Vulkan, if wgpu cannot translate it to
    /// SPIR-V, with a generic message (wgpu's log has the cause). On Direct3D 12, the translation
    /// happens when a pipeline is created, so its failure is a [`GfxError::Pipeline`] from
    /// [`Gpu::create_render_pipeline`]. [`GfxError::DeviceLost`] once the device is lost
    /// ([`Gpu::check`]), including when creating the module loses it: on Vulkan, wgpu treats a
    /// driver that fails to create it as a lost device.
    pub fn create_shader_module(&self, label: &str, wgsl: &str) -> Result<ShaderModule, GfxError> {
        self.check()?;
        let refused = |message| GfxError::Shader {
            label: label.to_owned(),
            message,
        };
        // WGSL that does not compile goes on to wgpu's compiler, which says why.
        let parsed = parse(wgsl);
        if let Ok(module) = &parsed {
            asks_for_what_is_given(module, &self.limits).map_err(refused)?;
        }
        let (module, error) = self.catch_errors(|| {
            self.device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(label),
                    source: wgpu::ShaderSource::Wgsl(wgsl.into()),
                })
        })?;
        let interface = match error {
            None => parsed.and_then(|module| ShaderInterface::read(&module, wgsl)),
            Some(error) => Err(error.to_string().trim_end().to_owned()),
        };
        match interface {
            Ok(interface) => Ok(ShaderModule {
                gpu: self.id,
                module,
                interface: Arc::new(interface),
            }),
            Err(message) => Err(refused(message)),
        }
    }
}
