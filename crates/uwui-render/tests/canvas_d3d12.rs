//! The canvas drawn with Direct3D 12 itself: the tests of `canvas/mod.rs`, which run on every graphics
//! interface, and what the contract of `uwui_render::d3d12` says beside them: frames recorded before
//! the GPU has read the one before each keep their own content; a steady frame makes nothing; the
//! draws in flight are bounded; a frame never submitted gives back what it held; each call of the
//! device's that can be refused, refused in turn, comes out as an error, leaks nothing, and leaves a
//! renderer that draws; a device removed comes out as an error, and a renderer of a new one draws;
//! what a draw reads is copied as far as it was written; a window's buffer is drawn into as DXGI
//! makes it.
//! Runs on a bare Direct3D 12 device of whatever adapter the machine offers, Windows' own renderer on
//! the processor (WARP) where it has no other, under the debug layer (`common/on_d3d12.rs`).
//!
//! What `canvas_vulkan.rs` holds and this file does not: a target larger than the device draws into,
//! since Direct3D makes none, and says its size itself; what a pass waits for, since Direct3D orders
//! by itself the draws of a queue into one target.
#![cfg(windows)]

mod canvas;
#[expect(dead_code, reason = "this file draws no glyph that is copied")]
#[path = "common/commands_d3d12.rs"]
mod commands;
#[path = "common/images.rs"]
mod images;
#[expect(
    dead_code,
    reason = "every window of this file has the color that its target is made for"
)]
#[path = "common/on_d3d12.rs"]
mod interface;
#[path = "common/refusals_d3d12.rs"]
mod refusals;
#[path = "common/scene.rs"]
mod scene;
#[path = "common/stand_in_d3d12.rs"]
mod stand_in;

use canvas::{FORMAT, Setup, drawn_bytes, pixel, shape};
use commands::Command;
use images::now;
use interface::{Bare, Renderer, TextureFormat, TextureView, view};
use scene::{BLUE, GREY, RED, SIZE, every_kind};
use slime_color::LinearColor;
use uwui_render::Error;
use uwui_render::canvas::{
    Canvas, CanvasBox, CanvasWindow, ImageId, ImageKind, ImagePart, ImageQuad, PixelRect,
};
use uwui_render::d3d12::MAX_DRAWS_IN_FLIGHT;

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

/// The debug layer hears what these tests must not do: without this, a layer that is not heard would
/// pass for one that has nothing to say.
#[test]
fn the_debug_layer_hears_a_target_in_another_state() {
    let gpu = Bare::new();
    let target = gpu.target("astray", SIZE, SIZE, FORMAT);
    gpu.clear_in_another_state(&target);
    gpu.wait_idle();
    let heard = gpu.heard();
    assert!(
        heard
            .iter()
            .any(|message| message.contains("RENDER_TARGET") && message.contains("COPY_DEST")),
        "{heard:?}"
    );
}

/// What a shader reads through a table is known as it runs alone: the GPU-based validation hears it.
/// It has spoken once the frame is finished: the other tests wait for no more as they end.
#[test]
fn the_validation_on_the_gpu_hears_an_image_in_another_state() {
    let Setup { gpu, mut renderer } = Setup::new();
    let image = gpu.texture("astray", 1, 1, TextureFormat::Rgba8Unorm, &[255; 4]);
    let target = gpu.target("read", SIZE, SIZE, FORMAT);
    gpu.record(|frame| {
        // As the copy that wrote it left it.
        renderer.draw_as_they_are(frame, &showing(ImageId(0)), &[&view(&image)], &target)
    })
    .expect("drawn");
    gpu.wait_idle();
    let heard = gpu.heard();
    assert!(
        heard.iter().any(
            |message| message.contains("GPU-BASED VALIDATION") && message.contains("COPY_DEST")
        ),
        "{heard:?}"
    );
}

