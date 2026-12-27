//! The renderer of display lists of `uwui_render::vulkan`, as a host that keeps its contract holds
//! it, on the bare device of `on_vulkan.rs`: it draws with the calls that the shared tests make.

#![expect(unsafe_code, reason = "a host keeps the contract of Vulkan's renderer")]

use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;
use uwui_render::canvas::{Canvas, CanvasStats};
use uwui_render::{Error, UiStats, vulkan};

use crate::on_vulkan::{Bare, Recording, Texture, TextureFormat, TextureView};

/// A renderer that keeps its device open, and that the GPU has finished with when it is dropped.
pub struct UiRenderer {
    own: vulkan::UiRenderer,
    gpu: Bare,
}

/// A renderer of display lists into targets of `format`, whose atlas takes at most `budget` bytes.
pub fn ui_renderer(gpu: &Bare, format: TextureFormat, budget: u64) -> Result<UiRenderer, Error> {
    // SAFETY: the handles are the device's, of Vulkan 1.1, which `UiRenderer` keeps open; it waits for
    // the GPU before it drops the renderer, and what follows keeps the contract.
    let own = unsafe { vulkan::UiRenderer::with_budget(&gpu.lent(), format.target(), budget)? };
    Ok(UiRenderer {
        own,
        gpu: gpu.clone(),
    })
}

impl UiRenderer {
    /// Draws `list` over `target`, once it and the images are in the layouts that the renderer asks
    /// for.
    pub fn draw<'i>(
        &mut self,
        recording: &mut Recording,
        fonts: &Fonts,
        list: &DisplayList,
        mut images: impl FnMut(ImageKey) -> Option<&'i TextureView>,
        target: &Texture,
    ) -> Result<UiStats, Error> {
        let recording = &*recording;
        let images = |key| images(key).map(|image| image.read_in(recording));
        let target = target.drawn_in(recording);
        // SAFETY: the frame is the host's, being recorded; the images and the target are the device's,
        // put in their layouts before the draw's pass, and are destroyed once the GPU is idle;
        // `begin` read the frames finished, and `submit` keeps their order. A test that does not submit
        // a frame abandons it.
        unsafe {
            self.own
                .draw(&recording.context, fonts, list, images, &target)
        }
    }

    /// Draws `canvas` over `target` with the canvas's renderer of the lists, once it and `images` are in
    /// the layouts that the renderer asks for.
    pub fn draw_canvas(
        &mut self,
        recording: &mut Recording,
        canvas: &Canvas,
        images: &[&TextureView],
        target: &Texture,
    ) -> Result<CanvasStats, Error> {
        let images: Vec<_> = images
            .iter()
            .map(|image| image.read_in(recording))
            .collect();
        let target = target.drawn_in(recording);
        // SAFETY: as in `draw`.
        unsafe {
            self.own
                .draw_canvas(&recording.context, canvas, &images, &target)
        }
    }

    /// Takes back what the draws of `recording` hold, then drops that frame.
    pub fn abandon(&mut self, recording: Recording) {
        let frame = recording.context.frame;
        self.gpu.forget(recording);
        // SAFETY: the frame's one command buffer is gone, and was not submitted.
        unsafe { self.own.abandon(frame) };
    }
}

impl Drop for UiRenderer {
    fn drop(&mut self) {
        self.gpu.wait_idle();
    }
}
