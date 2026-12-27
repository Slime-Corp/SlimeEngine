#![doc = include_str!("../README.md")]
// A public enumeration may gain cases without breaking a program; one closed by nature says why
// it is not marked (ADR-0282).
#![warn(clippy::exhaustive_enums)]

#[cfg(not(any(feature = "wgpu", feature = "vulkan")))]
compile_error!(
    "uwui-render draws with wgpu or with Vulkan: turn on its feature `wgpu` or `vulkan`"
);

mod atlas;
pub mod canvas;
mod display_list;
mod error;
#[cfg(feature = "wgpu")]
mod gpu;
#[cfg(feature = "vulkan")]
pub mod vulkan;

pub use atlas::{ATLAS_PAGE_SIZE, GLYPH_ATLAS_BUDGET};
#[cfg(feature = "wgpu")]
pub use display_list::UiRenderer;
pub use display_list::UiStats;
pub use error::Error;
#[cfg(feature = "wgpu")]
pub use gpu::DrawContext;

/// Which types may cross threads (`docs/ARCHITECTURE.md`, "Threads"): checked when the tests are
/// compiled.
#[cfg(test)]
mod threads {
    use super::*;

    fn send_and_sync<T: Send + Sync>() {}

    #[test]
    fn a_canvas_and_the_renderers_can_be_shared_between_threads() {
        send_and_sync::<canvas::Canvas>();
        send_and_sync::<canvas::CanvasStats>();
        send_and_sync::<UiStats>();
        send_and_sync::<Error>();
        #[cfg(feature = "wgpu")]
        {
            send_and_sync::<canvas::CanvasRenderer>();
            send_and_sync::<UiRenderer>();
        }
        #[cfg(feature = "vulkan")]
        {
            send_and_sync::<vulkan::CanvasRenderer>();
            send_and_sync::<vulkan::UiRenderer>();
        }
    }
}
