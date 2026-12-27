//! Display lists drawn with wgpu: the tests of `drawing/mod.rs`, which run on every graphics interface,
//! and what wgpu alone asks: on a device lost without a word, a list draws nothing without a panic,
//! after which a new renderer draws the text again.
//! Runs on a bare wgpu device of whatever adapter the machine offers (`common/mod.rs`), as a host that
//! is not the engine opens one.

use std::sync::Arc;

#[expect(
    dead_code,
    reason = "this file reads targets of floats alone, and times nothing"
)]
mod common;
mod drawing;
#[path = "common/texts.rs"]
mod texts;

/// What `drawing/mod.rs` asks of the host of an interface.
mod interface {
    pub use crate::common::{Bare, view};
    pub use uwui_render::UiRenderer;
    pub use wgpu::{Texture, TextureFormat, TextureView};

    /// A renderer of display lists into targets of `format`, whose atlas takes at most `budget` bytes.
    pub fn ui_renderer(
        gpu: &Bare,
        format: TextureFormat,
        budget: u64,
    ) -> Result<UiRenderer, uwui_render::Error> {
        UiRenderer::with_budget(&gpu.device, &gpu.queue, format, budget)
    }
}

use common::images::{self, now};
use drawing::{FORMAT, Setup, reference, worst};
use texts::{SCRIPTS, fonts, sentence, text_list};
use uwui_render::UiRenderer;

/// A bare device gives no word of its loss. A renderer that drew before it records on, a new page
/// of its atlas made and its glyphs written on the lost device; one made after it draws nothing.
/// Neither panics, nor raises an error of wgpu.
///
/// On wgpu alone, which says nothing of a loss to who draws: Vulkan's driver answers it, which
/// `drawing_vulkan.rs` holds.
#[test]
fn on_a_lost_device_a_list_draws_nothing_without_a_panic_and_a_new_renderer_draws_it_again() {
    let mut fonts = fonts();
    let mut setup = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let layout = Arc::new(sentence(&mut fonts, SCRIPTS[1], 1.0));
    let list = text_list(&layout, [0.0, 0.0]);
    // Emoji, whose glyphs go into a page of colors, which the first list did not make.
    let emoji = text_list(&Arc::new(sentence(&mut fonts, SCRIPTS[7], 1.0)), [0.0, 0.0]);
    let target = setup.target();
    setup
        .draw_into(&fonts, &list, |_| None, &target)
        .expect("drawn before the loss");
    setup.gpu.lose();
    let stats = setup
        .draw_into(&fonts, &emoji, |_| None, &target)
        .expect("nothing is known of the loss");
    assert!(stats.rasterized > 0 && stats.canvas.items > 0, "{stats:?}");
    let mut made_after =
        UiRenderer::new(&setup.gpu.device, &setup.gpu.queue, FORMAT).expect("made");
    let stats = setup
        .gpu
        .record(|context| made_after.draw(context, &fonts, &list, |_| None, &target))
        .expect("nothing is known of the loss");
    assert_eq!(stats.canvas.items, 0, "its buffer refused, nothing drawn");
    assert_eq!(setup.gpu.errors_after_loss(), 0);
    let mut again = Setup::new(uwui_render::GLYPH_ATLAS_BUDGET);
    let (image, stats) = now(again.draw(&fonts, &list));
    assert!(stats.rasterized > 0);
    let (difference, at) = worst(&image, &reference(&fonts, &layout, [0, 0]));
    assert!(difference < 0.01, "{difference} at {at:?}");
}
