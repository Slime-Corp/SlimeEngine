//! One canvas drawn by both paths, with wgpu and with Direct3D 12 itself, on the same adapter: a scene
//! of every kind of item, over a black target and within a window that is drawn first, into targets of
//! floats and of 8 bits, encoded as sRGB or not. The two images are the same, within one step of 8
//! bits a channel; the test says how many bytes differ.
//!
//! Direct3D gives a program one device for each adapter, which wgpu and the other path would share, were
//! they open together: [`with_wgpu`] and [`with_d3d12`] each hold the right to it as long as theirs is
//! open, so that a test calls them in any order.
#![cfg(windows)]

#[expect(
    dead_code,
    reason = "this file draws and reads bytes alone, on the adapter that wgpu picks"
)]
mod common;
#[expect(
    dead_code,
    reason = "this file draws and reads bytes alone, a frame at a time"
)]
#[path = "common/on_d3d12.rs"]
mod on_d3d12;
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

/// The bytes of `canvas` drawn with wgpu over a black target, and what was drawn.
fn with_wgpu(canvas: &Canvas, format: wgpu::TextureFormat) -> (Vec<u8>, CanvasStats) {
    // Declared first: given back once wgpu's device is closed.
    let _alone = on_d3d12::Alone::new();
    // Direct3D 12, whatever `WGPU_BACKEND` asks: the two paths draw on one driver.
    let gpu = common::Bare::on(wgpu::Backends::DX12, common::Limits::Adapter);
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

/// The bytes of `canvas` drawn with Direct3D 12 itself over a black target, and what was drawn.
fn with_d3d12(canvas: &Canvas, format: on_d3d12::TextureFormat) -> (Vec<u8>, CanvasStats) {
    let gpu = on_d3d12::Bare::new();
    let mut renderer = gpu.renderer(format).expect("made");
    let coverage = gpu.texture(
        "coverage",
        4,
        2,
        on_d3d12::TextureFormat::R8Unorm,
        &COVERAGE,
    );
    let colors = gpu.texture(
        "colors",
        2,
        2,
        on_d3d12::TextureFormat::Rgba8UnormSrgb,
        &COLORS,
    );
    let images = [&on_d3d12::view(&coverage), &on_d3d12::view(&colors)];
    let target = gpu.target("both", SIZE, SIZE, format);
    let stats = gpu
        .record(|context| renderer.draw(context, canvas, &images, &target))
        .expect("drawn");
    let bytes = gpu.read_bytes_of(&target);
    // The target is made for the one color of the other tests' windows. A window of another color is
    // cleared more slowly, to the same bytes: the debug layer's warning of it (#820) is no fault, and
    // the only word of its that a scene may bring.
    let faults: Vec<_> = gpu
        .heard()
        .into_iter()
        .filter(|message| !message.starts_with("#820:"))
        .collect();
    assert!(faults.is_empty(), "the debug layer said: {faults:?}");
    (bytes, stats)
}

#[test]
fn wgpu_and_direct3d_itself_draw_the_same_image_of_every_kind_of_item() {
    for (scene, canvas) in [
        ("over black", every_kind(1500, IMAGES)),
        ("in a window", windowed()),
    ] {
        for (of_wgpu, of_d3d12) in [
            (
                wgpu::TextureFormat::Rgba16Float,
                on_d3d12::TextureFormat::Rgba16Float,
            ),
            (
                wgpu::TextureFormat::Rgba8Unorm,
                on_d3d12::TextureFormat::Rgba8Unorm,
            ),
            (
                wgpu::TextureFormat::Rgba8UnormSrgb,
                on_d3d12::TextureFormat::Rgba8UnormSrgb,
            ),
        ] {
            let (expected, wgpu_stats) = with_wgpu(&canvas, of_wgpu);
            let (drawn, stats) = with_d3d12(&canvas, of_d3d12);
            assert_eq!(expected.len(), drawn.len());
            assert_eq!(stats, wgpu_stats);
            let channels = |bytes: &[u8]| -> Vec<f32> {
                if of_d3d12 == on_d3d12::TextureFormat::Rgba16Float {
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
                "{scene}, {of_d3d12:?}: {bytes} bytes of {} differ, the largest gap {gap} of 1, \
                 {} items",
                drawn.len(),
                stats.items
            );
            assert!(gap <= 1.0 / 255.0 + 1e-6, "{scene}, {of_d3d12:?}: {gap}");
            // The scene is there to be compared: not one color everywhere.
            let first = &drawn[..of_wgpu.block_copy_size(None).expect("a color") as usize];
            assert!(drawn.chunks(first.len()).any(|pixel| pixel != first));
        }
    }
}
