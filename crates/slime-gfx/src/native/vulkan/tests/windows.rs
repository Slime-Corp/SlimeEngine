//! Windows that nobody sees, by `VK_EXT_headless_surface`, which lavapipe offers: their images, their pace,
//! and what a loss leaves of them, without a compositor. `slime-app`'s tests have real ones.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};

use super::failures::{Fault, MAY_FAIL, inject, made, of_a_window, on_the_processor};
use super::*;
use crate::gpu::LossKind;
use crate::surface::WindowHandles;
use crate::{PresentMode, Surface, SurfaceFrame};

/// A window without a windowing system, whose display is of a system where the engine does not run.
struct Unseen;

impl HasDisplayHandle for Unseen {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::haiku())
    }
}

impl HasWindowHandle for Unseen {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        Err(HandleError::NotSupported)
    }
}

const SIZE: (u32, u32) = (64, 48);

fn try_open(window: Arc<dyn WindowHandles>) -> Result<(Gpu, Surface), GfxError> {
    Gpu::new_for_window_by(GpuBackend::Own, window, SIZE, PresentMode::Mailbox)
}

fn open() -> (Gpu, Surface) {
    try_open(Arc::new(Unseen)).expect("a driver that shows images in no window")
}

fn acquire(surface: &mut Surface) -> SurfaceFrame {
    surface.acquire("frame").expect("the window gives an image")
}

fn clear(gpu: &Gpu, target: &RenderTarget, color: LinearColor) {
    let targets = [ColorTarget::cleared(target, color)];
    gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
}

/// Draws over what `target` holds, without changing it.
fn keep(gpu: &Gpu, target: &RenderTarget) {
    let targets = [ColorTarget::kept(target)];
    gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
}

fn show(gpu: &Gpu, surface: &mut Surface) {
    let frame = acquire(surface);
    clear(gpu, frame.target(), LinearColor::WHITE);
    frame.present();
}

fn is_all(texels: &[u8], texel: [u8; 4]) -> bool {
    !texels.is_empty() && texels.as_chunks().0.iter().all(|other| *other == texel)
}

const WHITE: [u8; 4] = [255; 4];
const BLACK: [u8; 4] = [0; 4];

/// The panic of `misuse`.
#[track_caller]
fn refusal(misuse: impl FnOnce()) -> String {
    let panic = catch_unwind(AssertUnwindSafe(misuse)).expect_err("it is refused");
    match panic.downcast::<String>() {
        Ok(message) => *message,
        Err(panic) => (*panic.downcast::<&str>().expect("a message")).to_owned(),
    }
}

/// A frame of one submission or of several, read back between them or not, or of none, each of which starts
/// anew: what an image held for an earlier frame is not seen.
#[test]
fn a_window_shows_frame_after_frame() {
    let (gpu, mut surface) = open();
    assert_eq!(surface.size(), [SIZE.0, SIZE.1]);
    for _ in 0..10 {
        let frame = acquire(&mut surface);
        assert_eq!((frame.target().width(), frame.target().height()), SIZE);
        clear(&gpu, frame.target(), LinearColor::WHITE);
        keep(&gpu, frame.target());
        assert!(is_all(&texels(&gpu, frame.target()), WHITE));
        keep(&gpu, frame.target());
        frame.present();

        // What nothing drew is black, read or drawn over.
        let frame = acquire(&mut surface);
        assert!(is_all(&texels(&gpu, frame.target()), BLACK));
        frame.present();
        let frame = acquire(&mut surface);
        keep(&gpu, frame.target());
        assert!(is_all(&texels(&gpu, frame.target()), BLACK));
        frame.present();
        acquire(&mut surface).present();
    }
    gpu.wait_idle().expect("the GPU finishes");
    assert_eq!(device(&gpu).submissions.followed(), 0);
    assert!(surface.has_room());
    // The frame may end after what lent it.
    let frame = acquire(&mut surface);
    drop(surface);
    clear(&gpu, frame.target(), LinearColor::WHITE);
    drop(gpu);
    frame.present();
}

