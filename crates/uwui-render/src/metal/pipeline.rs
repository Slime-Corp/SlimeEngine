//! What the canvas draws with, made once for a renderer: its shader, its pipelines and its sampler.

use std::ffi::c_void;
use std::ptr;

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_foundation::{NSError, NSString};
use objc2_metal::{
    MTLBlendFactor, MTLDevice, MTLFunction, MTLLibrary, MTLPixelFormat,
    MTLRenderPipelineDescriptor, MTLRenderPipelineState, MTLSamplerDescriptor,
    MTLSamplerMinMagFilter, MTLSamplerState,
};

use super::device::out_of_memory;
use crate::error::Error;

/// The canvas's shader, both stages, as Apple's compiler wrote it from `canvas.metal`, beside it:
/// any Mac of macOS 15 or later reads it, whatever its processor and its GPU.
/// `tests/shader_metal.rs` writes both.
const LIBRARY: &[u8] = include_bytes!("canvas.metallib");

/// Where the shader reads what it does, in both stages, as `tests/shader_metal.rs` had naga write it.
pub(super) mod slot {
    /// Of the buffers, the frame's values.
    pub(crate) const FRAME: usize = 0;
    /// Of the buffers, the store.
    pub(crate) const STORE: usize = 1;
    /// Of the textures, the image.
    pub(crate) const IMAGE: usize = 0;
    /// Of the samplers, the image's.
    pub(crate) const SAMPLER: usize = 0;
}

/// The two stages of the canvas's shader.
pub(super) struct Shader {
    vertex: Retained<ProtocolObject<dyn MTLFunction>>,
    fragment: Retained<ProtocolObject<dyn MTLFunction>>,
}

impl Shader {
    /// Reads the canvas's shader on `device`.
    ///
    /// # Errors
    ///
    /// [`Error::Pipeline`] if the device refuses it.
    pub(super) fn new(device: &ProtocolObject<dyn MTLDevice>) -> Result<Self, Error> {
        let label = "canvas shader";
        let library = library(device, label, LIBRARY)?;
        let stage = |name: &str| {
            library
                .newFunctionWithName(&NSString::from_str(name))
                .ok_or_else(|| Error::Pipeline {
                    label: label.to_owned(),
                    message: format!("the library holds no `{name}`"),
                })
        };
        Ok(Self {
            vertex: stage("vs_main")?,
            fragment: stage("fs_main")?,
        })
    }

    /// A pipeline of the canvas into targets that it sees as of `format`: its items lie over the
    /// target, or replace what it holds where `replacing`.
    ///
    /// # Errors
    ///
    /// [`Error::Pipeline`] if the device refuses it.
    pub(super) fn pipeline(
        &self,
        device: &ProtocolObject<dyn MTLDevice>,
        format: MTLPixelFormat,
        replacing: bool,
    ) -> Result<Retained<ProtocolObject<dyn MTLRenderPipelineState>>, Error> {
        let label = if replacing {
            "canvas replacing"
        } else {
            "canvas"
        };
        // The shader places its vertices from their index alone, and nothing is culled by default.
        let descriptor = MTLRenderPipelineDescriptor::new();
        descriptor.setLabel(Some(&NSString::from_str(label)));
        descriptor.setVertexFunction(Some(&self.vertex));
        descriptor.setFragmentFunction(Some(&self.fragment));
        // SAFETY: every pipeline has a first color.
        let color = unsafe { descriptor.colorAttachments().objectAtIndexedSubscript(0) };
        color.setPixelFormat(format);
        if !replacing {
            // Colors come multiplied by their alpha.
            let (over, under) = (MTLBlendFactor::One, MTLBlendFactor::OneMinusSourceAlpha);
            color.setBlendingEnabled(true);
            color.setSourceRGBBlendFactor(over);
            color.setDestinationRGBBlendFactor(under);
            color.setSourceAlphaBlendFactor(over);
            color.setDestinationAlphaBlendFactor(under);
        }
        device
            .newRenderPipelineStateWithDescriptor_error(&descriptor)
            .map_err(|error| refused(label, &error))
    }
}

/// The error of the shader or of the pipeline `label`, refused with `error`.
fn refused(label: &str, error: &NSError) -> Error {
    Error::Pipeline {
        label: label.to_owned(),
        message: error.localizedDescription().to_string(),
    }
}

/// The sampler of the canvas's images: a texture's own texels, its first level's, filtered between
/// them, and those of its edges beyond them, as a sampler does by default.
///
/// # Errors
///
/// [`Error::OutOfMemory`] if the device gives none.
pub(super) fn sampler(
    device: &ProtocolObject<dyn MTLDevice>,
) -> Result<Retained<ProtocolObject<dyn MTLSamplerState>>, Error> {
    let descriptor = MTLSamplerDescriptor::new();
    descriptor.setMinFilter(MTLSamplerMinMagFilter::Linear);
    descriptor.setMagFilter(MTLSamplerMinMagFilter::Linear);
    device
        .newSamplerStateWithDescriptor(&descriptor)
        .ok_or_else(|| out_of_memory("canvas sampler"))
}

// Of the C library, which holds Grand Central Dispatch, and which every program links. The bindings
// have it in a crate of its own, `dispatch2`, for this one function.
unsafe extern "C" {
    /// A `dispatch_data_t` that holds a copy of the `size` bytes at `buffer`, where `destructor` is
    /// null, retained for the caller.
    fn dispatch_data_create(
        buffer: *const c_void,
        size: usize,
        queue: *mut c_void,
        destructor: *mut c_void,
    ) -> *mut AnyObject;
}

/// The library `label` that `bytes`, what Apple's compiler wrote, hold.
///
/// # Errors
///
/// [`Error::OutOfMemory`] if Dispatch cannot copy them, and [`Error::Pipeline`] if the device refuses
/// them.
fn library(
    device: &ProtocolObject<dyn MTLDevice>,
    label: &str,
    bytes: &[u8],
) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, Error> {
    // SAFETY: the bytes are live, and copied by the call, as a null destructor asks; on macOS, an
    // object of Dispatch's is one of Objective-C's, given retained, with no other owner, or null.
    let data = unsafe {
        let made = dispatch_data_create(
            bytes.as_ptr().cast(),
            bytes.len(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        Retained::from_raw(made)
    };
    let data = data.ok_or_else(|| out_of_memory(label))?;
    // SAFETY: the method takes a `dispatch_data_t` and the place of an error, and gives a library
    // retained, or nil with an error.
    let made: Result<_, Retained<NSError>> =
        unsafe { msg_send![device, newLibraryWithData: &*data, error: _] };
    made.map_err(|error| refused(label, &error))
}
