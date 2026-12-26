//! Display lists drawn through the canvas, read back from a target of floats and compared with the
//! same glyphs rasterized and laid over black by the CPU: the text of each writing system of
//! uwui's tests, at scales 1 and 2; an atlas within its budget, its glyphs that no draw asked
//! for the longest leaving first; images as the program gives them; a lost device, on which a list
//! draws nothing without a panic, after which a new renderer draws the text again; a tree of
//! elements drawn where its layout places it; and a window's frame drawn with its shadow outside
//! it, its corners rounded, the program's content within it, none of it once maximized. Runs on a bare wgpu device of whatever adapter the
//! machine offers (`common/mod.rs`), as a host that is not the engine opens one.

use std::path::{Path, PathBuf};
use std::sync::Arc;

#[expect(
    dead_code,
    reason = "this file reads targets of floats alone, and times nothing"
)]
mod common;

use common::{Bare, FloatImage, view};
use slime_color::LinearColor;
use uwui::Rect;
use uwui::display::{
    BoxPrimitive, DisplayList, GradientPrimitive, ImageKey, ImageKind, ImagePrimitive, Primitive,
    ShadowPrimitive, TextPrimitive,
};
use uwui::host::TargetId;
use uwui::host::TargetSize;
use uwui::style::{Align, Dimension};
use uwui::text::{Fonts, GlyphPixels, GlyphRasterizer, TextBounds, TextLayout, TextStyle};
use uwui::tree::{Element, LayoutDirection, RootSettings, Ui};
use uwui_render::{ATLAS_PAGE_SIZE, UiRenderer};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const WIDTH: u32 = 640;
const HEIGHT: u32 = 160;

/// Each writing system of uwui's tests: its text's file, its stack, its language.
const SCRIPTS: &[(&str, [&str; 2], &str)] = &[
    ("english", ["Noto Sans", "Noto Sans"], "en"),
    ("arabic", ["Noto Sans Arabic", "Noto Sans"], "ar"),
    ("hebrew", ["Noto Sans Hebrew", "Noto Sans"], "he"),
    ("hindi", ["Noto Sans Devanagari", "Noto Sans"], "hi"),
    ("thai", ["Noto Sans Thai", "Noto Sans"], "th"),
    ("japanese", ["Noto Sans CJK JP", "Noto Sans"], "ja"),
    ("chinese", ["Noto Sans CJK SC", "Noto Sans"], "zh-CN"),
    ("emoji", ["Noto Sans", "Noto Color Emoji"], "en"),
];

fn tests() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../uwui/tests")
}

/// The fonts of uwui's tests.
fn fonts() -> Fonts {
    let mut fonts = Fonts::new();
    for entry in std::fs::read_dir(tests().join("fonts")).expect("the fonts are there") {
        let path = entry.expect("a file").path();
        if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("ttf" | "otf")
        ) {
            fonts
                .register(std::fs::read(&path).expect("readable"))
                .expect("a font");
        }
    }
    fonts
}

/// The first sentence of a writing system's text, laid out 600 logical pixels wide at `scale`.
fn sentence(
    fonts: &mut Fonts,
    (name, stack, locale): (&str, [&str; 2], &str),
    scale: f32,
) -> TextLayout {
    let text = std::fs::read_to_string(tests().join(format!("texts/{name}.txt"))).expect("a text");
    let style = TextStyle {
        fonts: stack.iter().map(|&family| family.to_owned()).collect(),
        size: 16.0,
        locale: Some(locale.to_owned()),
        ..TextStyle::default()
    };
    let sentence = text.lines().next().expect("a sentence");
    fonts.lay_out(sentence, &style, scale, TextBounds::width(600.0 / scale))
}

struct Setup {
    gpu: Bare,
    ui: UiRenderer,
}

impl Setup {
    fn new(budget: u64) -> Self {
        let gpu = Bare::new();
        let ui = UiRenderer::with_budget(&gpu.device, &gpu.queue, FORMAT, budget)
            .expect("the renderer is created");
        Self { gpu, ui }
    }

    fn target(&self) -> wgpu::Texture {
        self.gpu.target("ui", WIDTH, HEIGHT, FORMAT)
    }

