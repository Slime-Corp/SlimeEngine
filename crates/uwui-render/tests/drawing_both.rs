//! One display list (`common/every_text.rs`) drawn by both paths, with wgpu and with Vulkan itself, on
//! the same GPU, into targets of floats and of 8 bits, encoded as sRGB or not. The two images are the
//! same, within one step of 8 bits a channel, and the two renderers say the same of what they drew; the
//! test says how many bytes differ.

#[expect(
    dead_code,
    reason = "this file draws and reads bytes alone, on the adapter that wgpu picks"
)]
mod common;
#[path = "common/every_text.rs"]
mod every_text;
#[expect(dead_code, reason = "this file abandons no frame")]
#[path = "common/lists_on_vulkan.rs"]
mod lists_on_vulkan;
#[expect(
    dead_code,
    reason = "this file draws lists and reads bytes alone, a frame at a time"
)]
#[path = "common/on_vulkan.rs"]
mod on_vulkan;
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
    // Vulkan, whatever `WGPU_BACKEND` asks: the two paths draw on one driver.
    let gpu = common::Bare::on(wgpu::Backends::VULKAN, common::Limits::Adapter);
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

fn with_vulkan(
    fonts: &Fonts,
    list: &DisplayList,
    format: on_vulkan::TextureFormat,
) -> (Vec<u8>, UiStats) {
    use on_vulkan::TextureFormat;
    let gpu = on_vulkan::Bare::new();
    let mut ui = lists_on_vulkan::ui_renderer(&gpu, format, GLYPH_ATLAS_BUDGET).expect("made");
    let coverage = gpu.texture("coverage", 4, 2, TextureFormat::R8Unorm, &COVERAGE);
    let colors = gpu.texture("colors", 2, 2, TextureFormat::Rgba8UnormSrgb, &COLORS);
    let views = [&coverage, &colors].map(on_vulkan::view);
    let images = |key: ImageKey| views.get(key.0 as usize - 1);
    let target = gpu.target("both", WIDTH, HEIGHT, format);
    let stats = gpu
        .record(|context| ui.draw(context, fonts, list, images, &target))
        .expect("drawn");
    (gpu.read_bytes_of(&target), stats)
}

#[test]
fn wgpu_and_vulkan_itself_draw_the_same_image_of_every_writing_system_and_of_images() {
    use on_vulkan::TextureFormat;
    let mut fonts = fonts();
    for (scene, list) in scenes(&mut fonts) {
        for (of_wgpu, of_vulkan) in [
            (wgpu::TextureFormat::Rgba16Float, TextureFormat::Rgba16Float),
            (wgpu::TextureFormat::Rgba8Unorm, TextureFormat::Rgba8Unorm),
            (
                wgpu::TextureFormat::Rgba8UnormSrgb,
                TextureFormat::Rgba8UnormSrgb,
            ),
        ] {
            compared(
                &format!("{scene}, {of_vulkan:?}"),
                of_vulkan == TextureFormat::Rgba16Float,
                with_wgpu(&fonts, &list, of_wgpu),
                with_vulkan(&fonts, &list, of_vulkan),
            );
        }
    }
}
