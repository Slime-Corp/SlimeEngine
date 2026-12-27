//! One display list drawn by both paths, with wgpu and with the system's own interface, Vulkan itself
//! or, on macOS, Metal itself, on the same GPU: the texts of every writing system of uwui's tests,
//! emoji among them, images of colors and of coverage, boxes, a gradient and a shadow, over a black
//! target and within a window, into targets of floats and of 8 bits, encoded as sRGB or not. The two
//! images are the same, within one step of 8 bits a channel, and the two renderers say the same of
//! what they drew; the test says how many bytes differ.
#![cfg(any(
    all(feature = "vulkan", not(target_os = "macos")),
    all(feature = "metal", target_os = "macos")
))]

#[expect(
    dead_code,
    reason = "this file draws and reads bytes alone, on the adapter that wgpu picks"
)]
mod common;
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

use std::sync::Arc;

use common::images;
use slime_color::LinearColor;
use texts::{SCRIPTS, fonts, sentence};
use uwui::Rect;
use uwui::display::{
    BoxPrimitive, DisplayList, GradientPrimitive, ImageKey, ImageKind, ImagePrimitive, Primitive,
    ShadowPrimitive, TextPrimitive, WindowPrimitive,
};
use uwui::text::Fonts;
use uwui_render::{GLYPH_ATLAS_BUDGET, UiRenderer, UiStats};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 480;

/// The images that the list draws: 4 × 2 texels of coverage, and 2 × 2 of colors.
const COVERAGE: [u8; 8] = [0, 64, 128, 255, 255, 128, 64, 0];
const COLORS: [u8; 16] = [
    255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 200, 200, 200, 255,
];

/// The text of every writing system, each in a color of its own over a box, in rows, and one cut by
/// its clip; images of both kinds beside them, and one that is not given.
fn every_text(fonts: &mut Fonts) -> DisplayList {
    let mut list = DisplayList::new();
    list.push(
        Primitive::Gradient(GradientPrimitive {
            rect: Rect::new(0.0, 0.0, 640.0, 200.0),
            radii: [0.0; 4],
            corners: [
                LinearColor::rgb(0.1, 0.1, 0.3),
                LinearColor::rgb(0.3, 0.1, 0.1),
                LinearColor::rgb(0.05, 0.2, 0.1),
                LinearColor::rgba(0.0, 0.0, 0.0, 0.5),
            ],
        }),
        None,
    );
    for (index, &script) in SCRIPTS.iter().enumerate() {
        let (row, share) = (index as f32 * 58.0, index as f32 / SCRIPTS.len() as f32);
        let rect = Rect::new(8.0, row + 2.5, 624.0, 53.0);
        list.push(
            ShadowPrimitive {
                rect,
                radii: [6.0; 4],
                color: LinearColor::rgba(0.0, 0.0, 0.0, 0.5),
                offset: [0.0, 2.0],
                blur: 5.0,
                spread: 0.0,
                covered: true,
            },
            None,
        );
        list.push(
            BoxPrimitive {
                rect,
                radii: [6.0; 4],
                fill: LinearColor::rgba(0.2, 0.2 + share / 4.0, 0.25, 0.8),
                border_width: 1.0,
                border: LinearColor::rgb(0.5, 0.5, 0.6),
            },
            None,
        );
        list.push(
            TextPrimitive {
                origin: [16.4, row + 5.6],
                layout: Arc::new(sentence(fonts, script, 1.0)),
                color: LinearColor::rgba(1.0, 1.0 - share, 0.4 + share / 2.0, 0.95),
            },
            (index == 2).then(|| Rect::new(0.0, row, 500.5, 40.25)),
        );
    }
    for (key, kind, x) in [
        (1, ImageKind::Coverage, 520.0),
        (2, ImageKind::Color, 560.0),
        (3, ImageKind::Color, 600.0),
    ] {
        list.push(
            ImagePrimitive {
                rect: Rect::new(x, 130.5, 36.0, 30.0),
                image: ImageKey(key),
                part: Rect::new(0.25, 0.0, 0.75, 1.0),
                kind,
                color: LinearColor::rgba(1.0, 0.9, 0.8, 0.9),
            },
            Some(Rect::new(0.0, 0.0, 640.0, 156.75)),
        );
    }
    list
}

/// `list` within a window, whose shadow lies in its margins, and which rounds what it holds.
fn windowed(list: &DisplayList) -> DisplayList {
    let mut list = list.clone();
    let rect = Rect::new(20.0, 16.0, 600.0, 440.0);
    let shadow = |offset, blur, spread, alpha| ShadowPrimitive {
        rect,
        radii: [12.0; 4],
        color: LinearColor::rgba(0.0, 0.0, 0.0, alpha),
        offset: [0.0, offset],
        blur,
        spread,
        covered: true,
    };
    list.set_window(Some(WindowPrimitive {
        rect,
        radii: [12.0; 4],
        background: LinearColor::rgba(0.02, 0.02, 0.03, 0.9),
        shadow: shadow(6.0, 14.0, 0.0, 0.5),
        outline: shadow(0.0, 0.0, 1.0, 0.7),
        bounds: Rect::new(0.0, 0.0, WIDTH as f32, HEIGHT as f32),
    }));
    list
}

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
    let over_black = every_text(&mut fonts);
    let in_a_window = windowed(&over_black);
    for (scene, list) in [("over black", over_black), ("in a window", in_a_window)] {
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
            let (expected, wgpu_stats) = with_wgpu(&fonts, &list, of_wgpu);
            let (drawn, stats) = with_its_own(&fonts, &list, of_its_own);
            assert_eq!(expected.len(), drawn.len());
            assert_eq!(stats, wgpu_stats);
            // A page of coverage and one of colors, and every glyph in them.
            assert_eq!(stats.atlas_bytes, 5 << 20);
            assert_eq!((stats.left_out_glyphs, stats.missing_images), (0, 1));
            let channels = |bytes: &[u8]| -> Vec<f32> {
                if of_its_own == TextureFormat::Rgba16Float {
                    images::f16s(bytes)
                } else {
                    bytes.iter().map(|&byte| f32::from(byte) / 255.0).collect()
                }
            };
            let bytes = expected.iter().zip(&drawn).filter(|(a, b)| a != b).count();
            let gap = channels(&expected)
                .iter()
                .zip(channels(&drawn))
                .map(|(a, b)| (a - b).abs())
                .map(|gap| if gap.is_nan() { f32::INFINITY } else { gap })
                .fold(0.0, f32::max);
            println!(
                "{scene}, {of_its_own:?}: {bytes} bytes of {} differ, the largest gap {gap} of 1, \
                 {} glyphs, {} items",
                drawn.len(),
                stats.glyphs,
                stats.canvas.items
            );
            assert!(gap <= 1.0 / 255.0 + 1e-6, "{scene}, {of_its_own:?}: {gap}");
        }
    }
}
