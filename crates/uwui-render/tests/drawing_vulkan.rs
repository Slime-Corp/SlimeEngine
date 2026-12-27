//! Display lists drawn with Vulkan itself: the tests of `drawing/mod.rs`, which run on every graphics
//! interface, those of `drawing/in_flight.rs`, which run on every one that records into its host's
//! frames, and what the contract of `uwui_render::vulkan` says beside them of the glyphs' atlas: a page
//! let go lives as long as a frame reads it, no longer; the copies and the passes wait for one
//! another; a steady frame makes nothing and copies nothing; each call that Vulkan can refuse, refused
//! in turn, comes out as an error, leaks nothing, and leaves a renderer that draws the same list whole.
//! What a draw records is read on the GPU as it is, then on one told for a card, whose memory is its
//! own (`common/card.rs`).
//! These last are not of wgpu's path: with wgpu, the host numbers no frame and abandons none, its queue
//! writes the glyphs itself, and wgpu records the barriers.
//! Runs on a bare Vulkan device of whatever GPU the machine offers (`common/on_vulkan.rs`), under
//! the validation layer where it is installed.

#[expect(dead_code, reason = "this file reads commands, not allocations")]
#[path = "common/card.rs"]
mod card;
#[path = "common/commands.rs"]
mod commands;
mod drawing;
#[expect(dead_code, reason = "this file reads targets of floats alone")]
#[path = "common/images.rs"]
mod images;
#[path = "drawing/in_flight.rs"]
mod in_flight;
#[path = "common/lists_on_vulkan.rs"]
mod lists_on_vulkan;
#[expect(
    dead_code,
    reason = "this file draws no canvas without a list's renderer"
)]
#[path = "common/on_vulkan.rs"]
mod on_vulkan;
#[expect(dead_code, reason = "this file reads barriers through `commands.rs`")]
#[path = "common/refusals.rs"]
mod refusals;
#[path = "common/texts.rs"]
mod texts;

/// What `drawing/mod.rs` and `drawing/in_flight.rs` ask of the host of an interface.
mod interface {
    pub use crate::lists_on_vulkan::{UiRenderer, ui_renderer};
    pub use crate::on_vulkan::{Bare, Recording, Texture, TextureFormat, TextureView, view};
}

use std::sync::Arc;

use ash::vk;
use card::Through;
use commands::{Bytes, Command, Turn};
use drawing::{FORMAT, HEIGHT, Setup, WIDTH, emoji, reference, worst};
use images::now;
use in_flight::{COLORS_PAGE, Page, holds, read_back, recorded};
use interface::{Bare, ui_renderer};
use texts::{SCRIPTS, fonts, sentence, text_list};
use uwui_render::{ATLAS_PAGE_SIZE, Error, GLYPH_ATLAS_BUDGET};

#[test]
fn glyphs_take_the_room_of_others_that_frames_in_flight_still_read() {
    in_flight::glyphs_take_the_room_of_others(Bare::through(commands::stand_in), || {
        // The glyphs that left are not copied again under those that took their room.
        lie_apart(&copied(&recorded_commands(), NEW).1);
    });
}

#[test]
fn a_page_let_go_lives_until_the_frame_that_let_go_of_it_is_finished() {
    let mut live = Vec::new();
    in_flight::a_page_is_let_go_while_a_frame_that_reads_it_is_in_flight(
        Bare::through(refusals::stand_in),
        |_| live.push(refusals::live()),
    );
    // The third frame takes a slot, as the second did, which made its page too: an image, its view and
    // its memory.
    let slot = live[2] - live[1];
    assert_eq!(live[1] - live[0], slot + 3, "the page let go is kept");
    // The slots of the three finished frames let go of their targets' views and framebuffers too, and
    // the fourth made one of each: four objects less.
    assert_eq!(live[3], live[2] - 3 - 4, "the page let go is gone");
}

/// A page that no frame in flight reads is not kept until a frame is finished.
#[test]
fn frames_abandoned_in_a_row_keep_no_page_of_one_another() {
    let mut live = Vec::new();
    in_flight::frames_are_abandoned_in_a_row(Bare::through(refusals::stand_in), || {
        live.push(refusals::live());
    });
    assert_eq!(live, [live[0]; 12]);
}

