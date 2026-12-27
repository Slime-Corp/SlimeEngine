//! The pages of the glyphs' atlas with Metal: their textures, and the glyphs that a draw copies into
//! them before its pass.

use objc2::runtime::ProtocolObject;
use objc2_foundation::ns_string;
use objc2_metal::{
    MTLBlitCommandEncoder, MTLBuffer, MTLCommandBuffer, MTLCommandEncoder, MTLOrigin,
    MTLPixelFormat, MTLSize,
};

use super::device::{Device, no_encoder};
use super::slots::Texture;
use crate::atlas::{ATLAS_PAGE_SIZE, Atlas, Change, GlyphTexels};
use crate::error::Error;

/// What the place of a glyph's texels in a buffer is a multiple of: Metal asks for that of a texel,
/// of 4 bytes at most.
const ALIGNMENT: u64 = 4;

/// The texture of a page of colors or of coverage, which holds nothing yet.
///
/// # Errors
///
/// [`Error::OutOfMemory`] if the device cannot hold it.
pub(super) fn page(device: &Device, color: bool) -> Result<Texture, Error> {
    let (format, label) = if color {
        (MTLPixelFormat::RGBA8Unorm_sRGB, "glyphs' atlas, colors")
    } else {
        (MTLPixelFormat::R8Unorm, "glyphs' atlas, coverage")
    };
    Texture::new(device.own(), label, ATLAS_PAGE_SIZE, format)
}

/// What a draw gives the atlas's pages before it reads them: its glyphs' texels, laid out one after
/// the other in the buffer of the draw's slot, and where each goes.
#[derive(Default)]
pub(super) struct Uploads<'a> {
    /// The glyphs, each with its page's texture and the place of its texels, from the first glyph's.
    glyphs: Vec<(&'a Texture, u64, &'a GlyphTexels)>,
    /// The bytes that the texels take in the buffer.
    size: u64,
}

impl<'a> Uploads<'a> {
    /// The uploads that make `changes` in the pages of `atlas`.
    pub(super) fn new(
        atlas: &'a Atlas<Texture>,
        changes: impl Iterator<Item = &'a Change>,
    ) -> Self {
        let mut uploads = Self::default();
        for change in changes {
            // A new page asks for nothing: Metal has no layout to put it in, and no draw reads a
            // texel of it that no glyph wrote.
            if let Change::Glyph(glyph) = change {
                let page = atlas.texture(glyph.page);
                uploads.glyphs.push((page, uploads.size, glyph));
                uploads.size += (glyph.texels.len() as u64).next_multiple_of(ALIGNMENT);
            }
        }
        uploads
    }

    /// The bytes that the texels take in the buffer.
    pub(super) fn size(&self) -> u64 {
        self.size
    }

    /// The texels of each glyph and their place in the buffer, the first glyph's at `start`.
    pub(super) fn texels(&self, start: u64) -> impl Iterator<Item = (u64, &'a [u8])> {
        let glyphs = self.glyphs.iter();
        glyphs.map(move |&(_, place, glyph)| (start + place, glyph.texels.as_slice()))
    }

    /// Records the copies of the texels, from `buffer`, the first glyph's at `start`, a multiple of
    /// [`ALIGNMENT`], into their pages, in an encoder of their own; none is made for no glyph.
    ///
    /// A frame in flight may still read a page that this writes: a glyph's room given to another, or
    /// the same glyph copied again. Metal tracks a page, a texture that the device made: the copies
    /// wait for all that was committed before them and reads it, and what comes after them and reads
    /// it waits for them. The frames go to one queue in the order in which they were drawn, by the
    /// module's contract, so that a texel is written over once every draw that reads what it held has
    /// read it. No draw reads a texel of a new page that was not copied: a glyph is drawn from its
    /// own, and the filter reaches no further than the empty ones copied around them.
    ///
    /// # Errors
    ///
    /// [`Error::Refused`] if the command buffer gives no encoder: nothing is recorded then.
    ///
    /// # Safety
    ///
    /// `commands` is a live command buffer of the device's, not committed, with no encoder open, and
    /// is committed after those of the draws before. `buffer` holds the [texels](Uploads::texels)
    /// there; it and the pages live, and it holds still, until the GPU has finished `commands`.
    pub(super) unsafe fn record(
        &self,
        commands: &ProtocolObject<dyn MTLCommandBuffer>,
        buffer: &ProtocolObject<dyn MTLBuffer>,
        start: u64,
    ) -> Result<(), Error> {
        if self.glyphs.is_empty() {
            return Ok(());
        }
        let encoder = commands
            .blitCommandEncoder()
            .ok_or_else(|| no_encoder("glyphs' copies"))?;
        encoder.setLabel(Some(ns_string!("glyphs' copies")));
        for &(page, place, glyph) in &self.glyphs {
            // The texels lie row after row, without padding.
            let row = glyph.texels.len() / glyph.height as usize;
            let size = MTLSize {
                width: glyph.width as usize,
                height: glyph.height as usize,
                depth: 1,
            };
            let corner = MTLOrigin {
                x: glyph.x as usize,
                y: glyph.y as usize,
                z: 0,
            };
            // SAFETY: the caller's word for the buffer, which holds the glyph's texels at that place,
            // a multiple of a texel, and for what lives; the region lies within the page, where the
            // atlas placed it. The bytes of an image are 0 for the only one of a texture of two
            // dimensions, as Metal asks.
            unsafe {
                encoder.copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                    buffer,
                    (start + place) as usize,
                    row,
                    0,
                    size,
                    page.get(),
                    0,
                    0,
                    corner,
                );
            }
        }
        encoder.endEncoding();
        Ok(())
    }
}
