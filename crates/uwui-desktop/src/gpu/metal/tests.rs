//! Metal's half on layers that lie in no window, as Rust's tests have no thread of AppKit's. CI runs them
//! under Metal's validation of calls, which ends the process at a wrong one. No test has a pool of its
//! own around the host's calls: what a call leaves to the thread's would stay to the test's end.

use std::time::{Duration, Instant};

use objc2::rc::Weak;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_core_graphics::{CGColorSpace, kCGColorSpaceSRGB};
use objc2_foundation::NSError;
use objc2_metal::{
    MTLBlitCommandEncoder, MTLBuffer, MTLCommandBufferError, MTLCommandBufferErrorDomain,
    MTLCommandBufferStatus, MTLCommandEncoder, MTLDrawable, MTLEvent, MTLOrigin, MTLPixelFormat,
    MTLResourceOptions, MTLSharedEvent, MTLSize, MTLTexture,
};
use objc2_quartz_core::{CAMetalLayer, CATransaction};
use uwui::tree::Ui;
use uwui_render::metal::MAX_DRAWS_IN_FLIGHT;

use super::super::tests::{one_over_the_other, words};
use super::super::{Configured, FRAMES, PATIENCE, Taken};
use super::*;

const SIZE: [u32; 2] = [96, 64];

/// How long a test waits for a hosted Mac, which may be slow for seconds, before it fails.
const LONGEST: Duration = Duration::from_secs(60);

type Event = Retained<ProtocolObject<dyn MTLSharedEvent>>;
type Commands = Retained<ProtocolObject<dyn MTLCommandBuffer>>;

define_class!(
    /// Stands in for the commands of a frame, in front of Metal's own, which the GPU draws: once they have
    /// ended, it says that they failed, for the reason that it holds.
    // SAFETY: `NSObject` asks nothing of its subclasses, and this one does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[ivars = (Commands, MTLCommandBufferError)]
    struct Failing;

    /// All that the host asks of the commands that it has recorded.
    impl Failing {
        #[unsafe(method(presentDrawable:))]
        fn present(&self, drawable: &ProtocolObject<dyn MTLDrawable>) {
            self.ivars().0.presentDrawable(drawable);
        }

        #[unsafe(method(commit))]
        fn commit(&self) {
            self.ivars().0.commit();
        }

        #[unsafe(method(status))]
        fn status(&self) -> MTLCommandBufferStatus {
            match self.ivars().0.status() {
                MTLCommandBufferStatus::Completed => MTLCommandBufferStatus::Error,
                before => before,
            }
        }

        #[unsafe(method_id(error))]
        fn error(&self) -> Option<Retained<NSError>> {
            // SAFETY: a constant of Metal's, live as long as the program.
            let domain = unsafe { MTLCommandBufferErrorDomain };
            Some(NSError::new(self.ivars().1.0 as isize, domain))
        }
    }
);

impl Failing {
    /// What stands in for `own`, which fail for `reason`.
    fn commands(own: Commands, reason: MTLCommandBufferError) -> Commands {
        let this = Self::alloc().set_ivars((own, reason));
        // SAFETY: the initializer of `NSObject`, which takes nothing.
        let this: Retained<Self> = unsafe { msg_send![super(this), init] };
        // SAFETY: it answers all that is asked of a command buffer from here on, and nothing is lent.
        unsafe { Retained::cast_unchecked(this) }
    }
}

/// What is drawn: a few words.
struct Words {
    /// The interface that laid out `list`, with its fonts.
    ui: Ui,
    list: DisplayList,
}

impl Words {
    fn new() -> Self {
        let (ui, list) = words(SIZE);
        Self { ui, list }
    }

    /// Draws `image` whole, the person's list over the program's.
    fn draw(&self, device: &mut Device, image: &mut Image) {
        device
            .draw(image, self.ui.fonts(), &self.list, Some(&self.list), false)
            .expect("drawn whole");
        assert!(!device.lost());
    }

    /// Shows a frame of `chain`, of the size of the image that it took.
    fn show(&self, device: &mut Device, chain: &mut Chain) -> [u32; 2] {
        let mut image = take(device, chain);
        let size = size_of(&image);
        self.draw(device, &mut image);
        chain.present(device, image);
        assert!(!device.lost());
        size
    }

