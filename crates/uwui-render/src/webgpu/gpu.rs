//! The objects of the browser's that cross between a host and the renderer, and what the module of
//! JavaScript beside this file, `gpu.js`, gives: the calls to WebGPU.

use wasm_bindgen::prelude::*;

use crate::error::Error;

#[wasm_bindgen]
extern "C" {
    /// A `GPUDevice`.
    #[wasm_bindgen(js_name = GPUDevice)]
    #[derive(Clone, Debug)]
    pub type Device;

    /// A `GPUCommandEncoder`.
    #[wasm_bindgen(js_name = GPUCommandEncoder)]
    #[derive(Clone, Debug)]
    pub type CommandEncoder;

    /// A `GPUTexture`.
    #[wasm_bindgen(js_name = GPUTexture)]
    #[derive(Clone, Debug)]
    pub type Texture;

    /// A `GPUTextureView`.
    #[wasm_bindgen(js_name = GPUTextureView)]
    #[derive(Clone, Debug)]
    pub type TextureView;
}

// What each does is said beside it, in `gpu.js`.
#[wasm_bindgen(module = "/src/webgpu/gpu.js")]
extern "C" {
    pub(super) type Gpu;

    #[wasm_bindgen(constructor, catch)]
    pub(super) fn new(device: &Device, format: &str, shader: &str) -> Result<Gpu, JsValue>;

    #[wasm_bindgen(method, getter)]
    pub(super) fn largest(this: &Gpu) -> u32;

    #[wasm_bindgen(method)]
    pub(super) fn refusal(this: &Gpu, replaces: bool) -> Option<Refusal>;

    #[wasm_bindgen(method, js_name = pageRefusal)]
    pub(super) fn page_refusal(this: &Gpu) -> Option<Refusal>;

    #[wasm_bindgen(method, catch)]
    pub(super) fn target(
        this: &Gpu,
        texture: &Texture,
        said: &mut [u32],
    ) -> Result<Option<String>, JsValue>;

    #[wasm_bindgen(method, catch)]
    pub(super) fn draw(
        this: &Gpu,
        encoder: &CommandEncoder,
        texture: &Texture,
        memory: &Memory,
        values: &[u8],
        store: &[u8],
        clear: &[f32],
        runs: &[u32],
        images: Vec<JsValue>,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method)]
    pub(super) fn destroy(this: &Gpu);

    pub(super) type Memory;

    #[wasm_bindgen(constructor, catch)]
    pub(super) fn new(gpu: &Gpu, size: f64) -> Result<Memory, JsValue>;

    #[wasm_bindgen(method, getter)]
    pub(super) fn refused(this: &Memory) -> bool;

    #[wasm_bindgen(method)]
    pub(super) fn time(this: &Memory) -> Option<f64>;

    #[wasm_bindgen(method)]
    pub(super) fn destroy(this: &Memory);

    pub(super) type Page;

    #[wasm_bindgen(constructor, catch)]
    pub(super) fn new(gpu: &Gpu, side: u32, color: bool) -> Result<Page, JsValue>;

    #[wasm_bindgen(method)]
    pub(super) fn write(this: &Page, x: u32, y: u32, width: u32, height: u32, texels: &[u8]);

    #[wasm_bindgen(method)]
    pub(super) fn copy(this: &Page) -> Page;

    #[wasm_bindgen(method)]
    pub(super) fn destroy(this: &Page);

    fn said(error: &JsValue) -> String;

    /// What the browser said that it refused.
    pub(super) type Refusal;

    #[wasm_bindgen(method, getter)]
    fn kind(this: &Refusal) -> String;

    #[wasm_bindgen(method, getter)]
    fn label(this: &Refusal) -> String;

    #[wasm_bindgen(method, getter)]
    fn message(this: &Refusal) -> String;
}

impl From<Refusal> for Error {
    fn from(refusal: Refusal) -> Self {
        let label = refusal.label();
        match refusal.kind().as_str() {
            "lost" => Self::DeviceLost,
            "memory" => Self::OutOfMemory { label },
            "pipeline" => Self::Pipeline {
                label,
                message: refusal.message(),
            },
            _ => Self::Refused {
                label,
                message: refusal.message(),
            },
        }
    }
}

/// The error of a call that threw: what the host gave is not what the call asks for.
pub(super) fn thrown(error: JsValue) -> Error {
    Error::Refused {
        label: "canvas".to_owned(),
        message: said(&error),
    }
}