#[test]
fn a_list_that_draws_nothing_records_nothing_and_leaves_its_glyphs_to_the_next() {
    let gpu = Bare::through(commands::stand_in);
    in_flight::a_list_that_draws_nothing_leaves_its_glyphs_to_the_next(gpu, || {
        let recorded_for_nothing = commands::take();
        assert!(recorded_for_nothing.is_empty(), "{recorded_for_nothing:?}");
    });
}

/// What a renderer recorded since the last time, but for the barrier of its blank image, which no copy
/// writes: between two uses by a fragment shader. But for the copy of what its draw reads too, on a
/// card, once it checked that the shaders of the draw wait for the whole of it.
fn recorded_commands() -> Vec<Command> {
    let shader = vk::PipelineStageFlags::FRAGMENT_SHADER;
    let mut commands = commands::take();
    commands.retain(|command| {
        !matches!(command, Command::Barrier { before, after, .. }
            if *before == shader && *after == shader)
    });
    if let [Command::CopyOfBytes { into, size }, ..] = commands[..] {
        let waited_for = Bytes {
            buffer: into,
            size,
            accesses: [
                vk::AccessFlags::TRANSFER_WRITE,
                vk::AccessFlags::UNIFORM_READ | vk::AccessFlags::SHADER_READ,
            ],
        };
        let Some(Command::Barrier {
            before,
            after,
            images,
            buffers,
        }) = commands.get(1)
        else {
            panic!("nothing waits for what a draw reads: {commands:?}");
        };
        let shaders = vk::PipelineStageFlags::VERTEX_SHADER | shader;
        assert!([*before, *after] == [vk::PipelineStageFlags::TRANSFER, shaders]);
        assert!(images.is_empty() && buffers[..] == [waited_for]);
        commands.drain(..2);
    }
    commands
}

/// The regions that `commands`, those of one draw, copy into one page, once it checked that they
/// copy between two barriers and then begin a pass: the first makes the copies wait for the fragment
/// shaders of every draw before, and turns the page from what it `held`; the second makes the
/// fragment shaders of this draw and of those after wait for the copies.
fn copied(commands: &[Command], held: (vk::ImageLayout, vk::AccessFlags)) -> (vk::Image, Regions) {
    let shader = vk::PipelineStageFlags::FRAGMENT_SHADER;
    let copy = vk::PipelineStageFlags::TRANSFER;
    let [
        Command::Barrier {
            before: from,
            after: to,
            images: first,
            ..
        },
        Command::Copy {
            image,
            layout,
            regions,
        },
        Command::Barrier {
            before: then_from,
            after: then_to,
            images: second,
            ..
        },
        Command::Pass,
    ] = commands
    else {
        panic!("a barrier, copies into one page, a barrier and a pass, not {commands:?}");
    };
    let written = (
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::AccessFlags::TRANSFER_WRITE,
    );
    let turn = |from: (vk::ImageLayout, vk::AccessFlags), to: (_, _)| Turn {
        image: *image,
        layouts: [from.0, to.0],
        accesses: [from.1, to.1],
    };
    assert!([*from, *to] == [shader, copy], "what the copies wait for");
    assert!(first[..] == [turn(held, written)], "the page before them");
    assert!(*layout == written.0);
    assert!(
        [*then_from, *then_to] == [copy, shader],
        "what waits for them"
    );
    assert!(second[..] == [turn(written, READ)], "the page after them");
    (*image, regions.clone())
}

type Regions = Vec<vk::BufferImageCopy>;

/// A page just made, of which nothing is kept.
const NEW: (vk::ImageLayout, vk::AccessFlags) =
    (vk::ImageLayout::UNDEFINED, vk::AccessFlags::empty());
/// A page that a fragment shader reads.
const READ: (vk::ImageLayout, vk::AccessFlags) = (
    vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    vk::AccessFlags::SHADER_READ,
);

