//! Metal's half on layers that lie in no window, as Rust's tests have no thread of AppKit's. CI runs them
//! under Metal's validation of calls, which ends the process at a wrong one. No test has a pool of its
//! own around the host's calls: what a call leaves to the thread's would stay to the test's end.

use std::time::{Duration, Instant};

use objc2::rc::Weak;
use objc2::runtime::AnyObject;
use objc2_core_graphics::{CGColorSpace, kCGColorSpaceSRGB};
use objc2_metal::{MTLCommandBufferStatus, MTLEvent, MTLPixelFormat, MTLSharedEvent, MTLTexture};
use objc2_quartz_core::{CAMetalLayer, CATransaction};
use uwui::host::{TargetId, TargetSize};
use uwui::tree::{Element, RootSettings, Ui};

use super::super::{Configured, Taken};
use super::super::{FRAMES, PATIENCE};
use super::*;

const SIZE: [u32; 2] = [96, 64];

/// How long a test waits for a hosted Mac, which may be slow for seconds, before it fails.
const LONGEST: Duration = Duration::from_secs(60);

type Event = Retained<ProtocolObject<dyn MTLSharedEvent>>;
type Commands = Retained<ProtocolObject<dyn MTLCommandBuffer>>;

/// What is drawn: a few words.
struct Words {
    /// The interface that laid out `list`, with its fonts.
    ui: Ui,
    list: DisplayList,
}

impl Words {
    fn new() -> Self {
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new(SIZE, 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
        ui.build(root, 0, |children| {
            children.add("words", Element::label("A few words"), |_| {});
        });
        let (list, _) = ui.frame(TargetId::MAIN);
        assert!(!list.is_empty(), "the words are drawn");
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

/// The GPU that the environment's other choice names draws too.
#[test]
fn the_gpu_that_drives_the_display_draws() {
    let words = Words::new();
    let window = Window::nowhere(CAMetalLayer::new());
    let (mut device, mut chain) =
        Device::on(window, Instance::HighPerformance).expect("a GPU draws");
    configure(&device, &mut chain, SIZE);
    words.show(&mut device, &mut chain);
}
