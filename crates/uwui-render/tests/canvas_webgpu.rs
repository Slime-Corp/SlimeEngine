//! The canvas drawn with the browser's WebGPU itself: the tests of `canvas/mod.rs`, which run on
//! every graphics interface, and what the contract of `uwui_render::webgpu` says beside them: a
//! frame keeps its own content, whether those before it are submitted or not; a steady frame makes
//! nothing; a target that holds nothing to keep is cleared; the draws in flight are bounded; a frame
//! never submitted gives back what it held; what the browser refuses, each object in turn, comes
//! out of a later draw as an error, leaks nothing, and leaves a renderer that draws or that keeps
//! saying it; a device lost, or that gives too little, and what is not the object that it should be,
//! come out as errors. Its image of every kind of item is the one that the native paths draw, within
//! one step of 8 bits a channel.
//!
//! Runs in a browser, on a bare device of its adapter (`common/on_webgpu.rs`): `scripts/check.sh
//! web`. An error that the browser tells a device alone fails the test that caused it. None is
//! skipped: an adapter that lacks what a test needs fails it.
#![cfg(target_family = "wasm")]

#[macro_use]
mod canvas;
#[path = "common/images.rs"]
mod images;
#[path = "common/on_webgpu.rs"]
mod interface;
#[path = "common/scene.rs"]
mod scene;
#[expect(dead_code, reason = "a canvas alone writes into no texture")]
#[path = "common/stand_in.rs"]
mod stand_in;

use canvas::{FORMAT, Setup, drawn_bytes, pixel, shape};
use images::f16s;
use interface::{Bare, Renderer, Texture, TextureFormat, TextureView, view};
use scene::{BLUE, GREY, RED, SIZE, every_kind};
use slime_color::LinearColor;
use stand_in::StandIn;
use uwui_render::Error;
use uwui_render::canvas::{
    Canvas, CanvasBox, CanvasWindow, ImageId, ImageKind, ImagePart, ImageQuad, MAX_CANVAS_ITEMS,
    PixelRect,
};
use uwui_render::webgpu::{CanvasRenderer, MAX_DRAWS_IN_FLIGHT, Target};
use wasm_bindgen::prelude::*;

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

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

/// A small canvas within a window, whose pipeline is made at its first draw.
fn windowed() -> Canvas {
    let mut canvas = Canvas::new();
    canvas.draw_window(&CanvasWindow {
        rect: PixelRect::new(8.0, 8.0, 48.0, 48.0),
        radii: [6.0; 4],
        background: GREY,
        shadows: &[],
        bounds: WHOLE,
    });
    canvas.draw_box(&shape(PixelRect::new(16.0, 16.0, 20.0, 20.0)));
    canvas
}

/// Images of coverage and of colors.
fn images(gpu: &Bare) -> [TextureView; 2] {
    let coverage = gpu.texture("coverage", 2, 1, TextureFormat::R8Unorm, &[0, 255]);
    let format = TextureFormat::Rgba8UnormSrgb;
    let colors = gpu.texture("colors", 1, 1, format, &[90, 160, 30, 200]);
    [view(&coverage), view(&colors)]
}

/// Whether the middle of `target` holds `color`.
async fn holds(gpu: &Bare, target: &Texture, color: LinearColor) -> bool {
    let image = gpu.read_floats(target).await;
    pixel(&image, (32, 32))[..3] == [color.r, color.g, color.b]
}

/// Without this, an error that no one hears would pass for a browser that has nothing to say.
async fn an_error_that_a_device_alone_is_told_fails_its_test() {
    Bare::new().await.target("empty", 0, 0, FORMAT);
}

async fn frames_recorded_before_the_first_is_submitted_keep_their_own_content() {
    let Setup { gpu, mut renderer } = Setup::on(Bare::new().await);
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
        assert!(holds(&gpu, target, *color).await);
    }
}

