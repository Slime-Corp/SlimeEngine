//! One display list (`common/every_text.rs`) drawn by both paths, with wgpu and with Direct3D 12 itself,
//! on the same adapter, into targets of floats and of 8 bits, encoded as sRGB or not. The two images are
//! the same to the byte, and the two renderers say the same of what they drew.
//!
//! The two paths hold the one device of the adapter in turn, as `canvas_both_d3d12.rs` says.
#![cfg(windows)]

#[expect(
    dead_code,
    reason = "this file draws and reads bytes alone, on the adapter that wgpu picks"
)]
mod common;
#[path = "common/every_text.rs"]
mod every_text;
#[expect(dead_code, reason = "this file abandons no frame")]
#[path = "common/lists_on_d3d12.rs"]
mod lists_on_d3d12;
#[expect(
    dead_code,
    reason = "this file draws lists and reads bytes alone, a frame at a time"
)]
#[path = "common/on_d3d12.rs"]
mod on_d3d12;
#[expect(dead_code, reason = "this file draws no canvas without a list")]
#[path = "common/scene.rs"]
mod scene;
#[expect(dead_code, reason = "this file draws every text in one list")]
#[path = "common/texts.rs"]
mod texts;

use common::images;
use every_text::{COLORS, COVERAGE, HEIGHT, WIDTH, compared, scenes};
use texts::fonts;
use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;
use uwui_render::{GLYPH_ATLAS_BUDGET, UiRenderer, UiStats};

fn with_wgpu(fonts: &Fonts, list: &DisplayList, format: wgpu::TextureFormat) -> (Vec<u8>, UiStats) {
    // Declared first: given back once wgpu's device is closed.
    let _alone = on_d3d12::Alone::new();
    // Direct3D 12, whatever `WGPU_BACKEND` asks: the two paths draw on one driver.
    let gpu = common::Bare::on(wgpu::Backends::DX12, common::Limits::Adapter);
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

fn with_d3d12(
    fonts: &Fonts,
    list: &DisplayList,
    format: on_d3d12::TextureFormat,
) -> (Vec<u8>, UiStats) {
    use on_d3d12::TextureFormat;
    let gpu = on_d3d12::Bare::new();
    let mut ui = lists_on_d3d12::ui_renderer(&gpu, format, GLYPH_ATLAS_BUDGET).expect("made");
    let coverage = gpu.texture("coverage", 4, 2, TextureFormat::R8Unorm, &COVERAGE);
    let colors = gpu.texture("colors", 2, 2, TextureFormat::Rgba8UnormSrgb, &COLORS);
    let views = [&coverage, &colors].map(on_d3d12::view);
    let images = |key: ImageKey| views.get(key.0 as usize - 1);
    let target = gpu.target("both", WIDTH, HEIGHT, format);
    let stats = gpu
        .record(|context| ui.draw(context, fonts, list, images, &target))
        .expect("drawn");
    (gpu.read_bytes_of(&target), stats)
}

#[test]
fn wgpu_and_direct3d_itself_draw_the_same_image_of_every_writing_system_and_of_images() {
    use on_d3d12::TextureFormat;
    let mut fonts = fonts();
    for (scene, list) in scenes(&mut fonts) {
        for (of_wgpu, of_d3d12) in [
            (wgpu::TextureFormat::Rgba16Float, TextureFormat::Rgba16Float),
            (wgpu::TextureFormat::Rgba8Unorm, TextureFormat::Rgba8Unorm),
            (
                wgpu::TextureFormat::Rgba8UnormSrgb,
                TextureFormat::Rgba8UnormSrgb,
            ),
        ] {
            let differing = compared(
                &format!("{scene}, {of_d3d12:?}"),
                of_d3d12 == TextureFormat::Rgba16Float,
                with_wgpu(&fonts, &list, of_wgpu),
                with_d3d12(&fonts, &list, of_d3d12),
            );
            assert_eq!(differing, 0, "{scene}, {of_d3d12:?}");
        }
    }
}
