//! The canvas drawn with Metal itself: the tests of `canvas/mod.rs`, which run on every graphics
//! interface, and what the contract of `uwui_render::metal` says beside them: frames recorded
//! before the GPU has read the one before each keep their own content; a target that holds nothing to
//! keep is cleared by the pass that draws; a steady frame allocates nothing; the draws in flight are
//! bounded; a frame is said to be ended only once the GPU has ended it; one never committed gives back
//! what it held; each call that Metal can refuse, refused in turn, comes out as an error, leaks
//! nothing, and leaves a renderer that draws; a GPU with a memory of its own is given the same items;
//! the textures of a window's layer are drawn into. Runs on the machine's own device
//! (`common/on_metal.rs`), under Metal's validation layer.
#![cfg(target_os = "macos")]

mod canvas;
#[path = "common/images.rs"]
mod images;
#[path = "common/on_metal.rs"]
mod interface;
#[expect(dead_code, reason = "this file copies no glyph")]
#[path = "common/refusals_metal.rs"]
mod refusals;
#[path = "common/scene.rs"]
mod scene;

use std::process::Command;
use std::task::Poll;

use canvas::{FORMAT, Setup, drawn_bytes, pixel, shape};
use images::now;
use interface::{Bare, Renderer, Texture, TextureFormat, TextureView, view};
use objc2_metal::{MTLDevice, MTLResourceOptions};
use scene::{BLUE, GREY, RED, SIZE, every_kind};
use slime_color::LinearColor;
use uwui_render::Error;
use uwui_render::canvas::{
    Canvas, CanvasBox, CanvasWindow, ImageId, ImageKind, ImagePart, ImageQuad, PixelRect,
};
use uwui_render::metal::MAX_DRAWS_IN_FLIGHT;

const WHOLE: PixelRect = PixelRect::new(0.0, 0.0, SIZE as f32, SIZE as f32);

/// A canvas that fills the targets with `color`.
fn filled(color: LinearColor) -> Canvas {
    let mut canvas = Canvas::new();
    canvas.draw_box(&CanvasBox {
        fill: color,
        ..shape(WHOLE)
    });
    canvas
}

/// Metal's validation fails a test that calls Metal wrongly, for nothing, or whose shader reads
/// past a buffer: without this, a validation that is asked for and not there would pass for one
/// that has nothing to say.
#[test]
fn metal_s_validation_fails_a_test_at_an_error_a_warning_and_a_shader_s_read_past_a_buffer() {
    let program = std::env::current_exe().expect("this program");
    for (wrong, expected) in [
        ("a_wrong_call", "Buffer Validation"),
        ("a_call_for_nothing", "unused binding"),
        ("a_wrong_read", "validation of shaders reports"),
    ] {
        let mut alone = Command::new(&program);
        alone.args(["--exact", wrong, "--ignored", "--nocapture"]);
        if wrong == "a_wrong_read" {
            if !Bare::new().bears_the_validation_of_shaders() {
                eprintln!("skipped, {wrong}: the GPU does not bear Metal's validation of shaders");
                continue;
            }
            // Whether this program has it or not.
            alone.env("MTL_SHADER_VALIDATION", "1");
        }
        let output = alone.output().expect("run");
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{wrong} went through: {said}");
        assert!(said.contains(expected), "{wrong}: {said}");
    }
}

#[test]
#[ignore = "run by the test above, which it must stop"]
fn a_wrong_call() {
    Bare::new().make_an_empty_buffer();
}

#[test]
#[ignore = "run by the test above, which it must stop"]
fn a_call_for_nothing() {
    Bare::new().bind_for_nothing();
}

#[test]
#[ignore = "run by the test above, which it must fail"]
fn a_wrong_read() {
    Bare::new().read_past_a_buffer();
}

