//! The images of a real window that a program keeps beyond their time: each misuse is refused with
//! `slime-gfx`'s words, where `slime-gfx` alone, which opens no window, cannot test it
//! (`crates/slime-gfx/tests/misuses.rs` lists them all), and the window goes on showing images.
//!
//! `scripts/check.sh` runs it in a headless Yuna. It is not in the default run of `cargo test`
//! (`test = false` in Cargo.toml), since it needs a compositor, and it has no harness, since the
//! windowing library needs the main thread.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use slime_color::LinearColor;
use slime_gfx::{
    ColorTarget, Gpu, GpuBackend, PresentMode, RenderPassDescriptor, RenderTarget, Surface,
    SurfaceFrame, TextureFormat,
};
use slime_platform::{Event, EventHandler, LoopControl, Window, WindowConfig, run_event_loop};

/// Checks that `misuse` panics with a message that holds `words`.
#[track_caller]
fn refuses(words: &str, misuse: impl FnOnce()) {
    let Err(panic) = catch_unwind(AssertUnwindSafe(misuse)) else {
        panic!("not refused, where it should be with: {words}");
    };
    let message = panic
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| {
            panic
                .downcast_ref::<&str>()
                .map(|&message| message.to_owned())
        })
        .expect("a message");
    assert!(message.contains(words), "{message}\nshould hold: {words}");
}

const TAKEN_BACK: &str = "`frame`, the image of a window, was used after the window took it back";

fn clear(gpu: &Gpu, target: &RenderTarget) {
    let targets = [ColorTarget::cleared(target, LinearColor::BLACK)];
    gpu.render(&RenderPassDescriptor::new(&targets), |_pass| {});
}

/// The window's next image, which a compositor may take a few tries to give.
fn acquire(surface: &mut Surface) -> SurfaceFrame {
    for _ in 0..100 {
        if let Some(frame) = surface.acquire("frame") {
            return frame;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("the window gives no image");
}

fn show(gpu: &Gpu, surface: &mut Surface) {
    let frame = acquire(surface);
    clear(gpu, frame.target());
    frame.present();
}

fn frames_kept_beyond_their_time(window: &Window) {
    let size = window.inner_size();
    // The window has one surface at a time: each check drops its own.
    let open = || {
        let (gpu, mut surface) = Gpu::new_for_window(
            window.clone(),
            size.width,
            size.height,
            PresentMode::Mailbox,
        )
        .expect("a GPU that draws into the window");
        let own = std::env::var("SLIME_GPU_BACKEND").is_ok_and(|asked| asked == "own");
        assert_eq!(
            gpu.backend() == GpuBackend::Own,
            own,
            "what was asked draws"
        );
        show(&gpu, &mut surface);
        (gpu, surface)
    };

    // The target of a frame presented, then of one dropped without being shown.
    let (gpu, mut surface) = open();
    let frame = acquire(&mut surface);
    let kept = frame.target().clone();
    clear(&gpu, &kept);
    frame.present();
    refuses(TAKEN_BACK, || clear(&gpu, &kept));
    let frame = acquire(&mut surface);
    let kept = frame.target().clone();
    drop(frame);
    refuses(TAKEN_BACK, || clear(&gpu, &kept));
    show(&gpu, &mut surface);

    // A second image, or the surface made again, while a frame is held.
    let frame = acquire(&mut surface);
    refuses("is still held", || drop(surface.acquire("second")));
    surface.lose();
    refuses("is still held", || {
        surface.make_again().expect("the window still stands");
    });
    drop(frame);
    surface.make_again().expect("the window still stands");
    show(&gpu, &mut surface);

    // A frame that outlives its surface is still shown, or dropped, without harm.
    let frame = acquire(&mut surface);
    drop(surface);
    clear(&gpu, frame.target());
    frame.present();
    drop(gpu);
    let (gpu, mut surface) = open();
    let frame = acquire(&mut surface);
    drop(surface);
    drop(frame);
    drop(gpu);
}

/// Surfaces that go while another thread submits, as threads that load a scene do.
fn surfaces_made_again_beside_submissions(window: &Window) {
    let size = window.inner_size();
    let (gpu, mut surface) = Gpu::new_for_window(
        window.clone(),
        size.width,
        size.height,
        PresentMode::Mailbox,
    )
    .expect("a GPU that draws into the window");
    let beside = gpu
        .create_render_target("beside", 64, 64, TextureFormat::Rgba8Unorm)
        .expect("the GPU has memory for it");
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !stop.load(Ordering::Relaxed) {
                clear(&gpu, &beside);
            }
        });
        for _ in 0..20 {
            show(&gpu, &mut surface);
            surface.lose();
            surface.make_again().expect("the window still stands");
        }
        stop.store(true, Ordering::Relaxed);
    });
}

/// Runs the checks once the window can be drawn into.
#[derive(Default)]
struct Checks {
    window: Option<Window>,
    asked: bool,
}

impl EventHandler for Checks {
    fn window_created(&mut self, window: &Window) {
        self.window = Some(window.clone());
        window.request_redraw();
    }

    fn event(&mut self, _event: Event) {}

    fn redraw_requested(&mut self) {
        self.asked = true;
    }

    fn about_to_wait(&mut self) -> LoopControl {
        if !self.asked {
            return LoopControl::Wait;
        }
        if let Some(window) = self.window.take() {
            frames_kept_beyond_their_time(&window);
            surfaces_made_again_beside_submissions(&window);
            println!("the frames kept beyond their time are refused");
        }
        LoopControl::Exit
    }

    fn exiting(&mut self) {}
}

fn main() {
    run_event_loop(&WindowConfig::default(), &mut Checks::default()).expect("the window opens");
}
