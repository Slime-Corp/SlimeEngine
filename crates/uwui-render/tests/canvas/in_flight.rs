//! What every interface that records into its host's frames promises of a canvas: the frames in flight
//! each keep their own content; the draws of a frame lie over each other; a target that holds nothing
//! to keep is cleared; the draws in flight are bounded; a frame that the GPU never draws takes nothing
//! from the others; a steady frame, and one after a large canvas, are drawn for each interface to look
//! at what it was asked.
//!
//! `canvas_vulkan.rs`, `canvas_d3d12.rs` and `canvas_metal.rs` each hold this module beside
//! `canvas/mod.rs`, and name `interface` their host. The functions that are no test are the frames of
//! one: each file gives them its device, and what it looks at.
//!
//! The browser's WebGPU is not among them: its queue writes what a draw reads at once
//! (`canvas_webgpu.rs`). So nothing here has a promise to await, and these tests are plain functions.

use slime_color::LinearColor;
use uwui_render::Error;
use uwui_render::canvas::{
    Canvas, CanvasBox, CanvasWindow, ImageId, ImageKind, ImagePart, ImageQuad, PixelRect,
};

use crate::MAX_DRAWS_IN_FLIGHT;
use crate::canvas::{FORMAT, Setup, drawn_bytes, pixel, shape};
use crate::images::now;
use crate::interface::{Bare, Renderer, Texture, TextureFormat, TextureView, view};
use crate::scene::{BLUE, GREY, RED, SIZE, every_kind};

pub const WHOLE: PixelRect = PixelRect::new(0.0, 0.0, SIZE as f32, SIZE as f32);

/// A canvas that fills the targets with `color`.
pub fn filled(color: LinearColor) -> Canvas {
    let mut canvas = Canvas::new();
    canvas.draw_box(&CanvasBox {
        fill: color,
        ..shape(WHOLE)
    });
    canvas
}

/// A canvas that shows the whole of `image` over its whole target.
pub fn showing(image: ImageId) -> Canvas {
    let mut canvas = Canvas::new();
    canvas.draw_image(&ImageQuad {
        rect: WHOLE,
        image,
        part: ImagePart::WHOLE,
        kind: ImageKind::Color,
        color: LinearColor::WHITE,
        clip: None,
    });
    canvas
}

#[test]
fn frames_recorded_before_the_gpu_reads_the_first_keep_their_own_content() {
    frames_keep_their_own_content(Bare::new());
}

/// On `gpu`, three frames, all recorded, then all submitted: a store written again too soon would show
/// in the first.
pub fn frames_keep_their_own_content(gpu: Bare) {
    let Setup { gpu, mut renderer } = Setup::on(gpu);
    let colors = [RED, BLUE, GREY];
    let targets = colors.map(|_| gpu.target("own", SIZE, SIZE, FORMAT));
    let mut frames = Vec::new();
    for (color, target) in colors.iter().zip(&targets) {
        let mut frame = gpu.begin();
        renderer
            .draw(&mut frame, &filled(*color), &[], target)
            .expect("drawn");
        frames.push(frame);
    }
    for frame in frames {
        gpu.submit(frame);
    }
    for (color, target) in colors.iter().zip(&targets) {
        let image = gpu.read_floats(target);
        assert_eq!(pixel(&image, (32, 32))[..3], [color.r, color.g, color.b]);
    }
}

/// Two draws in one frame, the second over the first, which it waits for by itself.
#[test]
fn a_frame_holds_several_draws_into_one_target() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("twice", SIZE, SIZE, FORMAT);
    gpu.record(|frame| {
        renderer
            .draw(frame, &filled(RED), &[], &target)
            .expect("drawn");
        let mut over = Canvas::new();
        over.draw_box(&shape(PixelRect::new(0.0, 0.0, 32.0, 64.0)));
        renderer.draw(frame, &over, &[], &target).expect("drawn");
    });
    let image = gpu.read_floats(&target);
    assert_eq!(pixel(&image, (16, 32))[..3], [0.0, 0.0, 1.0]);
    assert_eq!(pixel(&image, (48, 32))[..3], [1.0, 0.0, 0.0]);
}

