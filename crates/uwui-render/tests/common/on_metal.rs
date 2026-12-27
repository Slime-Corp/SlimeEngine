//! A bare Metal device for `uwui-render`'s tests, as a host that is not the engine opens one, with
//! `objc2-metal`: the host of `uwui_render::metal`'s contract. It opens the device, commits and
//! waits. It gives the shared tests what every host of theirs does, by the same names.
//!
//! Its command buffers retain nothing of what they read: what the renderer must keep, it alone
//! keeps. A frame that the GPU ends in error fails its test, with Metal's reason.
//!
//! Metal's validation layer checks every call, and stops the program at the first that is wrong,
//! with its reason. It is turned on by the environment of the program, before it starts: a test
//! fails where it is not. What Metal's validation of shaders reports fails a test too, where the
//! environment turns it on. The crate's README says how.

#![expect(unsafe_code, reason = "a host calls Metal, through objc2-metal")]

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ptr::{self, NonNull};
use std::rc::Rc;
use std::task::Poll;

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject};
use objc2_foundation::{NSFastEnumeration, NSFastEnumerationState, NSSize, NSString, ns_string};
use objc2_metal::{
    MTLBlitCommandEncoder, MTLBuffer, MTLClearColor, MTLCommandBuffer, MTLCommandEncoder,
    MTLCommandQueue, MTLComputeCommandEncoder, MTLCreateSystemDefaultDevice, MTLDevice,
    MTLGPUFamily, MTLLibrary, MTLLoadAction, MTLOrigin, MTLPixelFormat, MTLRenderCommandEncoder,
    MTLRenderPassDescriptor, MTLResource, MTLResourceOptions, MTLSize, MTLStorageMode,
    MTLStoreAction, MTLTexture, MTLTextureDescriptor, MTLTextureType, MTLTextureUsage,
};
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer};
pub use uwui_render::Error;
use uwui_render::canvas::{Canvas, CanvasStats, MAX_CANVAS_ITEMS};
use uwui_render::metal::{
    CanvasRenderer, DrawContext, ImageView, LentDevice, Target, TargetFormat, ended,
};

use crate::images::{FloatImage, Image, f16s};

