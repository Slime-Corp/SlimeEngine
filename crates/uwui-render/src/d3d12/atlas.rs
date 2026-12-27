//! The pages of the glyphs' atlas with Direct3D 12: their textures, and the glyphs that a draw copies
//! into them before its pass.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use windows::Win32::Graphics::Direct3D12::{
    D3D12_BOX, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, D3D12_HEAP_TYPE_DEFAULT,
    D3D12_PLACED_SUBRESOURCE_FOOTPRINT, D3D12_RESOURCE_BARRIER, D3D12_RESOURCE_DESC,
    D3D12_RESOURCE_DIMENSION_TEXTURE2D, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
    D3D12_RESOURCE_STATES, D3D12_SUBRESOURCE_FOOTPRINT, D3D12_TEXTURE_COPY_LOCATION,
    D3D12_TEXTURE_COPY_LOCATION_0, D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
    D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, D3D12_TEXTURE_DATA_PITCH_ALIGNMENT,
    D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, ID3D12GraphicsCommandList, ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_R8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, DXGI_SAMPLE_DESC,
};

use super::ImageView;
use super::device::{Descriptors, Device, named, transition};
use crate::atlas::{ATLAS_PAGE_SIZE, Atlas, Change, GlyphTexels};
use crate::error::Error;

/// What the place of a page's texels in a buffer is a multiple of: 512 bytes.
pub(super) const PLACEMENT: u64 = D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT as u64;

/// The state of a page from when it is made, and after each draw, one that wrote it too. A frame
/// dropped thus leaves it in the state that the next one expects, and no draw needs to know whether
/// the frames before it were executed.
pub(super) const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;

/// A page: a texture of colors or of coverage, and its descriptor, which each draw that reads it
/// copies.
pub(super) struct Page {
    texture: ID3D12Resource,
    format: DXGI_FORMAT,
    /// The bytes of a texel.
    texel: u32,
    view: Descriptors,
}

impl Page {
    /// A page of colors or of coverage, that nothing wrote.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold it.
    pub(super) fn new(device: &Device, color: bool) -> Result<Self, Error> {
        let (format, texel, label) = if color {
            (DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, 4, "glyphs' atlas, colors")
        } else {
            (DXGI_FORMAT_R8_UNORM, 1, "glyphs' atlas, coverage")
        };
        let description = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(ATLAS_PAGE_SIZE),
            Height: ATLAS_PAGE_SIZE,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            ..D3D12_RESOURCE_DESC::default()
        };
        let texture = device.resource(label, D3D12_HEAP_TYPE_DEFAULT, &description, READ)?;
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        let view = Descriptors::new(device, label, kind, 1, false)?;
        // SAFETY: the device, the texture and the heap are live, and the place is that heap's, which
        // nothing reads yet. Without a description, the view is of the whole texture, in its format.
        unsafe {
            device
                .own
                .CreateShaderResourceView(&texture, None, view.place(0));
        }
        Ok(Self {
            texture,
            format,
            texel,
            view,
        })
    }

    /// The page as an image that a canvas reads, live as long as this.
    pub(super) fn view(&self) -> ImageView {
        ImageView(self.view.place(0).ptr)
    }
}

/// What a draw gives the atlas's pages before it reads them: its glyphs' texels, laid out in the
/// buffer of the draw's slot, and where each goes.
#[derive(Default)]
pub(super) struct Uploads<'a> {
    pages: Vec<PageUploads<'a>>,
    /// The bytes that the texels take in the buffer.
    size: u64,
}

/// What a draw gives one page. Direct3D copies from a buffer as from a texture whose rows it holds,
/// each of a multiple of 256 bytes: the glyphs lie side by side in one.
struct PageUploads<'a> {
    page: &'a Page,
    /// Where that texture starts in the buffer, from the first page's.
    start: u64,
    /// Its width and its height, in texels.
    size: [u32; 2],
    /// The glyphs, each with the place of its top left texel in it.
    glyphs: Vec<([u32; 2], &'a GlyphTexels)>,
}

impl PageUploads<'_> {
    /// The bytes from a row to the next.
    fn pitch(&self) -> u32 {
        self.size[0] * self.page.texel
    }
}

