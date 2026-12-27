//! Display lists drawn with Direct3D 12 itself: the tests of `drawing/mod.rs`, which run on every
//! graphics interface, those of `drawing/in_flight.rs`, which run on every one that records into its
//! host's frames, and what the contract of `uwui_render::d3d12` says beside them of the glyphs' atlas,
//! as `drawing_vulkan.rs` holds Vulkan's path to it: a page let go lives as long as a frame reads it,
//! no longer; the copies and the draws wait for one another; a steady frame makes nothing and copies no
//! glyph; each call that Direct3D can refuse, refused in turn, comes out as an error, leaks nothing, and
//! leaves a renderer that draws the same list whole; a lost device is an error, and another renderer
//! draws on a new one.
//! Runs on a bare Direct3D 12 device of whatever adapter the machine offers, under the debug layer
//! (`common/on_d3d12.rs`).
#![cfg(windows)]

#[path = "common/commands_d3d12.rs"]
mod commands;
mod drawing;
#[expect(dead_code, reason = "this file reads targets of floats alone")]
#[path = "common/images.rs"]
mod images;
#[path = "drawing/in_flight.rs"]
mod in_flight;
#[path = "common/lists_on_d3d12.rs"]
mod lists_on_d3d12;
#[expect(
    dead_code,
    reason = "this file draws no canvas without a list's renderer"
)]
#[path = "common/on_d3d12.rs"]
mod on_d3d12;
#[path = "common/refusals_d3d12.rs"]
mod refusals;
#[expect(
    dead_code,
    reason = "this file draws lists, and no scene of the canvas's"
)]
#[path = "common/scene.rs"]
mod scene;
#[path = "common/stand_in_d3d12.rs"]
mod stand_in;
#[path = "common/texts.rs"]
mod texts;

/// What `drawing/mod.rs` and `drawing/in_flight.rs` ask of the host of an interface.
mod interface {
    pub use crate::lists_on_d3d12::{UiRenderer, ui_renderer};
    pub use crate::on_d3d12::{Bare, Error, Recording, Texture, TextureFormat, TextureView, view};
}

use std::sync::Arc;

use commands::{Command, Region, Resource, Turn};
use drawing::{FORMAT, HEIGHT, Setup, WIDTH, emoji, reference, worst};
use images::now;
use in_flight::{COLORS_PAGE, Page, holds, read_back, recorded};
use interface::{Bare, ui_renderer};
use texts::{SCRIPTS, fonts, sentence, text_list};
use uwui_render::{ATLAS_PAGE_SIZE, Error, GLYPH_ATLAS_BUDGET};
use windows::Win32::Graphics::Direct3D12::*;

#[test]
fn glyphs_take_the_room_of_others_that_frames_in_flight_still_read() {
    let gpu = Bare::new().recorded_through(commands::stand_in);
    in_flight::glyphs_take_the_room_of_others(gpu, || {
        // The glyphs that left are not copied again under those that took their room.
        lie_apart(&copied(&commands::take()).1);
    });
}

#[test]
fn a_page_let_go_lives_until_the_frame_that_let_go_of_it_is_finished() {
    let mut live = Vec::new();
    in_flight::a_page_is_let_go_while_a_frame_that_reads_it_is_in_flight(
        Bare::through(refusals::stand_in),
        |_| live.push(refusals::live()),
    );
    // The third frame takes a slot, as the second did, which made its page too: a texture, and the heap
    // of its descriptor.
    let slot = live[2] - live[1];
    assert_eq!(live[1] - live[0], slot + 2, "the page let go is kept");
    assert_eq!(live[3], live[2] - 2, "the page let go is gone");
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
    let gpu = Bare::new().recorded_through(commands::stand_in);
    in_flight::a_list_that_draws_nothing_leaves_its_glyphs_to_the_next(gpu, || {
        let recorded_for_nothing = commands::take();
        assert!(recorded_for_nothing.is_empty(), "{recorded_for_nothing:?}");
    });
}

/// The state of a page but while a draw copies into it.
const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
const WRITTEN: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_DEST;

