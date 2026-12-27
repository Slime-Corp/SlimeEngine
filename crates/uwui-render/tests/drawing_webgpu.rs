//! Display lists drawn with the browser's WebGPU itself: the tests of `drawing/mod.rs`, which run on
//! every graphics interface, and what the contract of `uwui_render::webgpu` says beside them of the
//! glyphs' atlas, which the device's queue writes at once, before what is recorded is submitted: the
//! draws not submitted yet each show their own glyphs, while others come, take their room or their
//! page; a frame never submitted leaves the atlas true; a steady frame makes nothing, writes no glyph
//! and rasterizes none; what the browser refuses, each object in turn, comes out of a later draw as an
//! error, leaks nothing, and leaves a renderer that draws the same list whole; so does a device lost.
//!
//! Runs in a browser, on a bare device of its adapter (`common/on_webgpu.rs`): `scripts/check.sh
//! web`. An error that the browser tells a device alone fails the test that caused it.
#![cfg(target_family = "wasm")]

#[macro_use]
mod drawing;
#[expect(dead_code, reason = "this file reads targets of floats alone")]
#[path = "common/images.rs"]
mod images;
#[path = "common/lists_on_webgpu.rs"]
mod lists_on_webgpu;
#[expect(
    dead_code,
    reason = "this file draws no canvas without a list's renderer"
)]
#[path = "common/on_webgpu.rs"]
mod on_webgpu;
#[expect(dead_code, reason = "this file looks at no object collected")]
#[path = "common/stand_in.rs"]
mod stand_in;
#[path = "common/texts.rs"]
mod texts;

/// What `drawing/mod.rs` asks of the host of an interface.
mod interface {
    pub use crate::lists_on_webgpu::{UiRenderer, ui_renderer};
    pub use crate::on_webgpu::{Bare, Error, Texture, TextureFormat, TextureView, run, view};
}

use std::sync::Arc;

use drawing::{FORMAT, HEIGHT, Setup, WIDTH, crowding, emoji, reference, worst};
use interface::{Bare, Texture, UiRenderer, ui_renderer};
use on_webgpu::Recording;
use slime_color::LinearColor;
use stand_in::StandIn;
use texts::{SCRIPTS, fonts, sentence, text_list};
use uwui::Rect;
use uwui::display::{DisplayList, TextPrimitive};
use uwui::text::{Fonts, TextLayout};
use uwui_render::webgpu::MAX_DRAWS_IN_FLIGHT;
use uwui_render::{Error, GLYPH_ATLAS_BUDGET, UiStats};

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

/// The memory of a page of coverage, and of one of colors.
const COVERAGE_PAGE: u64 = 1 << 20;
const COLORS_PAGE: u64 = 4 << 20;

/// `layout`, white, recorded in `frame` over `target`.
fn draw(
    ui: &mut UiRenderer,
    frame: &mut Recording,
    fonts: &Fonts,
    layout: &Arc<TextLayout>,
    target: &Texture,
) -> UiStats {
    let list = text_list(layout, [0.0, 0.0]);
    let stats = ui
        .draw(frame, fonts, &list, |_| None, target)
        .expect("drawn");
    assert_eq!(stats.left_out_glyphs, 0);
    stats
}

/// `layout`, white, recorded in a new frame over `target`.
fn recorded(
    ui: &mut UiRenderer,
    gpu: &Bare,
    fonts: &Fonts,
    layout: &Arc<TextLayout>,
    target: &Texture,
) -> (Recording, UiStats) {
    let mut frame = gpu.begin();
    let stats = draw(ui, &mut frame, fonts, layout, target);
    (frame, stats)
}

/// Fails unless `target` holds the white glyphs that `expected`, a [`reference`], says.
async fn holds(gpu: &Bare, target: &Texture, expected: &[f32], what: &str) {
    let (difference, at) = worst(&gpu.read_floats(target).await, expected);
    assert!(difference < 0.01, "{what}: {difference} at {at:?}");
}

/// How many textures `calls`, the functions that a draw called, made.
fn textures(calls: &str) -> usize {
    let calls = calls.split(' ');
    calls.filter(|call| *call == "createTexture").count()
}

/// `N` targets of a frame each.
fn targets<const N: usize>(gpu: &Bare) -> [Texture; N] {
    [(); N].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT))
}