#[test]
fn frames_recorded_before_the_gpu_reads_the_first_keep_their_own_content() {
    let Setup { gpu, mut renderer } = Setup::new();
    let colors = [RED, BLUE, GREY];
    let targets = colors.map(|_| gpu.target("own", SIZE, SIZE, FORMAT));
    // All recorded, then all submitted: a store written again too soon would show in the first.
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

/// Two draws in one command list, the second over the first.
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
fn a_fresh_target_is_cleared_by_the_draw() {
    let Setup { gpu, mut renderer } = Setup::new();
    // Black is another color than the one that the tests' targets are made to be cleared with.
    gpu.take_windows_of_any_color();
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

/// A canvas that shows the whole of `image` over its whole target.
fn showing(image: ImageId) -> Canvas {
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

/// As many images as the first descriptors of a slot name, then as many as the grown ones do, and
/// more than either.
#[test]
fn a_canvas_reads_the_last_of_its_images_whatever_their_number() {
    let gpu = Bare::new();
    let scene = Scene::new(&gpu);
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
        let target = self
            .gpu
            .target("scene", SIZE, SIZE, TextureFormat::Rgba8Unorm);
        let given: Vec<_> = self.images.iter().cycle().take(images).collect();
        self.gpu
            .record(|frame| renderer.draw(frame, canvas, &given, &target))?;
        Ok(self.gpu.read_bytes_of(&target))
    }
}

/// With two frames in flight, as a host that waits for the frame before the last: once each slot has
/// grown, a draw asks whether the device is there, and makes nothing.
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
        // The frame before is submitted once this one is recorded: two are always in flight.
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
    assert_eq!(calls, ["GetDeviceRemovedReason"; 12]);
}

/// The two buffers of a slot grown for one large canvas are made again, once, for the small ones that
/// follow.
#[test]
fn what_one_large_canvas_took_is_given_back_by_the_next_small_one() {
    let gpu = Bare::through(refusals::stand_in);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let scene = Scene::new(&gpu);
    let images = [&scene.images[0], &scene.images[1]];
    let target = gpu.target("burst", SIZE, SIZE, FORMAT);
    let made = [20_000, 200, 100].map(|count| {
        let canvas = every_kind(count, [ImageId(0), ImageId(1)]);
        refusals::take_calls();
        gpu.record(|frame| renderer.draw(frame, &canvas, &images, &target))
            .expect("drawn");
        gpu.wait_idle();
        let calls = refusals::take_calls();
        calls
            .iter()
            .filter(|call| **call == "CreateCommittedResource")
            .count()
    });
    // The first one's buffers are the whole slot's.
    assert_eq!(made[1..], [2, 0]);
}

/// A large canvas, then smaller ones that take its slot: each draw copies the frame's values, its own
/// items and the transforms, whatever the slot holds.
#[test]
fn a_draw_copies_what_it_wrote_and_no_more() {
    let gpu = Bare::new().recorded_through(commands::stand_in);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let target = gpu.target("copied", SIZE, SIZE, FORMAT);
    let copied = [1000, 0, 7].map(|count| {
        let mut canvas = filled(RED);
        for _ in 0..count {
            canvas.draw_box(&shape(WHOLE));
        }
        gpu.record(|frame| renderer.draw(frame, &canvas, &[], &target))
            .expect("drawn");
        gpu.wait_idle();
        let commands = commands::take();
        let [
            Command::Bytes { length, .. },
            Command::Barriers(_),
            Command::Pass,
        ] = commands[..]
        else {
            panic!("a copy, a barrier and a pass, not {commands:?}");
        };
        length
    });
    // An item takes 144 bytes.
    let [large, one, eight] = copied;
    assert_eq!([large - one, eight - one], [1000 * 144, 7 * 144]);
    assert!(one < 4096, "{one}");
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

/// The first frame of a renderer never submitted: the next one takes the memory that it held.
#[test]
fn a_frame_never_submitted_gives_back_what_it_held() {
    let gpu = Bare::through(refusals::stand_in);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let draw = |renderer: &mut Renderer, color| {
        let target = gpu.target("abandoned", SIZE, SIZE, FORMAT);
        let mut frame = gpu.begin();
        renderer
            .draw(&mut frame, &filled(color), &[], &target)
            .expect("drawn");
        (frame, target)
    };
    let (frame, _target) = draw(&mut renderer, RED);
    let held = refusals::live();
    renderer.abandon(frame);
    refusals::take_calls();
    let (frame, target) = draw(&mut renderer, BLUE);
    gpu.submit(frame);
    let image = gpu.read_floats(&target);
    assert_eq!(pixel(&image, (32, 32))[..3], [0.0, 0.0, 1.0]);
    assert_eq!(refusals::live(), held, "the memory held before, used again");
    assert_eq!(refusals::take_calls(), ["GetDeviceRemovedReason"]);
}

/// Two frames recorded, then the first dropped: the second draws whole without it.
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
fn each_call_refused_as_a_renderer_is_made_comes_out_as_an_error_and_leaks_nothing() {
    let gpu = Bare::through(refusals::stand_in);
    drop(gpu.renderer(FORMAT).expect("made"));
    assert_eq!(refusals::live(), 0, "all is destroyed with the renderer");
    let calls = refusals::take_calls();
    assert!(calls.contains(&"CreateRootSignature"), "{calls:?}");
    for result in refusals::RESULTS {
        for (through, name) in calls.iter().enumerate() {
            refusals::refuse_after(through, result);
            let made = gpu.renderer(FORMAT);
            refusals::refuse_none();
            let Err(error) = made else {
                panic!("{name}, call {through}, refused with {result}, and a renderer made");
            };
            assert!(
                refusals::says(&error, name, result),
                "{name}, {result}: {error:?}"
            );
            assert_eq!(refusals::live(), 0, "{name}, {result}: left behind");
        }
    }
}

#[test]
fn each_call_refused_as_a_canvas_is_drawn_comes_out_as_an_error_and_the_next_draw_is_whole() {
    let gpu = Bare::through(refusals::stand_in);
    let scene = Scene::new(&gpu);
    // A renderer's first draw, then one that makes the pipeline of windows, and a slot grown to hold
    // more items and more images.
    let first = Scene::small(false);
    let mut second = Scene::small(true);
    scene::draw_every_kind(&mut second, 1000, [ImageId(0), ImageId(8)]);
    let draws = [(&first, 0), (&second, 9)];
    let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
    refusals::take_calls();
    let reference = draws.map(|(canvas, images)| {
        let bytes = scene.draw(&mut renderer, canvas, images).expect("drawn");
        (bytes, refusals::take_calls())
    });
    drop(renderer);
    assert!(reference[0].1.contains(&"CreateQueryHeap"));
    assert!(reference[1].1.contains(&"CreateGraphicsPipelineState"));
    for (_, calls) in &reference {
        assert!(calls.contains(&"CreateCommittedResource"), "{calls:?}");
        assert!(calls.contains(&"CreateDescriptorHeap"), "{calls:?}");
    }
    for result in refusals::RESULTS {
        for (draw, (_, calls)) in reference.iter().enumerate() {
            for (through, name) in calls.iter().enumerate() {
                let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
                for (canvas, images) in &draws[..draw] {
                    scene.draw(&mut renderer, canvas, *images).expect("drawn");
                }
                let (canvas, images) = draws[draw];
                refusals::refuse_after(through, result);
                let drawn = scene.draw(&mut renderer, canvas, images);
                refusals::refuse_none();
                let Err(error) = drawn else {
                    panic!("{name}, call {through}, refused with {result}, and a canvas drawn");
                };
                assert!(
                    refusals::says(&error, name, result),
                    "{name}, {result}: {error:?}"
                );
                let again = scene.draw(&mut renderer, canvas, images).expect("drawn");
                assert!(
                    again == reference[draw].0,
                    "{name}, {result}: drawn otherwise"
                );
                drop(renderer);
                assert_eq!(refusals::live(), 0, "{name}, {result}: left behind");
            }
        }
    }
}

/// A host's fence reads the end of all frames once the device is removed, which the device may say
/// later.
#[test]
fn a_fence_that_reads_the_end_of_all_frames_is_a_lost_device() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("told", SIZE, SIZE, FORMAT);
    gpu.record(|frame| {
        let finished = std::mem::replace(&mut frame.context.finished, u64::MAX);
        let error = renderer
            .draw(frame, &filled(RED), &[], &target)
            .expect_err("the device is lost");
        assert_eq!(error, Error::DeviceLost);
        frame.context.finished = finished;
    });
}

/// A device removed, a frame of it in flight and another being recorded: the draw says so, even to a
/// host whose fence already reads the end of all frames; no other renderer is made on it; and once
/// it is let go, one of a new device draws.
#[test]
fn a_device_removed_is_an_error_and_a_renderer_of_a_new_one_draws() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("lost", SIZE, SIZE, FORMAT);
    gpu.record(|frame| renderer.draw(frame, &filled(RED), &[], &target))
        .expect("drawn");
    let mut frame = gpu.begin();
    gpu.lose();
    for finished in [frame.context.finished, u64::MAX] {
        frame.context.finished = finished;
        let error = renderer
            .draw(&mut frame, &filled(RED), &[], &target)
            .expect_err("the device is lost");
        assert_eq!(error, Error::DeviceLost);
    }
    let Err(error) = gpu.renderer(FORMAT) else {
        panic!("a renderer is made on a lost device");
    };
    assert_eq!(error, Error::DeviceLost);
    drop((frame, target, renderer, gpu));

    let mut setup = Setup::new();
    let image = now(setup.draw(&filled(BLUE), &[]));
    assert_eq!(pixel(&image, (32, 32))[..3], [0.0, 0.0, 1.0]);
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

#[test]
#[should_panic(expected = "a canvas draws into a texture of two dimensions and one layer that")]
fn a_texture_that_is_no_target_is_refused() {
    let Setup { gpu, mut renderer } = Setup::new();
    let texture = gpu.texture("plain", 1, 1, FORMAT, &[0; 8]);
    gpu.record(|frame| renderer.draw(frame, &filled(RED), &[], &texture))
        .expect("refused before");
}

/// Into a buffer of a window's, as DXGI makes it: the canvas takes it as it is, clears it with the
/// window's color without a warning (#820), and draws what it draws into a texture.
#[test]
fn a_window_s_buffer_is_drawn_into_as_dxgi_makes_it() {
    let gpu = Bare::new();
    let canvas = Scene::small(true);
    for format in [
        TextureFormat::Bgra8Unorm,
        TextureFormat::Rgba8Unorm,
        TextureFormat::Rgba16Float,
    ] {
        let mut renderer = gpu.renderer(format).expect("made");
        let texture = gpu.target("texture", SIZE, SIZE, format);
        let (chain, buffer) = gpu.back_buffer(format);
        for target in [&texture, &buffer] {
            gpu.record(|frame| renderer.draw(frame, &canvas, &[], target))
                .expect("drawn");
        }
        assert!(
            gpu.read_bytes_of(&buffer) == gpu.read_bytes_of(&texture),
            "{format:?}: drawn otherwise"
        );
        gpu.present(&chain, &buffer);
        let heard = gpu.heard();
        assert!(heard.is_empty(), "{format:?}: {heard:?}");
    }
}

#[test]
fn every_kind_of_item_shows_as_in_the_references() {
    let gpu = Bare::new();
    // One of the scenes has a window of its own color.
    gpu.take_windows_of_any_color();
    now(canvas::every_kind_of_item_shows_as_in_its_references(gpu));
}