// What `MTLCreateSystemDefaultDevice` needs of a program without windows.
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {}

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
    fn metal(self) -> MTLPixelFormat {
        match self {
            Self::R8Unorm => MTLPixelFormat::R8Unorm,
            Self::Rgba8Unorm => MTLPixelFormat::RGBA8Unorm,
            Self::Rgba8UnormSrgb => MTLPixelFormat::RGBA8Unorm_sRGB,
            Self::Bgra8Unorm => MTLPixelFormat::BGRA8Unorm,
            Self::Bgra8UnormSrgb => MTLPixelFormat::BGRA8Unorm_sRGB,
            Self::Rgba16Float => MTLPixelFormat::RGBA16Float,
        }
    }

    /// The renderer's name for a target of this format.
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

    /// Whether what reads and draws a texture of this format goes through its sRGB encoding.
    fn is_srgb(self) -> bool {
        matches!(self, Self::Rgba8UnormSrgb | Self::Bgra8UnormSrgb)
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

/// What gives the renderer another object than one of Metal's: the same one, or what stands in for
/// it.
type Through = fn(Retained<AnyObject>) -> Retained<AnyObject>;

/// An open device, its queue, and the frames committed to it. All that is made with it holds it, so
/// that it goes last.
struct Open {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    through: Through,
    frames: RefCell<Frames>,
}

/// The frames of a device, numbered from 1.
#[derive(Default)]
struct Frames {
    /// The last one begun.
    last: u64,
    /// The last one that the GPU finished, with all those before it.
    finished: u64,
    in_flight: VecDeque<Flight>,
}

/// A frame committed, that the GPU was not seen to finish.
struct Flight {
    frame: u64,
    commands: Retained<ProtocolObject<dyn MTLCommandBuffer>>,
}

/// `object`, whatever its class.
fn any<P: ?Sized>(object: &Retained<ProtocolObject<P>>) -> Retained<AnyObject> {
    // SAFETY: every object of a protocol of Metal's is an object, and no lifetime is lost.
    unsafe { Retained::cast_unchecked(object.clone()) }
}

impl Open {
    fn new(through: Through) -> Self {
        assert!(
            is_on("MTL_DEBUG_LAYER"),
            "run these tests with MTL_DEBUG_LAYER=1: Metal's validation layer checks every call"
        );
        let device = MTLCreateSystemDefaultDevice().expect("a GPU that Metal draws with");
        let queue = device.newCommandQueue().expect("made");
        Self {
            device,
            queue,
            through,
            frames: RefCell::default(),
        }
    }

    /// Looks at which frames the GPU has finished, once it has finished them all if `wait`. One
    /// that it ended in error fails the test.
    fn look(&self, wait: bool) {
        autoreleasepool(|_| self.look_within_a_pool(wait));
    }

    fn look_within_a_pool(&self, wait: bool) {
        let mut frames = self.frames.borrow_mut();
        while let Some(Flight { frame, commands }) = frames.in_flight.front() {
            if wait {
                commands.waitUntilCompleted();
            }
            // SAFETY: a live command buffer.
            let Poll::Ready(result) = (unsafe { ended(NonNull::from(&**commands).cast()) }) else {
                assert!(
                    !wait || std::thread::panicking(),
                    "the GPU has ended the frame {frame}, and `ended` does not say so"
                );
                return;
            };
            // The status is final before Metal has called the command buffer's completed handlers, in
            // which its validation of shaders still works on it: `logs`, read meanwhile, gave an array
            // that was freed under this thread, and the program died now and then. This waits for the
            // handlers' end.
            commands.waitUntilCompleted();
            let Flight { frame, commands } = frames.in_flight.pop_front().expect("looked at");
            frames.finished = frame;
            if let Err(error) = result
                && !std::thread::panicking()
            {
                let reason = commands.error();
                panic!("the GPU failed the frame {frame}: {error:?}; Metal says {reason:?}");
            }
            if is_on("MTL_SHADER_VALIDATION") && !std::thread::panicking() {
                let reports = shader_reports(&commands);
                assert!(
                    reports.is_empty(),
                    "Metal's validation of shaders reports, of the frame {frame}: {reports:#?}"
                );
            }
        }
    }
}

/// Whether the environment turns on the validation of Metal's named `name`.
fn is_on(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|set| set == "1")
}

/// What Metal's validation of shaders reports of `commands`, which the GPU has finished: the first
/// of its reports.
fn shader_reports(commands: &ProtocolObject<dyn MTLCommandBuffer>) -> Vec<String> {
    let logs = commands.logs();
    let mut enumeration = NSFastEnumerationState {
        state: 0,
        itemsPtr: ptr::null_mut(),
        mutationsPtr: ptr::null_mut(),
        extra: [0; 5],
    };
    let mut room = [ptr::null_mut::<AnyObject>(); 8];
    // SAFETY: an enumeration that begins, with room for as many objects as it is told.
    let count = unsafe {
        logs.countByEnumeratingWithState_objects_count(
            NonNull::from(&mut enumeration),
            NonNull::from(&mut room).cast(),
            room.len(),
        )
    };
    (0..count)
        .map(|at| {
            // SAFETY: the enumeration gives that many objects, live as long as `logs`, which holds
            // them.
            let report = unsafe {
                let object: *mut AnyObject = *enumeration.itemsPtr.add(at);
                &*object.cast::<ProtocolObject<dyn NSObjectProtocol>>()
            };
            format!("{report:?}")
        })
        .collect()
}

impl Drop for Open {
    fn drop(&mut self) {
        // All that was made with the device holds it, and is gone.
        self.look(true);
    }
}

/// The device of the machine that Metal prefers, and its queue.
#[derive(Clone)]
pub struct Bare {
    open: Rc<Open>,
}

/// A frame being recorded.
pub struct Recording {
    /// What a renderer draws with.
    pub context: DrawContext,
    own: Retained<ProtocolObject<dyn MTLCommandBuffer>>,
    /// What `context` points to.
    _lent: Retained<AnyObject>,
}

impl Recording {
    /// What the renderer's module says became of its command buffer.
    pub fn ended(&self) -> Poll<Result<(), Error>> {
        // SAFETY: a live command buffer.
        unsafe { ended(NonNull::from(&*self.own).cast()) }
    }
}

