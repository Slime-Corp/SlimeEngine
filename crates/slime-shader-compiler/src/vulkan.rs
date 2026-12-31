//! The SPIR-V of an entry point, by naga.

use naga::back::spv;
use naga::proc::{BoundsCheckPolicies, BoundsCheckPolicy};
use slime_shader::EntryPoint;

use crate::CompileError;
use crate::interface::stage;

/// The version of SPIR-V: Khronos's validator refuses some of what naga writes as version 1.6.
const VERSION: (u8, u8) = (1, 4);

/// The SPIR-V module that holds `entry_point` alone, under its name.
///
/// Its resources keep the `@group` and the `@binding` of the source, as set and binding. Its clip
/// space keeps WGSL's, `y` up, where Vulkan's has it down: the pipelines draw through a viewport of
/// negative height.
///
/// What it reads out of a buffer or an image is not checked in the code, since the engine asks each
/// GPU for `robustBufferAccess2` and `robustImageAccess2`, by which that reads as zeros; an index
/// into an array of its own is brought within it.
pub(crate) fn spirv(
    module: &naga::Module,
    info: &naga::valid::ModuleInfo,
    entry_point: &EntryPoint,
) -> Result<Vec<u32>, CompileError> {
    let options = spv::Options {
        lang_version: VERSION,
        // The names of the source, which a capture of a frame shows.
        flags: spv::WriterFlags::DEBUG | spv::WriterFlags::LABEL_VARYINGS,
        // What every GPU of the engine's does: a shader that needs more is refused.
        capabilities: Some(
            [
                spv::Capability::Shader,
                spv::Capability::ImageQuery,
                spv::Capability::DerivativeControl,
            ]
            .into_iter()
            .collect(),
        ),
        bounds_check_policies: BoundsCheckPolicies {
            index: BoundsCheckPolicy::Restrict,
            buffer: BoundsCheckPolicy::Unchecked,
            image_load: BoundsCheckPolicy::Unchecked,
            // The compiler refuses arrays of bindings.
            binding_array: BoundsCheckPolicy::Unchecked,
        },
        force_loop_bounding: true,
        emit_int_div_checks: true,
        ..spv::Options::default()
    };
    let refused = |message| CompileError::Write {
        entry_point: entry_point.to_string(),
        language: "SPIR-V",
        message,
    };
    let (module, info) = crate::alone(module, info, entry_point).map_err(refused)?;
    let pipeline = spv::PipelineOptions {
        shader_stage: stage(entry_point),
        entry_point: entry_point.name.clone(),
    };
    spv::write_vec(&module, &info, &options, Some(&pipeline))
        .map_err(|error| refused(error.to_string()))
}