/// Fails unless the regions, of a page of coverage, lie within it and within the buffer without
/// covering one another, each at a place of the buffer that Vulkan allows.
fn lie_apart(regions: &[vk::BufferImageCopy]) {
    let side = ATLAS_PAGE_SIZE;
    let mut texels = vec![false; (side * side) as usize];
    let mut bytes = Vec::new();
    for region in regions {
        assert_eq!(
            (region.buffer_row_length, region.buffer_image_height),
            (0, 0)
        );
        assert_eq!(region.buffer_offset % 4, 0);
        let (x, y) = (region.image_offset.x as u32, region.image_offset.y as u32);
        let (width, height) = (region.image_extent.width, region.image_extent.height);
        assert!(
            x + width <= side && y + height <= side,
            "{x}, {y}: {width} × {height}"
        );
        for texel in (y..y + height).flat_map(|y| (x..x + width).map(move |x| y * side + x)) {
            let written = std::mem::replace(&mut texels[texel as usize], true);
            assert!(!written, "written twice: {texel}");
        }
        let length = u64::from(width * height);
        bytes.push((region.buffer_offset, region.buffer_offset + length));
    }
    bytes.sort_unstable();
    assert!(
        bytes.is_sorted_by(|before, after| before.1 <= after.0),
        "{bytes:?}"
    );
}

/// Neither the validation layer nor an image drawn on the processor hears all that these barriers
/// would lack: they are read here as they are recorded.
#[test]
fn copies_wait_for_the_draws_before_and_the_draws_after_for_them() {
    let either: [Through; 2] = [commands::stand_in, |own| {
        commands::stand_in(card::stand_in(own))
    }];
    for through in either {
        copies_and_draws_wait_for_one_another(through);
    }
}

fn copies_and_draws_wait_for_one_another(through: Through) {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::through(through), GLYPH_ATLAS_BUDGET);
    let [english, arabic, hebrew] =
        [0, 1, 2].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let targets = [(); 4].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    // A frame of two draws of one text: the first makes the page and copies the glyphs, the second
    // finds them there.
    let (mut first, _) = recorded(&mut ui, &gpu, &fonts, &english, &targets[0]);
    let (page, of_first) = copied(&recorded_commands(), NEW);
    lie_apart(&of_first);
    let list = text_list(&english, [0.0, 80.0]);
    ui.draw(&mut first, &fonts, &list, |_| None, &targets[0])
        .expect("drawn");
    let again = recorded_commands();
    assert!(matches!(again[..], [Command::Pass]), "{again:?}");
    // A frame while the first is in flight, which may still be abandoned: it makes the page again,
    // with all that it holds.
    let (second, _) = recorded(&mut ui, &gpu, &fonts, &arabic, &targets[1]);
    let (same, of_second) = copied(&recorded_commands(), NEW);
    lie_apart(&of_second);
    assert_eq!(same, page);
    let places = |regions: &[vk::BufferImageCopy]| -> std::collections::HashSet<_> {
        regions
            .iter()
            .map(|region| (region.image_offset.x, region.image_offset.y))
            .collect()
    };
    assert!(places(&of_second).is_superset(&places(&of_first)));
    assert!(of_second.len() > of_first.len());
    gpu.submit(first);
    gpu.submit(second);
    gpu.wait_idle();
    // Once they are finished, a frame that draws what they drew copies nothing, and one that asks for
    // more copies that alone, in the page as it is.
    let (third, _) = recorded(&mut ui, &gpu, &fonts, &arabic, &targets[2]);
    let steady = recorded_commands();
    assert!(matches!(steady[..], [Command::Pass]), "{steady:?}");
    let (fourth, stats) = recorded(&mut ui, &gpu, &fonts, &hebrew, &targets[3]);
    let (same, of_fourth) = copied(&recorded_commands(), READ);
    lie_apart(&of_fourth);
    assert_eq!(same, page);
    assert!(of_fourth.len() <= stats.rasterized);
    assert!(places(&of_fourth).is_disjoint(&places(&of_second)));
    gpu.submit(third);
    gpu.submit(fourth);
    // The first frame's two draws, in one command buffer, are both there.
    let mut twice = reference(&fonts, &english, [0, 0]);
    for (red, below) in twice.iter_mut().zip(reference(&fonts, &english, [0, 80])) {
        *red += below;
    }
    let [arabic, hebrew] = [&arabic, &hebrew].map(|layout| reference(&fonts, layout, [0, 0]));
    for (target, expected) in targets.iter().zip([&twice, &arabic, &arabic, &hebrew]) {
        holds(&gpu, target, expected, "each frame");
    }
}

/// Once each slot has grown and a frame that copied the glyphs is finished, a draw makes the view and
/// the framebuffer of its target, reads a time back, and records its pass.
#[test]
fn a_steady_frame_makes_nothing_copies_nothing_and_rasterizes_nothing() {
    let either: [Through; 2] = [
        |own| commands::stand_in(refusals::stand_in(own)),
        |own| commands::stand_in(refusals::stand_in(card::stand_in(own))),
    ];
    for through in either {
        steady_frames_make_nothing(through);
    }
}

