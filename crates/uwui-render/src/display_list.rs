//! Display lists turned into canvases, the glyphs of their texts from the atlas
//! (`docs/adr/0139-text-drawn-and-the-display-list.md`).
//!
//! What is here knows no GPU, and is written once for every graphics interface. A renderer of an
//! interface's, `UiRenderer`, here with wgpu, in `vulkan` with Vulkan itself, in `d3d12` with
//! Direct3D 12 itself, in `metal` with Metal itself and in `webgpu` with the browser's WebGPU itself,
//! holds a canvas's renderer and an [`Atlas`], and draws a list in these steps:
//!
//! 1. [`Listed::new`] places the texts' glyphs in the atlas and gives the canvas that draws the list;
//! 2. [`Atlas::make_pages`] asks the interface for the textures of the pages that the atlas lacks;
//! 3. the interface writes the atlas's changes into them ([`Atlas::take_changes`]), at once, or in
//!    what it records before its pass, by the rule of `atlas::recorded`;
//! 4. the interface draws the canvas with the images that [`Listed::images`] gives;
//! 5. [`Listed::stats`] says what was drawn.
//!
//! An interface thus gives four things: a page's texture, made; a region of it, written before a
//! draw reads it; the canvas, drawn with images; and an image that the canvas reads, `V`, of a page
//! or of the program's. Nothing here waits for the GPU, nor for an answer of the interface's.

#[cfg(feature = "wgpu")]
mod on_wgpu;

use std::collections::HashMap;

use uwui::Rect;
use uwui::display::{DisplayList, ImageKey, ImageKind, Primitive};
use uwui::text::Fonts;

use crate::atlas::{ATLAS_PAGE_SIZE, Atlas, Placed};
use crate::canvas::{
    Canvas, CanvasBox, CanvasGradient, CanvasShadow, CanvasStats, CanvasWindow, ImageId, ImagePart,
    ImageQuad, PixelRect,
};

#[cfg(feature = "wgpu")]
pub use on_wgpu::UiRenderer;

/// What a `UiRenderer` drew of a display list, and what it cost.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiStats {
    /// What the canvas drew, its GPU time among it.
    pub canvas: CanvasStats,
    /// The glyphs looked up in the atlas: every one of the list's texts, spaces and the glyphs that
    /// their clips leave out included.
    pub looked_up: usize,
    /// The glyphs given to the canvas, whose clips may still leave them out.
    pub glyphs: usize,
    /// The glyphs that this draw rasterized: those that the atlas did not know, whether they then
    /// found room, drew nothing, or were left out.
    pub rasterized: usize,
    /// The glyphs left out, which the atlas had no room for within its budget, the glyphs of this
    /// draw kept, or larger than a page; a warning says so the first time.
    pub left_out_glyphs: usize,
    /// The image items left out, whose images the program did not give.
    pub missing_images: usize,
    /// The memory that the atlas's pages take.
    pub atlas_bytes: u64,
}

/// A display list as the canvas that draws it, whose quads read images `V` of the interface's.
pub(crate) struct Listed<V> {
    pub(crate) canvas: Canvas,
    /// The images that the canvas's quads name by their index: the atlas's pages, then those that the
    /// program gives, in the order that the list first asks for them.
    images: Vec<Image<V>>,
    /// All but what the canvas's renderer says.
    stats: UiStats,
}

/// An image that a canvas of a display list reads.
enum Image<V> {
    /// The atlas's page of this number.
    Page(usize),
    /// One of the program's.
    Given(V),
}

