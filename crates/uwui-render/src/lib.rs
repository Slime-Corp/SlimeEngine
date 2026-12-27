#![doc = include_str!("../README.md")]
// A public enumeration may gain cases without breaking a program; one closed by nature says why
// it is not marked (ADR-0282).
#![warn(clippy::exhaustive_enums)]
// `d3d12` draws on Windows alone, `metal` on macOS alone and `webgpu` on the web alone: elsewhere,
// they change nothing.
#![cfg_attr(
    not(any(
        feature = "vulkan",
        all(feature = "d3d12", windows),
        all(feature = "metal", target_os = "macos"),
        all(feature = "webgpu", target_family = "wasm")
    )),
    expect(
        dead_code,
        reason = "no renderer is built on this system: none reads the whole of the canvas, of the \
                  lists nor of the atlas here"
    )
)]

mod atlas;
pub mod canvas;
#[cfg(all(feature = "d3d12", windows))]
pub mod d3d12;
mod display_list;
mod error;
#[cfg(all(feature = "metal", target_os = "macos"))]
pub mod metal;
#[cfg(feature = "parts")]
pub mod parts;
#[cfg(feature = "vulkan")]
pub mod vulkan;
#[cfg(all(feature = "webgpu", target_family = "wasm"))]
pub mod webgpu;

pub use atlas::{ATLAS_PAGE_SIZE, GLYPH_ATLAS_BUDGET};
pub use display_list::UiStats;
pub use error::Error;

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
        #[cfg(feature = "vulkan")]
        {
            send_and_sync::<vulkan::CanvasRenderer>();
            send_and_sync::<vulkan::UiRenderer>();
        }
        #[cfg(all(feature = "d3d12", windows))]
        {
            send_and_sync::<d3d12::CanvasRenderer>();
            send_and_sync::<d3d12::UiRenderer>();
        }
        #[cfg(all(feature = "metal", target_os = "macos"))]
        {
            send_and_sync::<metal::CanvasRenderer>();
            send_and_sync::<metal::UiRenderer>();
        }
    }
}
