//! What every interface that records into its host's frames promises of the glyphs' atlas: the frames
//! in flight each read their own glyphs, while others come, take their room or their page; a frame
//! that the GPU never draws leaves the atlas true; a steady frame rasterizes nothing.
//!
//! `drawing_vulkan.rs`, `drawing_d3d12.rs` and `drawing_metal.rs` each hold this module beside
//! `drawing/mod.rs`, and name `interface` their host. The functions that are no test are the frames of
//! one: each file looks, once each is recorded, at what its interface was asked.

use std::sync::Arc;

use slime_color::LinearColor;
use uwui::Rect;
use uwui::display::{DisplayList, ImageKey, ImageKind, ImagePrimitive, TextPrimitive};
use uwui::text::{Fonts, TextBounds, TextLayout, TextStyle};
use uwui_render::{Error, GLYPH_ATLAS_BUDGET, UiStats};

use crate::drawing::{FORMAT, HEIGHT, Setup, WIDTH, crowding, reference, worst};
use crate::interface::{Bare, Recording, Texture, TextureFormat, TextureView, UiRenderer, view};
use crate::texts::{SCRIPTS, fonts, sentence, text_list};

/// The memory of a page of coverage, and of one of colors.
pub const COVERAGE_PAGE: u64 = 1 << 20;
pub const COLORS_PAGE: u64 = 4 << 20;

/// Emoji alone, whose glyphs all go into a page of colors.
pub fn emoji(fonts: &mut Fonts) -> Arc<TextLayout> {
    let style = TextStyle {
        fonts: vec!["Noto Color Emoji".to_owned()],
        size: 32.0,
        ..TextStyle::default()
    };
    let text = "\u{2705}\u{1F7E2}\u{1F4BB}";
    Arc::new(fonts.lay_out(text, &style, 1.0, TextBounds::default()))
}

/// `layout`, white, recorded in a new frame over a target of its own.
pub fn recorded(
    ui: &mut UiRenderer,
    gpu: &Bare,
    fonts: &Fonts,
    layout: &Arc<TextLayout>,
    target: &Texture,
) -> (Recording, UiStats) {
    let mut frame = gpu.begin();
    let list = text_list(layout, [0.0, 0.0]);
    let stats = ui
        .draw(&mut frame, fonts, &list, |_| None, target)
        .expect("drawn");
    assert_eq!(stats.left_out_glyphs, 0);
    (frame, stats)
}

/// Fails unless `target` holds the white glyphs that `expected`, a [`reference`], says.
pub fn holds(gpu: &Bare, target: &Texture, expected: &[f32], what: &str) {
    let (difference, at) = worst(&gpu.read_floats(target), expected);
    assert!(difference < 0.01, "{what}: {difference} at {at:?}");
}

#[test]
fn glyphs_copied_while_two_frames_are_in_flight_are_drawn_by_each() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::new(GLYPH_ATLAS_BUDGET);
    // Each frame adds glyphs to one page of coverage, and the third one's emoji make a page of colors.
    let layouts = [0, 1, 7].map(|script| Arc::new(sentence(&mut fonts, SCRIPTS[script], 1.0)));
    let targets = layouts
        .each_ref()
        .map(|_| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    // All recorded, then all submitted: the first two are in flight as the third one's glyphs come.
    let mut frames = Vec::new();
    for (layout, target) in layouts.iter().zip(&targets) {
        let (frame, stats) = recorded(&mut ui, &gpu, &fonts, layout, target);
        assert!(stats.rasterized > 0);
        frames.push(frame);
    }
    for frame in frames {
        gpu.submit(frame);
    }
    for (layout, target) in layouts.iter().zip(&targets) {
        let expected = reference(&fonts, layout, [0, 0]);
        holds(&gpu, target, &expected, "a frame in flight");
    }
}

/// On `gpu`, an atlas of one page of coverage, which the glyphs of one frame fill, so that those of
/// the next take their room while it is in flight, four times over.
pub fn glyphs_take_the_room_of_others(gpu: Bare, mut look: impl FnMut()) {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(gpu, COVERAGE_PAGE);
    let layouts = crowding(&mut fonts);
    let expected = layouts
        .each_ref()
        .map(|layout| reference(&fonts, layout, [0, 0]));
    let targets = [(); 5].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    let mut frames = Vec::new();
    for (index, target) in targets.iter().enumerate() {
        let (frame, stats) = recorded(&mut ui, &gpu, &fonts, &layouts[index % 2], target);
        assert!(
            stats.rasterized > 0,
            "the glyphs of the frame before the last left"
        );
        assert_eq!(stats.atlas_bytes, COVERAGE_PAGE);
        look();
        frames.push(frame);
    }
    for frame in frames {
        gpu.submit(frame);
    }
    for (index, target) in targets.iter().enumerate() {
        holds(&gpu, target, &expected[index % 2], "a frame in flight");
    }
}