impl<V: Copy> Listed<V> {
    /// The canvas that draws `list`, its texts' glyphs placed in `atlas`, rasterized with `fonts`, its
    /// images as `images` gives them for their keys, each asked for once. A text's origin is rounded
    /// to a whole pixel, so that its glyphs, placed at whole pixels within their layout, are drawn
    /// texel for pixel.
    pub(crate) fn new<T>(
        atlas: &mut Atlas<T>,
        fonts: &Fonts,
        list: &DisplayList,
        mut images: impl FnMut(ImageKey) -> Option<V>,
    ) -> Self {
        // The glyphs first: one placed may take the place of another that no text of this list draws,
        // so that where each lies is known once all are placed.
        atlas.begin();
        let mut placed = Placed::default();
        let mut places = Vec::new();
        for item in list.items() {
            if let Primitive::Text(text) = &item.primitive {
                for run in text.layout.runs() {
                    for glyph in run.placed() {
                        places.push(atlas.place(fonts, glyph.key, &mut placed));
                    }
                }
            }
        }
        let looked_up = places.len();
        let mut canvas = Canvas::new();
        let mut canvas_images = Vec::new();
        let mut add_image = |image| {
            let id = ImageId(u32::try_from(canvas_images.len()).expect("fewer than 2³² images"));
            canvas_images.push(image);
            id
        };
        let mut pages = vec![None; atlas.page_count()];
        for page in atlas.pages() {
            pages[page] = Some(add_image(Image::Page(page)));
        }
        if let Some(window) = list.window() {
            let shadow = |shadow: &uwui::display::ShadowPrimitive| CanvasShadow {
                rect: pixel_rect(window.rect),
                radii: window.radii,
                color: shadow.color,
                offset: shadow.offset,
                blur: shadow.blur,
                spread: shadow.spread,
                covered: true,
                clip: None,
            };
            canvas.draw_window(&CanvasWindow {
                rect: pixel_rect(window.rect),
                radii: window.radii,
                background: window.background,
                shadows: &[shadow(&window.shadow), shadow(&window.outline)],
                bounds: pixel_rect(window.bounds),
            });
        } else if let Some((rect, radii)) = list.within() {
            canvas.keep_within(pixel_rect(rect), radii);
        }
        let mut given = HashMap::new();
        let mut places = places.into_iter();
        let (mut glyphs, mut missing_images) = (0, 0);
        let page_side = ATLAS_PAGE_SIZE as f32;
        for item in list.items() {
            let clip = item.clip.map(pixel_rect);
            match &item.primitive {
                Primitive::Box(shape) => canvas.draw_box(&CanvasBox {
                    rect: pixel_rect(shape.rect),
                    radii: shape.radii,
                    fill: shape.fill,
                    border_width: shape.border_width,
                    border: shape.border,
                    clip,
                }),
                Primitive::Gradient(gradient) => canvas.draw_gradient(&CanvasGradient {
                    rect: pixel_rect(gradient.rect),
                    radii: gradient.radii,
                    corners: gradient.corners,
                    clip,
                }),
                Primitive::Shadow(shadow) => canvas.draw_shadow(&CanvasShadow {
                    rect: pixel_rect(shadow.rect),
                    radii: shadow.radii,
                    color: shadow.color,
                    offset: shadow.offset,
                    blur: shadow.blur,
                    spread: shadow.spread,
                    covered: shadow.covered,
                    clip,
                }),
                Primitive::Text(text) => {
                    let (x, y) = (text.origin[0].round(), text.origin[1].round());
                    for run in text.layout.runs() {
                        for glyph in run.placed() {
                            let Some(place) = places.next().flatten() else {
                                continue;
                            };
                            glyphs += 1;
                            canvas.draw_image(&ImageQuad {
                                rect: PixelRect::new(
                                    x + (glyph.x + place.left) as f32,
                                    y + (glyph.y - place.top) as f32,
                                    place.width as f32,
                                    place.height as f32,
                                ),
                                image: pages[place.page].expect("a page that a glyph lies in"),
                                part: ImagePart {
                                    x: place.x as f32 / page_side,
                                    y: place.y as f32 / page_side,
                                    width: place.width as f32 / page_side,
                                    height: place.height as f32 / page_side,
                                },
                                kind: if place.color {
                                    ImageKind::Color
                                } else {
                                    ImageKind::Coverage
                                },
                                color: text.color,
                                clip,
                            });
                        }
                    }
                }
                Primitive::Image(image) => {
                    let id = *given.entry(image.image).or_insert_with(|| {
                        images(image.image).map(|image| add_image(Image::Given(image)))
                    });
                    let Some(id) = id else {
                        missing_images += 1;
                        continue;
                    };
                    canvas.draw_image(&ImageQuad {
                        rect: pixel_rect(image.rect),
                        image: id,
                        part: ImagePart {
                            x: image.part.x,
                            y: image.part.y,
                            width: image.part.width,
                            height: image.part.height,
                        },
                        kind: image.kind,
                        color: image.color,
                        clip,
                    });
                }
                // A primitive that uwui gained and that this renderer does not draw yet.
                _ => {}
            }
        }
        Self {
            canvas,
            images: canvas_images,
            stats: UiStats {
                canvas: CanvasStats::default(),
                looked_up,
                glyphs,
                rasterized: placed.rasterized,
                left_out_glyphs: placed.left_out,
                missing_images,
                atlas_bytes: atlas.bytes(),
            },
        }
    }

    /// The images that the canvas is drawn with, in their order: `view` gives a page's, from its
    /// texture, which [`Atlas::make_pages`] has made.
    pub(crate) fn images<'a, T>(&self, atlas: &'a Atlas<T>, view: impl Fn(&'a T) -> V) -> Vec<V> {
        self.images
            .iter()
            .map(|image| match *image {
                Image::Page(page) => view(atlas.texture(page)),
                Image::Given(image) => image,
            })
            .collect()
    }

    /// What was drawn, `canvas` being what the canvas's renderer says.
    pub(crate) fn stats(&self, canvas: CanvasStats) -> UiStats {
        UiStats {
            canvas,
            ..self.stats
        }
    }
}

/// `rect` as the canvas takes it.
fn pixel_rect(rect: Rect) -> PixelRect {
    PixelRect::new(rect.x, rect.y, rect.width, rect.height)
}
