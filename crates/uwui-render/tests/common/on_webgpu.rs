//! A bare WebGPU device for `uwui-render`'s tests, as a host that is not the engine opens one: the
//! host of `uwui_render::webgpu`'s contract, whose calls to the browser are in `on_webgpu.js`. It
//! gives the shared tests what every host of theirs does, by the same names; what the browser
//! answers later, a device and an image read back, is awaited.
//!
//! An error that a device tells no one else (`uncapturederror`) fails the test that caused it, as
//! it ends ([`run`]).

use std::cell::Cell;
use std::rc::Rc;

use js_sys::futures::JsFuture;
use js_sys::{Promise, Uint8Array};
pub use uwui_render::Error;
use uwui_render::canvas::{Canvas, CanvasStats, MAX_CANVAS_ITEMS};
use uwui_render::webgpu::{
    self, CanvasRenderer, CommandEncoder, Device, DrawContext, Target, TargetFormat,
};
use wasm_bindgen::prelude::*;

pub use uwui_render::webgpu::TextureView;

use crate::images::{FloatImage, Image, f16s};

#[wasm_bindgen(module = "/tests/common/on_webgpu.js")]
extern "C" {
    #[derive(Clone)]
    type Host;

    fn begin();
    fn end() -> Promise;
    fn open(level: &str, most: bool) -> Promise;
    #[wasm_bindgen(js_name = view)]
    fn view_of(texture: &webgpu::Texture) -> TextureView;

    #[wasm_bindgen(method, getter)]
    fn device(this: &Host) -> Device;
    #[wasm_bindgen(method)]
    fn heard(this: &Host) -> String;
    #[wasm_bindgen(method)]
    fn idle(this: &Host) -> Promise;
    #[wasm_bindgen(method)]
    fn lose(this: &Host) -> Promise;
    #[wasm_bindgen(method)]
    fn target(
        this: &Host,
        label: &str,
        width: u32,
        height: u32,
        format: &str,
        samples: u32,
    ) -> webgpu::Texture;
    #[wasm_bindgen(method)]
    fn texture(
        this: &Host,
        label: &str,
        width: u32,
        height: u32,
        format: &str,
        texels: &[u8],
    ) -> webgpu::Texture;
    #[wasm_bindgen(method)]
    fn encoder(this: &Host) -> CommandEncoder;
    #[wasm_bindgen(method)]
    fn submit(this: &Host, encoder: &CommandEncoder);
    #[wasm_bindgen(method)]
    fn read(this: &Host, texture: &webgpu::Texture, texel: u32) -> Promise;
}

/// What the browser answers.
async fn answer(promise: Promise) -> JsValue {
    JsFuture::from(promise).await.expect("the browser answers")
}

/// Runs a test, then fails if one of its devices was told an error that no one else was.
pub async fn run(test: impl Future<Output = ()>) {
    begin();
    test.await;
    let errors = answer(end()).await.as_string().expect("a text");
    assert!(errors.is_empty(), "the browser told the device:\n{errors}");
}

/// A format of the tests' images.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat {
    R8Unorm,
    Rgba8Unorm,
    Rgba8UnormSrgb,
    Bgra8Unorm,
    Bgra8UnormSrgb,
    Rgba16Float,
}

impl TextureFormat {
    /// WebGPU's name for it.
    fn name(self) -> &'static str {
        match self {
            Self::R8Unorm => "r8unorm",
            Self::Rgba8Unorm => "rgba8unorm",
            Self::Rgba8UnormSrgb => "rgba8unorm-srgb",
            Self::Bgra8Unorm => "bgra8unorm",
            Self::Bgra8UnormSrgb => "bgra8unorm-srgb",
            Self::Rgba16Float => "rgba16float",
        }
    }

    /// The renderer's name for it.
    pub fn target(self) -> TargetFormat {
        match self {
            Self::R8Unorm => panic!("the canvas draws into no target of one channel"),
            Self::Rgba8Unorm => TargetFormat::Rgba8Unorm,
            Self::Rgba8UnormSrgb => TargetFormat::Rgba8UnormSrgb,
            Self::Bgra8Unorm => TargetFormat::Bgra8Unorm,
            Self::Bgra8UnormSrgb => TargetFormat::Bgra8UnormSrgb,
            Self::Rgba16Float => TargetFormat::Rgba16Float,
        }
    }

    /// The bytes of a texel.
    fn size(self) -> u32 {
        match self {
            Self::R8Unorm => 1,
            Self::Rgba8Unorm | Self::Rgba8UnormSrgb | Self::Bgra8Unorm | Self::Bgra8UnormSrgb => 4,
            Self::Rgba16Float => 8,
        }
    }
}

/// A device of the browser's adapter, and its frames.
#[derive(Clone)]
pub struct Bare {
    host: Host,
    frames: Rc<Frames>,
}

/// The frames of a device, numbered from 1.
#[derive(Default)]
struct Frames {
    /// The last one begun.
    last: Cell<u64>,
    /// The last one submitted: finished, as the contract says.
    submitted: Cell<u64>,
}

/// A frame being recorded.
pub struct Recording {
    /// What a renderer draws with.
    pub context: DrawContext,
}

impl Bare {
    /// A device with every limit of its adapter, whose passes are timed.
    pub async fn new() -> Self {
        Self::opened("core", true).await
    }

    /// A device of the level `"core"` or `"compatibility"`: where `most`, with every limit of its
    /// adapter, its passes timed, else with nothing asked.
    pub async fn opened(level: &str, most: bool) -> Self {
        Self {
            host: answer(open(level, most)).await.unchecked_into(),
            frames: Rc::default(),
        }
    }

    /// The device lent.
    pub fn device(&self) -> Device {
        self.host.device()
    }

