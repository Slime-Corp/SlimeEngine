//! One canvas drawn by both paths, with wgpu and with the system's own interface, Vulkan itself or,
//! on macOS, Metal itself, on the same GPU: a scene of every kind of item, over a black target and
//! within a window that is drawn first, into targets of floats and of 8 bits, encoded as sRGB or
//! not. The two images are the same, within one step of 8 bits a channel; the test says how many
//! bytes differ.
//!
//! A browser cannot draw beside them: `canvas_webgpu.rs` compares its image with a file that holds the
//! first scene's, `reference/every_kind.bin`, the bytes of its pixels in floats, as lavapipe draws it.
//! This writes the file again, on Linux, once a change alters on purpose what the canvas draws:
//!
//! ```sh
//! SLIME_UPDATE_REFERENCE_IMAGES=1 VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
//!     cargo test -p uwui-render --features vulkan --test canvas_both
//! ```
#![cfg(any(
    all(feature = "vulkan", not(target_os = "macos")),
    all(feature = "metal", target_os = "macos")
))]

#[expect(
    dead_code,
    reason = "this file draws and reads bytes alone, on the adapter that wgpu picks"
)]
mod common;
#[expect(
    dead_code,
    reason = "this file draws and reads bytes alone, a frame at a time"
)]
#[cfg_attr(not(target_os = "macos"), path = "common/on_vulkan.rs")]
#[cfg_attr(target_os = "macos", path = "common/on_metal.rs")]
mod own;
#[path = "common/scene.rs"]
mod scene;

use common::images;
use scene::{BLUE, GREY, SIZE, draw_every_kind, every_kind};
use slime_color::LinearColor;
use uwui_render::canvas::{
    Canvas, CanvasBox, CanvasShadow, CanvasStats, CanvasWindow, ImageId, PixelRect,
};

/// The images that the scene reads: 4 × 2 texels of coverage, and 2 × 2 of colors.
const COVERAGE: [u8; 8] = [0, 64, 128, 255, 255, 128, 64, 0];
const COLORS: [u8; 16] = [
    255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 200, 200, 200, 255,
];
const IMAGES: [ImageId; 2] = [ImageId(0), ImageId(1)];

/// Every kind of item within a window, whose margins hold its shadows alone and which rounds what
/// follows it, over a shadow drawn around an opaque box alone.
fn windowed() -> Canvas {
    let mut canvas = Canvas::new();
    let shadow = |offset, blur, alpha| CanvasShadow {
        rect: PixelRect::new(20.0, 22.0, 24.0, 18.5),
        radii: [5.0; 4],
        offset: [0.0, offset],
        blur,
        spread: 0.5,
        covered: true,
        color: LinearColor::rgba(0.0, 0.0, 0.1, alpha),
        clip: None,
    };
    canvas.draw_window(&CanvasWindow {
        rect: PixelRect::new(8.0, 7.0, 47.0, 46.0),
        radii: [9.5, 9.5, 4.0, 0.0],
        background: LinearColor::rgba(0.2, 0.25, 0.3, 0.8),
        shadows: &[shadow(3.0, 9.0, 0.6), shadow(1.0, 2.0, 0.3)],
        bounds: PixelRect::new(0.0, 0.0, 64.0, 64.0),
    });
    draw_every_kind(&mut canvas, 1500, IMAGES);
    canvas.draw_shadow(&shadow(4.0, 6.0, 0.7));
    canvas.draw_box(&CanvasBox {
        rect: PixelRect::new(20.0, 22.0, 24.0, 18.5),
        radii: [5.0; 4],
        fill: GREY,
        border_width: 1.0,
        border: BLUE,
        clip: None,
    });
    canvas
}