/// On `gpu`, an atlas that holds a page of colors or pages of coverage, and four frames that ask for
/// one, then for the other: the second lets go of a page while the first, which reads it, is in
/// flight, and the fourth is recorded once the three before are finished. `look` is given each one's
/// place.
pub fn a_page_is_let_go_while_a_frame_that_reads_it_is_in_flight(
    gpu: Bare,
    mut look: impl FnMut(usize),
) {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(gpu, COLORS_PAGE);
    let english = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let emoji = emoji(&mut fonts);
    let layouts = [&english, &emoji, &emoji, &emoji];
    let targets = layouts.map(|_| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    let (mut frames, mut bytes) = (Vec::new(), Vec::new());
    for (index, (layout, target)) in layouts.iter().zip(&targets).enumerate().take(3) {
        let (frame, stats) = recorded(&mut ui, &gpu, &fonts, layout, target);
        look(index);
        frames.push(frame);
        bytes.push(stats.atlas_bytes);
    }
    assert_eq!(bytes, [COVERAGE_PAGE, COLORS_PAGE, COLORS_PAGE]);
    for frame in frames {
        gpu.submit(frame);
    }
    gpu.wait_idle();
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, layouts[3], &targets[3]);
    look(3);
    gpu.submit(frame);
    for (layout, target) in layouts.iter().zip(&targets) {
        let expected = reference(&fonts, layout, [0, 0]);
        holds(&gpu, target, &expected, "a frame in flight");
    }
}

#[test]
fn a_frame_abandoned_after_it_copied_glyphs_leaves_them_to_the_next() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::new(GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let targets = [(); 2].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    let (frame, stats) = recorded(&mut ui, &gpu, &fonts, &layout, &targets[0]);
    assert!(stats.rasterized > 0);
    ui.abandon(frame);
    let (frame, stats) = recorded(&mut ui, &gpu, &fonts, &layout, &targets[1]);
    assert_eq!(
        stats.rasterized, 0,
        "their images are kept, and copied again"
    );
    gpu.submit(frame);
    let expected = reference(&fonts, &layout, [0, 0]);
    holds(&gpu, &targets[1], &expected, "the next frame");
}

/// As above, but the next frame that the GPU finishes draws no list: the glyphs are in no page yet.
#[test]
fn a_frame_abandoned_leaves_its_glyphs_to_copy_whatever_is_finished_since() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::new(GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let targets = [(); 2].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, &layout, &targets[0]);
    ui.abandon(frame);
    gpu.submit(gpu.begin());
    gpu.wait_idle();
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, &layout, &targets[1]);
    gpu.submit(frame);
    let expected = reference(&fonts, &layout, [0, 0]);
    holds(&gpu, &targets[1], &expected, "the next list");
}

/// On `gpu`, twelve times two frames that are dropped, each over the page of the one before: `look`
/// must find the same each time.
pub fn frames_are_abandoned_in_a_row(gpu: Bare, mut look: impl FnMut()) {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(gpu, COLORS_PAGE);
    let layouts = [
        Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0)),
        emoji(&mut fonts),
    ];
    let target = gpu.target("own", WIDTH, HEIGHT, FORMAT);
    for _ in 0..12 {
        for layout in &layouts {
            let (frame, _) = recorded(&mut ui, &gpu, &fonts, layout, &target);
            ui.abandon(frame);
        }
        look();
    }
}

/// A frame of several draws, each letting go of the page that the one before reads, once every frame
/// before is finished.
#[test]
fn a_page_let_go_by_a_draw_lives_as_long_as_the_frame_that_reads_it() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::new(COLORS_PAGE);
    let layouts = [
        Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0)),
        emoji(&mut fonts),
    ];
    let targets = [(); 4].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    gpu.wait_idle();
    let mut frame = gpu.begin();
    for (index, target) in targets.iter().enumerate() {
        let list = text_list(&layouts[index % 2], [0.0, 0.0]);
        ui.draw(&mut frame, &fonts, &list, |_| None, target)
            .expect("drawn");
    }
    gpu.submit(frame);
    for (index, target) in targets.iter().enumerate() {
        let expected = reference(&fonts, &layouts[index % 2], [0, 0]);
        holds(&gpu, target, &expected, "a draw of the frame");
    }
}

