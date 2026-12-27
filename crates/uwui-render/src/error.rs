//! What goes wrong in `uwui-render`, whatever graphics interface it draws with.

/// An error of `uwui-render`: memory that runs out, an object that the device refuses, a pipeline
/// among them, or a device lost.
///
/// The enumeration is `#[non_exhaustive]`, as every public one of uwui's that may gain cases
/// (`docs/adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md`): a host matches the cases that
/// it knows to errors of its own, and maps the others to its nearest.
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
    /// A render pipeline was refused, its shader among it: Vulkan, Direct3D 12 and Metal take shaders
    /// compiled before the program, and WebGPU says of the pipeline what it finds wrong in its shader;
    /// or, with Metal, the library that holds the shader.
    #[error("render pipeline `{label}` was rejected:\n{message}")]
    Pipeline {
        /// The label of the pipeline.
        label: String,
        /// What Vulkan's driver, Direct3D 12, Metal or the browser answered.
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