async fn glyphs_that_come_while_frames_are_recorded_are_drawn_by_each() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut ui = ui_renderer(&gpu, FORMAT, GLYPH_ATLAS_BUDGET).expect("made");
    // Each frame adds glyphs to one page of coverage, and the third one's emoji make a page of colors.
    let layouts = [0, 1, 7].map(|script| Arc::new(sentence(&mut fonts, SCRIPTS[script], 1.0)));
    let targets = targets::<3>(&gpu);
    // All recorded, then all submitted.
    let mut frames = Vec::new();
    for ((layout, target), pages) in layouts.iter().zip(&targets).zip([1, 0, 1]) {
        made.calls();
        let (frame, stats) = recorded(&mut ui, &gpu, &fonts, layout, target);
        assert!(stats.rasterized > 0);
        assert_eq!(textures(&made.calls()), pages, "no page is copied");
        frames.push(frame);
    }
    for frame in frames {
        gpu.submit(frame);
    }
    for (layout, target) in layouts.iter().zip(&targets) {
        let expected = reference(&fonts, layout, [0, 0]);
        holds(&gpu, target, &expected, "a frame in flight").await;
    }
}

/// Atlases of one page, which the glyphs of one draw fill, so that those of the next take their room,
/// or their page, before the first is submitted: draws of a frame each, or all of one frame.
async fn glyphs_take_the_room_or_the_page_of_others_that_draws_not_submitted_still_read() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let crowding = crowding(&mut fonts);
    let kinds = [
        Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0)),
        emoji(&mut fonts),
    ];
    for (what, budget, layouts) in [
        ("room", COVERAGE_PAGE, crowding),
        ("page", COLORS_PAGE, kinds),
    ] {
        let expected = layouts
            .each_ref()
            .map(|layout| reference(&fonts, layout, [0, 0]));
        for one_frame in [false, true] {
            let targets = targets::<5>(&gpu);
            let kept = made.live();
            let mut ui = ui_renderer(&gpu, FORMAT, budget).expect("made");
            let mut frames = vec![gpu.begin()];
            for (index, target) in targets.iter().enumerate() {
                if index > 0 && !one_frame {
                    frames.push(gpu.begin());
                }
                let frame = frames.last_mut().expect("begun");
                let stats = draw(&mut ui, frame, &fonts, &layouts[index % 2], target);
                assert!(stats.rasterized > 0, "the glyphs before the last left");
                assert!(stats.atlas_bytes <= budget);
            }
            for frame in frames {
                gpu.submit(frame);
            }
            for (index, target) in targets.iter().enumerate() {
                let what = format!("{what}, one frame: {one_frame}, draw {index}");
                holds(&gpu, target, &expected[index % 2], &what).await;
            }
            drop(ui);
            assert_eq!(made.live(), kept, "{what}: left behind");
        }
    }
}

/// A host that submits each frame before it draws the next: the room of glyphs that no draw waits
/// for is written over where it is, and a page let go is destroyed as the next draw comes.
async fn pages_are_copied_or_kept_only_while_a_draw_is_not_submitted() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let target = gpu.target("own", WIDTH, HEIGHT, FORMAT);
    let kinds = [
        Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0)),
        emoji(&mut fonts),
    ];
    for (budget, layouts, pages) in [
        (COVERAGE_PAGE, crowding(&mut fonts), 0),
        (COLORS_PAGE, kinds, 1),
    ] {
        let mut ui = ui_renderer(&gpu, FORMAT, budget).expect("made");
        let mut live = Vec::new();
        for index in 0..6 {
            made.calls();
            let (frame, stats) = recorded(&mut ui, &gpu, &fonts, &layouts[index % 2], &target);
            assert!(stats.rasterized > 0);
            let calls = made.calls();
            live.push(made.live());
            if index > 0 {
                assert_eq!(textures(&calls), pages, "{calls}");
            }
            gpu.submit(frame);
        }
        // The slot of the first draw has grown by the second at the latest.
        assert_eq!(live[2..], [live[2]; 4], "a page kept for each draw");
    }
}

