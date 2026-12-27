//! Display lists drawn with Metal itself: the tests of `drawing/mod.rs`, which run on every graphics
//! interface, those of `drawing/in_flight.rs`, which run on every one that records into its host's
//! frames, and what the contract of `uwui_render::metal` says beside them of the glyphs' atlas: a page
//! let go lives as long as a frame reads it, no longer, though the host's command buffers retain
//! nothing; the copies come before the pass that reads them, once in a frame; the glyphs of a frame
//! that failed are copied again; copies whose pass is refused keep the buffer that they read; a steady
//! frame makes nothing and copies nothing; each call that Metal can refuse, refused in turn, comes out
//! as an error, leaks nothing, and leaves a renderer that draws the same list whole.
//! Runs on the machine's own device (`common/on_metal.rs`), under Metal's validation layer.
#![cfg(target_os = "macos")]

mod drawing;
#[expect(dead_code, reason = "this file reads targets of floats alone")]
#[path = "common/images.rs"]
mod images;
#[path = "drawing/in_flight.rs"]
mod in_flight;
#[path = "common/lists_on_metal.rs"]
mod lists_on_metal;
#[expect(
    dead_code,
    reason = "this file draws no canvas without a list's renderer"
)]
#[path = "common/on_metal.rs"]
mod on_metal;
#[path = "common/refusals_metal.rs"]
mod refusals;
#[path = "common/texts.rs"]
mod texts;

/// What `drawing/mod.rs` and `drawing/in_flight.rs` ask of the host of an interface.
mod interface {
    pub use crate::lists_on_metal::{UiRenderer, ui_renderer};
    pub use crate::on_metal::{Bare, Error, Recording, Texture, TextureFormat, TextureView, view};
}

use std::collections::HashSet;
use std::sync::Arc;

use drawing::{FORMAT, HEIGHT, Setup, WIDTH, emoji, reference, worst};
use images::now;
use in_flight::{COLORS_PAGE, Page, holds, read_back, recorded};
use interface::{Bare, ui_renderer};
use objc2_metal::MTLResourceOptions;
use refusals::{Copied, Recorded};
use texts::{SCRIPTS, fonts, sentence, text_list};
use uwui_render::{ATLAS_PAGE_SIZE, GLYPH_ATLAS_BUDGET};

#[test]
fn glyphs_take_the_room_of_others_that_frames_in_flight_still_read() {
    in_flight::glyphs_take_the_room_of_others(Bare::through(refusals::stand_in), || {
        // The glyphs that left are not copied again under those that took their room.
        lie_apart(&copied(&refusals::take_recorded()).1);
    });
}

#[test]
fn a_page_let_go_lives_until_the_frame_that_let_go_of_it_is_finished() {
    // The blank image and a page, beside the one let go until its frame is finished.
    let expected = [2, 3, 3, 2];
    let mut live = Vec::new();
    in_flight::a_page_is_let_go_while_a_frame_that_reads_it_is_in_flight(
        Bare::through(refusals::stand_in),
        |frame| live.push(refusals::textures(expected[frame])),
    );
    assert_eq!(live, expected);
}

/// A page that no frame in flight reads is not kept until a frame is finished.
#[test]
fn frames_abandoned_in_a_row_keep_no_page_of_one_another() {
    let mut live = Vec::new();
    in_flight::frames_are_abandoned_in_a_row(Bare::through(refusals::stand_in), || {
        // The blank image, the last frame's page, and the one that it let go.
        live.push(refusals::textures(3));
    });
    assert_eq!(live, [3; 12]);
}

#[test]
fn a_list_that_draws_nothing_records_nothing_and_leaves_its_glyphs_to_the_next() {
    let gpu = Bare::through(refusals::stand_in);
    in_flight::a_list_that_draws_nothing_leaves_its_glyphs_to_the_next(gpu, || {
        let recorded_for_nothing = refusals::take_recorded();
        assert!(recorded_for_nothing.is_empty(), "{recorded_for_nothing:?}");
        assert!(!refusals::take_calls().contains(&"blitCommandEncoder"));
    });
}