#[test]
fn frames_recorded_before_the_gpu_reads_the_first_keep_their_own_content() {
    let Setup { gpu, mut renderer } = Setup::new();
    let colors = [RED, BLUE, GREY];
    let targets = colors.map(|_| gpu.target("own", SIZE, SIZE, FORMAT));
    // All recorded, then all committed: a store written again too soon would show in the first.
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

/// Two draws in one command buffer, the second over the first, which it waits for by itself.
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

/// What a target holds goes where its host says that it holds nothing to keep, under a canvas that
/// fills a half of it, and under one that draws nothing; a window's color stands in for the black.
#[test]
fn a_fresh_target_is_cleared_by_the_pass_that_draws() {
    let Setup { gpu, mut renderer } = Setup::new();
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

#[test]
fn a_canvas_reads_the_last_of_its_images_whatever_their_number() {
    let gpu = Bare::new();
    let scene = Scene::new(&gpu);
    let mut renderer = gpu.renderer(SCENE_FORMAT).expect("made");
    let last = |count: u32| {
        let mut canvas = Canvas::new();
        canvas.draw_image(&ImageQuad {
            rect: WHOLE,
            image: ImageId(count - 1),
            part: ImagePart::WHOLE,
            kind: ImageKind::Color,
            color: LinearColor::WHITE,
            clip: None,
        });
        canvas
    };
    // The images go by twos: an even count ends with the one of colors.
    let two = scene.draw(&mut renderer, &last(2), 2).expect("drawn");
    assert_ne!(two[..4], [0, 0, 0, 255], "the image shows");
    for count in [4, 8] {
        let drawn = scene
            .draw(&mut renderer, &last(count), count as usize)
            .expect("drawn");
        assert!(drawn == two, "{count} images");
    }
}

/// The scenes' format: the renderer draws into it through a view, which Metal can refuse.
const SCENE_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;

/// The images that canvases read, and the device that draws them over targets of their own.
struct Scene {
    images: [TextureView; 2],
    gpu: Bare,
}

impl Scene {
    fn new(gpu: &Bare) -> Self {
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
        }
    }

    /// A small canvas, that a window opens if `window`, whose pipeline is made at its first draw.
    fn small(window: bool) -> Canvas {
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

    /// `canvas` drawn with `images` images over a black target, read back.
    fn draw(
        &self,
        renderer: &mut Renderer,
        canvas: &Canvas,
        images: usize,
    ) -> Result<Vec<u8>, Error> {
        let target = self.gpu.target("scene", SIZE, SIZE, SCENE_FORMAT);
        let given: Vec<_> = self.images.iter().cycle().take(images).collect();
        self.gpu
            .record(|frame| renderer.draw(frame, canvas, &given, &target))?;
        Ok(self.gpu.read_bytes_of(&target))
    }
}

/// With two frames in flight, as a host that waits for the frame before the last: once each slot
/// has grown, a draw makes an encoder and nothing else.
#[test]
fn a_steady_frame_allocates_no_memory_of_the_gpu_s() {
    let gpu = Bare::through(refusals::stand_in);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let scene = Scene::new(&gpu);
    let images = [&scene.images[0], &scene.images[1]];
    let target = gpu.target("steady", SIZE, SIZE, FORMAT);
    let mut earlier = None;
    let mut calls = Vec::new();
    for frame in 0..24 {
        // Frames of 300 to 700 items, in no order, as an interface's are.
        let canvas = every_kind(300 + frame * 170 % 400, [ImageId(0), ImageId(1)]);
        let mut now = gpu.begin();
        renderer
            .draw(&mut now, &canvas, &images, &target)
            .expect("drawn");
        // The frame before is committed once this one is recorded: two are always in flight.
        if let Some(earlier) = earlier.replace(now) {
            gpu.submit(earlier);
        }
        gpu.wait_idle();
        let called = refusals::take_calls();
        if frame >= 12 {
            calls.extend(called);
        }
    }
    gpu.submit(earlier.expect("the last frame"));
    assert_eq!(calls, ["renderCommandEncoderWithDescriptor:"; 12]);
}

/// A store grown for one large canvas is made again, once, for the small ones that follow.
#[test]
fn what_one_large_canvas_took_is_given_back_by_the_next_small_one() {
    let gpu = Bare::through(refusals::stand_in);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let scene = Scene::new(&gpu);
    let images = [&scene.images[0], &scene.images[1]];
    let target = gpu.target("burst", SIZE, SIZE, FORMAT);
    let made = [20_000, 200, 100].map(|count| {
        let canvas = every_kind(count, [ImageId(0), ImageId(1)]);
        gpu.record(|now| renderer.draw(now, &canvas, &images, &target))
            .expect("drawn");
        gpu.wait_idle();
        let calls = refusals::take_calls();
        let buffers = calls
            .iter()
            .filter(|call| **call == "newBufferWithLength:options:");
        buffers.count()
    });
    assert_eq!(made, [1, 1, 0]);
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

/// An answer that came too soon would pass for drawn a frame that may still fail.
#[test]
fn a_frame_is_said_to_be_ended_only_once_the_gpu_has_ended_it() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("ended", SIZE, SIZE, FORMAT);
    let mut frame = gpu.begin();
    renderer
        .draw(&mut frame, &filled(RED), &[], &target)
        .expect("drawn");
    assert_eq!(frame.ended(), Poll::Pending, "it is not committed");
    gpu.submit(frame);
    // It fails the test if the frame is not said to be ended then.
    gpu.wait_idle();
}

/// The first frame of a renderer never committed: the next one takes the memory that it held.
#[test]
fn a_frame_never_committed_gives_back_what_it_held() {
    let gpu = Bare::through(refusals::stand_in);
    let mut renderer = gpu.renderer(SCENE_FORMAT).expect("made");
    let draw = |renderer: &mut Renderer, color| {
        let target = gpu.target("abandoned", SIZE, SIZE, SCENE_FORMAT);
        // The target's own frame, after the one abandoned, is finished: the renderer hears of it.
        gpu.wait_idle();
        let mut frame = gpu.begin();
        renderer
            .draw(&mut frame, &filled(color), &[], &target)
            .expect("drawn");
        (frame, target)
    };
    let (frame, _target) = draw(&mut renderer, RED);
    renderer.abandon(frame);
    let view = "newTextureViewWithPixelFormat:";
    assert_eq!(
        refusals::left(|name| name == view),
        [""; 0],
        "the view of its target goes with it"
    );
    refusals::take_calls();
    let (frame, target) = draw(&mut renderer, BLUE);
    gpu.submit(frame);
    let bytes = gpu.read_bytes_of(&target);
    assert_eq!(bytes[..4], [0, 0, 255, 255]);
    assert_eq!(
        refusals::take_calls(),
        [view, "renderCommandEncoderWithDescriptor:"],
        "the memory held before, used again"
    );
}

/// Two frames recorded, then the first dropped: the second draws whole without it.
#[test]
fn a_frame_recorded_after_one_never_committed_draws_without_it() {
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
fn each_call_refused_as_a_renderer_is_made_comes_out_as_an_error_and_leaks_nothing() {
    let gpu = Bare::through(refusals::stand_in);
    drop(gpu.renderer(FORMAT).expect("made"));
    assert_eq!(
        refusals::left(|_| true),
        [""; 0],
        "all goes with the renderer"
    );
    let calls = refusals::take_calls();
    assert_eq!(
        calls,
        [
            "newLibraryWithData:error:",
            "newRenderPipelineStateWithDescriptor:error:",
            "newSamplerStateWithDescriptor:",
            "newTextureWithDescriptor:"
        ]
    );
    for (through, name) in calls.iter().enumerate() {
        refusals::refuse_after(through);
        let made = gpu.renderer(FORMAT);
        refusals::refuse_none();
        let Err(error) = made else {
            panic!("{name}, call {through}, refused, and a renderer made");
        };
        assert!(refusals::says(&error, name), "{name}: {error:?}");
        assert_eq!(refusals::left(|_| true), [""; 0], "{name}: left behind");
    }
}

#[test]
fn each_call_refused_as_a_canvas_is_drawn_comes_out_as_an_error_and_the_next_draw_is_whole() {
    let gpu = Bare::through(refusals::stand_in);
    let scene = Scene::new(&gpu);
    // A renderer's first draw, then one that makes the pipeline of windows, and a slot grown to
    // hold more items.
    let first = Scene::small(false);
    let mut second = Scene::small(true);
    scene::draw_every_kind(&mut second, 1000, [ImageId(0), ImageId(1)]);
    let draws = [(&first, 0), (&second, 2)];
    let mut renderer = gpu.renderer(SCENE_FORMAT).expect("made");
    refusals::take_calls();
    let reference = draws.map(|(canvas, images)| {
        let bytes = scene.draw(&mut renderer, canvas, images).expect("drawn");
        (bytes, refusals::take_calls())
    });
    drop(renderer);
    let every_draw = [
        "newBufferWithLength:options:",
        "newTextureViewWithPixelFormat:",
        "renderCommandEncoderWithDescriptor:",
    ];
    assert_eq!(reference[0].1, every_draw);
    assert_eq!(
        reference[1].1,
        [
            &["newRenderPipelineStateWithDescriptor:error:"][..],
            &every_draw
        ]
        .concat()
    );
    for (draw, (_, calls)) in reference.iter().enumerate() {
        for (through, name) in calls.iter().enumerate() {
            let mut renderer = gpu.renderer(SCENE_FORMAT).expect("made");
            for (canvas, images) in &draws[..draw] {
                scene.draw(&mut renderer, canvas, *images).expect("drawn");
            }
            let (canvas, images) = draws[draw];
            refusals::refuse_after(through);
            let drawn = scene.draw(&mut renderer, canvas, images);
            refusals::refuse_none();
            let Err(error) = drawn else {
                panic!("{name}, call {through}, refused, and a canvas drawn");
            };
            assert!(refusals::says(&error, name), "{name}: {error:?}");
            let again = scene.draw(&mut renderer, canvas, images).expect("drawn");
            assert!(again == reference[draw].0, "{name}: drawn otherwise");
            drop(renderer);
            assert_eq!(refusals::left(|_| true), [""; 0], "{name}: left behind");
        }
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

/// The items of a GPU with a memory of its own lie in managed buffers, which a shared one's do not:
/// the images are the same, the store growing, then written again.
#[test]
fn a_gpu_with_a_memory_of_its_own_reads_the_same_items() {
    let gpu = Bare::through(refusals::stand_in);
    let counts = [600, 1500, 300];
    let drawn = |own, expected| {
        refusals::claim_own_memory(own);
        let (_, bytes, _) = now(drawn_bytes(&gpu, TextureFormat::Rgba8Unorm, &counts));
        assert_eq!(refusals::reached(), Some(expected));
        bytes
    };
    let managed = drawn(true, MTLResourceOptions::StorageModeManaged);
    if !gpu.device().hasUnifiedMemory() {
        eprintln!("skipped: the GPU has a memory of its own, and no other to compare with");
        return;
    }
    let shared = drawn(false, MTLResourceOptions::StorageModeShared);
    assert!(managed == shared, "the images differ");
}

/// The contract's way to draw into a window: a layer left at its defaults, its format among them.
/// Nothing reads the image back, which such a texture does not allow: the validation, and the frame's
/// end, say whether it was drawn.
#[test]
fn a_texture_of_a_window_s_layer_is_drawn_into() {
    draw_into_a_layer(&Bare::new(), TextureFormat::Bgra8Unorm, true, |_| {});
}

/// What Metal makes of the view depends on the GPU: the renderer refuses first, on every one.
#[test]
#[should_panic(expected = "it is to be made with MTLTextureUsagePixelFormatView")]
fn a_texture_for_drawing_alone_of_an_srgb_layer_is_refused() {
    let gpu = Bare::new();
    draw_into_a_layer(&gpu, TextureFormat::Bgra8UnormSrgb, true, |_| {});
}

/// A layer of an sRGB format whose textures are for every use is drawn into through their views.
#[test]
fn a_texture_for_every_use_of_an_srgb_layer_is_drawn_into() {
    let gpu = Bare::new();
    let format = TextureFormat::Bgra8UnormSrgb;
    let own = gpu.target("own", SIZE, SIZE, format);
    let mut renderer = gpu.renderer(format).expect("made");
    gpu.record(|frame| renderer.draw(frame, &filled(BLUE), &[], &own))
        .expect("drawn");
    let expected = gpu.read_bytes(&own).pixels;
    draw_into_a_layer(&gpu, format, false, |target| {
        assert!(gpu.read_bytes(target).pixels == expected, "drawn otherwise");
    });
}

/// Fills with blue the first texture of a window's layer of `format`, [made](Bare::drawable)
/// `for_drawing_alone` or not, then gives it to `look`, once the GPU has finished.
fn draw_into_a_layer(
    gpu: &Bare,
    format: TextureFormat,
    for_drawing_alone: bool,
    look: impl FnOnce(&Texture),
) {
    let mut renderer = gpu.renderer(format).expect("made");
    let (target, _drawable) = gpu.drawable([SIZE, SIZE], format, for_drawing_alone);
    gpu.record(|frame| renderer.draw(frame, &filled(BLUE), &[], &target))
        .expect("drawn");
    gpu.wait_idle();
    look(&target);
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

#[test]
fn every_kind_of_item_shows_as_in_the_references() {
    now(canvas::every_kind_of_item_shows_as_in_its_references(
        Bare::new(),
    ));
}
