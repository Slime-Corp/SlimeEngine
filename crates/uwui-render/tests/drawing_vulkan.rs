//! Display lists drawn with Vulkan itself: the tests of `drawing/mod.rs`, which run on every graphics
//! interface, and what the contract of `uwui_render::vulkan` says beside them of the glyphs' atlas:
//! the frames in flight each read their own glyphs, while others come, take their room or their
//! page; a frame never submitted leaves the atlas true; the copies and the passes wait for one
//! another; a steady frame makes nothing, copies nothing and rasterizes nothing; each call that Vulkan
//! can refuse, refused in turn, comes out as an error, leaks nothing, and leaves a renderer that draws
//! the same list whole. What a draw records is read on the GPU as it is, then on one told for a card,
//! whose memory is its own (`common/card.rs`).
//! These are of Vulkan's path alone: with wgpu, the host numbers no frame and abandons none, its queue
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

/// What `drawing/mod.rs` asks of the host of an interface.
mod interface {
    pub use crate::lists_on_vulkan::{UiRenderer, ui_renderer};
    pub use crate::on_vulkan::{Bare, Texture, TextureFormat, TextureView, view};
}

use std::sync::Arc;

use ash::vk;
use card::Through;
use commands::{Bytes, Command, Turn};
use drawing::{FORMAT, HEIGHT, Setup, WIDTH, crowding, reference, worst};
use interface::{Bare, Texture, TextureFormat, TextureView, UiRenderer, ui_renderer, view};
use on_vulkan::Recording;
use slime_color::LinearColor;
use texts::{SCRIPTS, fonts, sentence, text_list};
use uwui::Rect;
use uwui::display::{DisplayList, ImageKey, ImageKind, ImagePrimitive, TextPrimitive};
use uwui::text::{Fonts, TextBounds, TextLayout, TextStyle};
use uwui_render::{ATLAS_PAGE_SIZE, Error, GLYPH_ATLAS_BUDGET, UiStats};

/// The memory of a page of coverage, and of one of colors.
const COVERAGE_PAGE: u64 = 1 << 20;
const COLORS_PAGE: u64 = 4 << 20;

/// Emoji alone, whose glyphs all go into a page of colors.
fn emoji(fonts: &mut Fonts) -> Arc<TextLayout> {
    let style = TextStyle {
        fonts: vec!["Noto Color Emoji".to_owned()],
        size: 32.0,
        ..TextStyle::default()
    };
    let text = "\u{2705}\u{1F7E2}\u{1F4BB}";
    Arc::new(fonts.lay_out(text, &style, 1.0, TextBounds::default()))
}

/// `layout`, white, recorded in a new frame over a target of its own.
fn recorded(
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
fn holds(gpu: &Bare, target: &Texture, expected: &[f32], what: &str) {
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

/// An atlas of one page of coverage, which the glyphs of one frame fill, so that those of the next
/// take their room while it is in flight, four times over.
#[test]
fn glyphs_take_the_room_of_others_that_frames_in_flight_still_read() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::through(commands::stand_in), COVERAGE_PAGE);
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
        // The glyphs that left are not copied again under those that took their room.
        lie_apart(&copied(&recorded_commands(), NEW).1);
        frames.push(frame);
    }
    for frame in frames {
        gpu.submit(frame);
    }
    for (index, target) in targets.iter().enumerate() {
        holds(&gpu, target, &expected[index % 2], "a frame in flight");
    }
}

