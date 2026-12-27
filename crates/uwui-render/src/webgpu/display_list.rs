//! Display lists drawn with WebGPU, through the canvas, and the pages of the glyphs' atlas.

use std::rc::Rc;

use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;

use super::gpu::{self, thrown};
use super::{CanvasRenderer, Device, DrawContext, TargetFormat, Texture, TextureView};
use crate::atlas::{ATLAS_PAGE_SIZE, Atlas, Change, GLYPH_ATLAS_BUDGET, GlyphTexels};
use crate::canvas::{Canvas, CanvasStats};
use crate::display_list::{Listed, UiStats};
use crate::error::Error;

/// Draws display lists ([`DisplayList`]) through its canvas's renderer ([`CanvasRenderer`]), into
/// targets of one format, as `uwui_render::UiRenderer` does with wgpu: the glyphs of their texts kept
/// in an atlas, textures that hold each glyph's image once, rasterized the first time a draw asks for
/// it, in pages of coverage and pages of colors for emoji, within a budget of memory, the glyphs that
/// no draw asked for the longest leaving first
/// (`docs/adr/0139-text-drawn-and-the-display-list.md`). A glyph that finds no room is left out of
/// that draw, and one larger than a page of every draw ([`UiStats`]).
///
/// The [module](super) says what its host owes it, and how its atlas is written while frames are in
/// flight. After a lost device, the host drops it and makes another on a new device, which rasterizes
/// its glyphs again. It is to be used with the same [`Fonts`] each time: its atlas knows a glyph by
/// the face that those fonts number.
pub struct UiRenderer {
    canvas: CanvasRenderer,
    /// Its pages are shared with the draws in flight that read them.
    atlas: Atlas<Rc<Page>>,
}

impl UiRenderer {
    /// A renderer of display lists into targets of `format`, on `device`, whose atlas takes at most
    /// [`GLYPH_ATLAS_BUDGET`] ([`UiRenderer::with_budget`]).
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::new`].
    pub fn new(device: &Device, format: TargetFormat) -> Result<Self, Error> {
        Self::with_budget(device, format, GLYPH_ATLAS_BUDGET)
    }

    /// A renderer of display lists into targets of `format`, on `device`, whose atlas takes at most
    /// `budget` bytes of GPU memory, in pages of [`ATLAS_PAGE_SIZE`] texels a side, made as glyphs
    /// need them. The textures that draws in flight read, and that the atlas has let go of, add to it
    /// until those draws' frames are finished.
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::new`].
    pub fn with_budget(device: &Device, format: TargetFormat, budget: u64) -> Result<Self, Error> {
        Ok(Self {
            canvas: CanvasRenderer::new(device, format)?,
            atlas: Atlas::new(budget),
        })
    }

    /// Records `list`, drawn over what `target` holds, or over its window's color where it draws a
    /// window ([`DisplayList::window`]), into `context`'s encoder, through its canvas
    /// ([`CanvasRenderer::draw`]): its texts' glyphs from the atlas, rasterized with `fonts`, the
    /// fonts that laid them out, and written through the device's queue, and its images as `images`
    /// gives them for their keys, each asked for once. A text's origin is rounded to a whole pixel,
    /// so that its glyphs, placed at whole pixels within their layout, are drawn texel for pixel. An
    /// image that `images` does not give is left out, as a glyph that the atlas has no room for is
    /// ([`UiStats`]).
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::draw`]. What the browser said against a page of the atlas made before is
    /// told once too, [`Error::OutOfMemory`] or [`Error::Refused`]: the next draw rasterizes its
    /// glyphs again, in new pages.
    ///
    /// # Panics
    ///
    /// As [`CanvasRenderer::draw`]. If `fonts` are not those that this renderer drew with before, and
    /// number fewer faces: they must be the same each time.
    pub fn draw<'i>(
        &mut self,
        context: &DrawContext,
        fonts: &Fonts,
        list: &DisplayList,
        mut images: impl FnMut(ImageKey) -> Option<&'i TextureView>,
        target: &Texture,
    ) -> Result<UiStats, Error> {
        let Self { canvas, atlas } = self;
        // Lets go of the pages that the draws now finished read.
        canvas.slots.finish(context.finished)?;
        if let Some(refusal) = canvas.gpu.page_refusal() {
            // The page holds none of its glyphs, whose texels are not kept.
            atlas.restart();
            return Err(refusal.into());
        }
        let listed = Listed::new(atlas, fonts, list, |key| images(key).map(AsRef::as_ref));
        atlas.make_pages(drop, |color| Page::new(&canvas.gpu, color).map(Rc::new))?;
        for change in atlas.take_changes() {
            // The browser clears a texture before its first use: a new page asks for nothing.
            let Change::Glyph(glyph) = change else {
                continue;
            };
            let page = atlas.texture_mut(glyph.page);
            // What is written now shows in every frame submitted from now on, those recorded before
            // among them. Where a draw in flight reads the page, and the glyph takes the room of one
            // that it may draw, the page goes on in another texture, which none reads yet.
            if glyph.taken_over && Rc::strong_count(page) > 1 {
                *page = Rc::new(page.copy());
            }
            page.write(&glyph);
        }
        let images = listed.images(atlas, |page| page.0.as_ref());
        let images = images.into_iter().cloned().collect();
        let pages = atlas.pages().map(|page| Rc::clone(atlas.texture(page)));
        let stats = canvas.record(context, &listed.canvas, images, pages.collect(), target)?;
        Ok(listed.stats(stats))
    }

    /// Records `canvas`, which a program fills itself, drawn over what `target` holds, into
    /// `context`'s encoder, with the canvas's renderer that its display lists are drawn with; `images`
    /// are the images that its quads name by their index ([`ImageId`]).
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::draw`].
    ///
    /// # Panics
    ///
    /// As [`CanvasRenderer::draw`].
    ///
    /// [`ImageId`]: crate::canvas::ImageId
    pub fn draw_canvas(
        &mut self,
        context: &DrawContext,
        canvas: &Canvas,
        images: &[TextureView],
        target: &Texture,
    ) -> Result<CanvasStats, Error> {
        self.canvas.draw(context, canvas, images, target)
    }

    /// Takes back what the draws of the frame `frame` hold, whose encoders the host will not submit:
    /// a frame dropped ([`CanvasRenderer::abandon`]). The glyphs written as it was recorded stay in
    /// the atlas.
    pub fn abandon(&mut self, frame: u64) {
        self.canvas.abandon(frame);
    }
}

/// A page of the atlas, whose memory is given back once it is dropped: by the atlas, and by each draw
/// in flight that reads it.
pub(super) struct Page(gpu::Page);

impl Page {
    /// A page of colors or of coverage, which holds nothing.
    fn new(gpu: &gpu::Gpu, color: bool) -> Result<Self, Error> {
        gpu::Page::new(gpu, ATLAS_PAGE_SIZE, color)
            .map(Self)
            .map_err(thrown)
    }

    /// Writes `glyph` at once.
    fn write(&self, glyph: &GlyphTexels) {
        self.0
            .write(glyph.x, glyph.y, glyph.width, glyph.height, &glyph.texels);
    }

    /// Another page that holds the same, copied at once.
    fn copy(&self) -> Self {
        Self(self.0.copy())
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        self.0.destroy();
    }
}