fn steady_frames_make_nothing(through: Through) {
    let gpu = Bare::through(through);
    let mut called = Vec::new();
    in_flight::a_page_scrolls(gpu, |frame| {
        let (calls, commands) = (refusals::take_calls(), recorded_commands());
        if frame < 12 {
            return;
        }
        called.extend(calls);
        assert!(matches!(commands[..], [Command::Pass]), "{commands:?}");
    });
    let framebuffers = called.iter().filter(|call| **call == "vkCreateFramebuffer");
    assert_eq!(framebuffers.count(), 12);
    called.retain(|call| {
        ![
            "vkCreateImageView",
            "vkCreateFramebuffer",
            "vkGetQueryPoolResults",
        ]
        .contains(call)
    });
    assert_eq!(called, [""; 0], "called by a steady frame");
}

/// Two draws, of which the second makes pages in an atlas that has room, or that lets go of the first
/// one's page, and copies more than its slot held.
#[test]
fn each_call_refused_as_a_list_is_drawn_comes_out_as_an_error_and_the_next_draw_is_whole() {
    let mut fonts = fonts();
    let gpu = Bare::through(refusals::stand_in);
    let [english, chinese, mixed] =
        [0, 6, 7].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let emoji = emoji(&mut fonts);
    for (budget, layouts, pages) in [
        (GLYPH_ATLAS_BUDGET, [vec![], vec![chinese, mixed]], 2),
        (COLORS_PAGE, [vec![english], vec![emoji]], 1),
    ] {
        let draws = layouts.map(|layouts| Page::new(&gpu, layouts));
        let make = || ui_renderer(&gpu, FORMAT, budget).expect("made");
        let mut ui = make();
        refusals::take_calls();
        let drawn = draws.each_ref().map(|page| {
            let bytes = read_back(&mut ui, &gpu, &fonts, page).expect("drawn");
            (bytes, refusals::take_calls())
        });
        drop(ui);
        let made = drawn[1].1.iter().filter(|call| **call == "vkCreateImage");
        assert_eq!(made.count(), pages);
        for result in refusals::RESULTS {
            for (draw, (expected, calls)) in drawn.iter().enumerate() {
                for (through, name) in calls.iter().enumerate() {
                    let mut ui = make();
                    for page in &draws[..draw] {
                        read_back(&mut ui, &gpu, &fonts, page).expect("drawn");
                    }
                    refusals::refuse_after(through, result);
                    let refused = read_back(&mut ui, &gpu, &fonts, &draws[draw]);
                    refusals::refuse_none();
                    let Err(error) = refused else {
                        panic!("{name}, call {through}, refused with {result}, and a list drawn");
                    };
                    assert!(
                        refusals::says(&error, name, result),
                        "{name}, {result}: {error:?}"
                    );
                    let again = read_back(&mut ui, &gpu, &fonts, &draws[draw]).expect("drawn");
                    assert!(again == *expected, "{name}, {result}: drawn otherwise");
                    drop(ui);
                    assert_eq!(refusals::live(), 0, "{name}, {result}: left behind");
                }
            }
        }
    }
}

/// The driver tells a loss to a draw that makes something: the list's renderer goes with its device,
/// and another on a new device rasterizes the glyphs again.
#[test]
fn on_a_lost_device_a_draw_says_so_and_a_new_renderer_draws_the_list_again() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::through(refusals::stand_in), GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[1], 1.0));
    let page = Page::new(&gpu, vec![Arc::clone(&layout)]);
    read_back(&mut ui, &gpu, &fonts, &page).expect("drawn before the loss");
    refusals::refuse_after(0, vk::Result::ERROR_DEVICE_LOST);
    let error = read_back(&mut ui, &gpu, &fonts, &page).expect_err("lost");
    refusals::refuse_none();
    assert!(matches!(error, Error::DeviceLost), "{error:?}");
    drop(ui);
    assert_eq!(refusals::live(), 0);
    let mut again = Setup::new(GLYPH_ATLAS_BUDGET);
    let (image, stats) = now(again.draw(&fonts, &text_list(&layout, [0.0, 0.0])));
    assert!(stats.rasterized > 0);
    let (difference, at) = worst(&image, &reference(&fonts, &layout, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}