/// A frame submitted is finished, whatever the GPU has read of it: the next one writes its memory.
async fn frames_submitted_one_after_the_other_keep_their_own_content_in_the_same_memory() {
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let targets = [(); 8].map(|()| gpu.target("own", SIZE, SIZE, FORMAT));
    let colors = [RED, BLUE, GREY, LinearColor::WHITE];
    let mut live = 0;
    for (index, (color, target)) in colors.iter().cycle().zip(&targets).enumerate() {
        gpu.record(|frame| renderer.draw(frame, &filled(*color), &[], target))
            .expect("drawn");
        if index == 0 {
            live = made.live();
        }
    }
    assert_eq!(made.live(), live, "one slot is enough");
    for (color, target) in colors.iter().cycle().zip(&targets) {
        assert!(holds(&gpu, target, *color).await);
    }
}

/// Four draws, each over the ones before: two in one encoder of a frame, one in another, and one in
/// the frame after it.
async fn draws_into_one_target_lie_over_each_other_in_one_encoder_or_several() {
    let Setup { gpu, mut renderer } = Setup::on(Bare::new().await);
    let target = gpu.target("over", SIZE, SIZE, FORMAT);
    let strip = |color, x| {
        let mut canvas = Canvas::new();
        canvas.draw_box(&CanvasBox {
            fill: color,
            ..shape(PixelRect::new(x, 0.0, 64.0 - x, 64.0))
        });
        canvas
    };
    let mut first = gpu.begin();
    for (color, x) in [(RED, 0.0), (BLUE, 16.0)] {
        renderer
            .draw(&mut first, &strip(color, x), &[], &target)
            .expect("drawn");
    }
    let mut second = gpu.begin();
    second.context.frame = first.context.frame;
    renderer
        .draw(&mut second, &strip(GREY, 32.0), &[], &target)
        .expect("drawn");
    let mut third = gpu.begin();
    renderer
        .draw(&mut third, &strip(LinearColor::WHITE, 48.0), &[], &target)
        .expect("drawn");
    for recording in [first, second, third] {
        gpu.submit(recording);
    }
    let image = gpu.read_floats(&target).await;
    for (x, color) in [(8, RED), (24, BLUE), (40, GREY), (56, LinearColor::WHITE)] {
        let [r, g, b, _] = pixel(&image, (x, 32));
        assert_eq!([r, g, b], [color.r, color.g, color.b], "{x}");
    }
}

/// What a target holds goes where its host says that it holds nothing to keep, under a canvas that
/// fills a half of it, and under one that draws nothing; a window's color stands in for the black.
async fn a_fresh_target_is_cleared_by_the_pass_that_draws() {
    let Setup { gpu, mut renderer } = Setup::on(Bare::new().await);
    let mut half = Canvas::new();
    half.draw_box(&shape(PixelRect::new(0.0, 0.0, 32.0, 64.0)));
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
        let image = gpu.read_floats(&target).await;
        assert_eq!(pixel(&image, (16, 32)), left);
        assert_eq!(pixel(&image, (48, 32)), right);
    }
}

/// With two frames in flight, as a host that submits a frame once the next is recorded: once each
/// slot has grown, a draw makes the view of its target alone.
async fn a_steady_frame_makes_no_buffer_no_texture_and_no_bind_group() {
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let images = images(&gpu);
    let target = gpu.target("steady", SIZE, SIZE, FORMAT);
    let mut earlier = None;
    let mut timed = 0;
    for frame in 0..24 {
        if frame == 12 {
            let calls = made.calls();
            assert!(calls.contains("createBuffer"), "{calls}");
        }
        // Frames of 300 to 700 items, in no order, as an interface's are.
        let canvas = every_kind(300 + frame * 170 % 400, [ImageId(0), ImageId(1)]);
        let mut now = gpu.begin();
        let stats = renderer
            .draw(&mut now, &canvas, &[&images[0], &images[1]], &target)
            .expect("drawn");
        timed += u32::from(stats.gpu_time.is_some());
        if let Some(earlier) = earlier.replace(now) {
            gpu.submit(earlier);
        }
        gpu.wait_idle().await;
    }
    gpu.submit(earlier.expect("the last frame"));
    assert_eq!(made.calls(), "", "called by a steady frame");
    assert!(timed > 12, "{timed} frames of 24 know a time");
}

async fn the_draws_in_flight_are_bounded_and_go_on_once_their_frame_is_submitted() {
    let Setup { gpu, mut renderer } = Setup::on(Bare::new().await);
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
    gpu.record(|frame| renderer.draw(frame, &filled(BLUE), &[], &target))
        .expect("drawn again");
    assert!(holds(&gpu, &target, BLUE).await);
}