    /// Draws a frame into the next image of `chain`, which the GPU will fail for `reason`.
    fn draw_failing(
        &self,
        device: &mut Device,
        chain: &mut Chain,
        reason: MTLCommandBufferError,
    ) -> Image {
        let mut image = take(device, chain);
        self.draw(device, &mut image);
        let frame = image.drawn.as_mut().expect("just drawn");
        frame.commands = Failing::commands(Retained::clone(&frame.commands), reason);
        image
    }
}

fn open() -> (Device, Chain) {
    let (device, mut chain) = open_on(CAMetalLayer::new());
    configure(&device, &mut chain, SIZE);
    (device, chain)
}

fn open_on(layer: Retained<CAMetalLayer>) -> (Device, Chain) {
    Device::on(Window::nowhere(layer), Instance::LowPower).expect("a GPU draws")
}

/// The chain of another window on `device`.
fn another(device: &Device) -> Chain {
    let mut chain = Chain::new(&device.open, Window::nowhere(CAMetalLayer::new()));
    configure(device, &mut chain, SIZE);
    chain
}

fn configure(device: &Device, chain: &mut Chain, size: [u32; 2]) {
    assert!(matches!(
        chain.configure(device, size, false),
        Configured::Done
    ));
}

/// Takes the next image of `chain`, which gives one, late as the machine may be.
fn take(device: &Device, chain: &mut Chain) -> Image {
    let mut taken = None;
    within_longest(|| {
        taken = Some(chain.take(device));
        !matches!(taken, Some(Taken::Late)) || device.lost()
    });
    match taken {
        Some(Taken::Image(image)) => image,
        other => panic!("an image was to be given, not {other:?}"),
    }
}

