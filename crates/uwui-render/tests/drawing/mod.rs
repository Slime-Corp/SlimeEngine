//! Display lists drawn through the canvas, read back from a target of floats and compared with the
//! same glyphs rasterized and laid over black by the CPU: the text of each writing system of
//! uwui's tests, at scales 1 and 2; an atlas within its budget, its glyphs that no draw asked
//! for the longest leaving first; images as the program gives them; a tree of elements drawn where its
//! layout places it; and a window's frame drawn with its shadow outside it, its corners rounded, the
//! program's content within it, none of it once maximized.
//!
//! These tests run once on each graphics interface that the crate draws display lists with, with the
//! same expected values: `drawing_vulkan.rs`, `drawing_d3d12.rs`, `drawing_metal.rs` and
//! `drawing_webgpu.rs` each hold this module, beside the tests of theirs alone, and name `interface` the
//! host that opens a bare device of whatever the machine offers, as a host that is not the engine does.
//! The engine's bridge holds it too, in `slime-app`'s tests.
//!
//! They are async functions, listed at the end of this file, for the browser's sake: `common/shared.rs`
//! says how.

#[path = "../common/every_text.rs"]
mod every_text;
#[macro_use]
#[path = "../common/references.rs"]
mod references;
#[macro_use]
#[path = "../common/shared.rs"]
mod shared;

use std::sync::Arc;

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
use uwui_render::canvas::CanvasStats;
use uwui_render::canvas::{Canvas, ImageId, ImagePart, ImageQuad, PixelRect};
use uwui_render::{ATLAS_PAGE_SIZE, GLYPH_ATLAS_BUDGET, UiStats};

use crate::images::FloatImage;
use crate::interface::{
    Bare, Error, Texture, TextureFormat, TextureView, UiRenderer, ui_renderer, view,
};
use crate::texts::{SCRIPTS, fonts, sentence, text, text_list};
use references::Reference;

pub const FORMAT: TextureFormat = TextureFormat::Rgba16Float;
pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 160;

pub struct Setup {
    // Before the device that it was made on.
    pub ui: UiRenderer,
    pub gpu: Bare,
}

/// A device, and a renderer on it whose atlas takes at most `budget` bytes.
async fn setup(budget: u64) -> Setup {
    Setup::on(answer!(Bare::new()), budget)
}

impl Setup {
    /// As [`setup`], for the tests of a native interface alone.
    #[cfg(not(target_family = "wasm"))]
    pub fn new(budget: u64) -> Self {
        Self::on(Bare::new(), budget)
    }

    /// A renderer whose atlas takes at most `budget` bytes, on `gpu`.
    pub fn on(gpu: Bare, budget: u64) -> Self {
        let ui = ui_renderer(&gpu, FORMAT, budget).expect("the renderer is created");
        Self { ui, gpu }
    }

    /// A target cleared to black.
    pub fn target(&self) -> Texture {
        self.gpu.target("ui", WIDTH, HEIGHT, FORMAT)
    }

    /// `list` drawn over `target`, its images as `images` gives them, its encoder submitted.
    pub fn draw_into<'i>(
        &mut self,
        fonts: &Fonts,
        list: &DisplayList,
        images: impl FnMut(ImageKey) -> Option<&'i TextureView>,
        target: &Texture,
    ) -> Result<UiStats, Error> {
        let ui = &mut self.ui;
        self.gpu
            .record(|context| ui.draw(context, fonts, list, images, target))
    }

    /// `list` drawn over black, read back, and what drawing it reported.
    pub async fn draw(&mut self, fonts: &Fonts, list: &DisplayList) -> (FloatImage, UiStats) {
        let target = self.target();
        let stats = self
            .draw_into(fonts, list, |_| None, &target)
            .expect("drawn");
        (answer!(self.gpu.read_floats(&target)), stats)
    }
}