/// What a renderer is given of an object, and the object.
pub struct Lent<T> {
    pub handle: T,
    /// What `handle` points to.
    _object: Retained<AnyObject>,
}

impl Bare {
    pub fn new() -> Self {
        Self::through(|own| own)
    }

    /// A device whose renderers are given what `through` makes of the device, of the command
    /// buffers, and of the targets that they draw into through a view: those of an sRGB format.
    pub fn through(through: Through) -> Self {
        Self {
            open: Rc::new(Open::new(through)),
        }
    }

    /// Metal's own device.
    pub fn device(&self) -> &ProtocolObject<dyn MTLDevice> {
        &self.open.device
    }

    /// The device as a renderer is given it.
    pub fn lent(&self) -> Lent<LentDevice> {
        let object = (self.open.through)(any(&self.open.device));
        Lent {
            handle: LentDevice {
                device: NonNull::from(&*object).cast(),
            },
            _object: object,
        }
    }

    /// Whether the GPU is one of Apple's own, not one of a Mac with Intel's processor.
    pub fn is_apple_s(&self) -> bool {
        let apple_s = self.open.device.supportsFamily(MTLGPUFamily::Apple1);
        assert!(
            apple_s || cfg!(not(target_arch = "aarch64")),
            "every Mac with Apple's processor has Apple's GPU, whose tests are not to be skipped"
        );
        apple_s
    }

    /// Whether the GPU bears Metal's validation of shaders. That of GitHub's Macs with Intel's
    /// processors, a virtual one of neither Apple's families nor the Macs', does not: its driver gives
    /// no argument encoder, with which the validation begins each pass, and stops the program instead.
    pub fn bears_the_validation_of_shaders(&self) -> bool {
        self.is_apple_s() || self.open.device.supportsFamily(MTLGPUFamily::Mac2)
    }

    /// A renderer of canvases into targets of `format`.
    pub fn renderer(&self, format: TextureFormat) -> Result<Renderer, Error> {
        let lent = self.lent();
        // SAFETY: the device is live, and the renderer retains it; `Renderer` waits for the GPU
        // before it drops its own, and what follows keeps the contract.
        let own = unsafe { CanvasRenderer::new(&lent.handle, format.target())? };
        Ok(Renderer {
            own,
            gpu: self.clone(),
        })
    }

    /// A format of 8 bits a channel into which the canvas writes colors encoded as sRGB.
    pub fn encoded(&self) -> TextureFormat {
        TextureFormat::Rgba8UnormSrgb
    }

    /// Whether the device views an sRGB target without its encoding, as every one does.
    pub fn views_without_srgb(&self) -> bool {
        true
    }

    /// Whether lavapipe draws, which drew the images of `references.rs`: it is a driver of Vulkan's.
    pub fn is_lavapipe(&self) -> bool {
        false
    }

    /// Whether the renderer gives a time of the GPU's: not with Metal itself, as its module says.
    pub fn can_time(&self) -> bool {
        false
    }