impl<'a> Uploads<'a> {
    /// The uploads that make `changes` in the pages of `atlas`.
    pub(super) fn new(atlas: &'a Atlas<Page>, changes: impl Iterator<Item = &'a Change>) -> Self {
        let mut of_pages: BTreeMap<usize, Vec<&GlyphTexels>> = BTreeMap::new();
        for change in changes {
            match change {
                // It asks for nothing: the page was made ready to be read, and no draw reads a texel
                // of it that none wrote.
                Change::NewPage { .. } => {}
                Change::Glyph(glyph) => of_pages.entry(glyph.page).or_default().push(glyph),
            }
        }
        let mut uploads = Self::default();
        for (page, mut glyphs) in of_pages {
            let page = atlas.texture(page);
            glyphs.sort_by_key(|glyph| Reverse(glyph.height));
            let sizes: Vec<_> = glyphs
                .iter()
                .map(|glyph| [glyph.width, glyph.height])
                .collect();
            let (corners, size) = in_rows(&sizes, D3D12_TEXTURE_DATA_PITCH_ALIGNMENT / page.texel);
            let of_page = PageUploads {
                page,
                start: uploads.size,
                size,
                glyphs: corners.into_iter().zip(glyphs).collect(),
            };
            let bytes = u64::from(of_page.pitch()) * u64::from(size[1]);
            uploads.size += bytes.next_multiple_of(PLACEMENT);
            uploads.pages.push(of_page);
        }
        uploads
    }

    /// The bytes that the texels take in the buffer.
    pub(super) fn size(&self) -> u64 {
        self.size
    }

    /// The rows of the texels of each glyph, each with its place in the buffer, from the first page's.
    pub(super) fn rows(&self) -> impl Iterator<Item = (u64, &'a [u8])> {
        self.pages.iter().flat_map(|of_page| {
            let (texel, pitch) = (of_page.page.texel, u64::from(of_page.pitch()));
            of_page.glyphs.iter().flat_map(move |&([x, y], glyph)| {
                let start = of_page.start + u64::from(y) * pitch + u64::from(x * texel);
                let rows = glyph.texels.chunks_exact((glyph.width * texel) as usize);
                (0..)
                    .zip(rows)
                    .map(move |(row, texels)| (start + row * pitch, texels))
            })
        })
    }

    /// What turns each page that it writes from the state `from` to the state `to`.
    pub(super) fn turned(
        &self,
        from: D3D12_RESOURCE_STATES,
        to: D3D12_RESOURCE_STATES,
    ) -> impl Iterator<Item = D3D12_RESOURCE_BARRIER> {
        let pages = self.pages.iter();
        pages.map(move |of_page| transition(&of_page.page.texture, from, to))
    }

    /// Records the copies of the texels from `buffer`, where the first page's start at `start`, a
    /// multiple of [`PLACEMENT`], into their pages. No draw reads a texel of a page that was not
    /// copied: a glyph is drawn from its own, and the filter reaches no further than the empty ones
    /// copied around them.
    ///
    /// # Safety
    ///
    /// `commands` is live and being recorded, a direct one, outside a render pass. `buffer` holds the
    /// [rows](Uploads::rows) there, in a state from which it is copied, and the pages are in the state
    /// `D3D12_RESOURCE_STATE_COPY_DEST`; all live until the GPU has finished `commands`.
    pub(super) unsafe fn record(
        &self,
        commands: &ID3D12GraphicsCommandList,
        buffer: &ID3D12Resource,
        start: u64,
    ) {
        for of_page in &self.pages {
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: named(buffer),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: start + of_page.start,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: of_page.page.format,
                            Width: of_page.size[0],
                            Height: of_page.size[1],
                            Depth: 1,
                            RowPitch: of_page.pitch(),
                        },
                    },
                },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: named(&of_page.page.texture),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    SubresourceIndex: 0,
                },
            };
            for &([left, top], glyph) in &of_page.glyphs {
                let area = D3D12_BOX {
                    left,
                    top,
                    front: 0,
                    right: left + glyph.width,
                    bottom: top + glyph.height,
                    back: 1,
                };
                // SAFETY: the caller's word for the command list, the buffer and the page; each end
                // names its resource as its type says, for the call; the area lies within the texture
                // that the buffer holds, whose rows and place are of the multiples that Direct3D asks
                // for, and the region within the page, where the atlas placed it, none over another.
                unsafe {
                    commands.CopyTextureRegion(&to, glyph.x, glyph.y, 0, &from, Some(&area));
                }
            }
        }
    }
}

