#![doc = include_str!("../README.md")]
// A public enumeration may gain cases without breaking a program; one closed by nature says why
// it is not marked (ADR-0282).
#![warn(clippy::exhaustive_enums)]
// `metal` turned on elsewhere than on macOS changes nothing: alone there, it draws nothing, and the
// canvas, the display lists and the atlas are data that no renderer reads.
#![cfg_attr(
    not(any(
        feature = "wgpu",
        feature = "vulkan",
        all(feature = "metal", target_os = "macos")
    )),
    allow(dead_code, reason = "no path is built on this system")
)]

#[cfg(not(any(feature = "wgpu", feature = "vulkan", feature = "metal")))]
compile_error!(
    "uwui-render draws with wgpu, Vulkan or Metal: turn on its feature `wgpu`, `vulkan` or `metal`"
);

mod atlas;
pub mod canvas;
mod display_list;
mod error;
#[cfg(feature = "wgpu")]
mod gpu;
#[cfg(all(feature = "metal", target_os = "macos"))]
pub mod metal;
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
        #[cfg(all(feature = "metal", target_os = "macos"))]
        {
            send_and_sync::<metal::CanvasRenderer>();
            send_and_sync::<metal::UiRenderer>();
        }
    }
}