/// Draws whose glyphs take one another's room while others are not submitted, and that record nothing
/// themselves: refused, past those that may be in flight or for their target, or of a text that is
/// hidden. The page is copied for the first of them, and nothing reads the copy: the next write there.
async fn draws_that_record_nothing_copy_a_page_once_whatever_their_number() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let layouts = crowding(&mut fonts);
    let own = gpu.target("own", WIDTH, HEIGHT, FORMAT);
    let [shown, hidden] = [None, Some(Rect::new(0.0, 0.0, 0.0, 0.0))].map(|clip| {
        layouts.each_ref().map(|layout| {
            let mut list = DisplayList::new();
            let text = TextPrimitive {
                origin: [0.0, 0.0],
                layout: Arc::clone(layout),
                color: LinearColor::WHITE,
            };
            list.push(text, clip);
            list
        })
    });
    // The browser refuses to make it, and its object says what was asked.
    let large = gpu.target("large", 1 << 20, 1, FORMAT);
    assert_ne!(gpu.heard().await, "");
    for (what, before, lists, target) in [
        ("past those in flight", MAX_DRAWS_IN_FLIGHT, &shown, &own),
        ("into a target too large", 1, &shown, &large),
        ("of a text hidden", 1, &hidden, &own),
    ] {
        let kept = made.live();
        let mut ui = ui_renderer(&gpu, FORMAT, COVERAGE_PAGE).expect("made");
        let mut frame = gpu.begin();
        made.calls();
        for index in 0..before {
            draw(&mut ui, &mut frame, &fonts, &layouts[index % 2], &own);
        }
        assert_eq!(textures(&made.calls()), before, "{what}: one for each");
        for index in before..before + 10 {
            let drawn = ui.draw(&mut frame, &fonts, &lists[index % 2], |_| None, target);
            let recorded = drawn.is_ok_and(|stats| stats.canvas.passes > 0);
            assert!(!recorded, "{what}: recorded");
        }
        assert_eq!(textures(&made.calls()), 1, "{what}: copied again");
        gpu.submit(frame);
        drop(ui);
        assert_eq!(made.live(), kept, "{what}: left behind");
    }
}

/// Three frames, each of the eight choices of those that are abandoned, once all are recorded or
/// before the next one is, then the same three texts again: where the frames add glyphs to a page,
/// take the room of one another's, or let go of one another's page.
async fn frames_abandoned_leave_the_atlas_true_whichever_they_are() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let [english, arabic] = [0, 1].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let emoji = emoji(&mut fonts);
    let [first, second] = crowding(&mut fonts);
    for (what, budget, layouts) in [
        ("added", GLYPH_ATLAS_BUDGET, [&english, &arabic, &english]),
        (
            "in the room of others",
            COVERAGE_PAGE,
            [&first, &second, &first],
        ),
        ("in another page", COLORS_PAGE, [&english, &emoji, &english]),
    ] {
        let expected = layouts.map(|layout| reference(&fonts, layout, [0, 0]));
        for (abandoned, at_once) in (0..8u32).flat_map(|some| [(some, false), (some, true)]) {
            let mut ui = ui_renderer(&gpu, FORMAT, budget).expect("made");
            let targets = targets::<6>(&gpu);
            let is_abandoned = |index: usize| abandoned & (1 << index) != 0;
            let mut frames = Vec::new();
            for (index, layout) in layouts.iter().enumerate() {
                let (frame, _) = recorded(&mut ui, &gpu, &fonts, layout, &targets[index]);
                if at_once && is_abandoned(index) {
                    ui.abandon(frame);
                } else {
                    frames.push((index, frame));
                }
            }
            let (dropped, kept): (Vec<_>, Vec<_>) = frames
                .into_iter()
                .partition(|&(index, _)| is_abandoned(index));
            for (_, frame) in dropped {
                ui.abandon(frame);
            }
            for (_, frame) in kept {
                gpu.submit(frame);
            }
            for (index, layout) in layouts.iter().enumerate() {
                let (frame, _) = recorded(&mut ui, &gpu, &fonts, layout, &targets[3 + index]);
                gpu.submit(frame);
            }
            for (index, target) in targets.iter().enumerate() {
                if index >= 3 || !is_abandoned(index) {
                    let what = format!("{what}, {abandoned:#b} abandoned, frame {index}");
                    holds(&gpu, target, &expected[index % 3], &what).await;
                }
            }
        }
    }
}

/// A frame abandoned while the browser may still be asked for others: the next draw takes the memory
/// that it held.
async fn a_frame_abandoned_gives_what_it_held_to_the_next() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut ui = ui_renderer(&gpu, FORMAT, GLYPH_ATLAS_BUDGET).expect("made");
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let [first, second] = targets(&gpu);
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, &layout, &first);
    ui.abandon(frame);
    made.calls();
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, &layout, &second);
    assert_eq!(made.calls(), "", "the memory of the first is used again");
    gpu.submit(frame);
    let expected = reference(&fonts, &layout, [0, 0]);
    holds(&gpu, &second, &expected, "the next").await;
}