/// The images of each size, and the semaphores between them and the submissions, whose count settles.
#[test]
fn a_window_keeps_few_semaphores_and_changes_size() {
    let (gpu, mut surface) = open();
    for size in [(64, 48), (128, 16), (1, 1), (64, 48)] {
        surface.resize(size.0, size.1);
        for _ in 0..20 {
            let frame = acquire(&mut surface);
            assert_eq!((frame.target().width(), frame.target().height()), size);
            for _ in 0..3 {
                clear(&gpu, frame.target(), LinearColor::WHITE);
            }
            frame.present();
        }
    }
    surface.resize(0, 48);
    assert!(surface.acquire("hidden").is_none());
    surface.resize(64, 48);
    show(&gpu, &mut surface);
}

#[test]
fn a_window_that_takes_its_image_back_lets_no_one_use_it() {
    let (gpu, mut surface) = open();
    let frame = acquire(&mut surface);
    let shown = frame.target().clone();
    clear(&gpu, &shown, LinearColor::WHITE);
    frame.present();
    let taken_back = "`frame`, the image of a window, was used after the window took it back";
    let message = refusal(|| clear(&gpu, &shown, LinearColor::WHITE));
    assert!(message.contains(taken_back), "{message}");
    let message = refusal(|| drop(gpu.read_render_target(&shown)));
    assert!(message.contains(taken_back), "{message}");

    // One dropped unseen, drawn or not, takes no image from the window for good.
    for drawn in [true, false].repeat(10) {
        let frame = acquire(&mut surface);
        if drawn {
            clear(&gpu, frame.target(), LinearColor::WHITE);
        }
        drop(frame);
    }
    show(&gpu, &mut surface);
    gpu.check().expect("a misuse loses nothing");

    let frame = acquire(&mut surface);
    let layout = layout(&gpu, "colors", ShaderStages::Fragment, BindingType::Texture);
    let message = refusal(|| {
        drop(group(
            &gpu,
            "window",
            &layout,
            BindingResource::RenderTarget(frame.target()),
        ));
    });
    assert!(message.contains("image of a window"), "{message}");
}

/// The window takes the image back once another thread recorded it: what is recorded is refused, and what it
/// names lives until then, though the window has other images already.
#[test]
fn an_image_taken_back_while_it_is_recorded_is_not_submitted() {
    let (gpu, mut surface) = open();
    let frame = acquire(&mut surface);
    let target = frame.target().clone();
    let (recorded, taken) = (mpsc::channel(), mpsc::channel());
    std::thread::scope(|scope| {
        let gpu = &gpu;
        let late = scope.spawn(move || {
            refusal(|| {
                gpu.submit("late", |commands| {
                    let targets = [ColorTarget::cleared(&target, LinearColor::WHITE)];
                    commands.render(&RenderPassDescriptor::new(&targets), |_| {});
                    recorded.0.send(()).expect("the test listens");
                    taken.1.recv().expect("the test goes on");
                });
            })
        });
        recorded.1.recv().expect("the pass is recorded");
        frame.present();
        surface.resize(32, 32);
        show(gpu, &mut surface);
        taken.0.send(()).expect("the thread waits");
        let message = late.join().expect("refused, and caught");
        assert!(
            message.contains("was used after the window took it back"),
            "{message}"
        );
    });
    gpu.check().expect("a misuse loses nothing");
    show(&gpu, &mut surface);
}

/// As threads that load do.
#[test]
fn a_window_is_made_again_beside_the_submissions_of_others() {
    let (gpu, mut surface) = open();
    let beside = target(&gpu, "beside", (64, 64), TextureFormat::Rgba8Unorm);
    let (stop, stopped) = mpsc::channel::<()>();
    std::thread::scope(|scope| {
        let gpu = &gpu;
        scope.spawn(move || {
            while stopped.try_recv() == Err(mpsc::TryRecvError::Empty) {
                clear(gpu, &beside, LinearColor::WHITE);
            }
        });
        for turn in 0..20 {
            show(gpu, &mut surface);
            if turn % 2 == 0 {
                surface.lose();
                assert!(surface.check().is_err());
                surface.make_again().expect("the window still stands");
            } else {
                surface.resize(32 + turn, 32);
            }
        }
        drop(stop);
    });
}

/// A device lost at each point of a frame, and the window with it, is replaced by another that draws there.
#[test]
fn a_window_lives_through_the_loss_of_its_device() {
    let (mut gpu, mut surface) = open();
    for moment in 0..Moment::ALL.len() {
        (gpu, surface) = lose_and_restore(gpu, surface, Moment::ALL[moment]);
        show(&gpu, &mut surface);
        let frame = acquire(&mut surface);
        clear(&gpu, frame.target(), LinearColor::WHITE);
        assert!(is_all(&texels(&gpu, frame.target()), WHITE));
        frame.present();
    }
}