    /// A renderer of canvases into targets of `format`.
    pub fn renderer(&self, format: TextureFormat) -> Result<Renderer, Error> {
        CanvasRenderer::new(&self.device(), format.target()).map(Renderer)
    }

    /// A format of 8 bits a channel into which the canvas writes colors encoded as sRGB.
    pub fn encoded(&self) -> TextureFormat {
        TextureFormat::Rgba8UnormSrgb
    }

    /// Whether the device views an sRGB target without its encoding, as every one of core WebGPU
    /// does.
    pub fn views_without_srgb(&self) -> bool {
        true
    }

    /// Whether lavapipe draws, which drew the images of `references.rs`: a browser does not say.
    pub fn is_lavapipe(&self) -> bool {
        false
    }

    /// Whether the device times passes: one that does not is not opened.
    pub fn can_time(&self) -> bool {
        true
    }

    /// A target of `width` × `height` pixels of `format`, which can be viewed without its sRGB
    /// encoding, sampled and read back, cleared to opaque black.
    pub fn target(&self, label: &str, width: u32, height: u32, format: TextureFormat) -> Texture {
        self.target_of(label, width, height, format, 1)
    }

    /// A target as [`Bare::target`], of `samples` samples a pixel.
    pub fn target_of(
        &self,
        label: &str,
        width: u32,
        height: u32,
        format: TextureFormat,
        samples: u32,
    ) -> Texture {
        Texture {
            own: self
                .host
                .target(label, width, height, format.name(), samples),
            fresh: Cell::new(false),
            width,
            format,
        }
    }

    /// A texture of `width` × `height` texels of `format`, holding `texels`, row after row.
    pub fn texture(
        &self,
        label: &str,
        width: u32,
        height: u32,
        format: TextureFormat,
        texels: &[u8],
    ) -> Texture {
        assert_eq!(texels.len() as u32, width * height * format.size());
        Texture {
            own: self
                .host
                .texture(label, width, height, format.name(), texels),
            fresh: Cell::new(false),
            width,
            format,
        }
    }

    /// Begins a frame: its number is above that of every frame begun before.
    pub fn begin(&self) -> Recording {
        let frame = self.frames.last.get() + 1;
        self.frames.last.set(frame);
        Recording {
            context: DrawContext {
                encoder: self.host.encoder(),
                frame,
                finished: self.frames.submitted.get(),
            },
        }
    }

    /// Submits a frame, after those begun before it.
    pub fn submit(&self, recording: Recording) {
        self.host.submit(&recording.context.encoder);
        let last = self.frames.submitted.replace(recording.context.frame);
        assert!(
            last <= recording.context.frame,
            "frames are submitted in the order in which they were begun"
        );
    }

    /// Records what `record` draws in a frame, then submits it.
    pub fn record<T>(&self, record: impl FnOnce(&mut Recording) -> T) -> T {
        let mut recording = self.begin();
        let drawn = record(&mut recording);
        self.submit(recording);
        drawn
    }

    /// Waits until the GPU has finished what was submitted, and the browser has said what it
    /// refused.
    pub async fn wait_idle(&self) {
        answer(self.host.idle()).await;
    }

    /// What the device was told since the last call, that no one else was, which a test takes on
    /// itself.
    pub async fn heard(&self) -> String {
        self.wait_idle().await;
        self.host.heard()
    }

    /// Loses the device, as a driver reset does. What it gives ends once all have heard of it.
    pub fn lose(&self) -> impl Future<Output = ()> + use<> {
        let heard = self.host.lose();
        async {
            answer(heard).await;
        }
    }

    /// The pixels of `target`, `Rgba16Float`, as floats.
    pub async fn read_floats(&self, target: &Texture) -> FloatImage {
        assert_eq!(target.format, TextureFormat::Rgba16Float);
        FloatImage {
            width: target.width,
            pixels: f16s(&self.read_bytes_of(target).await),
        }
    }

    /// The pixels of `target`, of 4 bytes a pixel.
    pub async fn read_bytes(&self, target: &Texture) -> Image {
        assert_eq!(target.format.size(), 4);
        Image {
            pixels: self.read_bytes_of(target).await,
        }
    }

    /// The bytes of `target`'s pixels, row after row.
    pub async fn read_bytes_of(&self, target: &Texture) -> Vec<u8> {
        let read = self.host.read(&target.own, target.format.size());
        Uint8Array::new(&answer(read).await).to_vec()
    }
}

/// A renderer that draws with the tests' images.
pub struct Renderer(pub CanvasRenderer);

impl Renderer {
    /// The most items that one canvas draws with it: every device of core WebGPU has storage
    /// buffers that hold them.
    pub fn max_items(&self) -> usize {
        MAX_CANVAS_ITEMS
    }

    /// Draws `canvas` over `target`.
    pub fn draw(
        &mut self,
        recording: &mut Recording,
        canvas: &Canvas,
        images: &[&TextureView],
        target: &Texture,
    ) -> Result<CanvasStats, Error> {
        let images: Vec<_> = images.iter().map(|&view| view.clone()).collect();
        self.0
            .draw(&recording.context, canvas, &images, &target.target())
    }
}

/// An image.
pub struct Texture {
    own: webgpu::Texture,
    /// Whether a renderer is told that it holds nothing to keep.
    fresh: Cell<bool>,
    width: u32,
    format: TextureFormat,
}

impl Texture {
    /// What a renderer draws into.
    pub fn target(&self) -> Target {
        Target {
            texture: self.own.clone(),
            fresh: self.fresh.get(),
        }
    }

    /// Has renderers told that the image holds nothing to keep.
    pub fn renew(&self) {
        self.fresh.set(true);
    }
}

/// The view of the whole of `texture`, in its format.
pub fn view(texture: &Texture) -> TextureView {
    view_of(&texture.own)
}
