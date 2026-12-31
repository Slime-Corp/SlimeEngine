//! The bridge through which the engine draws uwui
//! (`docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md`): a display list, or a
//! canvas, drawn over one of the engine's targets, with the engine's images.
//!
//! `uwui-render`'s renderers draw on a device of Vulkan's, of Direct3D 12's or of Metal's. Where the
//! engine draws by its own backend, `slime-gfx` lends its device to one of them ([`InterfacePainter`]).
//! Where wgpu draws, which it does until the engine leaves it
//! (`docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md`, ADR-0406), uwui is drawn
//! here, from the parts that `uwui-render` opens to it (`uwui_render::parts`): the canvas
//! (`drawing/canvas.rs`), and the display lists through it (`drawing/lists.rs`), both on what the
//! door lends (`drawing/gpu.rs`).

mod canvas;
mod gpu;
mod lists;

use std::collections::HashMap;

use slime_gfx::{
    EngineObjects, GfxError, Gpu, GpuBackend, GpuId, InterfacePainter, RenderTarget, TextureFormat,
    WgpuLoan, wgpu,
};
use uwui::display::{DisplayList, ImageKey, Primitive};
use uwui::text::Fonts;
use uwui_render::UiStats;
use uwui_render::canvas::{Canvas, CanvasStats};

pub use slime_gfx::InterfaceImage;

use gpu::DrawContext;
use lists::UiRenderer;

/// The label of the encoder through which the bridge draws, in GPU capture tools and in
/// [`GfxError::OutOfMemory`].
const LABEL: &str = "interface";

/// What the engine, as uwui's host, draws uwui with: the dev overlay, the editor's window, the
/// examples and the benchmarks draw their interfaces through it
/// (`docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md`). It draws a display list
/// ([`InterfaceRenderer::draw`]), or a canvas that a program fills itself
/// ([`InterfaceRenderer::draw_canvas`]), over a target of one format, with the engine's images,
/// textures and targets that views drew ([`InterfaceImage`]), and keeps the atlas of the glyphs of
/// its texts. Each draw is a submission of its own: by uwui's own renderer where the engine's own backend
/// draws ([`InterfacePainter`]), and otherwise by wgpu, whose device it is lent through `slime-gfx`'s
/// guarded door ([`Gpu::with_wgpu`]).
///
/// Colors mix as the target holds them: as their sRGB values into one of 8 bits a channel, linearly
/// into one of floats. A canvas or a list that draws a window clears the target first; another lies
/// over what the target holds, as an interface over a frame's views. The glyphs that no draw asked
/// for the longest leave the atlas first, and one that finds no room is left out of its draw
/// ([`UiStats`]).
///
/// It holds GPU objects of the device it was made with: after a lost device, it is dropped before
/// the device is replaced, and one made with the new device draws again, rasterizing its glyphs
/// again. It is to be used with the same [`Fonts`] each time.
pub struct InterfaceRenderer(Way);

/// What draws, as the engine's device does.
enum Way {
    Own(InterfacePainter),
    Wgpu(Box<ByWgpu>),
}

/// What draws uwui with wgpu.
struct ByWgpu {
    renderer: UiRenderer,
    /// The device that made its wgpu objects, which carry no identity of their own: each draw checks
    /// that it draws with that device, where wgpu, each of whose instances numbers its objects from
    /// zero, would act on another device's objects of the same numbers
    /// (`docs/adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md`).
    made_with: GpuId,
}

impl InterfaceRenderer {
    /// What draws interfaces into targets of `format`, the window's
    /// ([`Context::surface_format`](crate::Context::surface_format)) for a windowed program, its
    /// glyphs' atlas within the default budget ([`uwui_render::GLYPH_ATLAS_BUDGET`]).
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU cannot hold its objects, [`GfxError::Shader`] or
    /// [`GfxError::Pipeline`] if the driver refuses the canvas's shader or pipeline, and
    /// [`GfxError::DeviceLost`] once the device is lost.
    ///
    /// # Panics
    ///
    /// Where the engine's own backend draws, if uwui draws into no target of `format`.
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Result<Self, GfxError> {
        if gpu.backend() == GpuBackend::Own {
            return Ok(Self(Way::Own(InterfacePainter::new(gpu, format)?)));
        }
        let renderer = gpu.with_wgpu(LABEL, &[], &[], |loan| {
            UiRenderer::new(loan.device, loan.queue, WgpuLoan::texture_format(format))
        })??;
        Ok(Self(Way::Wgpu(Box::new(ByWgpu {
            renderer,
            made_with: gpu.id(),
        }))))
    }