    /// `list` drawn over `target`, its images as `images` gives them, its encoder submitted.
    fn draw_into<'i>(
        &mut self,
        fonts: &Fonts,
        list: &DisplayList,
        images: impl FnMut(ImageKey) -> Option<&'i wgpu::TextureView>,
        target: &wgpu::Texture,
    ) -> Result<uwui_render::UiStats, uwui_render::Error> {
        let ui = &mut self.ui;
        self.gpu
            .record(|context| ui.draw(context, fonts, list, images, target))
    }

    /// `list` drawn over black, read back, and what drawing it reported.
    fn draw(&mut self, fonts: &Fonts, list: &DisplayList) -> (FloatImage, uwui_render::UiStats) {
        let target = self.target();
        let stats = self
            .draw_into(fonts, list, |_| None, &target)
            .expect("drawn");
        (self.gpu.read_floats(&target), stats)
    }
}

/// A list of one white text at `origin`.
fn text_list(layout: &Arc<TextLayout>, origin: [f32; 2]) -> DisplayList {
    let mut list = DisplayList::new();
    list.push(
        TextPrimitive {
            origin,
            layout: Arc::clone(layout),
            color: LinearColor::WHITE,
        },
        None,
    );
    list
}

/// The red of white glyphs laid over black, as the GPU lays them over a target of floats, each
/// glyph's image rasterized by the CPU and placed where the layout puts it, from `origin`.
fn reference(fonts: &Fonts, layout: &TextLayout, origin: [i32; 2]) -> Vec<f32> {
    let mut red = vec![0.0f32; (WIDTH * HEIGHT) as usize];
    let mut rasterizer = GlyphRasterizer::new();
    for run in layout.runs() {
        for glyph in run.placed() {
            let Some(image) = rasterizer.rasterize(fonts, glyph.key) else {
                continue;
            };
            let (left, top) = (
                origin[0] + glyph.x + image.left,
                origin[1] + glyph.y - image.top,
            );
            for row in 0..image.height as i32 {
                for column in 0..image.width as i32 {
                    let (x, y) = (left + column, top + row);
                    if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
                        continue;
                    }
                    let at = (row as u32 * image.width + column as u32) as usize;
                    let (value, alpha) = match &image.pixels {
                        GlyphPixels::Coverage(pixels) => {
                            let coverage = f32::from(pixels[at]) / 255.0;
                            (coverage, coverage)
                        }
                        GlyphPixels::Color(pixels) => {
                            let alpha = f32::from(pixels[at * 4 + 3]) / 255.0;
                            (slime_color::srgb8_to_linear(pixels[at * 4]) * alpha, alpha)
                        }
                        _ => unreachable!("a case that this test does not know"),
                    };
                    let pixel = &mut red[(y as u32 * WIDTH + x as u32) as usize];
                    *pixel = value + *pixel * (1.0 - alpha);
                }
            }
        }
    }
    red
}

/// The largest difference between the red of `image` and `expected`, and where it is.
fn worst(image: &FloatImage, expected: &[f32]) -> (f32, (u32, u32)) {
    let mut worst = (0.0, (0, 0));
    for (index, &value) in expected.iter().enumerate() {
        let drawn = image.pixels[index * 4];
        let difference = (drawn - value).abs();
        if difference > worst.0 {
            worst = (difference, (index as u32 % WIDTH, index as u32 / WIDTH));
        }
    }
    worst
}

#[test]
fn the_text_of_each_writing_system_is_drawn_where_its_layout_places_its_glyphs() {
    let mut fonts = fonts();
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    for &script in SCRIPTS {
        for scale in [1.0, 2.0] {
            let layout = Arc::new(sentence(&mut fonts, script, scale));
            // An origin between two pixels is rounded to the nearest.
            let (image, stats) = setup.draw(&fonts, &text_list(&layout, [10.4, 12.6]));
            assert!(stats.glyphs > 0, "{}: no glyph drawn", script.0);
            assert_eq!(stats.left_out_glyphs, 0, "{}", script.0);
            let expected = reference(&fonts, &layout, [10, 13]);
            let (difference, at) = worst(&image, &expected);
            assert!(
                difference < 0.01,
                "{} at scale {scale}: {difference} at {at:?}",
                script.0
            );
        }
    }
}

