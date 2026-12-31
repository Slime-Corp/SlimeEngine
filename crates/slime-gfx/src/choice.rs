//! Which of the two ways draws: wgpu, or the engine's own backend, which replaces it step by step
//! (`docs/plan/n.md`).

/// What a [`Gpu`](crate::Gpu) draws by, for as long as it lives.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuBackend {
    /// wgpu, which draws every program until the other has been judged.
    Wgpu,
    /// The engine's own Vulkan.
    Own,
}

/// The environment variable that chooses what [`Gpu::new`](crate::Gpu::new) draws by: `own` for the
/// engine's own backend, `wgpu`, or nothing, for wgpu.
pub(crate) const BACKEND_ENV_VAR: &str = "SLIME_GPU_BACKEND";

impl GpuBackend {
    /// What the environment asks for.
    pub(crate) fn asked() -> Self {
        Self::named(std::env::var(BACKEND_ENV_VAR).ok().as_deref())
    }

    /// The backend that `value`, that of [`BACKEND_ENV_VAR`], names. Another value is ignored, with a
    /// warning.
    fn named(value: Option<&str>) -> Self {
        match value {
            None | Some("wgpu") => Self::Wgpu,
            Some("own") => Self::Own,
            Some(value) => {
                tracing::warn!("{BACKEND_ENV_VAR}={value} is ignored: it is `own` or `wgpu`");
                Self::Wgpu
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wgpu_draws_unless_the_engine_s_own_backend_is_named() {
        assert_eq!(GpuBackend::named(Some("own")), GpuBackend::Own);
        for other in [None, Some("wgpu"), Some(""), Some("Own"), Some("vulkan")] {
            assert_eq!(GpuBackend::named(other), GpuBackend::Wgpu, "{other:?}");
        }
    }
}