    /// Draws `list` over what `target` holds, its texts with `fonts`, the fonts that laid them
    /// out, and its images as `images` gives them for their keys, and returns what it drew. A text's
    /// origin is rounded to a whole pixel. `images` is asked once for each key of the list, before
    /// anything is drawn, even on a lost device; an image that it does not give is left out.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU cannot hold an atlas page or the canvas's items, and
    /// [`GfxError::DeviceLost`] once the device is lost: nothing is drawn then.
    ///
    /// # Panics
    ///
    /// If `target` does not have this renderer's format, or holds several
    /// samples per pixel; if `fonts` are not those that it drew with before, and number fewer
    /// faces. If an image is `target` itself, a window's, a cube, or a target of several samples per
    /// pixel or of integers. If this renderer, `target` or an image belongs to another `Gpu` than `gpu`
    /// and its clones.
    #[track_caller]
    pub fn draw<'i>(
        &mut self,
        gpu: &Gpu,
        fonts: &Fonts,
        list: &DisplayList,
        mut images: impl FnMut(ImageKey) -> Option<InterfaceImage<'i>>,
        target: &RenderTarget,
    ) -> Result<UiStats, GfxError> {
        // The list's images, each asked for once, before the pass, which declares them.
        let mut asked = HashMap::new();
        for item in list.items() {
            if let Primitive::Image(image) = &item.primitive {
                asked
                    .entry(image.image)
                    .or_insert_with(|| images(image.image));
            }
        }
        let given = asked
            .into_iter()
            .filter_map(|(key, image)| Some((key, image?)));
        let given = given.collect();
        match &mut self.0 {
            Way::Own(painter) => painter.draw(gpu, fonts, list, &given, target),
            Way::Wgpu(bridge) => bridge.draw(gpu, (fonts, list), &given, target),
        }
    }

    /// Draws `canvas` over what `target` holds, `images` the images that its quads name by their
    /// index, and returns what it drew.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU cannot hold the canvas's items, and
    /// [`GfxError::DeviceLost`] once the device is lost: nothing is drawn then.
    ///
    /// # Panics
    ///
    /// If `target` does not have this renderer's format, or holds
    /// several samples per pixel; if an item drawn reads an image that is not below
    /// `images.len()`, or if [`draw`](Self::draw) refuses one of them. If this renderer, `target` or an
    /// image belongs to another `Gpu` than `gpu` and its clones.
    #[track_caller]
    pub fn draw_canvas(
        &mut self,
        gpu: &Gpu,
        canvas: &Canvas,
        images: &[InterfaceImage<'_>],
        target: &RenderTarget,
    ) -> Result<CanvasStats, GfxError> {
        match &mut self.0 {
            Way::Own(painter) => painter.draw_canvas(gpu, canvas, images, target),
            Way::Wgpu(bridge) => bridge.draw_canvas(gpu, canvas, images, target),
        }
    }
}

/// The view of `image`, which the door lends.
fn view<'a>(objects: &EngineObjects<'_>, image: InterfaceImage<'a>) -> &'a wgpu::TextureView {
    match image {
        InterfaceImage::Texture(texture) => objects.texture_view(texture),
        InterfaceImage::Target(target) => objects.target_view(target),
    }
}

