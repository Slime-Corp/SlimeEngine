//! One display list (`common/every_text.rs`) drawn by both paths, with wgpu and with the system's own
//! interface, Vulkan itself or, on macOS, Metal itself, on the same GPU, into targets of floats and of
//! 8 bits, encoded as sRGB or not. The two images are the same, within one step of 8 bits a channel,
//! and the two renderers say the same of what they drew; the test says how many bytes differ. For
//! Direct3D 12, `drawing_both_d3d12.rs` does so, on Windows.
#![cfg(any(
    all(feature = "vulkan", not(target_os = "macos")),
    all(feature = "metal", target_os = "macos")
))]

#[expect(
    dead_code,
    reason = "this file draws and reads bytes alone, on the adapter that wgpu picks"
)]
mod common;
#[path = "common/every_text.rs"]
mod every_text;
#[expect(dead_code, reason = "this file abandons no frame")]
#[cfg(target_os = "macos")]
#[path = "common/lists_on_metal.rs"]
mod lists_on_metal;
#[expect(dead_code, reason = "this file abandons no frame")]
#[cfg(not(target_os = "macos"))]
#[path = "common/lists_on_vulkan.rs"]
mod lists_on_vulkan;
#[expect(
    dead_code,
    reason = "this file draws lists and reads bytes alone, a frame at a time"
)]
#[cfg(target_os = "macos")]
#[path = "common/on_metal.rs"]
mod on_metal;
#[expect(
    dead_code,
    reason = "this file draws lists and reads bytes alone, a frame at a time"
)]
#[cfg(not(target_os = "macos"))]
#[path = "common/on_vulkan.rs"]
mod on_vulkan;
#[expect(dead_code, reason = "this file draws every text in one list")]
#[path = "common/texts.rs"]
mod texts;

/// The system's own interface.
mod own {
    #[cfg(target_os = "macos")]
    pub use crate::{lists_on_metal::ui_renderer, on_metal::*};
    #[cfg(not(target_os = "macos"))]
    pub use crate::{lists_on_vulkan::ui_renderer, on_vulkan::*};
}

use common::images;
use every_text::{COLORS, COVERAGE, HEIGHT, WIDTH, compared, scenes};
use texts::fonts;
use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;
use uwui_render::{GLYPH_ATLAS_BUDGET, UiRenderer, UiStats};

fn with_wgpu(fonts: &Fonts, list: &DisplayList, format: wgpu::TextureFormat) -> (Vec<u8>, UiStats) {
    // The system's own interface, whatever `WGPU_BACKEND` asks: the two paths draw on one driver.
    let backend = if cfg!(target_os = "macos") {
        wgpu::Backends::METAL
    } else {
        wgpu::Backends::VULKAN
    };
    let gpu = common::Bare::on(backend, common::Limits::Adapter);
    let mut ui = UiRenderer::new(&gpu.device, &gpu.queue, format).expect("made");
    let coverage = gpu.texture("coverage", 4, 2, wgpu::TextureFormat::R8Unorm, &COVERAGE);
    let colors = gpu.texture("colors", 2, 2, wgpu::TextureFormat::Rgba8UnormSrgb, &COLORS);
    let views = [&coverage, &colors].map(common::view);
    let images = |key: ImageKey| views.get(key.0 as usize - 1);
    let target = gpu.target("both", WIDTH, HEIGHT, format);
    let stats = gpu
        .record(|context| ui.draw(context, fonts, list, images, &target))
        .expect("drawn");
    (gpu.read_bytes_of(&target), stats)
}

fn with_its_own(
    fonts: &Fonts,
    list: &DisplayList,
    format: own::TextureFormat,
) -> (Vec<u8>, UiStats) {
    use own::TextureFormat;
    let gpu = own::Bare::new();
    let mut ui = own::ui_renderer(&gpu, format, GLYPH_ATLAS_BUDGET).expect("made");
    let coverage = gpu.texture("coverage", 4, 2, TextureFormat::R8Unorm, &COVERAGE);
    let colors = gpu.texture("colors", 2, 2, TextureFormat::Rgba8UnormSrgb, &COLORS);
    let views = [&coverage, &colors].map(own::view);
    let images = |key: ImageKey| views.get(key.0 as usize - 1);
    let target = gpu.target("both", WIDTH, HEIGHT, format);
    let stats = gpu
        .record(|context| ui.draw(context, fonts, list, images, &target))
        .expect("drawn");
    (gpu.read_bytes_of(&target), stats)
}

#[test]
fn wgpu_and_the_system_s_own_interface_draw_the_same_image_of_every_writing_system_and_of_images() {
    use own::TextureFormat;
    let mut fonts = fonts();
    for (scene, list) in scenes(&mut fonts) {
        for (of_wgpu, of_its_own) in [
            (wgpu::TextureFormat::Rgba16Float, TextureFormat::Rgba16Float),
            (wgpu::TextureFormat::Rgba8Unorm, TextureFormat::Rgba8Unorm),
            (
                wgpu::TextureFormat::Rgba8UnormSrgb,
                TextureFormat::Rgba8UnormSrgb,
            ),
        ] {
            // wgpu views its target too, and does not make it for that, which Metal's validation
            // refuses but on Apple's GPUs: there is nothing to compare with.
            #[cfg(target_os = "macos")]
            if of_wgpu.is_srgb() && !own::Bare::new().is_apple_s() {
                println!("{scene}, {of_its_own:?}: skipped, the GPU not being Apple's");
                continue;
            }
            compared(
                &format!("{scene}, {of_its_own:?}"),
                of_its_own == TextureFormat::Rgba16Float,
                with_wgpu(&fonts, &list, of_wgpu),
                with_its_own(&fonts, &list, of_its_own),
            );
        }
    }
}
