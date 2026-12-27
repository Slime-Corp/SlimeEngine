//! What the canvas costs by each path on this machine, with wgpu and with Vulkan itself: a measure
//! by hand, on a machine left alone, one path a run, so that neither warms the other's driver:
//!
//! ```sh
//! cargo test --release -p uwui-render --features vulkan --test canvas_times -- \
//!     --ignored --nocapture --exact vulkan_itself
//! ```
//!
//! and `with_wgpu`. The canvas is a full screen of an application, some 2,000 items in 40 draws,
//! glyphs mostly. It is drawn 120 times a second, as an animation asks, then without a pause.

#[expect(dead_code, reason = "this file times draws, and reads nothing back")]
mod common;
#[expect(dead_code, reason = "this file times draws, and reads nothing back")]
#[path = "common/on_vulkan.rs"]
mod on_vulkan;

use common::images;
use slime_color::LinearColor;
use std::time::{Duration, Instant};
use uwui_render::canvas::{
    Canvas, CanvasBox, CanvasStats, ImageId, ImageKind, ImagePart, ImageQuad, PixelRect,
};

/// The target's size, in pixels: a 4K screen's.
const SIZE: [u32; 2] = [3840, 2160];
/// The runs of glyphs, each of one image, the two images in turn.
const RUNS: usize = 40;
const GLYPHS: usize = 45;
/// The width and the height of an image of glyphs, in texels.
const PAGE: u32 = 256;
/// The frames of an animation, and those drawn without a pause, `QUEUED` before each wait.
const PACED: usize = 600;
const FAST: usize = 6000;
/// Enough that the GPU has work while the processor records: a GPU that waits lowers its clock, and
/// its times then say nothing.
const QUEUED: usize = 8;

/// The screen at `frame`: rows of panels, each with a line of glyphs, that move as one scrolls.
fn screen(frame: usize) -> Canvas {
    let mut canvas = Canvas::new();
    let ink = LinearColor::rgba(0.9, 0.9, 0.95, 1.0);
    for run in 0..RUNS {
        let y = (run * 54 + frame % 54) as f32;
        for column in 0..4 {
            canvas.draw_box(&CanvasBox {
                rect: PixelRect::new(20.0 + column as f32 * 950.0, y, 930.0, 46.0),
                radii: [10.0; 4],
                fill: LinearColor::rgba(0.05, 0.06, 0.08, 0.9),
                border_width: 1.0,
                border: LinearColor::rgba(0.2, 0.2, 0.25, 1.0),
                clip: None,
            });
        }
        for glyph in 0..GLYPHS {
            let part = (glyph * 7 + run) % 64;
            canvas.draw_image(&ImageQuad {
                rect: PixelRect::new(40.0 + glyph as f32 * 80.0, y + 8.0, 22.0, 30.0),
                image: ImageId((run % 2) as u32),
                part: ImagePart {
                    x: (part % 8) as f32 / 8.0,
                    y: (part / 8) as f32 / 8.0,
                    width: 22.0 / PAGE as f32,
                    height: 30.0 / PAGE as f32,
                },
                kind: ImageKind::Coverage,
                color: ink,
                clip: None,
            });
        }
    }
    canvas
}

/// The time that the process's threads have run on the processor, those that ended left out.
fn processor() -> Duration {
    let threads = std::fs::read_dir("/proc/self/task").expect("Linux or Android lists them");
    let nanoseconds = threads
        .filter_map(|thread| std::fs::read_to_string(thread.ok()?.path().join("schedstat")).ok())
        .filter_map(|times| times.split(' ').next()?.parse::<u64>().ok())
        .sum();
    Duration::from_nanos(nanoseconds)
}

/// The time that `share` of `times` do not pass, in microseconds.
fn rank(times: &mut [Duration], share: f64) -> f64 {
    times.sort_unstable();
    let index = ((times.len() - 1) as f64 * share) as usize;
    times[index].as_secs_f64() * 1e6
}