/// The regions that `commands`, those of one draw, copy into one page, once it checked that they come
/// between two barriers, then a pass: the first turns the page from what every draw leaves it in, and
/// so waits for the pixel shaders of those before; the second turns it back, and makes this draw and
/// those after wait for the copies.
fn copied(commands: &[Command]) -> (Resource, Vec<Region>) {
    let [
        Command::Barriers(first),
        Command::Bytes { to: store, length },
        copies @ ..,
        Command::Barriers(second),
        Command::Pass,
    ] = commands
    else {
        panic!("a barrier, copies, a barrier and a pass, not {commands:?}");
    };
    let regions: Vec<_> = copies
        .iter()
        .map(|copy| match copy {
            Command::Texels(region) => *region,
            other => panic!("copies of glyphs alone, not {other:?}"),
        })
        .collect();
    let page = regions.first().expect("a glyph is copied").texture;
    assert!(regions.iter().all(|region| region.texture == page));
    let turn = |resource, states| Turn { resource, states };
    assert_eq!(first[..], [turn(page, [READ, WRITTEN])]);
    assert_eq!(second[..], [readable(*store), turn(page, [WRITTEN, READ])]);
    // The texels lie after what the shader reads, in the buffer that both are copied from.
    assert!(regions.iter().all(|region| region.rows.Offset >= *length));
    (page, regions)
}

/// What turns a draw's items, just copied, to what its shaders read.
fn readable(store: Resource) -> Turn {
    let read = D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER
        | D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE
        | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
    Turn {
        resource: store,
        states: [WRITTEN, read],
    }
}

/// Fails unless `commands`, those of one draw, copy its items alone, then begin its pass.
fn copies_no_glyph(commands: &[Command]) {
    let [
        Command::Bytes { to: store, .. },
        Command::Barriers(turned),
        Command::Pass,
    ] = commands
    else {
        panic!("a copy, a barrier and a pass, not {commands:?}");
    };
    assert_eq!(turned[..], [readable(*store)]);
}

/// Fails unless the regions, of a page of coverage, lie within it and within the buffer without
/// covering one another, in rows of texels that start where Direct3D allows, as far apart as it asks.
fn lie_apart(regions: &[Region]) {
    let side = ATLAS_PAGE_SIZE;
    let rows = regions[0].rows;
    let held = rows.Footprint;
    assert_eq!(
        rows.Offset % u64::from(D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT),
        0
    );
    assert_eq!(held.RowPitch % D3D12_TEXTURE_DATA_PITCH_ALIGNMENT, 0);
    assert!(held.Width <= held.RowPitch, "a texel is a byte");
    let mut written = vec![false; (side * side) as usize];
    let mut read = vec![false; (held.Width * held.Height) as usize];
    for region in regions {
        assert_eq!(
            region.rows, rows,
            "the glyphs of a page lie in the same rows"
        );
        for (texels, across, down, [x, y]) in [
            (&mut written, side, side, region.to),
            (&mut read, held.Width, held.Height, region.from),
        ] {
            let [width, height] = region.size;
            assert!(x + width <= across && y + height <= down, "{region:?}");
            for texel in (y..y + height).flat_map(|y| (x..x + width).map(move |x| y * across + x)) {
                let again = std::mem::replace(&mut texels[texel as usize], true);
                assert!(!again, "twice: {region:?}");
            }
        }
    }
}

