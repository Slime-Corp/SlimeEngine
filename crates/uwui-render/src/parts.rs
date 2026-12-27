//! Parts of the renderer, for the engine alone: what its bridge, `slime-app`'s `InterfaceRenderer`,
//! needs of the canvas and of the display lists to draw them on the engine's device, with the
//! graphics library that the engine draws with.
//!
//! This is no stable contract, and nobody else is to use it. A host draws with the module of its
//! graphics interface, `vulkan`, `d3d12`, `metal` or `webgpu`, whose renderers do all that is here
//! and more. `slime-app` alone turns on the feature that compiles this, which `scripts/check.sh`
//! holds it to; and it goes once the engine draws with its own Vulkan and Direct3D 12, as uwui does
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`, ADR-0406).
//!
//! Nothing here knows the GPU. [`Canvases`] turns a canvas into a [`Pass`]: the bytes that the shader
//! reads and the draws that they take. [`Lists`] turns a display list into the canvas that draws it,
//! keeps its glyphs' atlas, and asks for its pages' textures. The shader is [`SHADER`].

use std::fmt::Debug;
use std::ops::Range;

use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;

use crate::UiStats;
use crate::atlas::{Atlas, Change};
use crate::canvas::{
    self, Canvas, CanvasStats, ITEM_VERTICES, ImageId, WORD_SIZE, check_target, items_within,
};
use crate::display_list::Listed;

/// The canvas's shader, in WGSL, `vs_main` and `fs_main`. It binds, in its first group, the frame's
/// values ([`Pass::frame`]), a uniform buffer; in the second, the image that a draw reads and its
/// sampler. It reads the store ([`Pass::store`]) through one function, `word`, which is to be
/// appended to it: [`READ_BUFFER`], or another that reads the same words from elsewhere.
pub const SHADER: &str = include_str!("canvas.wgsl");

/// `word`, which [`SHADER`] calls, from a storage buffer at the first group's binding 1.
pub const READ_BUFFER: &str = include_str!("read_buffer.wgsl");

/// The bytes of the frame's values ([`Pass::frame`]).
pub const FRAME_SIZE: u64 = canvas::FRAME_SIZE;

/// Canvases drawn into targets of one format, which the engine names `F`.
#[derive(Debug)]
pub struct Canvases<F> {
    format: F,
    encode: bool,
    max_items: usize,
    warned_of_items: bool,
}

/// What draws a canvas into a target, in one pass.
#[derive(Debug)]
pub struct Pass {
    /// How many items it draws. Where there is none, no draw reads the store: a pass clears the
    /// target, or there is none at all.
    pub items: usize,
    /// How many items were left out, past what the store holds.
    pub left_out: usize,
    /// The color that the target is cleared with first, as the target mixes colors; none where it
    /// keeps what it holds.
    pub clear: Option<[f32; 4]>,
    /// The frame's values, [`FRAME_SIZE`] bytes.
    pub frame: Vec<u8>,
    /// The store: words of 16 bytes, four 32-bit values each.
    pub store: Vec<u8>,
    /// The draws, in their order.
    pub draws: Vec<Draw>,
}

/// A draw of a [`Pass`].
#[derive(Debug)]
pub struct Draw {
    /// Its vertices, which no buffer holds: the shader finds what they draw by their numbers.
    pub vertices: Range<u32>,
    /// The image that it reads, below the number of the images given; none where it reads none.
    pub image: Option<ImageId>,
    /// Whether it replaces what the target holds, rather than lie over it, colors multiplied by
    /// their alpha.
    pub replaces: bool,
}

impl<F: Copy + PartialEq + Debug> Canvases<F> {
    /// Canvases drawn into targets of `format`, their colors encoded as sRGB before they mix if
    /// `encode`, from a store that holds at most `store` bytes; one too small for an item draws none.
    pub fn new(format: F, encode: bool, store: u64) -> Self {
        Self {
            format,
            encode,
            max_items: items_within(store / WORD_SIZE),
            warned_of_items: false,
        }
    }

    /// The most items that one canvas draws: those that the store holds,
    /// [`MAX_CANVAS_ITEMS`](canvas::MAX_CANVAS_ITEMS) at most.
    pub fn max_items(&self) -> usize {
        self.max_items
    }

    /// What draws `canvas`, given `images` images, into a target of `format`, of `samples` samples a
    /// pixel and of `size` pixels. Warns, the first time, of a canvas that the store does not hold
    /// whole.
    ///
    /// # Panics
    ///
    /// If the target is of another format than these canvases, or of several samples a pixel. If an
    /// item drawn reads an [`ImageId`] that is not below `images`.
    pub fn pass(
        &mut self,
        canvas: &Canvas,
        images: usize,
        (format, samples, size): (F, u32, [u32; 2]),
    ) -> Pass {
        check_target(self.format, format, samples);
        let drawn = canvas.drawn(self.max_items, images);
        drawn.warn_of_items(self.max_items, &mut self.warned_of_items);
        Pass {
            items: drawn.count(),
            left_out: drawn.left_out,
            clear: drawn.clear(self.encode),
            frame: drawn.frame(size, self.encode),
            store: drawn.store(self.encode),
            draws: drawn
                .batches
                .into_iter()
                .map(|batch| Draw {
                    vertices: batch.items.start * ITEM_VERTICES..batch.items.end * ITEM_VERTICES,
                    image: batch.image,
                    replaces: batch.replaces,
                })
                .collect(),
        }
    }
}

/// What turns display lists into canvases: the atlas of their glyphs, whose pages the engine makes, as
/// textures `T`, and writes.
pub struct Lists<T>(Atlas<T>);

/// The image of a glyph, as it is written into a page of the atlas.
#[derive(Debug)]
pub struct Glyph<'t> {
    /// The region's top left texel in the page.
    pub x: u32,
    /// As [`Glyph::x`], from the page's top.
    pub y: u32,
    /// The region's width, in texels.
    pub width: u32,
    /// The region's height, in texels.
    pub height: u32,
    /// Its texels, row after row without padding, of the page's format.
    pub texels: &'t [u8],
}

impl<T> Lists<T> {
    /// An atlas without a page, which takes at most `budget` bytes of the GPU's memory.
    pub fn new(budget: u64) -> Self {
        Self(Atlas::new(budget))
    }

    /// Draws `list`: its texts' glyphs placed in the atlas, rasterized with `fonts`, `make` makes the
    /// textures of the pages that the atlas lacks, `write` writes into them the glyphs that they lack,
    /// before the GPU reads them, then `draw` draws the canvas with the images that its quads name by
    /// their index, views `V` of the pages and those that `images` gives. Returns what was drawn.
    ///
    /// A page is a texture of [`ATLAS_PAGE_SIZE`](crate::ATLAS_PAGE_SIZE) texels a side, whose texels
    /// no draw reads before a glyph is written there: of colors of 8 bits a channel, red, green, blue
    /// and alpha, encoded as sRGB, if `make` is given `true`; of one channel of 8 bits otherwise. One
    /// that the atlas lets go is dropped, though draws recorded before may still read it.
    ///
    /// # Errors
    ///
    /// Those of `make` and of `draw`.
    ///
    /// # Panics
    ///
    /// If `fonts` number fewer faces than those of a list drawn before.
    pub fn draw<'a, 'i: 'a, V: 'i, E>(
        &'a mut self,
        (list, fonts): (&DisplayList, &Fonts),
        images: impl FnMut(ImageKey) -> Option<&'i V>,
        make: impl FnMut(bool) -> Result<T, E>,
        write: impl Fn(&T, &Glyph<'_>),
        draw: impl FnOnce(&Canvas, &[&'a V]) -> Result<CanvasStats, E>,
    ) -> Result<UiStats, E>
    where
        T: AsRef<V>,
    {
        let atlas = &mut self.0;
        let listed: Listed<&'a V> = Listed::new(atlas, fonts, list, images);
        atlas.make_pages(drop, make)?;
        for change in atlas.take_changes() {
            if let Change::Glyph(glyph) = change {
                write(
                    atlas.texture(glyph.page),
                    &Glyph {
                        x: glyph.x,
                        y: glyph.y,
                        width: glyph.width,
                        height: glyph.height,
                        texels: &glyph.texels,
                    },
                );
            }
        }
        let views = listed.images(atlas, |page| page.as_ref());
        Ok(listed.stats(draw(&listed.canvas, &views)?))
    }
}

#[cfg(test)]
mod tests {
    use slime_color::LinearColor;

    use super::*;
    use crate::canvas::{CanvasBox, PixelRect};

    #[test]
    fn a_store_too_small_for_an_item_draws_none() {
        let mut canvas = Canvas::new();
        canvas.draw_box(&CanvasBox {
            rect: PixelRect::new(0.0, 0.0, 8.0, 8.0),
            radii: [0.0; 4],
            fill: LinearColor::WHITE,
            border_width: 0.0,
            border: LinearColor::BLACK,
            clip: None,
        });
        // The transforms take 32 bytes of the store, and an item 144.
        for (store, items) in [(0, 0), (31, 0), (32, 0), (175, 0), (176, 1)] {
            let mut canvases = Canvases::new((), false, store);
            assert_eq!(canvases.max_items(), items, "{store} bytes");
            let pass = canvases.pass(&canvas, 0, ((), 1, [8, 8]));
            assert_eq!((pass.items, pass.left_out), (items, 1 - items));
            assert_eq!(pass.draws.len(), items);
        }
    }
}