#[test]
fn a_glyph_drawn_again_is_read_from_the_atlas_not_rasterized_again() {
    let mut fonts = fonts();
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let (_, first) = setup.draw(&fonts, &text_list(&layout, [0.0, 0.0]));
    let (image, again) = setup.draw(&fonts, &text_list(&layout, [0.0, 0.0]));
    assert!(first.rasterized > 0);
    assert_eq!(again.rasterized, 0);
    assert_eq!(again.glyphs, first.glyphs);
    assert_eq!(
        again.atlas_bytes,
        u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE)
    );
    let (difference, at) = worst(&image, &reference(&fonts, &layout, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}

#[test]
fn past_its_budget_the_atlas_lets_go_of_the_glyphs_that_no_draw_asked_for_the_longest() {
    let mut fonts = fonts();
    // One page of coverage, and the English text at a size whose glyphs would fill some 40 % of it,
    // then at a size larger by one pixel, whose glyphs are others of the same footprint: one fits,
    // the two do not.
    let page = u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE);
    let mut setup = Setup::new(page);
    let text = std::fs::read_to_string(tests().join("texts/english.txt")).expect("a text");
    let sentence = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let lay_out = |fonts: &mut Fonts, size: f32| {
        let style = TextStyle {
            fonts: vec!["Noto Sans".to_owned()],
            size,
            ..TextStyle::default()
        };
        Arc::new(fonts.lay_out(&sentence, &style, 1.0, TextBounds::default()))
    };
    let footprint = |fonts: &Fonts, layout: &TextLayout| {
        let mut rasterizer = GlyphRasterizer::new();
        let keys: std::collections::HashSet<_> = layout
            .runs()
            .iter()
            .flat_map(|run| run.placed())
            .map(|glyph| glyph.key)
            .collect();
        keys.into_iter()
            .filter_map(|key| rasterizer.rasterize(fonts, key))
            .map(|image| u64::from((image.width + 2) * (image.height + 2)))
            .sum::<u64>()
    };
    let size = (8..200)
        .map(|size| size as f32 * 4.0)
        .find(|&size| {
            let layout = lay_out(&mut fonts, size);
            footprint(&fonts, &layout) > page * 4 / 10
        })
        .expect("a size fills 40 % of a page");
    let (first, second) = (lay_out(&mut fonts, size), lay_out(&mut fonts, size + 1.0));
    let (_, drawn) = setup.draw(&fonts, &text_list(&first, [0.0, 0.0]));
    assert_eq!(drawn.left_out_glyphs, 0);
    // The second's glyphs take the place of the first's, which no draw asks for any more.
    let (_, drawn) = setup.draw(&fonts, &text_list(&second, [0.0, 0.0]));
    assert_eq!(drawn.left_out_glyphs, 0);
    assert_eq!(drawn.atlas_bytes, page);
    let (_, again) = setup.draw(&fonts, &text_list(&first, [0.0, 0.0]));
    assert!(again.rasterized > 0, "the first's glyphs were let go");
    assert_eq!(again.left_out_glyphs, 0);

    // A draw that asks for both draws what fits, and says what it left out.
    let mut list = text_list(&first, [0.0, 0.0]);
    list.push(
        TextPrimitive {
            origin: [0.0, 0.0],
            layout: second,
            color: LinearColor::WHITE,
        },
        None,
    );
    let (_, crowded) = setup.draw(&fonts, &list);
    assert!(crowded.left_out_glyphs > 0);
    assert!(crowded.glyphs > 0);
}

#[test]
fn an_image_is_drawn_as_the_program_gives_it_and_one_it_does_not_give_is_left_out() {
    let fonts = fonts();
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let red = view(&setup.gpu.texture(
        "red",
        1,
        1,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        &[255, 0, 0, 255],
    ));
    let mut list = DisplayList::new();
    list.push(
        BoxPrimitive {
            rect: Rect::new(0.0, 0.0, 64.0, 64.0),
            radii: [0.0; 4],
            fill: LinearColor::rgb(0.0, 0.0, 1.0),
            border_width: 0.0,
            border: LinearColor::BLACK,
        },
        Some(Rect::new(0.0, 0.0, 32.0, 64.0)),
    );
    for (key, x) in [(7, 64.0), (8, 96.0)] {
        list.push(
            ImagePrimitive {
                rect: Rect::new(x, 0.0, 32.0, 32.0),
                image: ImageKey(key),
                part: Rect::new(0.0, 0.0, 1.0, 1.0),
                kind: ImageKind::Color,
                color: LinearColor::WHITE,
            },
            None,
        );
    }
    let target = setup.target();
    let stats = setup
        .draw_into(
            &fonts,
            &list,
            |key| (key == ImageKey(7)).then_some(&red),
            &target,
        )
        .expect("drawn");
    assert_eq!(stats.missing_images, 1);
    let image = setup.gpu.read_floats(&target);
    let pixel = |x: u32, y: u32| {
        let at = ((y * WIDTH + x) * 4) as usize;
        [image.pixels[at], image.pixels[at + 1], image.pixels[at + 2]]
    };
    // The box, cut to its clip; the image given; nothing where the other was.
    assert_eq!(pixel(16, 16), [0.0, 0.0, 1.0]);
    assert_eq!(pixel(48, 16), [0.0; 3]);
    assert_eq!(pixel(80, 16), [1.0, 0.0, 0.0]);
    assert_eq!(pixel(112, 16), [0.0; 3]);
}

