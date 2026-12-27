//! uwui's display lists drawn with wgpu: the canvas that `uwui-render` turns each into
//! (`uwui_render::parts`), and the pages of its glyphs' atlas as textures of wgpu's, written through
//! its queue.

use slime_gfx::{GfxError, wgpu};
use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;
use uwui_render::canvas::{Canvas, CanvasStats};
use uwui_render::parts::{Glyph, Lists};
use uwui_render::{ATLAS_PAGE_SIZE, GLYPH_ATLAS_BUDGET, UiStats};

use super::canvas::CanvasRenderer;
use super::gpu::{DrawContext, within_memory};

/// Draws display lists ([`DisplayList`]) through its canvas ([`CanvasRenderer`]), into targets of
/// one format, the glyphs of their texts kept in an atlas: textures that hold each glyph's image
/// once, rasterized the first time a draw asks for it, in pages of coverage and pages of colors
/// for emoji, within a budget of memory, the glyphs that no draw asked for the longest leaving
/// first (`docs/adr/0139-text-drawn-and-the-display-list.md`). Past the budget, a
/// glyph that finds no room takes the place of the glyphs of its kind that no draw asked for the
/// longest, those of the draw under way kept; then pages of either kind that the draw draws nothing
/// from are let go, so that pages of one kind never keep the other out. A glyph that still finds no
/// room is left out of that draw, and one larger than a page of every draw ([`UiStats`]).
///
/// It holds wgpu objects of the device it was made with, and none of the device itself: after a
/// lost device, it is dropped before the device is replaced, and one made with the new device draws
/// again, rasterizing its glyphs again. On a lost device, it draws nothing and reports nothing: the
/// door reports the loss. It is to be used with the same [`Fonts`] each time: its atlas knows a
/// glyph by the face that those fonts number.
pub struct UiRenderer {
    canvas: CanvasRenderer,
    lists: Lists<Page>,
}

/// The texture of a page of the atlas.
struct Page {
    texture: wgpu::Texture,
    /// The view that the canvas samples.
    view: wgpu::TextureView,
}

impl UiRenderer {
    /// A renderer of display lists into targets of `format`, with `device` and `queue`, whose
    /// atlas takes at most [`GLYPH_ATLAS_BUDGET`] ([`UiRenderer::with_budget`]).
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::new`].
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Result<Self, GfxError> {
        Self::with_budget(device, queue, format, GLYPH_ATLAS_BUDGET)
    }

    /// A renderer of display lists into targets of `format`, whose atlas takes at most `budget`
    /// bytes of GPU memory, in pages of [`ATLAS_PAGE_SIZE`] texels a side, made as glyphs need
    /// them.
    ///
    /// # Errors
    ///
    /// As [`CanvasRenderer::new`].
    pub fn with_budget(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        budget: u64,
    ) -> Result<Self, GfxError> {
        Ok(Self {
            canvas: CanvasRenderer::new(device, queue, format)?,
            lists: Lists::new(budget),
        })
    }

    /// Records `list`, drawn over what `target` holds, or over its window's color where it draws a
    /// window ([`DisplayList::window`]), into `context`'s encoder, through its
    /// canvas ([`CanvasRenderer::draw`]): its texts' glyphs from the atlas, rasterized with `fonts`,
    /// the fonts that laid them out, and written through the queue, and its images as `images`
    /// gives them for their keys, views of textures of the device. A text's origin is rounded to a
    /// whole pixel, so that its glyphs, placed at whole pixels within their layout, are drawn texel
    /// for pixel. An image that `images` does not give is left out, as a glyph that the atlas has
    /// no room for is ([`UiStats`]).
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU cannot hold an atlas page or the canvas's items: nothing
    /// is recorded then.
    ///
    /// # Panics
    ///
    /// As [`CanvasRenderer::draw`]: if `target` does not have the renderer's format, or holds
    /// several samples per pixel. If `fonts` are not those that this renderer drew with before,
    /// and number fewer faces: they must be the same each time.
    pub fn draw<'i>(
        &mut self,
        context: &mut DrawContext<'_>,
        fonts: &Fonts,
        list: &DisplayList,
        images: impl FnMut(ImageKey) -> Option<&'i wgpu::TextureView>,
        target: &wgpu::Texture,
    ) -> Result<UiStats, GfxError> {
        let (device, queue) = (context.device, context.queue);
        // wgpu keeps a page let go until the GPU has finished with it, and clears a new one.
        self.lists.draw(
            (list, fonts),
            images,
            |color| Page::new(device, color),
            |page, glyph| page.write(queue, glyph),
            |canvas, views| self.canvas.draw(context, canvas, views, target),
        )
    }

    /// Records `canvas`, which a program fills itself, drawn over what `target` holds, into
    /// `context`'s encoder, with the canvas's renderer that its display lists are drawn with;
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
    /// [`ImageId`]: uwui_render::canvas::ImageId
    pub fn draw_canvas(
        &mut self,
        context: &mut DrawContext<'_>,
        canvas: &Canvas,
        images: &[&wgpu::TextureView],
        target: &wgpu::Texture,
    ) -> Result<CanvasStats, GfxError> {
        self.canvas.draw(context, canvas, images, target)
    }
}

impl AsRef<wgpu::TextureView> for Page {
    fn as_ref(&self) -> &wgpu::TextureView {
        &self.view
    }
}

impl Page {
    /// The texture of a page of colors or of coverage.
    fn new(device: &wgpu::Device, color: bool) -> Result<Self, GfxError> {
        let (format, label) = if color {
            (wgpu::TextureFormat::Rgba8UnormSrgb, "glyphs' atlas, colors")
        } else {
            (wgpu::TextureFormat::R8Unorm, "glyphs' atlas, coverage")
        };
        let texture = within_memory(device, label, || {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: ATLAS_PAGE_SIZE,
                    height: ATLAS_PAGE_SIZE,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        })?;
        Ok(Self {
            view: texture.create_view(&wgpu::TextureViewDescriptor::default()),
            texture,
        })
    }

    /// Writes `glyph` through `queue`: before anything submitted later reads it.
    fn write(&self, queue: &wgpu::Queue, glyph: &Glyph<'_>) {
        let bytes_per_row = glyph.texels.len() as u32 / glyph.height;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: glyph.x,
                    y: glyph.y,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            glyph.texels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(glyph.height),
            },
            wgpu::Extent3d {
                width: glyph.width,
                height: glyph.height,
                depth_or_array_layers: 1,
            },
        );
    }
}