/// Where the top left texel of each of `sizes`, widths and heights of glyphs of one page, the highest
/// first, lies in a texture that holds them all, and the size of that texture: as wide as they are side
/// by side, a multiple of `unit` texels, a page's side at most, in as many rows as they then need, each
/// as high as its first.
///
/// A row and the first glyph of the next are together wider than the texture, and no glyph of the two is
/// lower than that one: the rows after the first take twice the glyphs' texels at most. Glyphs fill
/// their page once at most, and so take three times its texels at most, where a texture for each would
/// take 256 bytes for each row of each glyph.
fn in_rows(sizes: &[[u32; 2]], unit: u32) -> (Vec<[u32; 2]>, [u32; 2]) {
    let side_by_side: u32 = sizes.iter().map(|[width, _]| width).sum();
    let across = side_by_side.next_multiple_of(unit).min(ATLAS_PAGE_SIZE);
    let ([mut x, mut y], mut below) = ([0, 0], 0);
    let corners = sizes.iter().map(|&[width, height]| {
        if x + width > across {
            (x, y) = (0, below);
        }
        let corner = [x, y];
        x += width;
        below = below.max(y + height);
        corner
    });
    let corners = corners.collect();
    (corners, [across, below])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lays `sizes` out, and fails unless each lies within the texture, over no other; gives the
    /// texture's size.
    fn laid_out(mut sizes: Vec<[u32; 2]>, unit: u32) -> [u32; 2] {
        sizes.sort_by_key(|&[_, height]| Reverse(height));
        let (corners, [across, down]) = in_rows(&sizes, unit);
        assert_eq!(corners.len(), sizes.len());
        assert_eq!(across % unit, 0);
        assert!(across <= ATLAS_PAGE_SIZE);
        let mut taken = vec![false; (across * down) as usize];
        for (&[x, y], &[width, height]) in corners.iter().zip(&sizes) {
            assert!(x + width <= across && y + height <= down, "{x}, {y}");
            for texel in (y..y + height).flat_map(|y| (x..x + width).map(move |x| y * across + x)) {
                assert!(!std::mem::replace(&mut taken[texel as usize], true));
            }
        }
        [across, down]
    }

    #[test]
    fn a_glyph_alone_takes_its_rows_and_a_few_lie_side_by_side() {
        assert_eq!(laid_out(vec![[9, 14]], 256), [256, 14]);
        assert_eq!(laid_out(vec![[9, 14], [200, 3], [47, 9]], 256), [256, 14]);
        assert_eq!(laid_out(vec![[9, 14], [200, 3], [48, 9]], 256), [512, 14]);
        // Of colors, 64 texels in 256 bytes.
        assert_eq!(laid_out(vec![[40, 40], [30, 40]], 64), [128, 40]);
        assert_eq!(
            laid_out(vec![[ATLAS_PAGE_SIZE; 2]], 64),
            [ATLAS_PAGE_SIZE; 2]
        );
    }

    #[test]
    fn the_glyphs_of_a_full_page_take_three_times_its_texels_at_most() {
        let side = ATLAS_PAGE_SIZE;
        for sizes in [
            // A text's; the narrowest and the widest, one after the other; those that leave the most
            // beside them.
            vec![[16, 16]; (side / 16 * side / 16) as usize],
            [[3, side / 2], [side, 3]].repeat(100),
            vec![[side / 2 + 1, 64]; (side / 64) as usize],
        ] {
            let texels: u32 = sizes.iter().map(|[width, height]| width * height).sum();
            assert!(texels <= side * side);
            let [across, down] = laid_out(sizes, 256);
            assert!(down <= 3 * side && across * down <= 2 * texels + side * side);
        }
    }
}