/// A bare device gives no word of its loss. A renderer that drew before it records on, a new page
/// of its atlas made and its glyphs written on the lost device; one made after it draws nothing.
/// Neither panics, nor raises an error of wgpu.
#[test]
fn on_a_lost_device_a_list_draws_nothing_without_a_panic_and_a_new_renderer_draws_it_again() {
    let mut fonts = fonts();
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[1], 1.0));
    let list = text_list(&layout, [0.0, 0.0]);
    // Emoji, whose glyphs go into a page of colors, which the first list did not make.
    let emoji = text_list(&Arc::new(sentence(&mut fonts, SCRIPTS[7], 1.0)), [0.0, 0.0]);
    let target = setup.target();
    setup
        .draw_into(&fonts, &list, |_| None, &target)
        .expect("drawn before the loss");
    setup.gpu.lose();
    let stats = setup
        .draw_into(&fonts, &emoji, |_| None, &target)
        .expect("nothing is known of the loss");
    assert!(stats.rasterized > 0 && stats.canvas.items > 0, "{stats:?}");
    let mut made_after =
        UiRenderer::new(&setup.gpu.device, &setup.gpu.queue, FORMAT).expect("made");
    let stats = setup
        .gpu
        .record(|context| made_after.draw(context, &fonts, &list, |_| None, &target))
        .expect("nothing is known of the loss");
    assert_eq!(stats.canvas.items, 0, "its buffer refused, nothing drawn");
    assert_eq!(setup.gpu.errors_after_loss(), 0);
    let mut again = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let (image, stats) = again.draw(&fonts, &list);
    assert!(stats.rasterized > 0);
    let (difference, at) = worst(&image, &reference(&fonts, &layout, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}

#[test]
fn a_text_cut_by_its_clip_is_drawn_inside_it_alone() {
    let mut fonts = fonts();
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let mut list = DisplayList::new();
    list.push(
        TextPrimitive {
            origin: [0.0, 0.0],
            layout: Arc::clone(&layout),
            color: LinearColor::WHITE,
        },
        Some(Rect::new(0.0, 0.0, 200.0, HEIGHT as f32)),
    );
    let (image, _) = setup.draw(&fonts, &list);
    let mut expected = reference(&fonts, &layout, [0, 0]);
    for (index, value) in expected.iter_mut().enumerate() {
        if index as u32 % WIDTH >= 200 {
            *value = 0.0;
        }
    }
    let (difference, at) = worst(&image, &expected);
    assert!(difference < 0.01, "{difference} at {at:?}");
}

/// Each kind of primitive, cut by clips all around it, quarter of a pixel by quarter: those that
/// [`Primitive::hidden_by`] says hidden draw no pixel, nor give the canvas anything.
#[test]
fn what_a_clip_is_said_to_hide_draws_nothing() {
    let mut fonts = fonts();
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let style = |size| TextStyle {
        fonts: ["Noto Sans", "Noto Sans Thai", "Noto Color Emoji"]
            .map(str::to_owned)
            .to_vec(),
        size,
        ..TextStyle::default()
    };
    // Marks stacked far above and below their line, a letter whose tail leaves its box, an emoji.
    let stacked =
        ['\u{e48}', '\u{e38}'].map(|mark| format!("\u{e01}{}", mark.to_string().repeat(6)));
    let stacked = stacked.join(" ");
    let texts = [(stacked.as_str(), 10.0), ("jÅf", 14.0), ("🦊", 12.0)].map(|(text, size)| {
        Arc::new(fonts.lay_out(text, &style(size), 1.0, TextBounds::default()))
    });
    let rect = Rect::new(300.3, 70.6, 21.0, 11.5);
    let shadow = |offset, blur, spread| {
        Primitive::from(ShadowPrimitive {
            rect,
            radii: [3.0; 4],
            color: LinearColor::WHITE,
            offset,
            blur,
            spread,
            covered: false,
        })
    };
    let mut primitives = vec![
        Primitive::from(BoxPrimitive {
            rect,
            radii: [2.0; 4],
            fill: LinearColor::WHITE,
            border_width: 1.0,
            border: LinearColor::WHITE,
        }),
        Primitive::Gradient(GradientPrimitive {
            rect,
            radii: [0.0; 4],
            corners: [LinearColor::WHITE; 4],
        }),
        Primitive::from(ImagePrimitive {
            rect,
            image: ImageKey(1),
            part: Rect::new(0.0, 0.0, 1.0, 1.0),
            kind: ImageKind::Color,
            color: LinearColor::WHITE,
        }),
        shadow([0.0, 0.0], 0.0, 0.0),
        shadow([4.4, 7.3], 9.0, 2.5),
        shadow([-5.0, 0.0], 13.0, -4.0),
    ];
    primitives.extend(texts.map(|layout| {
        Primitive::from(TextPrimitive {
            origin: [300.4, 70.5],
            layout,
            color: LinearColor::WHITE,
        })
    }));
    let white = view(&setup.gpu.texture(
        "white",
        1,
        1,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        &[255; 4],
    ));
    for primitive in primitives {
        let mut hidden = DisplayList::new();
        let mut shown = 0;
        for step in 0..320 {
            let along = step as f32 / 4.0;
            // A strip above, below, left and right, of which `along` moves the near edge.
            for clip in [
                Rect::new(0.0, along, 640.0, 0.75),
                Rect::new(0.0, 160.0 - along, 640.0, 0.75),
                Rect::new(230.0 + along, 0.0, 0.75, 160.0),
                Rect::new(390.0 - along, 0.0, 0.75, 160.0),
            ] {
                if primitive.hidden_by(clip) {
                    hidden.push(primitive.clone(), Some(clip));
                } else {
                    shown += 1;
                }
            }
        }
        assert!(shown > 0 && hidden.len() > 200, "{primitive:?}: {shown}");
        let target = setup.target();
        let stats = setup
            .draw_into(&fonts, &hidden, |_| Some(&white), &target)
            .expect("drawn");
        let image = setup.gpu.read_floats(&target);
        let (pixels, _) = image.pixels.as_chunks::<4>();
        let lit = pixels.iter().filter(|pixel| pixel[..3] != [0.0; 3]);
        assert_eq!(lit.count(), 0, "{primitive:?}");
        assert_eq!(stats.canvas.items, 0, "{primitive:?}");
        // What a clip of no area cuts is hidden; what no number places never is.
        assert!(primitive.hidden_by(Rect::new(300.0, 70.0, 0.0, 20.0)));
        assert!(!primitive.hidden_by(Rect::new(f32::NAN, f32::NAN, 9.0, 9.0)));
    }
}

#[test]
fn each_image_is_asked_for_once_a_draw_and_a_glyph_larger_than_a_page_is_left_out() {
    let mut fonts = fonts();
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let red = view(&setup.gpu.texture(
        "red",
        1,
        1,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        &[255, 0, 0, 255],
    ));
    let mut list = DisplayList::new();
    for x in [0.0, 40.0, 80.0] {
        list.push(
            ImagePrimitive {
                rect: Rect::new(x, 0.0, 32.0, 32.0),
                image: ImageKey(7),
                part: Rect::new(0.0, 0.0, 1.0, 1.0),
                kind: ImageKind::Color,
                color: LinearColor::WHITE,
            },
            None,
        );
    }
    // A letter of 1 500 pixels, whose image no page holds.
    let style = TextStyle {
        fonts: vec!["Noto Sans".to_owned()],
        size: 1500.0,
        ..TextStyle::default()
    };
    let huge = Arc::new(fonts.lay_out("A", &style, 1.0, TextBounds::default()));
    list.push(
        TextPrimitive {
            origin: [0.0, 0.0],
            layout: huge,
            color: LinearColor::WHITE,
        },
        None,
    );
    let target = setup.target();
    for _ in 0..2 {
        let mut asked = 0;
        let stats = setup
            .draw_into(
                &fonts,
                &list,
                |_| {
                    asked += 1;
                    Some(&red)
                },
                &target,
            )
            .expect("drawn");
        assert_eq!(asked, 1);
        assert_eq!(stats.left_out_glyphs, 1);
        assert_eq!(stats.atlas_bytes, 0);
    }
}

#[test]
fn a_page_whose_glyphs_a_draw_does_not_draw_makes_room_for_a_page_of_another_kind() {
    let mut fonts = fonts();
    // Room for one page of colors, or for four of coverage.
    let mut setup = Setup::new(4 << 20);
    let english = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let (_, drawn) = setup.draw(&fonts, &text_list(&english, [0.0, 0.0]));
    assert_eq!(drawn.atlas_bytes, 1 << 20);
    // Emoji alone: their page of colors takes the place of the English text's page of coverage,
    // which this draw does not draw.
    let style = TextStyle {
        fonts: vec!["Noto Color Emoji".to_owned()],
        size: 32.0,
        ..TextStyle::default()
    };
    let emoji = Arc::new(fonts.lay_out(
        "\u{2705}\u{1F7E2}\u{1F4BB}",
        &style,
        1.0,
        TextBounds::default(),
    ));
    let (image, drawn) = setup.draw(&fonts, &text_list(&emoji, [0.0, 0.0]));
    assert_eq!(drawn.left_out_glyphs, 0);
    assert_eq!(drawn.atlas_bytes, 4 << 20);
    let (difference, at) = worst(&image, &reference(&fonts, &emoji, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}

#[test]
fn a_tree_of_elements_is_drawn_where_its_layout_places_it_and_mirrored_from_right_to_left() {
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let colors = [
        LinearColor::rgba(1.0, 0.0, 0.0, 1.0),
        LinearColor::rgba(0.0, 1.0, 0.0, 1.0),
        LinearColor::rgba(0.0, 0.0, 1.0, 1.0),
    ];
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut ui = Ui::new(fonts());
        ui.set_target_size(
            uwui::host::TargetId::MAIN,
            // The image's pixels, at two pixels a logical pixel.
            TargetSize::new([WIDTH, HEIGHT], 2.0).expect("a size"),
        );
        let settings = RootSettings {
            direction,
            modal: false,
            target: uwui::host::TargetId::MAIN,
            person: false,
        };
        let root = ui.add_root("main", settings, |s| {
            s.padding_start(10.0)
                .column_gap(10.0)
                .align_items(Align::Start)
        });
        let mut ids = Vec::new();
        ui.build(root, 0, |children| {
            for (index, (color, width)) in colors
                .into_iter()
                .zip([Some(40.0), Some(60.0), None])
                .enumerate()
            {
                let element = Element::container().style(|s| {
                    let s = s.height(Dimension::Pixels(30.0));
                    match width {
                        Some(width) => s.width(Dimension::Pixels(width)),
                        None => s.grow(1.0),
                    }
                    .background(color)
                });
                ids.push(children.add(index, element, |_| {}));
            }
        });
        let (list, _) = ui.frame(TargetId::MAIN);
        let (image, _) = setup.draw(ui.fonts(), &list);
        let pixel = |x: f32, y: f32| {
            let index = (y as usize * WIDTH as usize + x as usize) * 4;
            [0, 1, 2].map(|channel| image.pixels[index + channel])
        };
        let first = ui.rect(ids[0]).expect("laid out");
        let expected = match direction {
            LayoutDirection::LeftToRight => 20.0,
            LayoutDirection::RightToLeft => WIDTH as f32 - 20.0 - 80.0,
            _ => unreachable!("a case that this test does not know"),
        };
        assert_eq!((first.x, first.width), (expected, 80.0), "{direction:?}");
        for (&id, color) in ids.iter().zip(colors) {
            let rect = ui.rect(id).expect("laid out");
            let inside = pixel(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
            assert_eq!(
                inside,
                [color.r, color.g, color.b],
                "{direction:?} {rect:?}"
            );
            assert_eq!(pixel(rect.x + 1.0, rect.y + rect.height + 1.0), [0.0; 3]);
        }
    }
}

#[test]
fn a_framed_window_is_drawn_with_its_shadow_outside_it_and_its_content_within_it() {
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let mut ui = Ui::new(fonts());
    ui.set_target_size(
        TargetId::MAIN,
        TargetSize::new([WIDTH, HEIGHT], 1.0).expect("a size"),
    );
    // The program fills its content area with red.
    let _ = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| {
        s.background(LinearColor::rgb(1.0, 0.0, 0.0))
    });
    ui.set_window_frame(TargetId::MAIN, Some(uwui::host::WindowFrame::new("t")));
    let (list, _) = ui.frame(TargetId::MAIN);
    let (image, _) = setup.draw(ui.fonts(), &list);
    let pixel = |x: u32, y: u32| {
        let index = ((y * WIDTH + x) * 4) as usize;
        [0, 1, 2, 3].map(|channel| image.pixels[index + channel])
    };
    let shape = ui.window_shape(TargetId::MAIN).expect("a frame");
    let (left, top) = (shape.margins.left, shape.margins.top);
    let (right, bottom) = (WIDTH - shape.margins.right, HEIGHT - shape.margins.bottom);
    // The margins' far corner is transparent; beside the window, its shadow: black, partly
    // transparent.
    assert!(pixel(0, 0)[3] < 0.01, "{:?}", pixel(0, 0));
    let [r, g, b, a] = pixel(left - 3, HEIGHT / 2);
    assert!(
        [r, g, b] == [0.0; 3] && a > 0.05 && a < 0.5,
        "{r} {g} {b} {a}"
    );
    // The program's red within the window, opaque, the bar's own above it.
    assert_eq!(pixel(WIDTH / 2, bottom - 20), [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(pixel(WIDTH / 2, top + 4)[3], 1.0);
    // The bottom left corner, rounded: beyond its arc, no red, the shadow.
    let [r, _, _, a] = pixel(left, bottom - 1);
    assert!(r == 0.0 && a < 1.0, "{r} {a}");
    assert_eq!(pixel(right - 1, bottom - 13), [1.0, 0.0, 0.0, 1.0]);
    // At a fractional scale whose corners' radii end on fractions of pixels, 13.8 at 1.15: no pixel
    // inside the window, but by its corners, lets what lies behind it show.
    let scale = 1.15;
    ui.set_target_size(
        TargetId::MAIN,
        TargetSize::new([WIDTH, HEIGHT], scale).expect("a size"),
    );
    let (list, _) = ui.frame(TargetId::MAIN);
    let (image, _) = setup.draw(ui.fonts(), &list);
    let window = list.window().expect("the window drawn first").rect;
    let (left, top) = (window.x.ceil(), window.y.ceil());
    let (right, bottom) = (
        (window.x + window.width).floor(),
        (window.y + window.height).floor(),
    );
    // Every pixel whose middle lies a pixel within the window's rounded corners.
    let radius = (12.0 * scale).ceil();
    for y in top as u32..bottom as u32 {
        for x in left as u32..right as u32 {
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            let nearest = [
                p[0].clamp(left + radius, right - radius),
                p[1].clamp(top + radius, bottom - radius),
            ];
            if (p[0] - nearest[0]).hypot(p[1] - nearest[1]) <= radius - 1.0 {
                // Opaque, within what a target of half floats holds on Mesa's OpenGL ES: a pixel
                // left see-through lost a tenth or more.
                let index = ((y * WIDTH + x) * 4) as usize;
                let alpha = image.pixels[index + 3];
                assert!(alpha > 0.999, "({x}, {y}) at {scale}: {alpha}");
            }
        }
    }
    ui.set_target_size(
        TargetId::MAIN,
        TargetSize::new([WIDTH, HEIGHT], 1.0).expect("a size"),
    );
    // Maximized: no margins, the red to the image's edges.
    let mut maximized = uwui::host::WindowFrame::new("t");
    maximized.maximized = true;
    ui.set_window_frame(TargetId::MAIN, Some(maximized));
    let (list, _) = ui.frame(TargetId::MAIN);
    let (image, _) = setup.draw(ui.fonts(), &list);
    let index = (((HEIGHT - 1) * WIDTH) * 4) as usize;
    assert_eq!(&image.pixels[index..index + 4], &[1.0, 0.0, 0.0, 1.0]);
}