/// The copies that `recorded`, what one draw did, makes into one page, and that page, once it checked
/// that a pass follows them.
fn copied(recorded: &[Recorded]) -> (usize, Vec<Copied>) {
    let Some((Recorded::Pass, before)) = recorded.split_last() else {
        panic!("copies into one page and a pass, not {recorded:?}");
    };
    let copies: Vec<_> = before
        .iter()
        .map(|command| match command {
            Recorded::Copy(copied) => *copied,
            Recorded::Pass => panic!("copies into one page and one pass, not {recorded:?}"),
        })
        .collect();
    let page = copies.first().expect("copies before the pass").texture;
    assert!(copies.iter().all(|copy| copy.texture == page), "{copies:?}");
    (page, copies)
}

/// Fails unless the copies, into a page of coverage, lie within it and within the buffer without
/// covering one another, each at a place of the buffer that any texel's size divides.
fn lie_apart(copies: &[Copied]) {
    let side = ATLAS_PAGE_SIZE as usize;
    let mut texels = vec![false; side * side];
    let mut bytes = Vec::new();
    for copy in copies {
        let ([x, y], [width, height]) = (copy.corner, copy.size);
        assert_eq!((copy.row, copy.start % 4), (width, 0), "{copy:?}");
        assert!(x + width <= side && y + height <= side, "{copy:?}");
        for texel in (y..y + height).flat_map(|y| (x..x + width).map(move |x| y * side + x)) {
            let written = std::mem::replace(&mut texels[texel], true);
            assert!(!written, "written twice: {texel}");
        }
        let end = copy.start + width * height;
        assert!(end <= copy.held, "{copy:?}");
        bytes.push((copy.start, end));
    }
    bytes.sort_unstable();
    assert!(
        bytes.is_sorted_by(|before, after| before.1 <= after.0),
        "{bytes:?}"
    );
}

#[test]
fn glyphs_are_copied_before_the_pass_once_in_a_frame_until_one_that_did_is_finished() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::through(refusals::stand_in), GLYPH_ATLAS_BUDGET);
    let [english, arabic, hebrew] =
        [0, 1, 2].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let targets = [(); 4].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    // A frame of two draws of one text: the first copies the glyphs, the second finds them there.
    let (mut first, _) = recorded(&mut ui, &gpu, &fonts, &english, &targets[0]);
    let (page, of_first) = copied(&refusals::take_recorded());
    lie_apart(&of_first);
    let list = text_list(&english, [0.0, 80.0]);
    ui.draw(&mut first, &fonts, &list, |_| None, &targets[0])
        .expect("drawn");
    let again = refusals::take_recorded();
    assert!(matches!(again[..], [Recorded::Pass]), "{again:?}");
    // A frame while the first is in flight, which may still be abandoned: it copies all again.
    let (second, _) = recorded(&mut ui, &gpu, &fonts, &arabic, &targets[1]);
    let (same, of_second) = copied(&refusals::take_recorded());
    lie_apart(&of_second);
    assert_eq!(same, page);
    let places =
        |copies: &[Copied]| -> HashSet<_> { copies.iter().map(|copy| copy.corner).collect() };
    assert!(places(&of_second).is_superset(&places(&of_first)));
    assert!(of_second.len() > of_first.len());
    gpu.submit(first);
    gpu.submit(second);
    gpu.wait_idle();
    // Once they are finished, a frame that draws what they drew copies nothing, and one that asks for
    // more copies that alone.
    let (third, _) = recorded(&mut ui, &gpu, &fonts, &arabic, &targets[2]);
    let steady = refusals::take_recorded();
    assert!(matches!(steady[..], [Recorded::Pass]), "{steady:?}");
    let (fourth, stats) = recorded(&mut ui, &gpu, &fonts, &hebrew, &targets[3]);
    let (same, of_fourth) = copied(&refusals::take_recorded());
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

/// A frame that the GPU ended without a copy done, as one that it failed: abandoned, as the contract
/// asks, it leaves its glyphs to the next, which would find none in their page otherwise.
#[test]
fn the_glyphs_of_a_frame_that_failed_are_copied_by_the_next() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::through(refusals::stand_in), GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let targets = [(); 2].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    refusals::lose_copies(true);
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, &layout, &targets[0]);
    refusals::lose_copies(false);
    ui.abandon_once_ended(frame);
    let (frame, stats) = recorded(&mut ui, &gpu, &fonts, &layout, &targets[1]);
    assert_eq!(stats.rasterized, 0);
    gpu.submit(frame);
    let expected = reference(&fonts, &layout, [0, 0]);
    holds(&gpu, &targets[1], &expected, "the next frame");
}

