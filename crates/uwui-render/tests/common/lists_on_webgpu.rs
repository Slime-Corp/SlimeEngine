//! The renderer of display lists of `uwui_render::webgpu`, on the bare device of `on_webgpu.rs`: it
//! draws with the calls that the shared tests make.

use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;
use uwui_render::canvas::{Canvas, CanvasStats};
use uwui_render::{Error, UiStats, webgpu};

use crate::on_webgpu::{Bare, Recording, Texture, TextureFormat, TextureView};

/// A renderer that draws with the tests' images.
pub struct UiRenderer(pub webgpu::UiRenderer);

/// A renderer of display lists into targets of `format`, whose atlas takes at most `budget` bytes.
pub fn ui_renderer(gpu: &Bare, format: TextureFormat, budget: u64) -> Result<UiRenderer, Error> {
    webgpu::UiRenderer::with_budget(&gpu.device(), format.target(), budget).map(UiRenderer)
}

impl UiRenderer {
    /// Draws `list` over `target`.
    pub fn draw<'i>(
        &mut self,
        recording: &mut Recording,
        fonts: &Fonts,
        list: &DisplayList,
        images: impl FnMut(ImageKey) -> Option<&'i TextureView>,
        target: &Texture,
    ) -> Result<UiStats, Error> {
        self.0
            .draw(&recording.context, fonts, list, images, &target.target())
    }

    /// Draws `canvas` over `target` with the canvas's renderer of the lists.
    pub fn draw_canvas(
        &mut self,
        recording: &mut Recording,
        canvas: &Canvas,
        images: &[&TextureView],
        target: &Texture,
    ) -> Result<CanvasStats, Error> {
        let images: Vec<_> = images.iter().map(|&view| view.clone()).collect();
        self.0
            .draw_canvas(&recording.context, canvas, &images, &target.target())
    }

    /// Takes back what the draws of `recording` hold, then drops that frame.
    pub fn abandon(&mut self, recording: Recording) {
        self.0.abandon(recording.context.frame);
    }
}
