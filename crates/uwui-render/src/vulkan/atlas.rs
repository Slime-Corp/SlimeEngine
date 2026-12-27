//! The pages of the glyphs' atlas with Vulkan: their textures, and the glyphs that a draw copies into
//! them before its pass.

use std::collections::BTreeMap;
use std::sync::Arc;

use ash::vk;

use super::device::Device;
use super::image::{self, Image, barrier};
use crate::atlas::{ATLAS_PAGE_SIZE, Atlas, Change, GlyphTexels};
use crate::error::Error;

/// What the place of a glyph's texels in a buffer is a multiple of: Vulkan asks for that of a texel,
/// of 4 bytes at most.
const ALIGNMENT: u64 = 4;

/// The texture of a page of colors or of coverage, which holds nothing yet.
pub(super) fn page(device: &Arc<Device>, color: bool) -> Result<Image, Error> {
    let (format, label) = if color {
        (vk::Format::R8G8B8A8_SRGB, "glyphs' atlas, colors")
    } else {
        (vk::Format::R8_UNORM, "glyphs' atlas, coverage")
    };
    let usage = vk::ImageUsageFlags::TRANSFER_DST;
    Image::new(device, label, ATLAS_PAGE_SIZE, format, usage)
}

/// What a draw gives the atlas's pages before it reads them: its glyphs' texels, laid out one after
/// the other in the buffer of the draw's slot, and where each goes.
#[derive(Default)]
pub(super) struct Uploads<'a> {
    /// The pages that it changes, by their numbers.
    pages: BTreeMap<usize, PageUploads<'a>>,
    /// The bytes that the texels take in the buffer.
    size: u64,
}

/// What a draw gives one page.
struct PageUploads<'a> {
    image: vk::Image,
    /// Whether no finished frame is known to have put the image in a layout: it holds nothing to
    /// keep.
    new: bool,
    /// The glyphs, each with the place of its texels, from the first glyph's.
    glyphs: Vec<(u64, &'a GlyphTexels)>,
}

impl<'a> Uploads<'a> {
    /// The uploads that make `changes` in the pages of `atlas`.
    pub(super) fn new(atlas: &Atlas<Image>, changes: impl Iterator<Item = &'a Change>) -> Self {
        let mut uploads = Self::default();
        let of = |page| PageUploads {
            image: atlas.texture(page).get(),
            new: false,
            glyphs: Vec::new(),
        };
        for change in changes {
            match change {
                &Change::NewPage { page, .. } => {
                    uploads.pages.entry(page).or_insert_with(|| of(page)).new = true;
                }
                Change::Glyph(glyph) => {
                    let page = uploads.pages.entry(glyph.page);
                    let page = page.or_insert_with(|| of(glyph.page));
                    page.glyphs.push((uploads.size, glyph));
                    uploads.size += (glyph.texels.len() as u64).next_multiple_of(ALIGNMENT);
                }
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
        let glyphs = self.pages.values().flat_map(|page| &page.glyphs);
        glyphs.map(move |&(place, glyph)| (start + place, glyph.texels.as_slice()))
    }

    /// Records the copies of the texels, from `buffer`, the first glyph's at `start`, a multiple of
    /// [`ALIGNMENT`], into their pages, and leaves these ready for a fragment shader.
    ///
    /// A frame in flight may still read a page that this writes: a glyph's room given to another, or
    /// the same glyph copied again. The first barrier makes the copies wait for the fragment shaders
    /// of all that was submitted before, and nothing else reads a page. The frames go to one queue in
    /// the order in which they were drawn, by the module's contract, so that what was submitted before
    /// is what was drawn before: a texel is written over once every draw that reads what it held has
    /// read it. The second barrier makes the fragment shaders of this draw, and of all those after
    /// it, wait for the copies. No draw reads a texel of a new page that was not copied: a glyph is
    /// drawn from its own, and the filter reaches no further than the empty ones copied around them.
    ///
    /// # Safety
    ///
    /// `commands` is live and being recorded, outside a pass, of a queue that draws graphics, and is
    /// submitted after those of the draws before. `buffer`, which may be copied from, holds the
    /// [texels](Uploads::texels) there; it and the pages' images live until the GPU has finished
    /// `commands`. A page that is not [new](Change::NewPage) is in the layout that this leaves it in.
    pub(super) unsafe fn record(
        &self,
        functions: &ash::Device,
        commands: vk::CommandBuffer,
        buffer: vk::Buffer,
        start: u64,
    ) {
        if self.pages.is_empty() {
            return;
        }
        let turn = |from: vk::PipelineStageFlags, to, barriers: Vec<_>| {
            // SAFETY: the caller's word for the command buffer and the images, each in the layout
            // that its barrier names; the queue draws graphics, and so copies too.
            unsafe {
                functions.cmd_pipeline_barrier(
                    commands,
                    from,
                    to,
                    vk::DependencyFlags::empty(),
                    &[],
                    &[],
                    &barriers,
                );
            }
        };
        let (copies, shader) = (
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
        );
        let before = self.pages.values().map(|page| {
            let held = if page.new {
                image::NOTHING
            } else {
                image::READ
            };
            barrier(page.image, held, image::WRITTEN)
        });
        turn(shader, copies, before.collect());
        for page in self.pages.values() {
            let regions: Vec<_> = page
                .glyphs
                .iter()
                .map(|&(place, glyph)| region(start + place, glyph))
                .collect();
            // A new page whose glyphs have all left since.
            if regions.is_empty() {
                continue;
            }
            // SAFETY: the caller's word for the command buffer, and for the buffer, which holds each
            // region's texels at its place; the image is in the layout named, by the barrier above;
            // the regions lie within a page, where the atlas placed them, and none over another.
            unsafe {
                functions.cmd_copy_buffer_to_image(
                    commands,
                    buffer,
                    page.image,
                    image::WRITTEN.0,
                    &regions,
                );
            }
        }
        let after = self.pages.values();
        let after = after.map(|page| barrier(page.image, image::WRITTEN, image::READ));
        turn(copies, shader, after.collect());
    }
}

/// The copy of `glyph`, whose texels lie at `place` in the buffer, row after row.
fn region(place: u64, glyph: &GlyphTexels) -> vk::BufferImageCopy {
    vk::BufferImageCopy {
        buffer_offset: place,
        // As many texels a row as the region, and no row between.
        buffer_row_length: 0,
        buffer_image_height: 0,
        image_subresource: vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        },
        image_offset: vk::Offset3D {
            x: glyph.x as i32,
            y: glyph.y as i32,
            z: 0,
        },
        image_extent: vk::Extent3D {
            width: glyph.width,
            height: glyph.height,
            depth: 1,
        },
    }
}
