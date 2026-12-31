//! uwui's interfaces drawn by the engine's own backend.

use std::collections::HashMap;

use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;
use uwui_render::canvas::{Canvas, CanvasStats};
use uwui_render::{Error, UiStats};

use crate::error::GfxError;
use crate::gpu::{Gpu, GpuId};
use crate::native::own;
use crate::pass_use::PassUse;
use crate::render_target::{RenderTarget, TextureFormat};
use crate::texture::Texture;

/// An image of the engine that an interface draws: a texture, or a render target that a view drew,
/// as an editor's viewport shows. Its colors are not multiplied by their alpha, and are filtered
/// before they are: a transparent texel should hold its neighbours' colors, or the edge between them
/// darkens. It names the engine's handles, each checked to be of the device that draws.
#[derive(Clone, Copy, Debug)]
pub enum InterfaceImage<'a> {
    /// A texture: of one channel, `R8Unorm`, how much of each texel a shape covers, drawn in a
    /// color; of colors, drawn as it is.
    Texture(&'a Texture),
    /// A render target, of one sample per pixel, that an earlier pass drew into. It cannot be the
    /// target drawn into.
    Target(&'a RenderTarget),
}

impl<'a> InterfaceImage<'a> {
    /// What the pass that draws it declares: nothing for a texture, into which nothing draws.
    pub fn declared(self) -> Option<PassUse<'a>> {
        match self {
            Self::Texture(_) => None,
            Self::Target(target) => Some(PassUse::SampledTarget(target)),
        }
    }

    /// Checks that the device `gpu` can show it in an interface drawn into `target`.
    ///
    /// # Panics
    ///
    /// As [`InterfacePainter::draw`] says.
    #[track_caller]
    fn check(self, gpu: GpuId, target: &RenderTarget) {
        match self {
            Self::Texture(texture) => {
                gpu.owns(texture.gpu, "a texture");
                assert!(
                    !texture.cube,
                    "an interface shows a cube, which is no image"
                );
            }
            Self::Target(shown) => {
                PassUse::SampledTarget(shown).check(gpu);
                assert!(
                    shown.id != target.id,
                    "`{}` is shown by the interface that is drawn into it",
                    shown.label()
                );
                assert!(
                    !shown.is_multisampled() && !shown.format().is_integer(),
                    "`{}` is shown by an interface, which reads colors of one sample per pixel",
                    shown.label()
                );
            }
        }
    }

    fn picture(&self) -> own::Picture<'a> {
        match self {
            Self::Texture(texture) => own::Picture::Texture(texture.view.own()),
            Self::Target(target) => own::Picture::Target(target.image.own()),
        }
    }
}

/// What draws uwui's interfaces into targets of one format, by the engine's own backend: uwui's own
/// renderer, on the engine's device. `slime-app`'s `InterfaceRenderer` goes through it, or through its
/// bridge to wgpu where wgpu draws.
///
/// Each draw is a submission of its own. Colors mix as the target holds them: as their sRGB values into
/// one of 8 bits a channel, linearly into one of floats. It keeps the atlas of the glyphs of its texts,
/// within uwui's budget ([`uwui_render::GLYPH_ATLAS_BUDGET`]). Its memory is uwui's, asked of the driver
/// beside the engine's: [`MEMORY_BUDGET_ENV_VAR`](crate::MEMORY_BUDGET_ENV_VAR) does not count it.
///
/// It belongs to the device that made it, as every object of a [`Gpu`] does, and is to be used with the same
/// [`Fonts`] each time.
#[derive(Debug)]
pub struct InterfacePainter {
    painter: own::Painter,
    format: TextureFormat,
    made_with: GpuId,
}

