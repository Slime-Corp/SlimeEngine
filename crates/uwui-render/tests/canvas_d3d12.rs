//! The canvas drawn with Direct3D 12 itself: the tests of `canvas/mod.rs`, which run on every graphics
//! interface, those of `canvas/in_flight.rs`, which run on every one that records into its host's
//! frames, and what the contract of `uwui_render::d3d12` says beside them: a steady frame makes nothing;
//! a frame never submitted gives back what it held; each call of the device's that can be refused,
//! refused in turn, comes out as an error, leaks nothing, and leaves a renderer that draws; a device
//! removed comes out as an error, and a renderer of a new one draws; what a draw reads is copied as far
//! as it was written; a window's buffer is drawn into as DXGI makes it.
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
#[path = "canvas/in_flight.rs"]
mod in_flight;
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

use canvas::{FORMAT, Setup, pixel, shape};
use commands::Command;
use images::now;
use in_flight::{Scene, WHOLE, filled, showing};
use interface::{Bare, TextureFormat, view};
use scene::{BLUE, RED, SIZE};
use uwui_render::Error;
use uwui_render::canvas::ImageId;
use uwui_render::d3d12::MAX_DRAWS_IN_FLIGHT;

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
fn a_fresh_target_is_cleared_by_the_draw() {
    let gpu = Bare::new();
    // Black is another color than the one that the tests' targets are made to be cleared with.
    gpu.take_windows_of_any_color();
    in_flight::a_fresh_target_is_cleared(gpu);
}

/// Once each slot has grown, a draw asks whether the device is there, and makes nothing.
#[test]
fn a_steady_frame_allocates_no_memory_of_the_gpu_s() {
    let mut calls = Vec::new();
    in_flight::steady_frames(Bare::through(refusals::stand_in), |frame| {
        let called = refusals::take_calls();
        if frame >= 12 {
            calls.extend(called);
        }
    });
    assert_eq!(calls, ["GetDeviceRemovedReason"; 12]);
}

/// The two buffers of a slot grown for one large canvas are made again, once, for the small ones that
/// follow.
#[test]
fn what_one_large_canvas_took_is_given_back_by_the_next_small_one() {
    let gpu = Bare::through(refusals::stand_in);
    let made = in_flight::a_large_canvas_then_small_ones(gpu, || {
        let calls = refusals::take_calls();
        calls
            .iter()
            .filter(|call| **call == "CreateCommittedResource")
            .count()
    });
    // The first one's buffers are the whole slot's, and the renderer's.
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

/// The first frame of a renderer never submitted: the next one takes the memory that it held.
#[test]
fn a_frame_never_submitted_gives_back_what_it_held() {
    let gpu = Bare::through(refusals::stand_in);
    let look = || (refusals::live(), refusals::take_calls());
    let (target, looks) = in_flight::a_frame_is_abandoned_then_another_drawn(&gpu, FORMAT, look);
    let image = gpu.read_floats(&target);
    assert_eq!(pixel(&image, (32, 32))[..3], [0.0, 0.0, 1.0]);
    let [(held, _), _, (again, calls)] = looks;
    assert_eq!(again, held, "the memory held before, used again");
    assert_eq!(calls, ["GetDeviceRemovedReason"]);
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
    let scene = Scene::new(&gpu, TextureFormat::Rgba8Unorm);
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