/// Neither the debug layer nor an image drawn on the processor hears all that these barriers would
/// lack: they are read here as they are recorded.
#[test]
fn copies_wait_for_the_draws_before_and_the_draws_after_for_them() {
    let mut fonts = fonts();
    let gpu = Bare::new().recorded_through(commands::stand_in);
    let Setup { mut ui, gpu } = Setup::on(gpu, GLYPH_ATLAS_BUDGET);
    let [english, arabic, hebrew] =
        [0, 1, 2].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let targets = [(); 4].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    // A frame of two draws of one text: the first makes the page and copies the glyphs, the second
    // finds them there.
    let (mut first, _) = recorded(&mut ui, &gpu, &fonts, &english, &targets[0]);
    let (page, of_first) = copied(&commands::take());
    lie_apart(&of_first);
    let list = text_list(&english, [0.0, 80.0]);
    ui.draw(&mut first, &fonts, &list, |_| None, &targets[0])
        .expect("drawn");
    copies_no_glyph(&commands::take());
    // A frame while the first is in flight, which may still be abandoned: it copies again all that the
    // page holds.
    let (second, _) = recorded(&mut ui, &gpu, &fonts, &arabic, &targets[1]);
    let (same, of_second) = copied(&commands::take());
    lie_apart(&of_second);
    assert_eq!(same, page);
    let places = |regions: &[Region]| -> std::collections::HashSet<_> {
        regions.iter().map(|region| region.to).collect()
    };
    assert!(places(&of_second).is_superset(&places(&of_first)));
    assert!(of_second.len() > of_first.len());
    gpu.submit(first);
    gpu.submit(second);
    gpu.wait_idle();
    // Once they are finished, a frame that draws what they drew copies no glyph, and one that asks for
    // more copies that alone, in the same page.
    let (third, _) = recorded(&mut ui, &gpu, &fonts, &arabic, &targets[2]);
    copies_no_glyph(&commands::take());
    let (fourth, stats) = recorded(&mut ui, &gpu, &fonts, &hebrew, &targets[3]);
    let (same, of_fourth) = copied(&commands::take());
    lie_apart(&of_fourth);
    assert_eq!(same, page);
    assert!(of_fourth.len() <= stats.rasterized);
    assert!(places(&of_fourth).is_disjoint(&places(&of_second)));
    gpu.submit(third);
    gpu.submit(fourth);
    // The first frame's two draws, in one command list, are both there.
    let mut twice = reference(&fonts, &english, [0, 0]);
    for (red, below) in twice.iter_mut().zip(reference(&fonts, &english, [0, 80])) {
        *red += below;
    }
    let [arabic, hebrew] = [&arabic, &hebrew].map(|layout| reference(&fonts, layout, [0, 0]));
    for (target, expected) in targets.iter().zip([&twice, &arabic, &arabic, &hebrew]) {
        holds(&gpu, target, expected, "each frame");
    }
}

/// Once each slot has grown and a frame that copied the glyphs is finished, a draw asks whether the
/// device is there, copies its items and records its pass.
#[test]
fn a_steady_frame_makes_nothing_copies_no_glyph_and_rasterizes_nothing() {
    let gpu = Bare::through(refusals::stand_in).recorded_through(commands::stand_in);
    let mut called = Vec::new();
    in_flight::a_page_scrolls(gpu, |frame| {
        let (calls, commands) = (refusals::take_calls(), commands::take());
        if frame >= 12 {
            called.extend(calls);
            copies_no_glyph(&commands);
        }
    });
    assert_eq!(called, ["GetDeviceRemovedReason"; 12]);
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
        // Once the device is there: a page's texture, and the heap of its descriptor.
        let page = ["CreateCommittedResource", "CreateDescriptorHeap"];
        assert_eq!(drawn[1].1[1..][..2 * pages], page.repeat(pages));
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

/// A fence that reads the end of all frames, which the device may say later, then the device removed,
/// two frames of it in flight and another being recorded: each draw says that it is lost, whatever the
/// host read of the fence. The list's renderer goes with its device, and another on a new device
/// rasterizes the glyphs again.
#[test]
fn on_a_lost_device_a_draw_says_so_and_a_new_renderer_draws_the_list_again() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::new(COLORS_PAGE);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[1], 1.0));
    let emoji = emoji(&mut fonts);
    // The second lets go of the first one's page, which a frame in flight reads.
    let targets = [(); 3].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    for (layout, target) in [&layout, &emoji].into_iter().zip(&targets) {
        let (frame, _) = recorded(&mut ui, &gpu, &fonts, layout, target);
        gpu.submit(frame);
    }
    let mut frame = gpu.begin();
    let list = text_list(&layout, [0.0, 0.0]);
    let read = frame.context.finished;
    let mut lost = |finished| {
        frame.context.finished = finished;
        let error = ui
            .draw(&mut frame, &fonts, &list, |_| None, &targets[2])
            .expect_err("the device is lost");
        assert_eq!(error, Error::DeviceLost);
    };
    lost(u64::MAX);
    gpu.lose();
    lost(read);
    lost(u64::MAX);
    drop((frame, targets, ui, gpu));

    let mut again = Setup::new(GLYPH_ATLAS_BUDGET);
    let (image, stats) = now(again.draw(&fonts, &list));
    assert!(stats.rasterized > 0);
    let (difference, at) = worst(&image, &reference(&fonts, &layout, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}