impl ByWgpu {
    /// [`InterfaceRenderer::draw`], once the images of the list were asked for.
    #[track_caller]
    fn draw(
        &mut self,
        gpu: &Gpu,
        (fonts, list): (&Fonts, &DisplayList),
        images: &HashMap<ImageKey, InterfaceImage<'_>>,
        target: &RenderTarget,
    ) -> Result<UiStats, GfxError> {
        gpu.id().owns(self.made_with, "an interface renderer");
        let uses = images.values().filter_map(|image| image.declared());
        let uses: Vec<_> = uses.collect();
        gpu.with_wgpu(LABEL, &[target], &uses, |loan| {
            let texture = loan.objects.target(target);
            let objects = &loan.objects;
            let mut context = DrawContext {
                device: loan.device,
                queue: loan.queue,
                encoder: loan.encoder,
            };
            self.renderer.draw(
                &mut context,
                fonts,
                list,
                |key| images.get(&key).map(|&image| view(objects, image)),
                texture,
            )
        })?
    }

    /// [`InterfaceRenderer::draw_canvas`].
    #[track_caller]
    fn draw_canvas(
        &mut self,
        gpu: &Gpu,
        canvas: &Canvas,
        images: &[InterfaceImage<'_>],
        target: &RenderTarget,
    ) -> Result<CanvasStats, GfxError> {
        gpu.id().owns(self.made_with, "an interface renderer");
        let uses = images.iter().filter_map(|image| image.declared());
        let uses: Vec<_> = uses.collect();
        gpu.with_wgpu(LABEL, &[target], &uses, |loan| {
            let texture = loan.objects.target(target);
            let views = images.iter().map(|&image| view(&loan.objects, image));
            let views: Vec<_> = views.collect();
            let mut context = DrawContext {
                device: loan.device,
                queue: loan.queue,
                encoder: loan.encoder,
            };
            self.renderer
                .draw_canvas(&mut context, canvas, &views, texture)
        })?
    }
}

#[cfg(test)]
mod tests {
    use uwui::Rect;
    use uwui::color::Color;
    use uwui::display::{BoxPrimitive, ImageKind, ImagePrimitive};
    use uwui_render::canvas::{ImageId, ImagePart, ImageQuad, PixelRect};
    use uwui_render::parts::SHADER;

    use super::canvas::CanvasRenderer;
    use super::*;

    const FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;

    fn gpu() -> Gpu {
        Gpu::new().expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers")
    }

    /// A list of one opaque box over the whole of a target of 8 × 8 pixels.
    fn list() -> DisplayList {
        let mut list = DisplayList::new();
        list.push(
            BoxPrimitive {
                rect: Rect::new(0.0, 0.0, 8.0, 8.0),
                radii: [0.0; 4],
                fill: Color::linear(1.0, 0.0, 0.0),
                border_width: 0.0,
                border: Color::BLACK,
            },
            None,
        );
        list
    }

    #[test]
    fn the_bridge_draws_through_the_door_and_a_lost_device_is_reported() {
        let gpu = gpu();
        let target = gpu
            .create_render_target("interface", 8, 8, FORMAT)
            .expect("the GPU has memory for it");
        let mut renderer = InterfaceRenderer::new(&gpu, FORMAT).expect("the renderer is made");
        let stats = renderer
            .draw(&gpu, &Fonts::new(), &list(), |_| None, &target)
            .expect("drawn");
        assert_eq!(stats.canvas.items, 1);
        let image = gpu.read_render_target(&target).expect("read back");
        assert_eq!(image.pixels[..4], [255, 0, 0, 255]);
        gpu.lose();
        let error = renderer
            .draw(&gpu, &Fonts::new(), &list(), |_| None, &target)
            .expect_err("the device is lost");
        assert!(matches!(error, GfxError::DeviceLost { .. }), "{error:?}");
        let error = InterfaceRenderer::new(&gpu, FORMAT)
            .err()
            .expect("the device is lost");
        assert!(matches!(error, GfxError::DeviceLost { .. }), "{error:?}");
    }