/// An atlas that holds a page of colors or pages of coverage, and frames that ask for one, then for
/// the other: the page let go lives as long as a frame that may read it is in flight, no longer.
#[test]
fn a_page_let_go_lives_until_the_frame_that_let_go_of_it_is_finished() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::through(refusals::stand_in), COLORS_PAGE);
    let english = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let emoji = emoji(&mut fonts);
    let layouts = [&english, &emoji, &emoji, &emoji];
    let targets = layouts.map(|_| gpu.target("own", WIDTH, HEIGHT, FORMAT));
    let (mut frames, mut live, mut bytes) = (Vec::new(), Vec::new(), Vec::new());
    for (layout, target) in layouts.iter().zip(&targets).take(3) {
        let (frame, stats) = recorded(&mut ui, &gpu, &fonts, layout, target);
        frames.push(frame);
        live.push(refusals::live());
        bytes.push(stats.atlas_bytes);
    }
    assert_eq!(bytes, [COVERAGE_PAGE, COLORS_PAGE, COLORS_PAGE]);
    // The third frame takes a slot, as the second did, which made its page too: an image, its view and
    // its memory.
    let slot = live[2] - live[1];
    assert_eq!(live[1] - live[0], slot + 3, "the page let go is kept");
    for frame in frames {
        gpu.submit(frame);
    }
    gpu.wait_idle();
    let (frame, _) = recorded(&mut ui, &gpu, &fonts, layouts[3], &targets[3]);
    // The slots of the three finished frames let go of their targets' views and framebuffers too, and
    // this frame made one of each: four objects less.
    assert_eq!(refusals::live(), live[2] - 3 - 4, "the page let go is gone");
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

/// Frames that are all dropped, each over the page of the one before: a page that no frame in flight
/// reads is not kept until a frame is finished.
#[test]
fn frames_abandoned_in_a_row_keep_no_page_of_one_another() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::through(refusals::stand_in), COLORS_PAGE);
    let layouts = [
        Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0)),
        emoji(&mut fonts),
    ];
    let target = gpu.target("own", WIDTH, HEIGHT, FORMAT);
    let live = [(); 12].map(|()| {
        for layout in &layouts {
            let (frame, _) = recorded(&mut ui, &gpu, &fonts, layout, &target);
            ui.abandon(frame);
        }
        refusals::live()
    });
    assert_eq!(live, [live[0]; 12]);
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

/// A list whose clips hide its text gives the atlas glyphs, and the GPU nothing to do.
#[test]
fn a_list_that_draws_nothing_records_nothing_and_leaves_its_glyphs_to_the_next() {
    let mut fonts = fonts();
    let Setup { mut ui, gpu } = Setup::on(Bare::through(commands::stand_in), GLYPH_ATLAS_BUDGET);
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
    let recorded_for_nothing = commands::take();
    assert!(recorded_for_nothing.is_empty(), "{recorded_for_nothing:?}");
    let (frame, stats) = recorded(&mut ui, &gpu, &fonts, &layout, &targets[1]);
    assert_eq!(stats.rasterized, 0);
    gpu.submit(frame);
    let expected = reference(&fonts, &layout, [0, 0]);
    holds(&gpu, &targets[1], &expected, "the next list");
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

/// An image of the program's, and a list that draws it beside texts, `down` pixels lower.
struct Page {
    layouts: Vec<Arc<TextLayout>>,
    image: TextureView,
}

impl Page {
    fn new(gpu: &Bare, layouts: Vec<Arc<TextLayout>>) -> Self {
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

/// A page that scrolls, with two frames in flight, as a host that waits for the frame before the
/// last: once each slot has grown and a frame that copied the glyphs is finished, a draw makes the
/// view and the framebuffer of its target, reads a time back, and records its pass.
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
    let mut fonts = fonts();
    let gpu = Bare::through(through);
    let Setup { mut ui, .. } = Setup::on(gpu.clone(), GLYPH_ATLAS_BUDGET);
    let layouts = [0, 1, 5, 7].map(|at| Arc::new(sentence(&mut fonts, SCRIPTS[at], 1.0)));
    let page = Page::new(&gpu, layouts.to_vec());
    let target = gpu.target("steady", WIDTH, HEIGHT, FORMAT);
    let mut earlier = None;
    let mut called = Vec::new();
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
        let (calls, commands) = (refusals::take_calls(), recorded_commands());
        assert_eq!(stats.atlas_bytes, COVERAGE_PAGE + COLORS_PAGE);
        if frame < 12 {
            continue;
        }
        called.extend(calls);
        assert_eq!((stats.rasterized, stats.left_out_glyphs), (0, 0));
        assert!(matches!(commands[..], [Command::Pass]), "{commands:?}");
    }
    gpu.submit(earlier.expect("the last frame"));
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

/// `page`'s list drawn over a target of its own, read back.
fn read_back(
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
    let (image, stats) = again.draw(&fonts, &text_list(&layout, [0.0, 0.0]));
    assert!(stats.rasterized > 0);
    let (difference, at) = worst(&image, &reference(&fonts, &layout, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}