/// Times `draw`, which records and submits a canvas, and `wait`, until the GPU has finished; the
/// device was asked for at `start`.
fn times(start: Instant, mut draw: impl FnMut(&Canvas) -> CanvasStats, wait: impl Fn()) {
    let first = draw(&screen(0));
    wait();
    println!(
        "{} items, {} draws; the first image after {:.1} ms",
        first.items,
        first.draws,
        start.elapsed().as_secs_f64() * 1e3
    );
    let screens: Vec<_> = (0..54).map(screen).collect();

    let (mut submits, from, mut due) = (Vec::new(), processor(), Instant::now());
    for frame in 0..PACED {
        let begun = Instant::now();
        draw(&screens[frame % 54]);
        submits.push(begun.elapsed());
        due += Duration::from_nanos(1_000_000_000 / 120);
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
    }
    let used = (processor() - from).as_secs_f64() * 1e6 / PACED as f64;
    println!(
        "120 images a second: recorded and submitted in {:.0} µs (99 % within {:.0}), {used:.0} µs \
         of the processor an image",
        rank(&mut submits, 0.5),
        rank(&mut submits, 0.99)
    );
    wait();

    let (mut submits, mut gpu) = (Vec::new(), Vec::new());
    let (from, begun) = (processor(), Instant::now());
    for frame in 0..FAST {
        let begun = Instant::now();
        let stats = draw(&screens[frame % 54]);
        submits.push(begun.elapsed());
        gpu.extend(stats.gpu_time);
        if frame % QUEUED == QUEUED - 1 {
            wait();
        }
    }
    let each = 1e6 / FAST as f64;
    println!(
        "{QUEUED} at a time: recorded and submitted in {:.0} µs, {:.0} µs of the processor and \
         {:.0} µs in all an image",
        rank(&mut submits, 0.5),
        (processor() - from).as_secs_f64() * each,
        begun.elapsed().as_secs_f64() * each
    );
    if gpu.is_empty() {
        println!("the GPU gives no time");
    } else {
        println!("on the GPU: {:.1} µs", rank(&mut gpu, 0.5));
    }
    let status = std::fs::read_to_string("/proc/self/status").expect("Linux or Android tells it");
    let memory = status.lines().find(|line| line.starts_with("VmRSS"));
    println!("{}", memory.unwrap_or("no memory told"));
}

/// The two images of glyphs: a slope, so that no texel is like the next.
fn pages() -> [Vec<u8>; 2] {
    [3, 5].map(|step| (0..PAGE * PAGE).map(|texel| (texel * step) as u8).collect())
}

#[test]
#[ignore = "a measure, by hand"]
fn with_wgpu() {
    let start = Instant::now();
    let gpu = common::Bare::on(wgpu::Backends::VULKAN, common::Limits::Adapter);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = gpu.renderer(format).expect("made");
    let pages = pages().map(|page| {
        common::view(&gpu.texture("page", PAGE, PAGE, wgpu::TextureFormat::R8Unorm, &page))
    });
    let target = gpu.target("screen", SIZE[0], SIZE[1], format);
    times(
        start,
        |canvas| {
            gpu.record(|context| renderer.draw(context, canvas, &[&pages[0], &pages[1]], &target))
                .expect("drawn")
        },
        // A driver was seen to give up a wait too early (`on_vulkan::Open::look`).
        || {
            while gpu
                .device
                .poll(wgpu::PollType::wait_indefinitely())
                .is_err()
            {}
        },
    );
}

#[test]
#[ignore = "a measure, by hand"]
fn vulkan_itself() {
    let start = Instant::now();
    let gpu = on_vulkan::Bare::new();
    assert!(gpu.heard().is_none(), "timed without the validation layer");
    let format = on_vulkan::TextureFormat::Rgba8Unorm;
    let mut renderer = gpu.renderer(format).expect("made");
    let pages = pages().map(|page| {
        on_vulkan::view(&gpu.texture("page", PAGE, PAGE, on_vulkan::TextureFormat::R8Unorm, &page))
    });
    let target = gpu.target("screen", SIZE[0], SIZE[1], format);
    times(
        start,
        |canvas| {
            gpu.record(|context| renderer.draw(context, canvas, &[&pages[0], &pages[1]], &target))
                .expect("drawn")
        },
        || gpu.wait_idle(),
    );
}