    /// What its groups hold is declared to the door, which panics at a target that is not: the
    /// target of a view, drawn by a list, by a canvas, and twice, beside a texture and an image that
    /// the program does not give, each asked for once.
    #[test]
    fn an_interface_declares_the_targets_that_it_samples() {
        let gpu = gpu();
        let target = |label| {
            gpu.create_render_target(label, 8, 8, FORMAT)
                .expect("the GPU has memory for it")
        };
        let (view, window) = (target("view"), target("window"));
        let green = slime_color::LinearColor::rgb(0.0, 1.0, 0.0);
        gpu.render(
            &slime_gfx::RenderPassDescriptor::new(&[slime_gfx::ColorTarget::cleared(&view, green)]),
            |_pass| {},
        );
        let texture = gpu
            .create_texture("blue", 1, 1, FORMAT, &[0, 0, 255, 255])
            .expect("the GPU has memory for it");
        let mut list = DisplayList::new();
        // Two pixels wide each, side by side.
        for (column, key) in [(0, 1), (1, 2), (2, 1), (3, 3)] {
            list.push(
                ImagePrimitive {
                    rect: Rect::new(2.0 * column as f32, 0.0, 2.0, 8.0),
                    image: ImageKey(key),
                    part: Rect::new(0.0, 0.0, 1.0, 1.0),
                    kind: ImageKind::Color,
                    color: Color::linear(1.0, 1.0, 1.0),
                },
                None,
            );
        }
        let mut renderer = InterfaceRenderer::new(&gpu, FORMAT).expect("the renderer is made");
        let mut asked = Vec::new();
        let give = |ImageKey(key)| {
            asked.push(key);
            match key {
                1 => Some(InterfaceImage::Target(&view)),
                2 => Some(InterfaceImage::Texture(&texture)),
                _ => None,
            }
        };
        renderer
            .draw(&gpu, &Fonts::new(), &list, give, &window)
            .expect("drawn");
        assert_eq!(asked, [1, 2, 3], "each asked for once");
        let shown = |target: &RenderTarget| {
            let image = gpu.read_render_target(target).expect("read back");
            [0, 2, 4, 6].map(|x| <[u8; 3]>::try_from(&image.pixels[x * 4..][..3]).expect("three"))
        };
        let (green, blue, nothing) = ([0, 255, 0], [0, 0, 255], [0; 3]);
        assert_eq!(shown(&window), [green, blue, green, nothing]);

        let mut canvas = Canvas::new();
        canvas.draw_image(&ImageQuad {
            rect: PixelRect::new(0.0, 0.0, 8.0, 8.0),
            image: ImageId(0),
            part: ImagePart {
                x: 0.0,
                y: 0.0,
                width: 1.0,
                height: 1.0,
            },
            kind: uwui_render::canvas::ImageKind::Color,
            color: Color::linear(1.0, 1.0, 1.0),
            clip: None,
        });
        let panel = target("panel");
        renderer
            .draw_canvas(&gpu, &canvas, &[InterfaceImage::Target(&view)], &panel)
            .expect("drawn");
        assert_eq!(shown(&panel), [green; 4]);
    }

    #[test]
    #[should_panic(expected = "an interface renderer of another GPU device used with this one")]
    fn a_renderer_drawn_with_another_device_is_refused() {
        let (gpu, other) = (gpu(), gpu());
        let theirs = other
            .create_render_target("interface", 8, 8, FORMAT)
            .expect("the GPU has memory for it");
        let mut renderer = InterfaceRenderer::new(&gpu, FORMAT).expect("the renderer is made");
        let _ = renderer.draw(&other, &Fonts::new(), &list(), |_| None, &theirs);
    }

    /// The canvas checks its shaders in scopes of its own: a broken one is an error, which the door,
    /// whose scopes would panic on it, never sees.
    #[test]
    fn a_broken_shader_of_the_canvas_stays_out_of_the_door() {
        let gpu = Gpu::new_by(GpuBackend::Wgpu).expect("a GPU adapter must be available");
        let refused = gpu
            .with_wgpu("checked", &[], &[], |loan| {
                let mut canvas =
                    CanvasRenderer::new(loan.device, loan.queue, WgpuLoan::texture_format(FORMAT))
                        .expect("the canvas is made");
                let refused = canvas.set_shader(loan.device, "@fragment fn main( -> {}");
                canvas
                    .set_shader(loan.device, SHADER)
                    .expect("the embedded shader compiles");
                refused
            })
            .expect("the door saw no error");
        let Err(GfxError::Shader { label, message }) = refused else {
            panic!("a shader's error: {refused:?}");
        };
        assert_eq!(label, "canvas.wgsl");
        assert!(!message.is_empty());
        assert!(gpu.check().is_ok());
    }
}