/// Three frames, each of the eight choices of those that are abandoned, once all are recorded or
/// before the next one is, then the same three texts again: where the frames add glyphs to a page,
/// take the room of one another's, or let go of one another's page.
#[test]
fn frames_abandoned_leave_the_atlas_true_whichever_they_are() {
    let mut fonts = fonts();
    let gpu = Bare::new();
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
            let Setup { mut ui, .. } = Setup::on(gpu.clone(), budget);
            let targets = [(); 6].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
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
                    holds(&gpu, target, &expected[index % 3], &what);
                }
            }
        }
    }
}

/// On `gpu`, a list whose clips hide its text, which gives the atlas glyphs and the GPU nothing to do:
/// `look` must find that nothing was recorded. The next list draws the glyphs.
pub fn a_list_that_draws_nothing_leaves_its_glyphs_to_the_next(gpu: Bare, look: impl FnOnce()) {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(gpu, GLYPH_ATLAS_BUDGET);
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
    let targets = [(); 2].map(|()| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    let stats = gpu
        .record(|frame| ui.draw(frame, &fonts, &hidden, |_| None, &targets[0]))
        .expect("drawn");
    assert_eq!((stats.canvas.items, stats.canvas.passes), (0, 0));
    assert!(stats.rasterized > 0);
    look();
    let (frame, stats) = recorded(&mut ui, &gpu, &fonts, &layout, &targets[1]);
    assert_eq!(stats.rasterized, 0);
    gpu.submit(frame);
    let expected = reference(&fonts, &layout, [0, 0]);
    holds(&gpu, &targets[1], &expected, "the next list");
}

/// An image of the program's, and a list that draws it beside texts, `down` pixels lower.
pub struct Page {
    layouts: Vec<Arc<TextLayout>>,
    image: TextureView,
}

impl Page {
    pub fn new(gpu: &Bare, layouts: Vec<Arc<TextLayout>>) -> Self {
        let texels = [90, 160, 30, 200];
        let texture = gpu.texture("image", 1, 1, TextureFormat::Rgba8UnormSrgb, &texels);
        Self {
            layouts,
            image: view(&texture),
        }
    }

    fn list(&self, down: f32) -> DisplayList {
        let mut list = DisplayList::new();
        list.push(
            ImagePrimitive {
                rect: Rect::new(500.0, down, 100.0, 40.0),
                image: ImageKey(1),
                part: Rect::new(0.0, 0.0, 1.0, 1.0),
                kind: ImageKind::Color,
                color: LinearColor::WHITE,
            },
            None,
        );
        for (index, layout) in self.layouts.iter().enumerate() {
            list.push(
                TextPrimitive {
                    origin: [4.0 * index as f32, 30.0 * index as f32 + down],
                    layout: Arc::clone(layout),
                    color: LinearColor::rgba(0.9, 0.7, 0.2, 0.8),
                },
                None,
            );
        }
        list
    }
}

/// On `gpu`, a page that scrolls, for 24 frames with two in flight, as a host that waits for the frame
/// before the last. `look` is given each one's place: from the 12th on, each slot has grown, and a
/// frame that copied the glyphs is finished.
pub fn a_page_scrolls(gpu: Bare, mut look: impl FnMut(usize)) {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(gpu, GLYPH_ATLAS_BUDGET);
    let layouts = [0, 1, 5, 7].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let page = Page::new(&gpu, layouts.to_vec());
    let target = gpu.target("steady", WIDTH, HEIGHT, FORMAT);
    let mut earlier = None;
    for frame in 0..24 {
        let mut now = gpu.begin();
        let list = page.list((frame * 7 % 40) as f32);
        let stats = ui
            .draw(&mut now, &fonts, &list, |_| Some(&page.image), &target)
            .expect("drawn");
        // The frame before is submitted once this one is recorded: two are always in flight.
        if let Some(earlier) = earlier.replace(now) {
            gpu.submit(earlier);
        }
        gpu.wait_idle();
        look(frame);
        assert_eq!(stats.atlas_bytes, COVERAGE_PAGE + COLORS_PAGE);
        if frame >= 12 {
            assert_eq!((stats.rasterized, stats.left_out_glyphs), (0, 0));
        }
    }
    gpu.submit(earlier.expect("the last frame"));
}

/// `page`'s list drawn over a target of its own, read back.
pub fn read_back(
    ui: &mut UiRenderer,
    gpu: &Bare,
    fonts: &Fonts,
    page: &Page,
) -> Result<Vec<u8>, Error> {
    let target = gpu.target("own", WIDTH, HEIGHT, FORMAT);
    let list = page.list(3.0);
    gpu.record(|frame| ui.draw(frame, fonts, &list, |_| Some(&page.image), &target))?;
    Ok(gpu.read_bytes_of(&target))
}
