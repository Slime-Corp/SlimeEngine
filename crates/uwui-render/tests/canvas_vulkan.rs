//! The canvas drawn with Vulkan itself: the tests of `canvas/mod.rs`, which run on every graphics
//! interface, those of `canvas/in_flight.rs`, which run on every one that records into its host's
//! frames, and what the contract of `uwui_render::vulkan` says beside them: a steady frame makes nothing
//! but the names of its target; a frame never submitted gives back what it held; each call that Vulkan
//! can refuse, refused in turn, comes out as an error, leaks nothing, and leaves a renderer that draws.
//! What depends on where a draw's items lie runs twice, on the GPU as it is, then told for a card, whose
//! memory is its own (`common/card.rs`).
//! Runs on a bare Vulkan device of whatever GPU the machine offers (`common/on_vulkan.rs`), under
//! the validation layer where it is installed.

mod canvas;
#[path = "common/card.rs"]
mod card;
#[path = "common/images.rs"]
mod images;
#[path = "canvas/in_flight.rs"]
mod in_flight;
#[path = "common/on_vulkan.rs"]
mod interface;
#[path = "common/refusals.rs"]
mod refusals;
#[path = "common/scene.rs"]
mod scene;

use ash::vk;
use canvas::{FORMAT, Setup, pixel};
use card::{Memory, Through};
use images::now;
use in_flight::{Scene, filled};
use interface::{Bare, TextureFormat};
use scene::{RED, SIZE, every_kind};
use uwui_render::Error;
use uwui_render::canvas::ImageId;
use uwui_render::vulkan::MAX_DRAWS_IN_FLIGHT;

/// The machine's GPU as it is, then told for a card.
const EITHER: [Through; 2] = [|own| own, card::stand_in];
/// As [`EITHER`], its calls [counted and refused](refusals).
const EITHER_REFUSED: [Through; 2] = [refusals::stand_in, |own| {
    refusals::stand_in(card::stand_in(own))
}];

/// How many times the call `name` is among `calls`.
fn count(calls: &[&str], name: &str) -> usize {
    calls.iter().filter(|call| **call == name).count()
}

/// The validation layer hears what these tests must not do: without this, a layer that is not heard
/// would pass for one that has nothing to say.
#[test]
fn the_validation_layer_hears_two_writes_that_nothing_orders() {
    let gpu = Bare::new();
    let target = gpu.target("raced", SIZE, SIZE, FORMAT);
    gpu.race(&target);
    gpu.wait_idle();
    let Some(messages) = gpu.heard() else {
        assert!(
            std::env::var_os("VK_ADD_LAYER_PATH").is_none(),
            "VK_ADD_LAYER_PATH names a folder that holds no validation layer"
        );
        eprintln!("skipped: no validation layer is installed, and none checks this file's tests");
        return;
    };
    assert!(
        messages
            .iter()
            .any(|message| message.starts_with("SYNC-HAZARD-WRITE-AFTER-WRITE")),
        "{messages:?}"
    );
}

#[test]
fn frames_recorded_before_a_card_reads_the_first_keep_their_own_content() {
    in_flight::frames_keep_their_own_content(Bare::through(card::stand_in));
}

#[test]
fn a_fresh_target_is_cleared_by_the_pass_that_draws() {
    in_flight::a_fresh_target_is_cleared(Bare::new());
}

/// Neither the validation layer nor an image drawn on the processor hears that this is missing: a
/// pass that would not wait for the colors that the one before wrote into the same target.
#[test]
fn a_pass_waits_for_the_colors_written_before_it() {
    let gpu = Bare::through(refusals::stand_in);
    let _renderer = gpu.renderer(FORMAT).expect("made");
    let output = vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT;
    let written = vk::AccessFlags::COLOR_ATTACHMENT_WRITE;
    let dependencies = refusals::take_dependencies();
    assert_eq!(dependencies.len(), 2, "one for each pass");
    for dependency in dependencies {
        assert_eq!(dependency.src_subpass, vk::SUBPASS_EXTERNAL);
        assert!(dependency.src_stage_mask == output);
        assert!(dependency.src_access_mask == written);
        assert!(dependency.dst_stage_mask == output);
        let both = written | vk::AccessFlags::COLOR_ATTACHMENT_READ;
        assert!(dependency.dst_access_mask == both);
    }
}

#[test]
fn a_target_larger_than_the_device_draws_into_is_refused() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("small", SIZE, SIZE, FORMAT);
    target.claim([1 << 30, SIZE]);
    let error = gpu
        .record(|frame| renderer.draw(frame, &filled(RED), &[], &target))
        .expect_err("too large");
    assert!(matches!(error, Error::Refused { .. }), "{error:?}");
}

/// With two frames in flight, as a host that waits for the frame before the last: once each slot
/// has grown, a draw makes the view and the framebuffer of its target, and reads a time back.
#[test]
fn a_steady_frame_allocates_no_memory_of_the_gpu_s() {
    let [_, on_a_card] = EITHER_REFUSED.map(copies_of_steady_frames);
    assert_eq!(on_a_card, 12, "one copy of what each draw reads");
}