/// On `gpu`, what a target holds goes where its host says that it holds nothing to keep, under a
/// canvas that fills a half of it, and under one that draws nothing; a window's color stands in for the
/// black.
pub fn a_fresh_target_is_cleared(gpu: Bare) {
    let Setup { gpu, mut renderer } = Setup::on(gpu);
    let mut half = Canvas::new();
    half.draw_box(&CanvasBox {
        fill: BLUE,
        ..shape(PixelRect::new(0.0, 0.0, 32.0, 64.0))
    });
    let mut window = Canvas::new();
    window.draw_window(&CanvasWindow {
        rect: WHOLE,
        radii: [0.0; 4],
        background: GREY,
        shadows: &[],
        bounds: WHOLE,
    });
    let black = [0.0, 0.0, 0.0, 1.0];
    let grey = [GREY.r, GREY.g, GREY.b, 1.0];
    for (canvas, left, right) in [
        (&half, [BLUE.r, BLUE.g, BLUE.b, 1.0], black),
        (&Canvas::new(), black, black),
        (&window, grey, grey),
    ] {
        let target = gpu.target("fresh", SIZE, SIZE, FORMAT);
        gpu.record(|frame| renderer.draw(frame, &filled(RED), &[], &target))
            .expect("drawn");
        target.renew();
        let stats = gpu
            .record(|frame| renderer.draw(frame, canvas, &[], &target))
            .expect("drawn");
        assert_eq!(stats.passes, 1);
        let image = gpu.read_floats(&target);
        assert_eq!(pixel(&image, (16, 32)), left);
        assert_eq!(pixel(&image, (48, 32)), right);
    }
}

/// The images that canvases read, and the device that draws them over targets of their own, of one
/// format.
pub struct Scene {
    pub images: [TextureView; 2],
    gpu: Bare,
    format: TextureFormat,
}

impl Scene {
    pub fn new(gpu: &Bare, format: TextureFormat) -> Self {
        let coverage = gpu.texture("coverage", 2, 1, TextureFormat::R8Unorm, &[0, 255]);
        let colors = gpu.texture(
            "colors",
            1,
            1,
            TextureFormat::Rgba8UnormSrgb,
            &[90, 160, 30, 200],
        );
        Self {
            images: [view(&coverage), view(&colors)],
            gpu: gpu.clone(),
            format,
        }
    }

    /// A small canvas, that a window opens if `window`, whose pipeline is made at its first draw.
    pub fn small(window: bool) -> Canvas {
        let mut canvas = Canvas::new();
        if window {
            canvas.draw_window(&CanvasWindow {
                rect: PixelRect::new(8.0, 8.0, 48.0, 48.0),
                radii: [6.0; 4],
                background: GREY,
                shadows: &[],
                bounds: WHOLE,
            });
        }
        canvas.draw_box(&shape(PixelRect::new(16.0, 16.0, 20.0, 20.0)));
        canvas
    }

    /// `canvas` drawn by `renderer`, made for the scene's format, with `images` images over a black
    /// target, read back.
    pub fn draw(
        &self,
        renderer: &mut Renderer,
        canvas: &Canvas,
        images: usize,
    ) -> Result<Vec<u8>, Error> {
        let target = self.gpu.target("scene", SIZE, SIZE, self.format);
        let given: Vec<_> = self.images.iter().cycle().take(images).collect();
        self.gpu
            .record(|frame| renderer.draw(frame, canvas, &given, &target))?;
        Ok(self.gpu.read_bytes_of(&target))
    }
}

/// As many images as a slot first has room for, then as many as a grown one has, and more than either,
/// where an interface keeps the images' names in its slots.
#[test]
fn a_canvas_reads_the_last_of_its_images_whatever_their_number() {
    let gpu = Bare::new();
    let scene = Scene::new(&gpu, TextureFormat::Rgba8Unorm);
    let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
    // The images go by twos: an even count ends with the one of colors.
    let two = scene
        .draw(&mut renderer, &showing(ImageId(1)), 2)
        .expect("drawn");
    assert_ne!(two[..4], [0, 0, 0, 255], "the image shows");
    for count in [4, 6, 8] {
        let drawn = scene
            .draw(&mut renderer, &showing(ImageId(count - 1)), count as usize)
            .expect("drawn");
        assert!(drawn == two, "{count} images");
    }
}

/// On `gpu`, 24 frames with two in flight, as a host that waits for the frame before the last. `look`
/// is given each one's place: from the 12th on, each slot has grown.
pub fn steady_frames(gpu: Bare, mut look: impl FnMut(usize)) {
    let Setup { gpu, mut renderer } = Setup::on(gpu);
    let scene = Scene::new(&gpu, FORMAT);
    let images = [&scene.images[0], &scene.images[1]];
    let target = gpu.target("steady", SIZE, SIZE, FORMAT);
    let mut earlier = None;
    for frame in 0..24 {
        // Frames of 300 to 700 items, in no order, as an interface's are.
        let canvas = every_kind(300 + frame * 170 % 400, [ImageId(0), ImageId(1)]);
        let mut now = gpu.begin();
        renderer
            .draw(&mut now, &canvas, &images, &target)
            .expect("drawn");
        // The frame before is submitted once this one is recorded: two are always in flight.
        if let Some(earlier) = earlier.replace(now) {
            gpu.submit(earlier);
        }
        gpu.wait_idle();
        look(frame);
    }
    gpu.submit(earlier.expect("the last frame"));
}