fn with_wgpu(canvas: &Canvas, format: wgpu::TextureFormat) -> (Vec<u8>, CanvasStats) {
    // The system's own interface, whatever `WGPU_BACKEND` asks: the two paths draw on one driver.
    let backend = if cfg!(target_os = "macos") {
        wgpu::Backends::METAL
    } else {
        wgpu::Backends::VULKAN
    };
    let gpu = common::Bare::on(backend, common::Limits::Adapter);
    let mut renderer = gpu.renderer(format).expect("made");
    let coverage = gpu.texture("coverage", 4, 2, wgpu::TextureFormat::R8Unorm, &COVERAGE);
    let colors = gpu.texture("colors", 2, 2, wgpu::TextureFormat::Rgba8UnormSrgb, &COLORS);
    let images = [&common::view(&coverage), &common::view(&colors)];
    let target = gpu.target("both", SIZE, SIZE, format);
    let stats = gpu
        .record(|context| renderer.draw(context, canvas, &images, &target))
        .expect("drawn");
    (gpu.read_bytes_of(&target), stats)
}

fn with_its_own(canvas: &Canvas, format: own::TextureFormat) -> (Vec<u8>, CanvasStats) {
    let gpu = own::Bare::new();
    let mut renderer = gpu.renderer(format).expect("made");
    let coverage = gpu.texture("coverage", 4, 2, own::TextureFormat::R8Unorm, &COVERAGE);
    let colors = gpu.texture("colors", 2, 2, own::TextureFormat::Rgba8UnormSrgb, &COLORS);
    let images = [&own::view(&coverage), &own::view(&colors)];
    let target = gpu.target("both", SIZE, SIZE, format);
    let stats = gpu
        .record(|context| renderer.draw(context, canvas, &images, &target))
        .expect("drawn");
    (gpu.read_bytes_of(&target), stats)
}

#[test]
fn wgpu_and_the_system_s_own_interface_draw_the_same_image_of_every_kind_of_item() {
    for (scene, canvas) in [
        ("over black", every_kind(1500, IMAGES)),
        ("in a window", windowed()),
    ] {
        for (of_wgpu, of_its_own) in [
            (
                wgpu::TextureFormat::Rgba16Float,
                own::TextureFormat::Rgba16Float,
            ),
            (
                wgpu::TextureFormat::Rgba8Unorm,
                own::TextureFormat::Rgba8Unorm,
            ),
            (
                wgpu::TextureFormat::Rgba8UnormSrgb,
                own::TextureFormat::Rgba8UnormSrgb,
            ),
        ] {
            // wgpu views its target too, and does not make it for that, which Metal's validation
            // refuses but on Apple's GPUs: there is nothing to compare with.
            #[cfg(target_os = "macos")]
            if of_wgpu.is_srgb() && !own::Bare::new().is_apple_s() {
                println!("{scene}, {of_its_own:?}: skipped, the GPU not being Apple's");
                continue;
            }
            let (expected, wgpu_stats) = with_wgpu(&canvas, of_wgpu);
            let (drawn, stats) = with_its_own(&canvas, of_its_own);
            assert_eq!(expected.len(), drawn.len());
            assert_eq!(stats, wgpu_stats);
            let channels = |bytes: &[u8]| -> Vec<f32> {
                if of_its_own == own::TextureFormat::Rgba16Float {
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
                 {} items",
                drawn.len(),
                stats.items
            );
            assert!(gap <= 1.0 / 255.0 + 1e-6, "{scene}, {of_its_own:?}: {gap}");
            // The scene is there to be compared: not one color everywhere.
            let first = &drawn[..of_wgpu.block_copy_size(None).expect("a color") as usize];
            assert!(drawn.chunks(first.len()).any(|pixel| pixel != first));
            if cfg!(target_os = "linux")
                && (scene, of_its_own) == ("over black", own::TextureFormat::Rgba16Float)
                && std::env::var_os("SLIME_UPDATE_REFERENCE_IMAGES").is_some()
            {
                let kept = concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/reference/every_kind.bin"
                );
                std::fs::write(kept, &drawn).expect("the reference is written");
            }
        }
    }
}