/// A list whose clips hide its text gives the atlas glyphs, and records nothing.
async fn a_list_that_draws_nothing_leaves_its_glyphs_to_the_next() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::new().await, GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let mut hidden = DisplayList::new();
    hidden.push(
        TextPrimitive {
            origin: [0.0, 0.0],
            layout: Arc::clone(&layout),
            color: LinearColor::WHITE,
        },
        Some(Rect::new(0.0, 0.0, 0.0, 0.0)),
    );
    let [first, second] = targets(&gpu);
    let stats = gpu
        .record(|frame| ui.draw(frame, &fonts, &hidden, |_| None, &first))
        .expect("drawn");
    assert_eq!((stats.canvas.items, stats.canvas.passes), (0, 0));
    assert!(stats.rasterized > 0);
    let (frame, stats) = recorded(&mut ui, &gpu, &fonts, &layout, &second);
    assert_eq!(stats.rasterized, 0);
    gpu.submit(frame);
    let expected = reference(&fonts, &layout, [0, 0]);
    holds(&gpu, &second, &expected, "the next list").await;
}

/// Texts of coverage and of colors that scroll, with two frames in flight, as a host that submits a
/// frame once the next is recorded.
async fn a_steady_frame_makes_nothing_writes_no_glyph_and_rasterizes_none() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut ui = ui_renderer(&gpu, FORMAT, GLYPH_ATLAS_BUDGET).expect("made");
    let layouts = [0, 1, 5, 7].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let target = gpu.target("steady", WIDTH, HEIGHT, FORMAT);
    let mut earlier = None;
    let mut written = 0;
    for frame in 0..24 {
        if frame == 12 {
            assert!(made.calls().contains("createTexture"));
            written = made.written();
            assert!(written > 0);
        }
        let mut list = DisplayList::new();
        for (row, layout) in layouts.iter().enumerate() {
            let text = TextPrimitive {
                origin: [0.0, (frame * 7 % 40 + row * 30) as f32],
                layout: Arc::clone(layout),
                color: LinearColor::WHITE,
            };
            list.push(text, None);
        }
        let mut now = gpu.begin();
        let stats = ui
            .draw(&mut now, &fonts, &list, |_| None, &target)
            .expect("drawn");
        assert_eq!(stats.atlas_bytes, COVERAGE_PAGE + COLORS_PAGE);
        if frame > 0 {
            assert_eq!((stats.rasterized, stats.left_out_glyphs), (0, 0));
        }
        if let Some(earlier) = earlier.replace(now) {
            gpu.submit(earlier);
        }
        gpu.wait_idle().await;
    }
    gpu.submit(earlier.expect("the last frame"));
    assert_eq!(made.calls(), "", "called by a steady frame");
    assert_eq!(made.written(), written, "written by a steady frame");
}

/// `layout` drawn in a frame of its own over a target of its own, read back.
async fn read_back(
    ui: &mut UiRenderer,
    gpu: &Bare,
    fonts: &Fonts,
    layout: &Arc<TextLayout>,
) -> Result<Vec<f32>, Error> {
    let target = gpu.target("own", WIDTH, HEIGHT, FORMAT);
    let list = text_list(layout, [0.0, 0.0]);
    gpu.record(|frame| ui.draw(frame, fonts, &list, |_| None, &target))?;
    Ok(gpu.read_floats(&target).await.pixels)
}

/// Whether `error` is what the browser says of an object that it refused: for want of memory where
/// `memory`, else for its description.
fn told(error: &Error, memory: bool) -> bool {
    match error {
        Error::OutOfMemory { .. } => memory,
        Error::Refused { message, .. } => !memory && !message.is_empty(),
        _ => false,
    }
}