/// Asks until it is `done`, for at most [`LONGEST`].
fn within_longest(mut done: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    while !done() {
        if start.elapsed() > LONGEST {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    true
}

/// Whether the GPU ends every frame of `device`'s.
fn all_end(device: &Device) -> bool {
    device.open.falls_to(0, LONGEST)
}

/// Draws into each of the next [`FRAMES`] images of `chain`, by commands that the GPU ends only once the
/// event that this gives is signaled 1, beside those commands.
fn frames_held(words: &Words, device: &mut Device, chain: &mut Chain) -> (Event, Vec<Commands>) {
    let gate = device.open.device.newSharedEvent().expect("made");
    let event: &ProtocolObject<dyn MTLEvent> = ProtocolObject::from_ref(&*gate);
    let mut held = Vec::new();
    for _ in 0..FRAMES {
        let mut image = take(device, chain);
        words.draw(device, &mut image);
        let frame = image.drawn.as_ref().expect("just drawn");
        frame.commands.encodeWaitForEvent_value(event, 1);
        held.push(Retained::clone(&frame.commands));
        chain.discard(image);
    }
    (gate, held)
}

fn size_of(image: &Image) -> [u32; 2] {
    let texture = image.texture();
    [texture.width() as u32, texture.height() as u32]
}

/// Without this, a validation that is not on would pass for one that has nothing to say.
#[test]
fn metals_validation_is_on_where_the_environment_asks_it() {
    let (device, _chain) = open();
    let gpu: &AnyObject = (*device.open.device).as_ref();
    let class = gpu.class().name();
    eprintln!("the device's class: {class:?}");
    if std::env::var("MTL_DEBUG_LAYER").is_ok_and(|asked| asked == "1") {
        let class = class.to_string_lossy();
        assert!(class.contains("Debug"), "Metal checks no call: {class}");
    }
}

#[test]
fn the_layer_shows_the_canvas_colors_as_they_are_and_never_waits_for_good() {
    let (device, chain) = open();
    let layer = chain.layer();
    // The canvas writes sRGB's bytes: neither encoded again, nor shown as the display's own colors.
    assert_eq!(layer.pixelFormat(), MTLPixelFormat::BGRA8Unorm);
    // SAFETY: a name of Core Graphics', constant.
    let srgb = unsafe { kCGColorSpaceSRGB };
    let space = layer.colorspace().expect("a color space");
    assert_eq!(CGColorSpace::name(Some(&space)).as_deref(), Some(srgb));
    assert!(layer.isOpaque() && layer.framebufferOnly() && layer.displaySyncEnabled());
    // What this module and the platform's layer count on, and leave as Core Animation has it.
    assert_eq!(layer.maximumDrawableCount(), 3);
    assert!(layer.allowsNextDrawableTimeout());
    assert!(!layer.presentsWithTransaction());
    assert!(device.described().ends_with(", Metal"));
    assert!(!device.lost());
}

#[test]
fn at_most_two_frames_are_in_flight() {
    let words = Words::new();
    let (mut device, mut chain) = open();
    let mut finished = 0;
    for frame in 1..=40 {
        assert_eq!(words.show(&mut device, &mut chain), SIZE);
        let open = &device.open;
        assert!(open.in_flight() <= FRAMES, "at the frame {frame}");
        assert!(open.finished() >= finished, "a frame finished stays so");
        finished = open.finished();
        assert!(finished + FRAMES as u64 >= frame);
    }
    assert!(all_end(&device));
    assert_eq!((device.open.in_flight(), device.open.finished()), (0, 40));
}

/// What the person's roots draw comes over what the program draws, which shows around it.
#[test]
fn the_persons_list_is_drawn_over_the_programs() {
    let words = Words::new();
    let layer = CAMetalLayer::new();
    // The host's images are for drawing alone; this one is copied too.
    layer.setFramebufferOnly(false);
    let (mut device, mut chain) = open_on(layer);
    configure(&device, &mut chain, SIZE);
    let ([program, person], expected) = one_over_the_other(SIZE);
    let mut image = take(&device, &mut chain);
    device
        .draw(&mut image, words.ui.fonts(), &program, Some(&person), false)
        .expect("drawn whole");
    let [width, height] = SIZE.map(|side| side as usize);
    let read = device
        .open
        .device
        .newBufferWithLength_options(4 * width * height, MTLResourceOptions::StorageModeShared)
        .expect("made");
    let commands = &image.drawn.as_ref().expect("just drawn").commands;
    let copy = commands.blitCommandEncoder().expect("made");
    let (origin, size) = (
        MTLOrigin { x: 0, y: 0, z: 0 },
        MTLSize {
            width,
            height,
            depth: 1,
        },
    );
    // SAFETY: the buffer holds four bytes for each pixel of the image, row after row, and both live until
    // the GPU has ended the frame, which is waited for below.
    unsafe {
        copy.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(
            &image.texture(),
            0,
            0,
            origin,
            size,
            &read,
            0,
            4 * width,
            4 * width * height,
        );
    }
    copy.endEncoding();
    chain.discard(image);
    assert!(all_end(&device));
    // SAFETY: the buffer's bytes, whole and never empty, which the GPU has ended writing.
    let pixels = unsafe {
        std::slice::from_raw_parts(read.contents().cast::<[u8; 4]>().as_ptr(), width * height)
    };
    let [first, last] = [width / 4, width * 3 / 4].map(|at| {
        let [b, g, r, _] = pixels[height / 2 * width + at];
        [r, g, b]
    });
    assert_eq!([first, last], expected);
}

#[test]
fn an_image_drawn_and_not_shown_goes_back_to_its_layer() {
    let words = Words::new();
    let (mut device, mut chain) = open();
    // More than the layer has: each that was not given back would lack to the next ones.
    for discarded in 0..12 {
        let mut image = take(&device, &mut chain);
        words.draw(&mut device, &mut image);
        assert!(!chain.discard(image), "the layer is as it was");
        // One that nothing was drawn into, as when the frame's commands could not be made.
        let empty = take(&device, &mut chain);
        assert!(!chain.discard(empty));
        if discarded % 3 == 0 {
            words.show(&mut device, &mut chain);
        }
    }
    assert!(all_end(&device));
    assert_eq!(device.open.finished(), 16, "each frame drawn was committed");
}

#[test]
fn a_window_resized_shows_an_image_of_each_size_within_transactions_or_not() {
    let words = Words::new();
    let (mut device, mut chain) = open();
    for step in 0..24 {
        // As the platform's layer does while a size changes.
        let within = step % 8 >= 4;
        chain.layer().setPresentsWithTransaction(within);
        let size = [SIZE[0] + 7 * step, SIZE[1] + 5 * step];
        configure(&device, &mut chain, size);
        assert_eq!(words.show(&mut device, &mut chain), size);
        if within {
            CATransaction::flush();
        }
    }
    // Smaller than a pixel, and larger than any display.
    configure(&device, &mut chain, [0, 20_000]);
    let image = take(&device, &mut chain);
    assert_eq!(size_of(&image), [1, 16_384]);
}

#[test]
fn several_windows_share_the_device_and_close_while_their_frames_are_drawn() {
    let words = Words::new();
    let (mut device, mut first) = open();
    let mut layers = Vec::new();
    for _ in 0..8 {
        let mut chain = another(&device);
        layers.push(Weak::new(chain.layer()));
        words.show(&mut device, &mut chain);
        words.show(&mut device, &mut first);
        words.show(&mut device, &mut chain);
        drop(chain);
    }
    words.show(&mut device, &mut first);
    assert!(all_end(&device));
    // Core Animation holds each layer changed until its transaction ends, as a run loop's turn ends it.
    CATransaction::flush();
    let left = || layers.iter().filter(|layer| layer.load().is_some()).count();
    // What presents an image lets go of it on a thread of the system's.
    let gone = within_longest(|| left() == 0);
    assert!(gone, "{} layers of windows closed are left", left());
}

/// Metal lets go of an image that it shows after the host does, but on a busy machine; of one not shown,
/// or shown by the host within a transaction, the host lets go last each time.
#[test]
fn a_window_closes_whole_whose_images_the_host_lets_go_of_last() {
    let words = Words::new();
    let (mut device, _first) = open();
    for within in [false, true] {
        let mut chain = another(&device);
        let layer = Weak::new(chain.layer());
        chain.layer().setPresentsWithTransaction(within);
        let mut image = take(&device, &mut chain);
        words.draw(&mut device, &mut image);
        if within {
            chain.present(&device, image);
        } else {
            chain.discard(image);
        }
        assert!(all_end(&device));
        drop(chain);
        CATransaction::flush();
        let gone = within_longest(|| layer.load().is_none());
        assert!(gone, "the layer is left, within a transaction: {within}");
    }
}

#[test]
fn a_window_drawn_by_another_device_goes_on_with_its_layer() {
    let words = Words::new();
    let layer = CAMetalLayer::new();
    let (mut device, mut chain) = open_on(layer.clone());
    configure(&device, &mut chain, SIZE);
    words.show(&mut device, &mut chain);

    // Lost in a draw, while the window holds its image.
    let mut image = take(&device, &mut chain);
    let fonts = words.ui.fonts();
    let drawn = device.draw(&mut image, fonts, &words.list, None, true);
    assert!(drawn.is_ok(), "a loss is no error");
    assert!(device.lost());
    drop(image);
    assert!(matches!(chain.take(&device), Taken::Late));
    drop(chain);
    let instance = device.close();

    let (mut device, mut chain) =
        Device::on(Window::nowhere(layer.clone()), instance).expect("a GPU draws again");
    configure(&device, &mut chain, SIZE);
    assert!(!device.lost());
    words.show(&mut device, &mut chain);
    // And its surface made again on the same device.
    chain = Chain::new(&device.open, Window::nowhere(layer));
    configure(&device, &mut chain, SIZE);
    words.show(&mut device, &mut chain);
}

#[test]
fn a_gpu_that_is_late_puts_the_frame_off_and_is_heard_once_it_goes_on() {
    let words = Words::new();
    let (mut device, mut chain) = open();
    let (gate, _) = frames_held(&words, &mut device, &mut chain);
    let start = Instant::now();
    assert!(matches!(chain.take(&device), Taken::Late));
    let waited = start.elapsed();
    assert!(waited >= PATIENCE, "{waited:?}");
    assert!(!device.lost(), "a frame that is late is not lost");
    assert_eq!(device.open.finished(), 0);

    gate.setSignaledValue(1);
    words.show(&mut device, &mut chain);
    assert!(all_end(&device));
    assert_eq!(device.open.finished(), 3);
}

/// The commands retain what the GPU reads: neither the window nor the device waits as it goes, and the
/// window is drawn by another device at once.
#[test]
fn a_device_let_go_while_the_gpu_is_late_leaves_its_frames_to_end_by_themselves() {
    let words = Words::new();
    let layer = CAMetalLayer::new();
    let (mut device, mut chain) = open_on(layer.clone());
    configure(&device, &mut chain, SIZE);
    let (gate, held) = frames_held(&words, &mut device, &mut chain);
    drop(chain);
    let instance = device.close();
    let ended = |commands: &Commands| commands.status() == MTLCommandBufferStatus::Completed;
    assert!(!held.iter().any(ended), "the GPU went on by itself");
    gate.setSignaledValue(1);
    assert!(within_longest(|| held.iter().all(ended)), "{held:?}");

    let window = Window::nowhere(layer);
    let (mut device, mut chain) = Device::on(window, instance).expect("a GPU draws again");
    configure(&device, &mut chain, SIZE);
    words.show(&mut device, &mut chain);
}

/// More frames in a row than the renderer keeps, of two draws each, so that the next one would be refused
/// if what the others held were not taken back.
#[test]
fn a_shortage_of_memory_that_lasts_neither_loses_the_device_nor_keeps_what_its_frames_held() {
    let words = Words::new();
    let (mut device, mut chain) = open();
    words.show(&mut device, &mut chain);
    let failures = MAX_DRAWS_IN_FLIGHT as u64 / 2 + 1;
    for failure in 0..failures {
        let short = MTLCommandBufferError::OutOfMemory;
        let image = words.draw_failing(&mut device, &mut chain, short);
        chain.present(&device, image);
        assert!(all_end(&device), "lost at the failure {failure}");
        assert!(chain.failed(), "its window is to be drawn again");
        assert!(!chain.failed(), "told once");
        assert_eq!(device.open.finished(), 1, "a frame that failed is not told");
    }
    words.show(&mut device, &mut chain);
    assert!(all_end(&device));
    assert!(!chain.failed());
    assert_eq!(device.open.finished(), failures + 2);
}

#[test]
fn a_failed_image_is_drawn_again_only_where_its_window_shows_it() {
    let words = Words::new();
    let (mut device, mut chain) = open();
    let mut other = another(&device);
    let slow = MTLCommandBufferError::Timeout;

    let replaced = words.draw_failing(&mut device, &mut chain, slow);
    chain.present(&device, replaced);
    words.show(&mut device, &mut chain);
    words.show(&mut device, &mut other);
    let discarded = words.draw_failing(&mut device, &mut other, slow);
    assert!(!other.discard(discarded));
    assert!(all_end(&device));
    assert!(!chain.failed() && !other.failed());

    let shown = words.draw_failing(&mut device, &mut chain, slow);
    chain.present(&device, shown);
    assert!(all_end(&device));
    assert!(chain.failed() && !other.failed());
}

#[test]
fn a_frame_that_failed_as_its_gpu_went_loses_the_device() {
    let words = Words::new();
    for gone in [
        MTLCommandBufferError::DeviceRemoved,
        MTLCommandBufferError::AccessRevoked,
    ] {
        let (mut device, mut chain) = open();
        let image = words.draw_failing(&mut device, &mut chain, gone);
        chain.present(&device, image);
        assert!(!all_end(&device));
        assert!(device.lost(), "{gone:?}");
        assert!(!chain.failed(), "the next device draws every window again");
    }
}

/// The GPU that the environment's other choice names draws too.
#[test]
fn the_fastest_gpu_draws() {
    let words = Words::new();
    let window = Window::nowhere(CAMetalLayer::new());
    let (mut device, mut chain) =
        Device::on(window, Instance::HighPerformance).expect("a GPU draws");
    configure(&device, &mut chain, SIZE);
    words.show(&mut device, &mut chain);
}