/// Two frames recorded, then the first dropped: the second draws whole, and a third takes the
/// memory that the first held.
async fn a_frame_never_submitted_gives_back_what_it_held_and_the_next_draws_without_it() {
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut renderer = gpu.renderer(FORMAT).expect("made");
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
    renderer.0.abandon(first.context.frame);
    made.calls();
    let third = draw(&mut renderer, GREY, &targets[2]);
    assert_eq!(made.calls(), "", "the memory of the first is used again");
    gpu.submit(second);
    gpu.submit(third);
    for (target, color) in targets[1..].iter().zip([BLUE, GREY]) {
        assert!(holds(&gpu, target, color).await);
    }
}

/// The renderer dropped as soon as its last frame is submitted: the frame is drawn whole, and
/// nothing is left behind.
async fn a_renderer_dropped_gives_its_memory_back_once_the_gpu_has_read_it() {
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let target = gpu.target("last", SIZE, SIZE, FORMAT);
    let kept = made.live();
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    gpu.record(|frame| renderer.draw(frame, &windowed(), &[], &target))
        .expect("drawn");
    assert!(made.live() > kept);
    drop(renderer);
    assert_eq!(made.live(), kept);
    let image = gpu.read_floats(&target).await;
    assert_eq!(pixel(&image, (20, 20)), [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(pixel(&image, (50, 50)), [0.5, 0.5, 0.5, 1.0]);
}

/// Renderers made, drawn with and dropped while their device lives, as a host makes one for each
/// window: the browser takes back all that they made.
async fn renderers_dropped_are_not_kept_by_their_device() {
    let gpu = Bare::new().await;
    let target = gpu.target("kept", SIZE, SIZE, FORMAT);
    let images = images(&gpu);
    let made = StandIn::new(&gpu.device());
    for _ in 0..5 {
        let mut renderer = gpu.renderer(FORMAT).expect("made");
        for _ in 0..3 {
            let mut canvas = windowed();
            scene::draw_every_kind(&mut canvas, 100, [ImageId(0), ImageId(1)]);
            gpu.record(|frame| renderer.draw(frame, &canvas, &[&images[0], &images[1]], &target))
                .expect("drawn");
            gpu.wait_idle().await;
        }
    }
    assert!(made.calls().contains("createRenderPipeline"));
    assert_eq!(made.uncollected().await, "", "made and still kept");
}

/// What one canvas alone asked for, of more than a mebibyte, is not kept for the small ones after it.
async fn memory_grown_for_one_canvas_is_given_back() {
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let target = gpu.target("burst", SIZE, SIZE, FORMAT);
    let mut burst = Canvas::new();
    for _ in 0..20_000 {
        burst.draw_box(&shape(PixelRect::new(0.0, 0.0, 1.0, 1.0)));
    }
    let mut calls = |canvas: &Canvas| {
        gpu.record(|frame| renderer.draw(frame, canvas, &[], &target))
            .expect("drawn");
        made.calls()
    };
    calls(&burst);
    let small = filled(RED);
    let again = calls(&small);
    assert!(again.contains("createBuffer"), "made again, smaller");
    assert_eq!(calls(&small), "", "and kept");
    assert!(holds(&gpu, &target, RED).await);
}

/// Whether `error` is what the browser says of an object that it refused: for want of memory where
/// `memory`, else for its description.
fn told(error: &Error, memory: bool) -> bool {
    match error {
        Error::OutOfMemory { .. } => memory,
        Error::Pipeline { message, .. } | Error::Refused { message, .. } => {
            !memory && !message.is_empty()
        }
        _ => false,
    }
}

async fn each_object_refused_as_a_renderer_is_made_comes_out_of_its_draws_and_leaks_nothing() {
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let target = gpu.target("refused", SIZE, SIZE, FORMAT);
    let kept = made.live();
    made.calls();
    drop(gpu.renderer(FORMAT).expect("made"));
    assert_eq!(made.live(), kept, "all is destroyed with the renderer");
    let calls = made.calls();
    // What times the passes is made last, and is not needed to draw.
    let (needed, timing) = calls
        .split_once(" createQuerySet ")
        .expect("the passes are timed");
    assert!(needed.contains("createRenderPipeline"), "{calls}");
    assert_eq!(timing, "createBuffer");
    let needed: Vec<_> = needed.split(' ').collect();
    for memory in [false, true] {
        for (through, name) in needed.iter().enumerate() {
            made.refuse(through, memory);
            let mut renderer = gpu.renderer(FORMAT).expect("not known yet");
            gpu.wait_idle().await;
            for _ in 0..2 {
                let error = gpu
                    .record(|frame| renderer.draw(frame, &filled(RED), &[], &target))
                    .expect_err(name);
                let pipeline = matches!(error, Error::Pipeline { .. });
                assert!(
                    told(&error, memory) && pipeline != memory,
                    "{name}: {error:?}"
                );
            }
            drop(renderer);
            assert_eq!(made.live(), kept, "{name}: left behind");
        }
    }
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    gpu.record(|frame| renderer.draw(frame, &filled(RED), &[], &target))
        .expect("drawn");
    assert!(holds(&gpu, &target, RED).await);
    drop(renderer);
    // Whether the browser throws at a type of query that it does not know, or refuses later, before
    // a draw or after the first.
    for (memory, at_once) in [(false, false), (false, true), (true, false), (true, true)] {
        for through in needed.len()..needed.len() + 2 {
            made.refuse(through, memory);
            let mut renderer = gpu.renderer(FORMAT).expect("not needed");
            if at_once {
                gpu.record(|frame| renderer.draw(frame, &filled(BLUE), &[], &target))
                    .expect("not known yet");
                // Refused as it is submitted, where the browser refuses what times it.
                gpu.heard().await;
            }
            // Memory runs out by the test's word alone: what is there times the first draw.
            let timed = at_once && memory;
            for color in [BLUE, GREY, RED] {
                gpu.wait_idle().await;
                let stats = gpu
                    .record(|frame| renderer.draw(frame, &filled(color), &[], &target))
                    .expect("drawn untimed");
                assert!(timed || stats.gpu_time.is_none(), "{:?}", stats.gpu_time);
                assert!(holds(&gpu, &target, color).await);
            }
            drop(renderer);
            assert_eq!(made.live(), kept, "{through}: left behind");
        }
    }
}

/// A slot made, then one grown: what the browser refuses of it is told once, and the next draw
/// makes it again. The frame drawn meanwhile is refused as it is submitted, which the device alone
/// is told.
async fn each_object_refused_for_a_draw_comes_out_of_the_next_and_the_one_after_is_whole() {
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut large = filled(GREY);
    scene::draw_every_kind(&mut large, 1000, [ImageId(0), ImageId(0)]);
    large.draw_box(&shape(WHOLE));
    let image = &images(&gpu)[0];
    let target = gpu.target("refused", SIZE, SIZE, FORMAT);
    let kept = made.live();
    for memory in [false, true] {
        for grown in [false, true] {
            for through in 0..3 {
                let mut renderer = gpu.renderer(FORMAT).expect("made");
                let mut draw = |canvas: &Canvas| {
                    gpu.record(|frame| renderer.draw(frame, canvas, &[image], &target))
                };
                if grown {
                    draw(&filled(RED)).expect("drawn");
                }
                let canvas = if grown { &large } else { &filled(BLUE) };
                made.calls();
                made.refuse(through, memory);
                draw(canvas).expect("not known yet");
                let calls = made.calls();
                assert!(
                    calls.starts_with("createBuffer createBindGroup createBuffer"),
                    "{calls}"
                );
                assert_ne!(gpu.heard().await, "", "{calls}: the frame is refused");
                let error = draw(canvas).expect_err("known now");
                assert!(told(&error, memory), "{calls}, {through}: {error:?}");
                draw(canvas).expect("drawn");
                assert!(holds(&gpu, &target, BLUE).await);
                drop(renderer);
                assert_eq!(made.live(), kept, "{calls}, {through}: left behind");
            }
        }
    }
}

async fn a_pipeline_of_windows_refused_comes_out_of_the_canvases_that_draw_one_alone() {
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let target = gpu.target("windows", SIZE, SIZE, FORMAT);
    for memory in [false, true] {
        let mut renderer = gpu.renderer(FORMAT).expect("made");
        let mut draw =
            |canvas: &Canvas| gpu.record(|frame| renderer.draw(frame, canvas, &[], &target));
        draw(&filled(BLUE)).expect("drawn");
        made.calls();
        made.refuse(0, memory);
        draw(&windowed()).expect("not known yet");
        assert_eq!(made.calls(), "createRenderPipeline");
        assert_ne!(gpu.heard().await, "", "the frame is refused");
        for _ in 0..2 {
            let error = draw(&windowed()).expect_err("known now");
            assert!(told(&error, memory), "{error:?}");
            draw(&filled(RED)).expect("drawn");
        }
        assert!(holds(&gpu, &target, RED).await);
    }
}

/// Destroyed, a device says that it is lost once the page has turned. What was recorded in the turn
/// before, as by a renderer made on the lost device, draws nothing; then every draw says it, and a
/// renderer on another device draws again.
async fn a_device_lost_comes_out_of_every_draw_and_a_new_renderer_draws_on_another() {
    let mut setup = Setup::on(Bare::new().await);
    let target = setup.target("lost");
    let canvas = filled(RED);
    setup
        .draw_into(&canvas, &[], &target)
        .expect("drawn before the loss");
    let lost = setup.gpu.lose();
    let stats = setup
        .draw_into(&canvas, &[], &target)
        .expect("not known yet");
    assert_eq!((stats.items, stats.draws), (1, 1), "recorded as before");
    let mut made_after = setup.gpu.renderer(FORMAT).expect("not known yet");
    lost.await;
    for renderer in [&mut setup.renderer, &mut made_after] {
        for _ in 0..2 {
            let error = setup
                .gpu
                .record(|frame| renderer.draw(frame, &canvas, &[], &target))
                .expect_err("lost");
            assert!(matches!(error, Error::DeviceLost), "{error:?}");
        }
    }
    let mut again = Setup::on(Bare::new().await);
    let image = again.draw(&canvas, &[]).await;
    assert_eq!(pixel(&image, (32, 32))[..3], [1.0, 0.0, 0.0]);
}

/// The limits that every device of core WebGPU has hold the largest canvas; nothing times its
/// passes.
async fn a_device_opened_with_nothing_asked_draws_the_largest_canvas() {
    let gpu = Bare::opened("core", false).await;
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let mut canvas = Canvas::new();
    for _ in 1..MAX_CANVAS_ITEMS {
        canvas.draw_box(&shape(PixelRect::new(0.0, 0.0, 1.0, 1.0)));
    }
    canvas.draw_box(&CanvasBox {
        fill: RED,
        ..shape(WHOLE)
    });
    let target = gpu.target("full", SIZE, SIZE, FORMAT);
    for _ in 0..3 {
        let stats = gpu
            .record(|frame| renderer.draw(frame, &canvas, &[], &target))
            .expect("drawn");
        assert_eq!((stats.items, stats.gpu_time), (MAX_CANVAS_ITEMS, None));
        gpu.wait_idle().await;
    }
    assert!(holds(&gpu, &target, RED).await);
}

/// By the renderer, where the device says that it gives that stage none; else by the browser, for the
/// shader asks for what the level lacks, whatever its limits.
async fn a_device_of_the_compatibility_level_is_refused() {
    let gpu = Bare::opened("compatibility", false).await;
    let Err(Error::Refused { message, .. }) = gpu.renderer(FORMAT) else {
        panic!("a renderer made on a device of the compatibility level");
    };
    assert!(
        message.contains("the canvas needs core WebGPU"),
        "{message}"
    );
    let gpu = Bare::opened("compatibility", true).await;
    let mut renderer = gpu.renderer(FORMAT).expect("not known yet");
    let target = gpu.target("compatibility", SIZE, SIZE, FORMAT);
    gpu.wait_idle().await;
    let error = gpu
        .record(|frame| renderer.draw(frame, &filled(RED), &[], &target))
        .expect_err("known now");
    assert!(matches!(error, Error::Pipeline { .. }), "{error:?}");
}

/// A host casts its objects as it likes: one that is not what it is said to be is an error, and the
/// renderer draws on.
async fn what_is_not_the_object_that_it_should_be_is_refused_and_the_next_draw_is_whole() {
    let Setup { gpu, mut renderer } = Setup::on(Bare::new().await);
    let refused = |error| matches!(error, Error::Refused { .. });
    let target = gpu.target("right", SIZE, SIZE, FORMAT);
    let image = &images(&gpu)[1];
    let mut canvas = filled(RED);
    canvas.draw_image(&ImageQuad {
        rect: PixelRect::new(0.0, 0.0, 8.0, 8.0),
        image: ImageId(0),
        part: ImagePart::WHOLE,
        kind: ImageKind::Color,
        color: LinearColor::WHITE,
        clip: None,
    });
    for wrong in [
        JsValue::NULL,
        JsValue::from_str("wrong"),
        JsValue::from(js_sys::Object::new()),
    ] {
        let made = CanvasRenderer::new(wrong.unchecked_ref(), FORMAT.target());
        assert!(refused(made.err().expect("no device")), "{wrong:?}");
        let mut frame = gpu.begin();
        let encoder = frame.context.encoder.clone();
        frame.context.encoder = wrong.clone().unchecked_into();
        let error = renderer.draw(&mut frame, &canvas, &[image], &target);
        assert!(refused(error.expect_err("no encoder")), "{wrong:?}");
        frame.context.encoder = encoder;
        let view: TextureView = wrong.clone().unchecked_into();
        let error = renderer.draw(&mut frame, &canvas, &[&view], &target);
        assert!(refused(error.expect_err("no image")), "{wrong:?}");
        let target_of_nothing = Target {
            texture: wrong.clone().unchecked_into(),
            fresh: false,
        };
        let error = renderer.0.draw(
            &frame.context,
            &canvas,
            std::slice::from_ref(image),
            &target_of_nothing,
        );
        assert!(refused(error.expect_err("no target")), "{wrong:?}");
        renderer
            .draw(&mut frame, &canvas, &[image], &target)
            .expect("drawn");
        gpu.submit(frame);
        assert!(holds(&gpu, &target, RED).await);
    }
}

async fn a_target_larger_than_the_device_draws_into_is_refused() {
    let Setup { gpu, mut renderer } = Setup::on(Bare::new().await);
    // The browser refuses to make it, and its object says what was asked.
    let target = gpu.target("large", 1 << 20, 1, FORMAT);
    assert_ne!(gpu.heard().await, "");
    let error = gpu
        .record(|frame| renderer.draw(frame, &filled(RED), &[], &target))
        .expect_err("too large");
    assert!(matches!(error, Error::Refused { .. }), "{error:?}");
}

async fn an_empty_target_is_refused() {
    let mut setup = Setup::on(Bare::new().await);
    let target = setup.gpu.target("empty", 0, SIZE, FORMAT);
    let _ = setup.draw_into(&filled(RED), &[], &target);
}

async fn a_frame_that_is_finished_is_refused() {
    let Setup { gpu, mut renderer } = Setup::on(Bare::new().await);
    let target = gpu.target("finished", SIZE, SIZE, FORMAT);
    let mut frame = gpu.begin();
    frame.context.finished = 1;
    let _ = renderer.draw(&mut frame, &filled(RED), &[], &target);
}

/// Every kind of item, 1500 boxes laid over each other among them, against the image that lavapipe
/// draws (`canvas_both.rs`). In floats, which no item's mixing rounds: in a target of 8 bits, each
/// driver rounds at every item, and SwiftShader ends up to 3 steps from lavapipe, whatever draws
/// with it.
async fn every_kind_of_item_shows_as_lavapipe_draws_it_within_a_step_of_8_bits() {
    let gpu = Bare::new().await;
    let (_, drawn, _) = drawn_bytes(&gpu, TextureFormat::Rgba16Float, &[1500]).await;
    let reference = include_bytes!("reference/every_kind.bin");
    assert_eq!(drawn.len(), reference.len());
    let largest = f16s(&drawn)
        .into_iter()
        .zip(f16s(reference))
        .map(|(channel, expected)| (channel - expected).abs())
        .map(|gap| if gap.is_nan() { f32::INFINITY } else { gap })
        .fold(0.0, f32::max);
    assert!(largest <= 1.0 / 255.0, "a channel is {largest} of 1 away");
}

async fn a_canvas_reads_the_last_of_its_images_whatever_their_number() {
    let gpu = Bare::new().await;
    let images = images(&gpu);
    let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
    let mut last = async |count: u32| {
        let mut canvas = Canvas::new();
        canvas.draw_image(&ImageQuad {
            rect: WHOLE,
            image: ImageId(count - 1),
            part: ImagePart::WHOLE,
            kind: ImageKind::Color,
            color: LinearColor::WHITE,
            clip: None,
        });
        // The images go by twos: an even count ends with the one of colors.
        let given: Vec<_> = images.iter().cycle().take(count as usize).collect();
        let target = gpu.target("last", SIZE, SIZE, TextureFormat::Rgba8Unorm);
        gpu.record(|frame| renderer.draw(frame, &canvas, &given, &target))
            .expect("drawn");
        gpu.read_bytes_of(&target).await
    };
    let two = last(2).await;
    assert_ne!(two[..4], [0, 0, 0, 255], "the image shows");
    for count in [4, 8] {
        assert!(last(count).await == two, "{count} images");
    }
}

async fn a_target_whose_bytes_go_from_blue_to_red_holds_the_same_colors() {
    let gpu = Bare::new().await;
    for (blue, red) in [
        (TextureFormat::Bgra8UnormSrgb, TextureFormat::Rgba8UnormSrgb),
        (TextureFormat::Bgra8Unorm, TextureFormat::Rgba8Unorm),
    ] {
        let (_, mut blue_first, _) = drawn_bytes(&gpu, blue, &[600]).await;
        for pixel in blue_first.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        let (_, red_first, _) = drawn_bytes(&gpu, red, &[600]).await;
        assert!(
            blue_first == red_first,
            "the images of {blue:?} and {red:?} differ"
        );
    }
}

tests! {
    #[should_panic(expected = "the browser told the device")]
    an_error_that_a_device_alone_is_told_fails_its_test,
    frames_recorded_before_the_first_is_submitted_keep_their_own_content,
    frames_submitted_one_after_the_other_keep_their_own_content_in_the_same_memory,
    draws_into_one_target_lie_over_each_other_in_one_encoder_or_several,
    a_fresh_target_is_cleared_by_the_pass_that_draws,
    a_steady_frame_makes_no_buffer_no_texture_and_no_bind_group,
    the_draws_in_flight_are_bounded_and_go_on_once_their_frame_is_submitted,
    a_frame_never_submitted_gives_back_what_it_held_and_the_next_draws_without_it,
    a_renderer_dropped_gives_its_memory_back_once_the_gpu_has_read_it,
    renderers_dropped_are_not_kept_by_their_device,
    memory_grown_for_one_canvas_is_given_back,
    each_object_refused_as_a_renderer_is_made_comes_out_of_its_draws_and_leaks_nothing,
    each_object_refused_for_a_draw_comes_out_of_the_next_and_the_one_after_is_whole,
    a_pipeline_of_windows_refused_comes_out_of_the_canvases_that_draw_one_alone,
    a_device_lost_comes_out_of_every_draw_and_a_new_renderer_draws_on_another,
    a_device_opened_with_nothing_asked_draws_the_largest_canvas,
    a_device_of_the_compatibility_level_is_refused,
    what_is_not_the_object_that_it_should_be_is_refused_and_the_next_draw_is_whole,
    a_target_larger_than_the_device_draws_into_is_refused,
    #[should_panic(expected = "a canvas is drawn into a target that holds no pixel")]
    an_empty_target_is_refused,
    #[should_panic(expected = "a canvas is drawn in the frame 1, which the GPU has finished")]
    a_frame_that_is_finished_is_refused,
    every_kind_of_item_shows_as_lavapipe_draws_it_within_a_step_of_8_bits,
    a_canvas_reads_the_last_of_its_images_whatever_their_number,
    a_target_whose_bytes_go_from_blue_to_red_holds_the_same_colors,
}