/// A draw that makes pages: the atlas's first, one in the place of another, or one that goes on for
/// the draw before, which is not submitted yet. What the browser refuses of it is told once, by the
/// next draw, and the one after draws the list whole. The frame drawn meanwhile is refused as it is
/// submitted, which the device alone is told.
async fn each_object_refused_for_a_list_comes_out_of_the_next_and_the_one_after_is_whole() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let [english, mixed] = [0, 7].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let emoji = emoji(&mut fonts);
    let [first, second] = crowding(&mut fonts);
    for (budget, before, submitted, layout, pages) in [
        (GLYPH_ATLAS_BUDGET, None, true, &mixed, 2),
        (COLORS_PAGE, Some(&english), true, &emoji, 1),
        (COVERAGE_PAGE, Some(&first), false, &second, 1),
    ] {
        let expected = {
            let mut ui = ui_renderer(&gpu, FORMAT, budget).expect("made");
            let drawn = read_back(&mut ui, &gpu, &fonts, layout).await;
            drawn.expect("drawn")
        };
        for memory in [false, true] {
            for through in 0..pages {
                let kept = made.live();
                let mut ui = ui_renderer(&gpu, FORMAT, budget).expect("made");
                let earlier = before.map(|before| {
                    let target = gpu.target("before", WIDTH, HEIGHT, FORMAT);
                    let (frame, _) = recorded(&mut ui, &gpu, &fonts, before, &target);
                    (frame, target, reference(&fonts, before, [0, 0]))
                });
                let mut waiting = None;
                match earlier {
                    Some((frame, ..)) if submitted => gpu.submit(frame),
                    earlier => waiting = earlier,
                }
                let target = gpu.target("refused", WIDTH, HEIGHT, FORMAT);
                made.calls();
                made.refuse(through, memory);
                let (frame, _) = recorded(&mut ui, &gpu, &fonts, layout, &target);
                let calls = made.calls();
                assert_eq!(textures(&calls), pages, "{calls}");
                if let Some((frame, target, expected)) = waiting {
                    gpu.submit(frame);
                    holds(&gpu, &target, &expected, "the frame before").await;
                }
                gpu.submit(frame);
                assert_ne!(gpu.heard().await, "", "{calls}: the frame is refused");
                let error = read_back(&mut ui, &gpu, &fonts, layout).await;
                let error = error.expect_err("known now");
                assert!(told(&error, memory), "{calls}, {through}: {error:?}");
                let again = read_back(&mut ui, &gpu, &fonts, layout).await;
                assert!(again.expect("drawn") == expected, "drawn otherwise");
                drop(ui);
                let targets = if before.is_some() { 4 } else { 3 };
                let left = made.live() - kept;
                assert_eq!(left, targets, "{calls}, {through}: more than the targets");
            }
        }
    }
}

/// A page refused, whose glyphs' room others take before the browser says so: the texture in which it
/// goes on holds nothing either, and what is told is why the first was refused.
async fn a_page_refused_that_goes_on_in_another_texture_is_told_as_the_first_was() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut ui = ui_renderer(&gpu, FORMAT, COVERAGE_PAGE).expect("made");
    let layouts = crowding(&mut fonts);
    let [first, second] = targets(&gpu);
    let mut frame = gpu.begin();
    made.refuse(0, true);
    draw(&mut ui, &mut frame, &fonts, &layouts[0], &first);
    made.calls();
    draw(&mut ui, &mut frame, &fonts, &layouts[1], &second);
    assert_eq!(textures(&made.calls()), 1, "the page goes on in another");
    gpu.submit(frame);
    assert_ne!(gpu.heard().await, "", "the frame is refused");
    let error = read_back(&mut ui, &gpu, &fonts, &layouts[1]).await;
    let error = error.expect_err("known now");
    assert!(told(&error, true), "{error:?}");
    let expected = reference(&fonts, &layouts[1], [0, 0]);
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, &layouts[1], &second);
    gpu.submit(frame);
    holds(&gpu, &second, &expected, "the one after").await;
}

/// A page refused, whose place another took before the browser said so: the next draw tells it all the
/// same, once, for the frame that read it shows nothing new.
async fn a_page_refused_is_told_though_the_atlas_let_go_of_it_before() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut ui = ui_renderer(&gpu, FORMAT, COLORS_PAGE).expect("made");
    let english = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let emoji = emoji(&mut fonts);
    let [first, second, third] = targets(&gpu);
    made.refuse(0, false);
    for (layout, target) in [(&english, &first), (&emoji, &second)] {
        let (frame, _) = recorded(&mut ui, &gpu, &fonts, layout, target);
        gpu.submit(frame);
    }
    assert_ne!(gpu.heard().await, "", "the first frame is refused");
    let expected = reference(&fonts, &emoji, [0, 0]);
    holds(&gpu, &second, &expected, "the second").await;
    let error = read_back(&mut ui, &gpu, &fonts, &emoji).await;
    assert!(told(&error.map(|_| ()).expect_err("known now"), false));
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, &emoji, &third);
    gpu.submit(frame);
    holds(&gpu, &third, &expected, "the one after").await;
}

