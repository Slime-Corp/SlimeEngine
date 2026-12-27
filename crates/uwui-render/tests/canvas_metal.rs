//! The canvas drawn with Metal itself: the tests of `canvas/mod.rs`, which run on every graphics
//! interface, those of `canvas/in_flight.rs`, which run on every one that records into its host's
//! frames, and what the contract of `uwui_render::metal` says beside them: a steady frame allocates
//! nothing; a frame is said to be ended only once the GPU has ended it; one never committed gives back
//! what it held; each call that Metal can refuse, refused in turn, comes out as an error, leaks
//! nothing, and leaves a renderer that draws; a GPU with a memory of its own is given the same items;
//! the textures of a window's layer are drawn into. Runs on the machine's own device
//! (`common/on_metal.rs`), under Metal's validation layer.
#![cfg(target_os = "macos")]

mod canvas;
#[path = "common/images.rs"]
mod images;
#[path = "canvas/in_flight.rs"]
mod in_flight;
#[path = "common/on_metal.rs"]
mod interface;
#[expect(dead_code, reason = "this file copies no glyph")]
#[path = "common/refusals_metal.rs"]
mod refusals;
#[path = "common/scene.rs"]
mod scene;

use std::process::Command;
use std::task::Poll;

use canvas::{FORMAT, Setup, drawn_bytes};
use images::now;
use in_flight::{Scene, filled};
use interface::{Bare, Texture, TextureFormat};
use objc2_metal::{MTLDevice, MTLResourceOptions};
use scene::{BLUE, RED, SIZE};
use uwui_render::canvas::ImageId;
use uwui_render::metal::MAX_DRAWS_IN_FLIGHT;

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
fn a_fresh_target_is_cleared_by_the_pass_that_draws() {
    in_flight::a_fresh_target_is_cleared(Bare::new());
}

/// The scenes' format: the renderer draws into it through a view, which Metal can refuse.
const SCENE_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;

/// Once each slot has grown, a draw makes an encoder and nothing else.
#[test]
fn a_steady_frame_allocates_no_memory_of_the_gpu_s() {
    let mut calls = Vec::new();
    in_flight::steady_frames(Bare::through(refusals::stand_in), |frame| {
        let called = refusals::take_calls();
        if frame >= 12 {
            calls.extend(called);
        }
    });
    assert_eq!(calls, ["renderCommandEncoderWithDescriptor:"; 12]);
}

/// A store grown for one large canvas is made again, once, for the small ones that follow.
#[test]
fn what_one_large_canvas_took_is_given_back_by_the_next_small_one() {
    let gpu = Bare::through(refusals::stand_in);
    let made = in_flight::a_large_canvas_then_small_ones(gpu, || {
        let calls = refusals::take_calls();
        let buffers = calls
            .iter()
            .filter(|call| **call == "newBufferWithLength:options:");
        buffers.count()
    });
    assert_eq!(made, [1, 1, 0]);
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
    let view = "newTextureViewWithPixelFormat:";
    let look = || {
        let views = refusals::left(|name| name == view);
        (views, refusals::take_calls())
    };
    let (target, looks) =
        in_flight::a_frame_is_abandoned_then_another_drawn(&gpu, SCENE_FORMAT, look);
    let bytes = gpu.read_bytes_of(&target);
    assert_eq!(bytes[..4], [0, 0, 255, 255]);
    let [(held, _), (left, _), (_, calls)] = looks;
    assert_eq!(held, [view]);
    assert_eq!(left, [""; 0], "the view of its target goes with it");
    assert_eq!(
        calls,
        [view, "renderCommandEncoderWithDescriptor:"],
        "the memory held before, used again"
    );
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
    let scene = Scene::new(&gpu, SCENE_FORMAT);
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
fn every_kind_of_item_shows_as_in_the_references() {
    now(canvas::every_kind_of_item_shows_as_in_its_references(
        Bare::new(),
    ));
}