    /// A target of `width` × `height` pixels of `format`, sampled and read back, cleared to opaque
    /// black.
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
        let mut usage = MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead;
        // As the renderer asks of a target that it views without its encoding.
        usage.set(MTLTextureUsage::PixelFormatView, format.is_srgb());
        let target = self.image(label, [width, height], format, samples, usage);
        // One of several samples, which every draw refuses, is not even cleared: a new one hangs the
        // GPU of GitHub's Macs with Intel's processors now and then, for every program there
        // (https://github.com/actions/runner-images/issues/14836).
        if samples == 1 {
            self.clear(&target, |_| {});
        }
        target
    }

    /// Clears `target` to opaque black, in a pass that `record` records into.
    fn clear(
        &self,
        target: &Texture,
        record: impl FnOnce(&ProtocolObject<dyn MTLRenderCommandEncoder>),
    ) {
        self.record(|recording| {
            autoreleasepool(|_| {
                let pass = MTLRenderPassDescriptor::new();
                // SAFETY: every pass has a first color.
                let color = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
                color.setTexture(Some(&target.0.texture));
                color.setLoadAction(MTLLoadAction::Clear);
                color.setClearColor(MTLClearColor {
                    red: 0.0,
                    green: 0.0,
                    blue: 0.0,
                    alpha: 1.0,
                });
                color.setStoreAction(MTLStoreAction::Store);
                let encoder = recording.own.renderCommandEncoderWithDescriptor(&pass);
                let encoder = encoder.expect("made");
                record(&encoder);
                encoder.endEncoding();
            });
        });
    }

    /// Asks for a buffer that holds nothing, which Metal's validation layer calls an error.
    pub fn make_an_empty_buffer(&self) {
        let made = self
            .open
            .device
            .newBufferWithLength_options(0, MTLResourceOptions::StorageModeShared);
        println!("nothing stopped it: {made:?}");
    }

    /// Binds what no draw reads, of which Metal's validation layer warns.
    pub fn bind_for_nothing(&self) {
        let target = self.target("bound for nothing", 4, 4, TextureFormat::Rgba8Unorm);
        let bytes = [0_u8; 16];
        self.clear(&target, |encoder| {
            // SAFETY: the bytes are live, and copied by the call.
            unsafe {
                encoder.setFragmentBytes_length_atIndex(
                    NonNull::from(&bytes).cast(),
                    bytes.len(),
                    0,
                );
            }
        });
    }

    /// Runs a shader that reads past the end of its buffer, which Metal's validation of shaders,
    /// without which this is refused, answers with zeros and reports.
    pub fn read_past_a_buffer(&self) {
        assert!(is_on("MTL_SHADER_VALIDATION"));
        let source = ns_string!(
            "#include <metal_stdlib>
            kernel void past(device metal::uint *words [[buffer(0)]]) {
                words[0] = words[1024];
            }"
        );
        let device = &self.open.device;
        let library = device.newLibraryWithSource_options_error(source, None);
        let shader = library
            .expect("compiled")
            .newFunctionWithName(ns_string!("past"))
            .expect("the function above");
        let pipeline = device
            .newComputePipelineStateWithFunction_error(&shader)
            .expect("made");
        let words = self.reached(16);
        self.record(|recording| {
            autoreleasepool(|_| {
                let encoder = recording.own.computeCommandEncoder().expect("made");
                encoder.setComputePipelineState(&pipeline);
                // SAFETY: the buffer lives until the GPU has finished, which is waited for below;
                // no read past its end reaches the memory there: the validation of shaders, which
                // is on, gives zero.
                unsafe { encoder.setBuffer_offset_atIndex(Some(&words), 0, 0) };
                encoder.dispatchThreadgroups_threadsPerThreadgroup(extent([1; 2]), extent([1; 2]));
                encoder.endEncoding();
            });
        });
        self.wait_idle();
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
        let size = [width, height];
        assert_eq!(texels.len() as u32, width * height * format.size());
        let texture = self.image(label, size, format, 1, MTLTextureUsage::ShaderRead);
        let given = self.reached(texels.len());
        // SAFETY: the buffer holds that many bytes, which the program reaches, and nothing else
        // uses it yet.
        unsafe {
            let bytes = given.contents().cast::<u8>().as_ptr();
            bytes.copy_from_nonoverlapping(texels.as_ptr(), texels.len());
        }
        self.record(|recording| {
            autoreleasepool(|_| {
                let copy = recording.own.blitCommandEncoder().expect("made");
                // SAFETY: the buffer holds the texture's texels, row after row, and both live until
                // the GPU has finished, which is waited for below.
                unsafe {
                    copy.copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                        &given,
                        0,
                        (width * format.size()) as usize,
                        texels.len(),
                        extent(size),
                        &texture.0.texture,
                        0,
                        0,
                        ORIGIN,
                    );
                }
                copy.endEncoding();
            });
        });
        self.wait_idle();
        texture
    }

    /// An image of `size` texels, in the GPU's own memory, holding nothing yet.
    fn image(
        &self,
        label: &str,
        size: [u32; 2],
        format: TextureFormat,
        samples: u32,
        usage: MTLTextureUsage,
    ) -> Texture {
        let descriptor = MTLTextureDescriptor::new();
        descriptor.setPixelFormat(format.metal());
        // SAFETY: a size and samples that every device gives.
        unsafe {
            descriptor.setWidth(size[0] as usize);
            descriptor.setHeight(size[1] as usize);
            if samples > 1 {
                descriptor.setTextureType(MTLTextureType::Type2DMultisample);
                descriptor.setSampleCount(samples as usize);
            }
        }
        descriptor.setUsage(usage);
        descriptor.setStorageMode(MTLStorageMode::Private);
        let texture = self
            .open
            .device
            .newTextureWithDescriptor(&descriptor)
            .expect("made");
        texture.setLabel(Some(&NSString::from_str(label)));
        self.held(texture, size, format)
    }

    fn held(
        &self,
        texture: Retained<ProtocolObject<dyn MTLTexture>>,
        size: [u32; 2],
        format: TextureFormat,
    ) -> Texture {
        Texture(Rc::new(Allocated {
            open: Rc::clone(&self.open),
            texture,
            size,
            fresh: Cell::new(false),
            format,
        }))
    }

    /// The first texture that a window's layer gives, of `size` pixels and `format`, for drawing alone,
    /// the layer's default, or for every use; and what holds it, to go after it.
    pub fn drawable(
        &self,
        size: [u32; 2],
        format: TextureFormat,
        for_drawing_alone: bool,
    ) -> (Texture, Retained<ProtocolObject<dyn CAMetalDrawable>>) {
        autoreleasepool(|_| {
            let layer = CAMetalLayer::new();
            layer.setDevice(Some(&self.open.device));
            layer.setPixelFormat(format.metal());
            layer.setDrawableSize(NSSize::new(size[0].into(), size[1].into()));
            assert!(
                layer.framebufferOnly(),
                "a layer's textures are for drawing alone, unless it is told otherwise"
            );
            layer.setFramebufferOnly(for_drawing_alone);
            let drawable = layer.nextDrawable().expect("a drawable");
            (self.held(drawable.texture(), size, format), drawable)
        })
    }

    /// A buffer of `length` bytes that the program reaches.
    fn reached(&self, length: usize) -> Retained<ProtocolObject<dyn MTLBuffer>> {
        self.open
            .device
            .newBufferWithLength_options(length, MTLResourceOptions::StorageModeShared)
            .expect("made")
    }

    /// Begins a frame: its number is above that of every frame begun before.
    pub fn begin(&self) -> Recording {
        self.open.look(false);
        let own = autoreleasepool(|_| self.open.queue.commandBufferWithUnretainedReferences());
        let own = own.expect("made");
        let lent = (self.open.through)(any(&own));
        let mut frames = self.open.frames.borrow_mut();
        frames.last += 1;
        Recording {
            context: DrawContext {
                commands: NonNull::from(&*lent).cast(),
                frame: frames.last,
                finished: frames.finished,
            },
            own,
            _lent: lent,
        }
    }

    /// Commits a frame, after those begun before it.
    pub fn submit(&self, recording: Recording) {
        let mut frames = self.open.frames.borrow_mut();
        let frame = recording.context.frame;
        assert!(
            frames
                .in_flight
                .back()
                .is_none_or(|last| last.frame < frame),
            "frames are committed in the order in which they were begun"
        );
        autoreleasepool(|_| recording.own.commit());
        frames.in_flight.push_back(Flight {
            frame,
            commands: recording.own,
        });
    }

    /// Records what `record` draws in a frame, then commits it, without waiting for the GPU.
    pub fn record<T>(&self, record: impl FnOnce(&mut Recording) -> T) -> T {
        let mut recording = self.begin();
        let drawn = record(&mut recording);
        self.submit(recording);
        drawn
    }

    /// Waits until the GPU has finished what was committed.
    pub fn wait_idle(&self) {
        self.open.look(true);
    }

    /// The pixels of `target`, `Rgba16Float`, as floats.
    pub fn read_floats(&self, target: &Texture) -> FloatImage {
        assert_eq!(target.0.format, TextureFormat::Rgba16Float);
        FloatImage {
            width: target.0.size[0],
            pixels: f16s(&self.read_bytes_of(target)),
        }
    }

    /// The pixels of `target`, of 4 bytes a pixel.
    pub fn read_bytes(&self, target: &Texture) -> Image {
        assert_eq!(target.0.format.size(), 4);
        Image {
            pixels: self.read_bytes_of(target),
        }
    }

    /// The bytes of `target`'s pixels, row after row.
    pub fn read_bytes_of(&self, target: &Texture) -> Vec<u8> {
        let [width, height] = target.0.size;
        let row = (width * target.0.format.size()) as usize;
        let length = row * height as usize;
        let read = self.reached(length);
        self.record(|recording| {
            autoreleasepool(|_| {
                let copy = recording.own.blitCommandEncoder().expect("made");
                // SAFETY: the buffer holds the target's texels, row after row, and both live until
                // the GPU has finished, which is waited for below.
                unsafe {
                    copy.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(
                        &target.0.texture,
                        0,
                        0,
                        ORIGIN,
                        extent(target.0.size),
                        &read,
                        0,
                        row,
                        length,
                    );
                }
                copy.endEncoding();
            });
        });
        self.wait_idle();
        let bytes = read.contents().cast::<u8>().as_ptr();
        // SAFETY: the buffer holds that many bytes, all written by the GPU, which has finished;
        // nothing else reaches them before they are copied.
        unsafe { std::slice::from_raw_parts(bytes, length) }.to_vec()
    }
}