/// Checks twelve steady frames, and gives the copies that they recorded.
fn copies_of_steady_frames(through: Through) -> usize {
    let (mut calls, mut barriers, mut copies) = (Vec::new(), 0, 0);
    in_flight::steady_frames(Bare::through(through), |frame| {
        let called = refusals::take_calls();
        let (turned, copied) = (refusals::take_barriers(), refusals::take_copies());
        if frame >= 12 {
            calls.extend(called);
            barriers += turned;
            copies += copied;
        }
    });
    assert_eq!(count(&calls, "vkCreateFramebuffer"), 12);
    // The blank image is put in its layout by the first frames alone, before one is seen finished.
    assert_eq!(barriers, copies, "recorded by a steady frame");
    calls.retain(|call| {
        ![
            "vkCreateImageView",
            "vkCreateFramebuffer",
            "vkGetQueryPoolResults",
        ]
        .contains(call)
    });
    assert_eq!(calls, [""; 0], "called by a steady frame");
    copies
}

/// A store grown for one large canvas is made again, once, for the small ones that follow; so is its
/// copy, on a card.
#[test]
fn what_one_large_canvas_took_is_given_back_by_the_next_small_one() {
    for through in EITHER_REFUSED {
        a_large_canvas_is_given_back(through);
    }
}

fn a_large_canvas_is_given_back(through: Through) {
    let made = in_flight::a_large_canvas_then_small_ones(Bare::through(through), || {
        let copied = refusals::take_copies();
        let allocated = count(&refusals::take_calls(), "vkAllocateMemory");
        (allocated, copied)
    });
    // The first one's allocations are the renderer's too, and the slot's.
    let [_, (again, copied), (steady, _)] = made;
    assert_eq!((again, steady), (1 + copied, 0));
}

/// The processor writes in the machine's memory alone, never across the bus, and the shader reads the
/// card's alone.
#[test]
fn a_card_is_written_in_the_machine_s_memory_and_reads_its_own() {
    let gpu = Bare::through(card::stand_in);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    assert_eq!(card::take_allocated(), [Memory::Card], "the blank image");
    let target = gpu.target("own", SIZE, SIZE, FORMAT);
    gpu.record(|now| renderer.draw(now, &filled(RED), &[], &target))
        .expect("drawn");
    assert_eq!(card::take_allocated(), [Memory::Machine, Memory::Card]);
}

/// A card draws from the copy of what the processor wrote: the bytes of every canvas are the same, as
/// a slot grows, is given back, and holds other items.
#[test]
fn a_card_draws_the_same_bytes_from_its_copy() {
    let counts = [30, 3000, 200, 700, 40_000, 5];
    let [shared, copied] = EITHER.map(|through| {
        let gpu = Bare::through(through);
        let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
        let scene = Scene::new(&gpu, TextureFormat::Rgba8Unorm);
        counts.map(|items| {
            let canvas = every_kind(items, [ImageId(0), ImageId(1)]);
            scene.draw(&mut renderer, &canvas, 2).expect("drawn")
        })
    });
    for ((items, shared), copied) in counts.iter().zip(&shared).zip(&copied) {
        assert!(shared == copied, "{items} items are drawn otherwise");
    }
}

#[test]
fn a_frame_never_submitted_gives_back_what_it_held() {
    let gpu = Bare::through(refusals::stand_in);
    let look = || (refusals::live(), refusals::take_calls());
    let (target, looks) = in_flight::a_frame_is_abandoned_then_another_drawn(&gpu, FORMAT, look);
    let image = gpu.read_floats(&target);
    assert_eq!(pixel(&image, (32, 32))[..3], [0.0, 0.0, 1.0]);
    let [(held, _), (left, _), (again, calls)] = looks;
    // The view and the framebuffer of its target went with it.
    assert_eq!(left, held - 2);
    assert_eq!(again, held, "the memory held before, used again");
    assert_eq!(calls, ["vkCreateImageView", "vkCreateFramebuffer"]);
}

#[test]
fn each_call_refused_as_a_renderer_is_made_comes_out_as_an_error_and_leaks_nothing() {
    let gpu = Bare::through(refusals::stand_in);
    drop(gpu.renderer(FORMAT).expect("made"));
    assert_eq!(refusals::live(), 0, "all is destroyed with the renderer");
    let calls = refusals::take_calls();
    assert!(calls.contains(&"vkAllocateMemory"), "{calls:?}");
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
    for through in EITHER_REFUSED {
        refused_canvases_are_errors(through);
    }
}

fn refused_canvases_are_errors(through: Through) {
    let gpu = Bare::through(through);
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
    assert!(reference[1].1.contains(&"vkCreateGraphicsPipelines"));
    for (_, calls) in &reference {
        assert!(calls.contains(&"vkAllocateMemory"), "{calls:?}");
        assert!(calls.contains(&"vkAllocateDescriptorSets"), "{calls:?}");
    }
    for result in refusals::RESULTS {
        for (draw, (_, calls)) in reference.iter().enumerate() {
            for through in 0..calls.len() {
                let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
                for (canvas, images) in &draws[..draw] {
                    scene.draw(&mut renderer, canvas, *images).expect("drawn");
                }
                let (canvas, images) = draws[draw];
                refusals::refuse_after(through, result);
                let drawn = scene.draw(&mut renderer, canvas, images);
                refusals::refuse_none();
                let name = calls[through];
                let Err(error) = drawn else {
                    panic!("{name}, call {through}, refused with {result}, and a canvas drawn");
                };
                // A time that cannot be read, but for a lost device, is left out: what answers is
                // the call after it, refused too.
                let name = match name {
                    "vkGetQueryPoolResults" => calls[through + 1],
                    name => name,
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

#[test]
fn every_kind_of_item_shows_as_in_the_references() {
    now(canvas::every_kind_of_item_shows_as_in_its_references(
        Bare::new(),
    ));
}
