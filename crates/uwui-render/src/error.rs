//! What goes wrong in `uwui-render`, whatever graphics interface it draws with.

/// An error of `uwui-render`: memory that runs out, an object that the device refuses, a shader or
/// a pipeline among them, or a device lost. With wgpu, a device lost is never one of them: wgpu
/// cannot be asked whether a device is lost, and on a lost device every creation seems to succeed
/// and draws nothing; the host, which knows of the loss, reports it.
///
/// The enumeration is `#[non_exhaustive]`, as every public one of uwui's that may gain cases
/// (`docs/adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md`): a host matches the cases that
/// it knows to errors of its own, as the engine's bridge does (`gfx_error` in `slime-app`'s
/// `drawing.rs`), and maps the others to its nearest.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The GPU's memory cannot hold an object being created, a buffer or a texture: nothing was
    /// created, the device goes on, and the same draw can succeed once memory is freed.
    #[error("out of GPU memory: cannot create `{label}`")]
    OutOfMemory {
        /// The label of the object.
        label: String,
    },
    /// A shader module was refused, usually because its WGSL does not compile. wgpu's path alone
    /// gives it, whose shader can be replaced. Elsewhere, a shader refused is its pipeline refused:
    /// Vulkan, Direct3D 12 and Metal take shaders compiled before the program, and WebGPU says it of
    /// the pipeline.
    #[error("shader `{label}` was rejected:\n{message}")]
    Shader {
        /// The label of the shader.
        label: String,
        /// wgpu's message, with the line and column of the error in the source.
        message: String,
    },
    /// A render pipeline was refused, as Direct3D 12's shader compiler may refuse one whose shader
    /// wgpu accepted, or a Vulkan driver's; or, with Metal, the library that holds its shader.
    #[error("render pipeline `{label}` was rejected:\n{message}")]
    Pipeline {
        /// The label of the pipeline.
        label: String,
        /// The message of wgpu, or what Vulkan's driver, Direct3D 12, Metal or the browser answered.
        message: String,
    },
    /// The device is lost, as Vulkan's driver, Direct3D 12 or the browser said: nothing was recorded,
    /// and nothing that this renderer drew comes back. Its host drops the renderer, opens a device
    /// again and makes another. Metal says it of a frame alone, once the GPU has ended it
    /// (`metal::ended`).
    #[error("the GPU device is lost")]
    DeviceLost,
    /// The device refused an object for a reason that is neither its memory nor its loss, or it
    /// lacks what the renderer needs: nothing was created, and asking again gives the same. Of a
    /// frame that Metal ended in error (`metal::ended`), that frame alone is lost.
    #[error("the GPU refused `{label}`: {message}")]
    Refused {
        /// The label of what was refused.
        label: String,
        /// What Vulkan's driver, Direct3D 12, Metal or the browser answered, or what the device lacks.
        message: String,
    },
}
