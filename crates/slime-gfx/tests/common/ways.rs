//! The two ways of drawing (`docs/plan/n.md`), for a test of what is the same on both: shared, through
//! `#[path]`, by the tests of `slime-gfx`.
#![allow(dead_code, reason = "each test file uses its own part")]

use slime_gfx::{Gpu, ShaderModule};
use slime_shader_compiler::Shader;

/// A device, by one of the ways.
pub struct Way {
    pub gpu: Gpu,
    /// Whether the engine's own backend draws, or wgpu.
    pub own: bool,
}

impl Way {
    /// The module of `wgsl`, compiled as this way takes it.
    pub fn shader(&self, label: &str, wgsl: &str) -> ShaderModule {
        let read = Shader::read(wgsl).expect("it compiles");
        let package = if self.own {
            read.for_vulkan().expect("it compiles for Vulkan")
        } else {
            read.package()
        };
        let module = self.gpu.create_shader_module(label, &package);
        module.expect("the shader compiles")
    }
}

/// Runs `test` by wgpu, then by the engine's own backend, where it draws: not on Windows yet. A test that
/// fails prints by which.
pub fn on_both(test: impl Fn(&Way)) {
    for own in [false, true] {
        if own && cfg!(windows) {
            continue;
        }
        let gpu = if own {
            Gpu::new_with_own_backend()
        } else {
            Gpu::new()
        };
        let gpu = gpu.expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers");
        let by = if own {
            "the engine's own backend"
        } else {
            "wgpu"
        };
        eprintln!("by {by}, on {}", gpu.adapter_name());
        test(&Way { gpu, own });
    }
}