/// A renderer that keeps its device open, and that the GPU has finished with when it is dropped.
pub struct Renderer {
    pub own: CanvasRenderer,
    gpu: Bare,
}

impl Renderer {
    /// The most items that one canvas draws with it: every device of Metal's has buffers that hold
    /// them.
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
        let images: Vec<_> = images.iter().map(|image| image.lent()).collect();
        let target = target.lent();
        // SAFETY: the command buffer is the host's, not committed, with no encoder open; the images
        // and the target are the device's, which Metal tracks, and go once the GPU is idle
        // (`Allocated`); `begin` read the frames finished, and `submit` keeps their order. A test
        // that does not commit a frame abandons it.
        unsafe {
            self.own
                .draw(&recording.context, canvas, &images, &target.handle)
        }
    }

    /// Takes back what the draws of `recording` hold, then drops that frame.
    pub fn abandon(&mut self, recording: Recording) {
        let frame = recording.context.frame;
        drop(recording);
        // SAFETY: the frame's one command buffer was not committed, and the host has let it go.
        unsafe { self.own.abandon(frame) };
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.gpu.wait_idle();
    }
}

/// A texture.
pub struct Texture(Rc<Allocated>);

impl Texture {
    /// The texture as a renderer is given its target.
    pub fn lent(&self) -> Lent<Target> {
        let own = any(&self.0.texture);
        // Any other target goes into the pass as it is: only Metal's own object can.
        let object = if self.0.format.is_srgb() {
            (self.0.open.through)(own)
        } else {
            own
        };
        Lent {
            handle: Target {
                texture: NonNull::from(&*object).cast(),
                fresh: self.0.fresh.get(),
            },
            _object: object,
        }
    }

    /// Has renderers told that the texture holds nothing to keep.
    pub fn renew(&self) {
        self.0.fresh.set(true);
    }
}

struct Allocated {
    open: Rc<Open>,
    texture: Retained<ProtocolObject<dyn MTLTexture>>,
    size: [u32; 2],
    /// Whether a renderer is told that it holds nothing to keep.
    fresh: Cell<bool>,
    format: TextureFormat,
}

impl Drop for Allocated {
    fn drop(&mut self) {
        // No command buffer retains it.
        self.open.look(true);
    }
}

/// A texture as an image that a canvas reads: Metal reads the texture itself.
pub struct TextureView(Rc<Allocated>);

impl TextureView {
    /// The image as a renderer is given it.
    pub fn lent(&self) -> ImageView {
        ImageView(NonNull::from(&*self.0.texture).cast())
    }
}

/// The view of the whole of `texture`, in its format.
pub fn view(texture: &Texture) -> TextureView {
    TextureView(Rc::clone(&texture.0))
}

const ORIGIN: MTLOrigin = MTLOrigin { x: 0, y: 0, z: 0 };

fn extent([width, height]: [u32; 2]) -> MTLSize {
    MTLSize {
        width: width as usize,
        height: height as usize,
        depth: 1,
    }
}