/// When a device is lost.
#[derive(Clone, Copy, Debug)]
enum Moment {
    AtRest,
    /// With writes that wait, and work that nothing waited for.
    AtWork,
    /// By the driver, as it is given work.
    AsItIsGivenWork,
    /// While a frame is held, not drawn, then drawn.
    BeforeTheDrawing,
    BeforeTheWindow,
    /// By the driver, as it shows the image, or lends one.
    AsItShows,
    AsItLends,
}

impl Moment {
    const ALL: [Self; 7] = [
        Self::AtRest,
        Self::AtWork,
        Self::AsItIsGivenWork,
        Self::BeforeTheDrawing,
        Self::BeforeTheWindow,
        Self::AsItShows,
        Self::AsItLends,
    ];
}

/// Loses the device at `moment`, the objects that it made still there, then replaces it.
fn lose_and_restore(gpu: Gpu, mut surface: Surface, moment: Moment) -> (Gpu, Surface) {
    let lost = vk::Result::ERROR_DEVICE_LOST;
    let mut by_the_driver = false;
    let mut next_fails = |name| {
        by_the_driver = true;
        inject(Some(Fault::Next(name, lost)));
    };
    {
        let color = target(&gpu, "color", (256, 256), TextureFormat::Rgba8Unorm);
        let buffer = storage(&gpu, "values", &[1.0; 64]);
        clear(&gpu, &color, LinearColor::WHITE);
        match moment {
            Moment::AtRest => {
                gpu.wait_idle().expect("the GPU finishes");
                gpu.lose();
            }
            Moment::AtWork => {
                let texels = vec![7; 256 * 256 * 4];
                let format = TextureFormat::Rgba8Unorm;
                let texture =
                    gpu.create_texture_with_levels("texels", 256, 256, format, &[&texels]);
                texture.expect("the GPU has memory for it");
                gpu.write_storage_buffer(&buffer, 0, &[0; 16]);
                gpu.lose();
            }
            Moment::AsItIsGivenWork => {
                next_fails("vkQueueSubmit2");
                show(&gpu, &mut surface);
            }
            Moment::BeforeTheDrawing => {
                let frame = acquire(&mut surface);
                gpu.lose();
                frame.present();
            }
            Moment::BeforeTheWindow => {
                let frame = acquire(&mut surface);
                clear(&gpu, frame.target(), LinearColor::WHITE);
                gpu.lose();
                frame.present();
            }
            Moment::AsItShows => {
                next_fails("vkQueuePresentKHR");
                show(&gpu, &mut surface);
            }
            Moment::AsItLends => {
                next_fails("vkAcquireNextImageKHR");
                assert!(surface.acquire("lost").is_none());
            }
        }
    }
    inject(None);
    let expected = if by_the_driver {
        LossKind::Driver
    } else {
        LossKind::Destroyed
    };
    let state = gpu.check();
    assert!(
        matches!(&state, Err(GfxError::DeviceLost { kind, .. }) if *kind == expected),
        "{moment:?}: {state:?}"
    );
    assert!(surface.acquire("lost").is_none());
    assert!(surface.has_room(), "the next frame finds the loss");
    let restored = surface.restore(gpu);
    restored.expect("another device opens")
}

/// What the process holds of the system: its memory in KiB, its threads and its files.
fn held() -> [usize; 3] {
    let status = std::fs::read_to_string("/proc/self/status").expect("Linux tells it");
    let of = |name: &str| {
        let line = status.lines().find_map(|line| line.strip_prefix(name));
        let number = line.expect("each is told").split_whitespace().next();
        number
            .and_then(|number| number.parse().ok())
            .expect("a number")
    };
    let files = std::fs::read_dir("/proc/self/fd").expect("Linux tells it");
    [of("VmRSS:"), of("Threads:"), files.count()]
}