/// The red of white glyphs laid over black, as the GPU lays them over a target of floats, each
/// glyph's image rasterized by the CPU and placed where the layout puts it, from `origin`.
pub fn reference(fonts: &Fonts, layout: &TextLayout, origin: [i32; 2]) -> Vec<f32> {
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
pub fn worst(image: &FloatImage, expected: &[f32]) -> (f32, (u32, u32)) {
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

async fn the_text_of_each_writing_system_is_drawn_where_its_layout_places_its_glyphs() {
    let mut fonts = fonts();
    let mut setup = setup(uwui_render::GLYPH_ATLAS_BUDGET).await;
    for &script in SCRIPTS {
        for scale in [1.0, 2.0] {
            let layout = Arc::new(sentence(&mut fonts, script, scale));
            // An origin between two pixels is rounded to the nearest.
            let (image, stats) = setup.draw(&fonts, &text_list(&layout, [10.4, 12.6])).await;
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

async fn a_glyph_drawn_again_is_read_from_the_atlas_not_rasterized_again() {
    let mut fonts = fonts();
    let mut setup = setup(uwui_render::GLYPH_ATLAS_BUDGET).await;
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let (_, first) = setup.draw(&fonts, &text_list(&layout, [0.0, 0.0])).await;
    let (image, again) = setup.draw(&fonts, &text_list(&layout, [0.0, 0.0])).await;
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

/// Two layouts of the English text, of which the glyphs of one fill a page of coverage by some 40 %,
/// and those of the other, larger by one pixel, are others of the same footprint: one fits a page, the
/// two do not.
pub fn crowding(fonts: &mut Fonts) -> [Arc<TextLayout>; 2] {
    let page = u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE);
    let text = text("english").split_whitespace();
    let sentence = text.collect::<Vec<_>>().join(" ");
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
            let layout = lay_out(fonts, size);
            footprint(fonts, &layout) > page * 4 / 10
        })
        .expect("a size fills 40 % of a page");
    [lay_out(fonts, size), lay_out(fonts, size + 1.0)]
}

async fn past_its_budget_the_atlas_lets_go_of_the_glyphs_that_no_draw_asked_for_the_longest() {
    let mut fonts = fonts();
    let page = u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE);
    let mut setup = setup(page).await;
    let [first, second] = crowding(&mut fonts);
    let (_, drawn) = setup.draw(&fonts, &text_list(&first, [0.0, 0.0])).await;
    assert_eq!(drawn.left_out_glyphs, 0);
    // The second's glyphs take the place of the first's, which no draw asks for any more.
    let (_, drawn) = setup.draw(&fonts, &text_list(&second, [0.0, 0.0])).await;
    assert_eq!(drawn.left_out_glyphs, 0);
    assert_eq!(drawn.atlas_bytes, page);
    let (_, again) = setup.draw(&fonts, &text_list(&first, [0.0, 0.0])).await;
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
    let (_, crowded) = setup.draw(&fonts, &list).await;
    assert!(crowded.left_out_glyphs > 0);
    assert!(crowded.glyphs > 0);
}

async fn an_image_is_drawn_as_the_program_gives_it_and_one_it_does_not_give_is_left_out() {
    let fonts = fonts();
    let mut setup = setup(uwui_render::GLYPH_ATLAS_BUDGET).await;
    let red = view(&setup.gpu.texture(
        "red",
        1,
        1,
        TextureFormat::Rgba8UnormSrgb,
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
    let image = answer!(setup.gpu.read_floats(&target));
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

/// An atlas whose budget holds no page has room for no glyph: the text is left out, and what else the
/// list draws is there.
async fn an_atlas_whose_budget_holds_no_page_leaves_every_glyph_out() {
    let mut fonts = fonts();
    let mut setup = setup(u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE) - 1).await;
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let mut list = text_list(&layout, [0.0, 0.0]);
    let rect = Rect::new(0.0, 120.0, 40.0, 40.0);
    list.push(
        BoxPrimitive {
            rect,
            radii: [0.0; 4],
            fill: LinearColor::WHITE,
            border_width: 0.0,
            border: LinearColor::BLACK,
        },
        None,
    );
    let (image, stats) = setup.draw(&fonts, &list).await;
    assert_eq!((stats.glyphs, stats.atlas_bytes), (0, 0));
    assert!(stats.left_out_glyphs > 0);
    let inside = |x: u32, y: u32| x < 40 && y >= 120;
    let expected: Vec<_> = (0..WIDTH * HEIGHT)
        .map(|index| f32::from(u8::from(inside(index % WIDTH, index / WIDTH))))
        .collect();
    let (difference, at) = worst(&image, &expected);
    assert!(difference < 0.01, "{difference} at {at:?}");
}

/// A canvas that the program fills itself, drawn with the renderer of its lists, over one of them.
async fn a_canvas_is_drawn_with_the_renderer_of_lists() {
    let mut fonts = fonts();
    let mut setup = setup(uwui_render::GLYPH_ATLAS_BUDGET).await;
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let list = text_list(&layout, [0.0, 0.0]);
    let texels = [255, 0, 0, 255];
    let red = setup
        .gpu
        .texture("red", 1, 1, TextureFormat::Rgba8UnormSrgb, &texels);
    let red = view(&red);
    let mut canvas = Canvas::new();
    canvas.draw_image(&ImageQuad {
        rect: PixelRect::new(0.0, 100.0, 40.0, 40.0),
        image: ImageId(0),
        part: ImagePart::WHOLE,
        kind: ImageKind::Color,
        color: LinearColor::WHITE,
        clip: None,
    });
    let target = setup.target();
    setup
        .draw_into(&fonts, &list, |_| None, &target)
        .expect("drawn");
    let ui = &mut setup.ui;
    let stats = setup
        .gpu
        .record(|context| ui.draw_canvas(context, &canvas, &[&red], &target))
        .expect("drawn");
    assert_eq!(stats.items, 1);
    let image = answer!(setup.gpu.read_floats(&target));
    let mut expected = reference(&fonts, &layout, [0, 0]);
    for (index, value) in expected.iter_mut().enumerate() {
        let (x, y) = (index as u32 % WIDTH, index as u32 / WIDTH);
        if x < 40 && (100..140).contains(&y) {
            *value = 1.0;
        }
    }
    let (difference, at) = worst(&image, &expected);
    assert!(difference < 0.01, "{difference} at {at:?}");
}

async fn a_text_cut_by_its_clip_is_drawn_inside_it_alone() {
    let mut fonts = fonts();
    let mut setup = setup(uwui_render::GLYPH_ATLAS_BUDGET).await;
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
    let (image, _) = setup.draw(&fonts, &list).await;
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
async fn what_a_clip_is_said_to_hide_draws_nothing() {
    let mut fonts = fonts();
    let mut setup = setup(uwui_render::GLYPH_ATLAS_BUDGET).await;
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
    let white = view(
        &setup
            .gpu
            .texture("white", 1, 1, TextureFormat::Rgba8UnormSrgb, &[255; 4]),
    );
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
        let image = answer!(setup.gpu.read_floats(&target));
        let (pixels, _) = image.pixels.as_chunks::<4>();
        let lit = pixels.iter().filter(|pixel| pixel[..3] != [0.0; 3]);
        assert_eq!(lit.count(), 0, "{primitive:?}");
        assert_eq!(stats.canvas.items, 0, "{primitive:?}");
        // What a clip of no area cuts is hidden; what no number places never is.
        assert!(primitive.hidden_by(Rect::new(300.0, 70.0, 0.0, 20.0)));
        assert!(!primitive.hidden_by(Rect::new(f32::NAN, f32::NAN, 9.0, 9.0)));
    }
}

async fn each_image_is_asked_for_once_a_draw_and_a_glyph_larger_than_a_page_is_left_out() {
    let mut fonts = fonts();
    let mut setup = setup(uwui_render::GLYPH_ATLAS_BUDGET).await;
    let red = view(&setup.gpu.texture(
        "red",
        1,
        1,
        TextureFormat::Rgba8UnormSrgb,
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

async fn a_page_whose_glyphs_a_draw_does_not_draw_makes_room_for_a_page_of_another_kind() {
    let mut fonts = fonts();
    // Room for one page of colors, or for four of coverage.
    let mut setup = setup(4 << 20).await;
    let english = Arc::new(sentence(&mut fonts, SCRIPTS[0], 1.0));
    let (_, drawn) = setup.draw(&fonts, &text_list(&english, [0.0, 0.0])).await;
    assert_eq!(drawn.atlas_bytes, 1 << 20);
    // Emoji alone: their page of colors takes the place of the English text's page of coverage,
    // which this draw does not draw.
    let emoji = emoji(&mut fonts);
    let (image, drawn) = setup.draw(&fonts, &text_list(&emoji, [0.0, 0.0])).await;
    assert_eq!(drawn.left_out_glyphs, 0);
    assert_eq!(drawn.atlas_bytes, 4 << 20);
    let (difference, at) = worst(&image, &reference(&fonts, &emoji, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}

async fn a_tree_of_elements_is_drawn_where_its_layout_places_it_and_mirrored_from_right_to_left() {
    let mut setup = setup(uwui_render::GLYPH_ATLAS_BUDGET).await;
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
        let (image, _) = setup.draw(ui.fonts(), &list).await;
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

async fn a_framed_window_is_drawn_with_its_shadow_outside_it_and_its_content_within_it() {
    let mut setup = setup(uwui_render::GLYPH_ATLAS_BUDGET).await;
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
    let (image, _) = setup.draw(ui.fonts(), &list).await;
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
    let (image, _) = setup.draw(ui.fonts(), &list).await;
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
    let (image, _) = setup.draw(ui.fonts(), &list).await;
    let index = (((HEIGHT - 1) * WIDTH) * 4) as usize;
    assert_eq!(&image.pixels[index..index + 4], &[1.0, 0.0, 0.0, 1.0]);
}

/// The texts of every writing system and images, over a black target and within a window, into
/// targets of floats and, in the window, of 8 bits, encoded as sRGB or not: the glyphs in a page of
/// coverage and in one of colors, the image that the program does not give left out.
async fn every_writing_system_and_images_show_as_in_the_references() {
    let gpu = answer!(Bare::new());
    let mut fonts = fonts();
    let srgb = TextureFormat::Rgba8UnormSrgb;
    let coverage = TextureFormat::R8Unorm;
    let coverage = gpu.texture("coverage", 4, 2, coverage, &every_text::COVERAGE);
    let colors = gpu.texture("colors", 2, 2, srgb, &every_text::COLORS);
    let views = [view(&coverage), view(&colors)];
    let (width, height) = (every_text::WIDTH, every_text::HEIGHT);
    let over_black = every_text::every_text(&mut fonts);
    let in_a_window = every_text::in_a_window(&over_black);
    let in_floats = reference!("texts-in-a-window-floats");
    let in_8_bits = reference!("texts-in-a-window-8-bits");
    for (list, (items, draws), format, reference) in [
        (
            &over_black,
            (603, 9),
            FORMAT,
            &reference!("texts-over-black-floats"),
        ),
        (&in_a_window, (573, 10), FORMAT, &in_floats),
        (
            &in_a_window,
            (573, 10),
            TextureFormat::Rgba8Unorm,
            &in_8_bits,
        ),
        (&in_a_window, (573, 10), srgb, &in_8_bits),
    ] {
        if format == srgb && !gpu.views_without_srgb() {
            eprintln!("skipped: the device draws into no sRGB target, as OpenGL ES");
            continue;
        }
        let mut ui = ui_renderer(&gpu, format, GLYPH_ATLAS_BUDGET).expect("made");
        let target = gpu.target(reference.name, width, height, format);
        let images = |key: ImageKey| views.get(key.0 as usize - 1);
        let stats = gpu
            .record(|context| ui.draw(context, &fonts, list, images, &target))
            .expect("drawn");
        let expected = UiStats {
            canvas: CanvasStats {
                items,
                draws,
                passes: 1,
                ..CanvasStats::default()
            },
            looked_up: 624,
            glyphs: 546,
            rasterized: 358,
            left_out_glyphs: 0,
            missing_images: 1,
            atlas_bytes: 5 << 20,
        };
        assert_eq!(stats, expected, "{}", reference.name);
        let drawn = answer!(gpu.read_bytes_of(&target));
        reference.hold(&gpu, format == FORMAT, width, &drawn);
    }
}

tests! {
    the_text_of_each_writing_system_is_drawn_where_its_layout_places_its_glyphs,
    a_glyph_drawn_again_is_read_from_the_atlas_not_rasterized_again,
    past_its_budget_the_atlas_lets_go_of_the_glyphs_that_no_draw_asked_for_the_longest,
    an_image_is_drawn_as_the_program_gives_it_and_one_it_does_not_give_is_left_out,
    an_atlas_whose_budget_holds_no_page_leaves_every_glyph_out,
    a_canvas_is_drawn_with_the_renderer_of_lists,
    a_text_cut_by_its_clip_is_drawn_inside_it_alone,
    what_a_clip_is_said_to_hide_draws_nothing,
    each_image_is_asked_for_once_a_draw_and_a_glyph_larger_than_a_page_is_left_out,
    a_page_whose_glyphs_a_draw_does_not_draw_makes_room_for_a_page_of_another_kind,
    a_tree_of_elements_is_drawn_where_its_layout_places_it_and_mirrored_from_right_to_left,
    a_framed_window_is_drawn_with_its_shadow_outside_it_and_its_content_within_it,
    every_writing_system_and_images_show_as_in_the_references,
}