/// A page refused while a draw that reads another is not submitted: every page leaves the atlas, and
/// that draw still shows its glyphs.
async fn a_page_refused_takes_no_other_from_the_draws_that_read_it() {
    let mut fonts = fonts();
    let gpu = Bare::new().await;
    let made = StandIn::new(&gpu.device());
    let mut ui = ui_renderer(&gpu, FORMAT, GLYPH_ATLAS_BUDGET).expect("made");
    let english = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let emoji = emoji(&mut fonts);
    let [first, second, third] = targets(&gpu);
    let (before, _) = recorded(&mut ui, &gpu, &fonts, &english, &first);
    made.refuse(0, false);
    let (refused, _) = recorded(&mut ui, &gpu, &fonts, &emoji, &second);
    // The browser says so while neither is submitted.
    gpu.wait_idle().await;
    let mut frame = gpu.begin();
    let list = text_list(&english, [0.0, 0.0]);
    let error = ui.draw(&mut frame, &fonts, &list, |_| None, &third);
    assert!(told(&error.expect_err("known now"), false));
    let stats = draw(&mut ui, &mut frame, &fonts, &english, &third);
    assert!(stats.rasterized > 0, "the atlas starts again");
    gpu.submit(before);
    gpu.submit(refused);
    gpu.submit(frame);
    assert_ne!(gpu.heard().await, "", "the frame between is refused");
    let expected = reference(&fonts, &english, [0, 0]);
    for (target, what) in [(&first, "the frame before"), (&third, "the one after")] {
        holds(&gpu, target, &expected, what).await;
    }
}

/// The list's renderer goes with its device, and another on a new device rasterizes the glyphs again.
async fn a_device_lost_comes_out_of_every_list_and_a_new_renderer_draws_it_on_another() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::new().await, GLYPH_ATLAS_BUDGET);
    let [english, emoji] = [0, 7].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let target = gpu.target("lost", WIDTH, HEIGHT, FORMAT);
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, &english, &target);
    gpu.submit(frame);
    let lost = gpu.lose();
    // A page made and glyphs written on the lost device, before the browser says so.
    let (frame, stats) = recorded(&mut ui, &gpu, &fonts, &emoji, &target);
    assert!(stats.rasterized > 0);
    gpu.submit(frame);
    lost.await;
    let list = text_list(&english, [0.0, 0.0]);
    for _ in 0..2 {
        let error = gpu
            .record(|frame| ui.draw(frame, &fonts, &list, |_| None, &target))
            .expect_err("lost");
        assert!(matches!(error, Error::DeviceLost), "{error:?}");
    }
    let mut again = Setup::on(Bare::new().await, GLYPH_ATLAS_BUDGET);
    let (image, stats) = again.draw(&fonts, &list).await;
    assert!(stats.rasterized > 0);
    let (difference, at) = worst(&image, &reference(&fonts, &english, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}

tests! {
    glyphs_that_come_while_frames_are_recorded_are_drawn_by_each,
    glyphs_take_the_room_or_the_page_of_others_that_draws_not_submitted_still_read,
    pages_are_copied_or_kept_only_while_a_draw_is_not_submitted,
    draws_that_record_nothing_copy_a_page_once_whatever_their_number,
    frames_abandoned_leave_the_atlas_true_whichever_they_are,
    a_frame_abandoned_gives_what_it_held_to_the_next,
    a_list_that_draws_nothing_leaves_its_glyphs_to_the_next,
    a_steady_frame_makes_nothing_writes_no_glyph_and_rasterizes_none,
    each_object_refused_for_a_list_comes_out_of_the_next_and_the_one_after_is_whole,
    a_page_refused_that_goes_on_in_another_texture_is_told_as_the_first_was,
    a_page_refused_is_told_though_the_atlas_let_go_of_it_before,
    a_page_refused_takes_no_other_from_the_draws_that_read_it,
    a_device_lost_comes_out_of_every_list_and_a_new_renderer_draws_it_on_another,
}