/// A thousand losses of the device and its window, at each point of a frame, leave nothing: neither a device
/// that the engine still holds, nor memory, threads or files of the driver's, nor anything that the layers
/// find as each closes.
///
/// Run by itself, by its name: the other tests of the process change what it holds.
#[test]
#[ignore = "alone in its process: scripts/check.sh vulkan runs it"]
fn a_thousand_losses_leave_nothing() {
    if !on_the_processor() {
        return;
    }
    inject(None);
    let (mut gpu, mut surface) = open();
    let start = Instant::now();
    let mut settled = [0; 3];
    for turn in 0..1000 {
        let before = Arc::downgrade(device(&gpu));
        (gpu, surface) = lose_and_restore(gpu, surface, Moment::ALL[turn % Moment::ALL.len()]);
        show(&gpu, &mut surface);
        assert!(before.upgrade().is_none(), "the lost device is still held");
        let memory = device(&gpu).memory_in_use();
        assert_eq!(memory, 0, "the new device begins with objects");
        if turn % 200 == 199 {
            let held = held();
            eprintln!(
                "{} losses, {:?}: {held:?} KiB, threads, files",
                turn + 1,
                start.elapsed()
            );
            if turn == 199 {
                settled = held;
            }
        }
    }
    let end = held();
    // What the driver's allocator keeps moves a little from one device to the next.
    assert!(end[0] < settled[0] + 8 * 1024, "memory is left");
    assert_eq!(end[1..], settled[1..], "a thread or a file is left");
}

/// Opens a window, draws there, changes its size, holds its pace and closes.
fn work(window: Arc<dyn WindowHandles>) -> Result<(Gpu, Surface), GfxError> {
    let (gpu, mut surface) = try_open(window)?;
    for turn in 0..6 {
        if turn == 3 {
            surface.resize(32, 16);
        }
        if let Some(frame) = surface.acquire("frame") {
            if turn % 3 != 1 {
                clear(&gpu, frame.target(), LinearColor::WHITE);
            }
            if turn % 3 != 2 {
                frame.present();
            }
        }
        let until = Instant::now() + Duration::from_secs(5);
        while !surface.has_room() {
            assert!(Instant::now() < until, "the GPU never keeps up");
            std::thread::yield_now();
        }
    }
    Ok((gpu, surface))
}

/// Each call in turn fails by `error`: the window or the device is lost, and says so, or a frame is not
/// shown; then the program goes on, by what it has or by another.
fn each_call_fails(error: vk::Result, among: impl Fn(&str) -> bool) {
    if !on_the_processor() {
        return;
    }
    inject(None);
    drop(work(Arc::new(Unseen)).expect("nothing fails"));
    let calls = made();
    for name in MAY_FAIL.iter().filter(|name| of_a_window(name)) {
        assert!(calls.contains(name), "the work never calls {name}");
    }
    for (number, name) in calls.iter().enumerate().filter(|(_, name)| among(name)) {
        eprintln!("the call {number}, {name}, fails by {error}");
        inject(Some(Fault::Once(number, error)));
        let done = work(Arc::new(Unseen));
        inject(None);
        let Ok((gpu, mut surface)) = done else {
            // Told as it opened.
            continue;
        };
        let (gpu, mut surface) = match gpu.check() {
            Ok(()) => {
                surface.make_again().expect("nothing fails any more");
                (gpu, surface)
            }
            Err(GfxError::DeviceLost {
                kind: LossKind::OutOfMemory,
                ..
            }) => {
                assert_ne!(error, vk::Result::ERROR_DEVICE_LOST);
                continue;
            }
            Err(_) => surface.restore(gpu).expect("nothing fails any more"),
        };
        // An image may still be out of date, or the window's surface be renewed.
        let frame = (0..3).find_map(|_| surface.acquire("again"));
        let frame = frame.expect("the window gives an image again");
        clear(&gpu, frame.target(), LinearColor::WHITE);
        assert!(is_all(&texels(&gpu, frame.target()), WHITE));
        frame.present();
    }
}

#[test]
fn a_window_whose_calls_lack_memory_goes_on_or_says_so() {
    each_call_fails(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY, |_| true);
}

#[test]
fn a_window_whose_calls_lose_the_device_says_so() {
    each_call_fails(vk::Result::ERROR_DEVICE_LOST, |_| true);
}

#[test]
fn a_window_whose_surface_is_lost_is_made_again() {
    each_call_fails(vk::Result::ERROR_SURFACE_LOST_KHR, |name| {
        of_a_window(name) && name != "vkGetSwapchainImagesKHR"
    });
}

#[test]
fn a_window_whose_images_are_out_of_date_gets_others() {
    each_call_fails(vk::Result::ERROR_OUT_OF_DATE_KHR, |name| {
        ["vkAcquireNextImageKHR", "vkQueuePresentKHR"].contains(&name)
    });
}
