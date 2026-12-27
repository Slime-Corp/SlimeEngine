//! Display lists drawn with Metal, through the canvas.

use std::ptr::NonNull;

use objc2::rc::autoreleasepool;
use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;

use super::atlas::{Uploads, page};
use super::slots::Texture;
use super::{CanvasRenderer, DrawContext, ImageView, LentDevice, Target, TargetFormat};
use crate::atlas::GLYPH_ATLAS_BUDGET;
use crate::atlas::recorded::InFrames;
use crate::canvas::{Canvas, CanvasStats};
use crate::display_list::{Listed, UiStats};
use crate::error::Error;

/// Draws display lists ([`DisplayList`]) through its canvas's renderer ([`CanvasRenderer`]), into
/// targets of one format: the glyphs of their texts kept in an atlas, textures that hold each
/// glyph's image once, rasterized the first time a draw asks for it, in pages of coverage and pages
/// of colors for emoji, within a budget of memory, the glyphs that no draw asked for the longest
/// leaving first (`docs/adr/0139-text-drawn-and-the-display-list.md`). A glyph that finds no room
/// is left out of that draw, and one larger than a page of every draw ([`UiStats`]).
///
/// The [module](super) says what its host owes it, how its atlas is written while frames are in
/// flight, and what the host does of a frame that failed. After a lost device, the host drops it and
/// makes another on a new device, which rasterizes its glyphs again. It is to be used with the same
/// [`Fonts`] each time: its atlas knows a glyph by the face that those fonts number.
pub struct UiRenderer {
    canvas: CanvasRenderer,
    atlas: InFrames<Texture>,
}

impl UiRenderer {
    /// A renderer of display lists into targets of `format`, on the device `lent`, whose atlas takes
    /// at most [`GLYPH_ATLAS_BUDGET`] ([`UiRenderer::with_budget`]).
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::new`].
    ///
    /// # Safety
    ///
    /// As [`CanvasRenderer::new`].
    pub unsafe fn new(lent: &LentDevice, format: TargetFormat) -> Result<Self, Error> {
        // SAFETY: the caller's word, which is the same.
        unsafe { Self::with_budget(lent, format, GLYPH_ATLAS_BUDGET) }
    }

    /// A renderer of display lists into targets of `format`, on the device `lent`, whose atlas takes
    /// at most `budget` bytes of GPU memory, in pages of
    /// [`ATLAS_PAGE_SIZE`](crate::ATLAS_PAGE_SIZE) texels a side, made as glyphs need them. The pages
    /// let go for others add to it until the GPU has finished the frames that may read them, and so do
    /// the glyphs' texels on their way to the pages, once for each frame in flight that copies them.
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::new`].
    ///
    /// # Safety
    ///
    /// As [`CanvasRenderer::new`].
    pub unsafe fn with_budget(
        lent: &LentDevice,
        format: TargetFormat,
        budget: u64,
    ) -> Result<Self, Error> {
        Ok(Self {
            // SAFETY: the caller's word, which is the same.
            canvas: unsafe { CanvasRenderer::new(lent, format)? },
            atlas: InFrames::new(budget),
        })
    }

    /// Records `list`, drawn over what `target` holds, or over its window's color where it draws a
    /// window ([`DisplayList::window`]), into `context`'s command buffer, through its canvas
    /// ([`CanvasRenderer::draw`]): its texts' glyphs from the atlas, rasterized with `fonts`, the
    /// fonts that laid them out, and copied into it before the canvas's pass, and its images as
    /// `images` gives them for their keys, each asked for once. A text's origin is rounded to a whole
    /// pixel, so that its glyphs, placed at whole pixels within their layout, are drawn texel for
    /// pixel. An image that `images` does not give is left out, as a glyph that the atlas has no room
    /// for is ([`UiStats`]).
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::draw`], and [`Error::OutOfMemory`] if the GPU cannot hold an atlas page:
    /// nothing is drawn then, and the renderer draws again once the cause is gone. Nothing is recorded
    /// either, but where the command buffer gives an encoder for the glyphs' copies, then none for the
    /// pass: the copies stay in it, show nothing, and are recorded again by the next draw.
    ///
    /// # Panics
    ///
    /// As [`CanvasRenderer::draw`]. If `fonts` are not those that this renderer drew with before, and
    /// number fewer faces: they must be the same each time.
    ///
    /// # Safety
    ///
    /// As [`CanvasRenderer::draw`], for the images that `images` gives.
    pub unsafe fn draw(
        &mut self,
        context: &DrawContext,
        fonts: &Fonts,
        list: &DisplayList,
        images: impl FnMut(ImageKey) -> Option<ImageView>,
        target: &Target,
    ) -> Result<UiStats, Error> {
        let Self { canvas, atlas } = self;
        // As in the canvas's draw, for what Metal makes for a page or a copy.
        autoreleasepool(|_| {
            let listed = Listed::new(&mut atlas.atlas, fonts, list, images);
            atlas.prepare(&canvas.slots, context.frame, context.finished, |color| {
                page(&canvas.device, color)
            })?;
            let uploads = Uploads::new(&atlas.atlas, atlas.lacking(context.frame));
            let views = listed.images(&atlas.atlas, |page| {
                ImageView(NonNull::from(page.get()).cast())
            });
            // SAFETY: the caller's word. The pages are the device's own, tracked, made to be read by
            // shaders, and live until the frame is finished or abandoned (`InFrames::prepare`).
            let stats =
                unsafe { canvas.draw_after(&uploads, context, &listed.canvas, &views, target)? };
            atlas.drawn(context.frame, &stats);
            Ok(listed.stats(stats))
        })
    }

    /// Records `canvas`, which a program fills itself, drawn over what `target` holds, into
    /// `context`'s command buffer, with the canvas's renderer that its display lists are drawn with;
    /// `images` are the images that its quads name by their index ([`ImageId`]).
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::draw`].
    ///
    /// # Panics
    ///
    /// As [`CanvasRenderer::draw`].
    ///
    /// # Safety
    ///
    /// As [`CanvasRenderer::draw`].
    ///
    /// [`ImageId`]: crate::canvas::ImageId
    pub unsafe fn draw_canvas(
        &mut self,
        context: &DrawContext,
        canvas: &Canvas,
        images: &[ImageView],
        target: &Target,
    ) -> Result<CanvasStats, Error> {
        // SAFETY: the caller's word, which is the same.
        unsafe { self.canvas.draw(context, canvas, images, target) }
    }

    /// Takes back what the draws of the frame `frame` hold, which the GPU will never draw: a frame
    /// dropped before its command buffers were committed, or one that [failed](super::ended). The
    /// glyphs that they were to copy into the atlas are copied by the next draw.
    ///
    /// # Safety
    ///
    /// As [`CanvasRenderer::abandon`].
    pub unsafe fn abandon(&mut self, frame: u64) {
        // SAFETY: the caller's word, which is the same.
        unsafe { self.canvas.abandon(frame) };
        self.atlas.abandon(frame);
    }
}