impl InterfacePainter {
    /// What draws into targets of `format`, one of colors that passes draw into.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU cannot hold its objects, [`GfxError::Pipeline`] if the driver
    /// refuses the canvas's pipeline or its shader, and [`GfxError::DeviceLost`] once the device is lost.
    ///
    /// # Panics
    ///
    /// If `gpu` draws by wgpu ([`Gpu::backend`]), or if uwui draws into no target of `format`.
    #[track_caller]
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Result<Self, GfxError> {
        let drawn = own::target_format(format);
        let drawn =
            drawn.unwrap_or_else(|| panic!("no interface is drawn into {format:?} targets"));
        gpu.check()?;
        let painter = own::Painter::new(gpu.way.own(), drawn);
        Ok(Self {
            painter: told(gpu, painter)?,
            format,
            made_with: gpu.id,
        })
    }

    /// Draws `list` over what `target` holds, its texts with `fonts`, the fonts that laid them out, and
    /// its images as `images` has them for their keys, and returns what it drew. A text's origin is
    /// rounded to a whole pixel. An image that `images` has not is left out.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU cannot hold an atlas page or the canvas's items, and
    /// [`GfxError::DeviceLost`] once the device is lost: nothing is drawn then.
    ///
    /// # Panics
    ///
    /// If `target` does not have the format of this painter, holds several samples per pixel, or is the image
    /// of a window that took it back. If an image is `target` itself, a window's, a cube, or a target of
    /// several samples per pixel or of integers. If this painter, `target` or an image belongs to another
    /// `Gpu` than `gpu` and its clones. If `fonts` are not those that it drew with before, and number fewer
    /// faces.
    #[track_caller]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        fonts: &Fonts,
        list: &DisplayList,
        images: &HashMap<ImageKey, InterfaceImage<'_>>,
        target: &RenderTarget,
    ) -> Result<UiStats, GfxError> {
        self.check(gpu, images.values(), target)?;
        let pictures = images.iter().map(|(&key, image)| (key, image.picture()));
        let pictures = pictures.collect();
        let into = target.image.own();
        told(gpu, self.painter.draw(fonts, list, &pictures, into))
    }

    /// Draws `canvas` over what `target` holds, `images` the images that its quads name by their index,
    /// and returns what it drew.
    ///
    /// # Errors
    ///
    /// As [`draw`](Self::draw).
    ///
    /// # Panics
    ///
    /// As [`draw`](Self::draw), and if an item drawn reads an image that is not below `images.len()`.
    #[track_caller]
    pub fn draw_canvas(
        &mut self,
        gpu: &Gpu,
        canvas: &Canvas,
        images: &[InterfaceImage<'_>],
        target: &RenderTarget,
    ) -> Result<CanvasStats, GfxError> {
        self.check(gpu, images.iter(), target)?;
        let pictures: Vec<_> = images.iter().map(InterfaceImage::picture).collect();
        let into = target.image.own();
        told(gpu, self.painter.draw_canvas(canvas, &pictures, into))
    }

    /// Checks that the device is there, and that it can draw `images` into `target` with this.
    #[track_caller]
    fn check<'i>(
        &self,
        gpu: &Gpu,
        images: impl Iterator<Item = &'i InterfaceImage<'i>>,
        target: &RenderTarget,
    ) -> Result<(), GfxError> {
        gpu.id.owns(self.made_with, "an interface renderer");
        gpu.check()?;
        gpu.id.owns(target.gpu, "a render target");
        target.state.expect_held();
        assert!(
            target.format() == self.format && !target.is_multisampled(),
            "an interface for {:?} targets of one sample per pixel is drawn into `{}`, {} {:?}",
            self.format,
            target.label(),
            if target.is_multisampled() {
                "multisampled"
            } else {
                "of"
            },
            target.format()
        );
        for image in images {
            image.check(gpu.id, target);
        }
        Ok(())
    }
}

/// What uwui answered, in this crate's words. A loss comes first, whatever the answer.
fn told<T>(gpu: &Gpu, answer: Result<T, Error>) -> Result<T, GfxError> {
    gpu.check()?;
    answer.map_err(|error| match error {
        Error::OutOfMemory { label } => GfxError::OutOfMemory { label },
        Error::Pipeline { label, message } => GfxError::Pipeline { label, message },
        other => unreachable!("the own backend records a loss before it tells it: {other}"),
    })
}