/// The copies are in the command buffer, which the host still commits: a draw that wrote its own glyphs
/// in the buffer that they read would change what they copy.
#[test]
fn copies_whose_pass_is_refused_keep_the_buffer_that_they_read() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::through(refusals::stand_in), GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let list = text_list(&layout, [0.0, 0.0]);
    let target = gpu.target("own", WIDTH, HEIGHT, FORMAT);
    let mut frame = gpu.begin();
    let calls = [
        "newTextureWithDescriptor:",
        "newBufferWithLength:options:",
        "blitCommandEncoder",
        "renderCommandEncoderWithDescriptor:",
    ];
    refusals::take_calls();
    refusals::refuse_after(calls.len() - 1);
    let refused = ui.draw(&mut frame, &fonts, &list, |_| None, &target);
    refusals::refuse_none();
    let error = refused.expect_err("the pass is refused");
    assert!(refusals::says(&error, calls[3]), "{error:?}");
    assert_eq!(refusals::take_calls(), calls);
    // The page is there; the same glyphs take another buffer, of the same size.
    ui.draw(&mut frame, &fonts, &list, |_| None, &target)
        .expect("drawn");
    assert_eq!(refusals::take_calls(), calls[1..]);
    gpu.submit(frame);
    let expected = reference(&fonts, &layout, [0, 0]);
    holds(&gpu, &target, &expected, "the draw after");
}

/// Once each slot has grown and a frame that copied the glyphs is finished, a draw makes an encoder,
/// its pass's, and nothing else.
#[test]
fn a_steady_frame_makes_nothing_copies_nothing_and_rasterizes_nothing() {
    let mut called = Vec::new();
    in_flight::a_page_scrolls(Bare::through(refusals::stand_in), |frame| {
        let calls = refusals::take_calls();
        if frame >= 12 {
            called.extend(calls);
        }
    });
    assert_eq!(called, ["renderCommandEncoderWithDescriptor:"; 12]);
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
    let page = "newTextureWithDescriptor:";
    let copies_and_pass = ["blitCommandEncoder", "renderCommandEncoderWithDescriptor:"];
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
        let calls = &drawn[1].1;
        assert_eq!(calls[..pages], [page; 2][..pages]);
        assert!(calls.ends_with(&copies_and_pass), "{calls:?}");
        for (draw, (expected, calls)) in drawn.iter().enumerate() {
            for (through, name) in calls.iter().enumerate() {
                let mut ui = make();
                for page in &draws[..draw] {
                    read_back(&mut ui, &gpu, &fonts, page).expect("drawn");
                }
                refusals::refuse_after(through);
                let refused = read_back(&mut ui, &gpu, &fonts, &draws[draw]);
                refusals::refuse_none();
                let Err(error) = refused else {
                    panic!("{name}, call {through}, refused, and a list drawn");
                };
                assert!(refusals::says(&error, name), "{name}: {error:?}");
                let again = read_back(&mut ui, &gpu, &fonts, &draws[draw]).expect("drawn");
                assert!(again == *expected, "{name}: drawn otherwise");
                drop(ui);
                assert_eq!(refusals::left(|_| true), [""; 0], "{name}: left behind");
            }
        }
    }
}

/// The glyphs of a GPU with a memory of its own are copied from managed buffers.
#[test]
fn a_gpu_with_a_memory_of_its_own_draws_the_same_glyphs() {
    let mut fonts = fonts();
    refusals::claim_own_memory(true);
    let mut setup = Setup::on(Bare::through(refusals::stand_in), GLYPH_ATLAS_BUDGET);
    refusals::claim_own_memory(false);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[7], 1.0));
    let (image, _) = now(setup.draw(&fonts, &text_list(&layout, [0.0, 0.0])));
    assert_eq!(
        refusals::reached(),
        Some(MTLResourceOptions::StorageModeManaged)
    );
    let (difference, at) = worst(&image, &reference(&fonts, &layout, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}