/// On `gpu`, a large canvas, then two small ones, each once the one before is finished: what `look`
/// gives after each.
pub fn a_large_canvas_then_small_ones<T>(gpu: Bare, mut look: impl FnMut() -> T) -> [T; 3] {
    let Setup { gpu, mut renderer } = Setup::on(gpu);
    let scene = Scene::new(&gpu, FORMAT);
    let images = [&scene.images[0], &scene.images[1]];
    let target = gpu.target("burst", SIZE, SIZE, FORMAT);
    [20_000, 200, 100].map(|items| {
        let canvas = every_kind(items, [ImageId(0), ImageId(1)]);
        gpu.record(|frame| renderer.draw(frame, &canvas, &images, &target))
            .expect("drawn");
        gpu.wait_idle();
        look()
    })
}

#[test]
fn the_draws_in_flight_are_bounded_and_go_on_once_a_frame_is_finished() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("many", SIZE, SIZE, FORMAT);
    let canvas = filled(RED);
    gpu.record(|frame| {
        for _ in 0..MAX_DRAWS_IN_FLIGHT {
            renderer.draw(frame, &canvas, &[], &target).expect("drawn");
        }
        let error = renderer
            .draw(frame, &canvas, &[], &target)
            .expect_err("too many");
        assert!(matches!(error, Error::OutOfMemory { .. }), "{error:?}");
    });
    gpu.wait_idle();
    gpu.record(|frame| renderer.draw(frame, &filled(BLUE), &[], &target))
        .expect("drawn again");
    let image = gpu.read_floats(&target);
    assert_eq!(pixel(&image, (32, 32))[..3], [0.0, 0.0, 1.0]);
}

/// On `gpu`, the first frame of a renderer, never submitted, then a blue one, into the target of
/// `format` given back: with it, what `look` gives once the first is recorded, once it is abandoned,
/// and once the second is submitted.
pub fn a_frame_is_abandoned_then_another_drawn<T>(
    gpu: &Bare,
    format: TextureFormat,
    mut look: impl FnMut() -> T,
) -> (Texture, [T; 3]) {
    let mut renderer = gpu.renderer(format).expect("made");
    let draw = |renderer: &mut Renderer, color| {
        let target = gpu.target("abandoned", SIZE, SIZE, format);
        // The target's own frame, after the one abandoned, is finished: the renderer hears of it.
        gpu.wait_idle();
        let mut frame = gpu.begin();
        renderer
            .draw(&mut frame, &filled(color), &[], &target)
            .expect("drawn");
        (frame, target)
    };
    let (frame, _target) = draw(&mut renderer, RED);
    let recorded = look();
    renderer.abandon(frame);
    let abandoned = look();
    let (frame, target) = draw(&mut renderer, BLUE);
    gpu.submit(frame);
    (target, [recorded, abandoned, look()])
}

/// Two frames recorded, then the first dropped: the second draws whole without it, though the first
/// was to make ready what the renderer's draws share, as its blank image is on Vulkan.
#[test]
fn a_frame_recorded_after_one_never_submitted_draws_without_it() {
    let Setup { gpu, mut renderer } = Setup::new();
    let targets = [(); 3].map(|()| gpu.target("either", SIZE, SIZE, FORMAT));
    let draw = |renderer: &mut Renderer, color, target| {
        let mut frame = gpu.begin();
        renderer
            .draw(&mut frame, &filled(color), &[], target)
            .expect("drawn");
        frame
    };
    let first = draw(&mut renderer, RED, &targets[0]);
    let second = draw(&mut renderer, BLUE, &targets[1]);
    renderer.abandon(first);
    gpu.submit(second);
    let third = draw(&mut renderer, GREY, &targets[2]);
    gpu.submit(third);
    for (target, color) in targets[1..].iter().zip([BLUE, GREY]) {
        let image = gpu.read_floats(target);
        assert_eq!(pixel(&image, (32, 32))[..3], [color.r, color.g, color.b]);
    }
}

#[test]
fn a_target_whose_bytes_go_from_blue_to_red_holds_the_same_colors() {
    let gpu = Bare::new();
    for (blue, red) in [
        (TextureFormat::Bgra8UnormSrgb, TextureFormat::Rgba8UnormSrgb),
        (TextureFormat::Bgra8Unorm, TextureFormat::Rgba8Unorm),
    ] {
        let (_, mut blue_first, _) = now(drawn_bytes(&gpu, blue, &[600]));
        for pixel in blue_first.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        let (_, red_first, _) = now(drawn_bytes(&gpu, red, &[600]));
        assert!(
            blue_first == red_first,
            "the images of {blue:?} and {red:?} differ"
        );
    }
}

#[test]
#[should_panic(expected = "a canvas is drawn in the frame 1, which the GPU has finished")]
fn a_frame_that_the_gpu_has_finished_is_refused() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("finished", SIZE, SIZE, FORMAT);
    gpu.record(|frame| {
        frame.context.frame = 1;
        frame.context.finished = 1;
        renderer.draw(frame, &filled(RED), &[], &target)
    })
    .expect("refused before");
}
