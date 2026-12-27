//! The renderer of display lists of `uwui_render::metal`, as a host that keeps its contract holds
//! it, on the bare device of `on_metal.rs`: it draws with the calls that the shared tests make.

#![expect(unsafe_code, reason = "a host keeps the contract of Metal's renderer")]

use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;
use uwui_render::canvas::{Canvas, CanvasStats};
use uwui_render::{Error, UiStats, metal};

use crate::on_metal::{Bare, Recording, Texture, TextureFormat, TextureView};

/// A renderer that keeps its device open, and that the GPU has finished with when it is dropped.
pub struct UiRenderer {
    own: metal::UiRenderer,
    gpu: Bare,
}

/// A renderer of display lists into targets of `format`, whose atlas takes at most `budget` bytes.
pub fn ui_renderer(gpu: &Bare, format: TextureFormat, budget: u64) -> Result<UiRenderer, Error> {
    let lent = gpu.lent();
    // SAFETY: the device is live, and the renderer retains it; `UiRenderer` waits for the GPU before it
    // drops its own, and what follows keeps the contract.
    let own = unsafe { metal::UiRenderer::with_budget(&lent.handle, format.target(), budget)? };
    Ok(UiRenderer {
        own,
        gpu: gpu.clone(),
    })
}

impl UiRenderer {
    /// Draws `list` over `target`.
    pub fn draw<'i>(
        &mut self,
        recording: &mut Recording,
        fonts: &Fonts,
        list: &DisplayList,
        mut images: impl FnMut(ImageKey) -> Option<&'i TextureView>,
        target: &Texture,
    ) -> Result<UiStats, Error> {
        let images = |key| images(key).map(TextureView::lent);
        let target = target.lent();
        // SAFETY: the command buffer is the host's, not committed, with no encoder open; the images and
        // the target are the device's, which Metal tracks, and go once the GPU is idle; `begin` read
        // the frames finished, and `submit` keeps their order. A test that does not commit a frame
        // abandons it.
        unsafe {
            self.own
                .draw(&recording.context, fonts, list, images, &target.handle)
        }
    }

    /// Draws `canvas` over `target` with the canvas's renderer of the lists.
    pub fn draw_canvas(
        &mut self,
        recording: &mut Recording,
        canvas: &Canvas,
        images: &[&TextureView],
        target: &Texture,
    ) -> Result<CanvasStats, Error> {
        let images: Vec<_> = images.iter().map(|image| image.lent()).collect();
        let target = target.lent();
        // SAFETY: as in `draw`.
        unsafe {
            self.own
                .draw_canvas(&recording.context, canvas, &images, &target.handle)
        }
    }

    /// Takes back what the draws of `recording` hold, then drops that frame.
    pub fn abandon(&mut self, recording: Recording) {
        let frame = recording.context.frame;
        drop(recording);
        // SAFETY: the frame's one command buffer was not committed, and the host has let it go.
        unsafe { self.own.abandon(frame) };
    }

    /// Commits `recording`, waits until the GPU has ended it, then takes back what its draws hold, as a
    /// host does of a frame that failed.
    pub fn abandon_once_ended(&mut self, recording: Recording) {
        let frame = recording.context.frame;
        self.gpu.submit(recording);
        self.gpu.wait_idle();
        // SAFETY: the GPU has ended the frame's one command buffer, and no draw was recorded since.
        unsafe { self.own.abandon(frame) };
    }
}

impl Drop for UiRenderer {
    fn drop(&mut self) {
        self.gpu.wait_idle();
    }
}
