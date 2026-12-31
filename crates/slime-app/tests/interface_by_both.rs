//! An interface drawn by uwui's own renderer, on the device of the engine's own backend, and through the
//! bridge to wgpu: the same pictures, in every format of target, of every kind of item of a display list and
//! of a canvas, of texts in every writing system of uwui's tests. On Linux alone, where the engine's own
//! backend draws.
#![cfg(not(windows))]

#[expect(dead_code, reason = "this file makes its lists itself")]
#[path = "uwui-fb76b552/common/texts.rs"]
mod texts;

use std::sync::Arc;

use slime_app::{InterfaceImage, InterfaceRenderer};
use slime_color::LinearColor;
use slime_gfx::{ColorTarget, Gpu, GpuBackend, RenderPassDescriptor, RenderTarget, TextureFormat};
use texts::{SCRIPTS, fonts, sentence};
use uwui::Rect;
use uwui::color::Color;
use uwui::display::{
    BoxPrimitive, DisplayList, ImageKey, ImageKind, ImagePrimitive, TextPrimitive,
};
use uwui_render::canvas::{
    Canvas, CanvasBox, CanvasGradient, CanvasShadow, ImageId, ImagePart, ImageQuad, PixelRect,
};

const SIZE: (u32, u32) = (640, 320);

const FORMATS: [TextureFormat; 5] = [
    TextureFormat::Rgba8UnormSrgb,
    TextureFormat::Rgba8Unorm,
    TextureFormat::Bgra8UnormSrgb,
    TextureFormat::Bgra8Unorm,
    TextureFormat::Rgba16Float,
];

fn target(gpu: &Gpu, label: &str, size: (u32, u32), format: TextureFormat) -> RenderTarget {
    gpu.create_render_target(label, size.0, size.1, format)
        .expect("the GPU has memory for it")
}

fn clear(gpu: &Gpu, target: &RenderTarget, color: LinearColor) {
    let targets = [ColorTarget::cleared(target, color)];
    gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
}

fn texels(gpu: &Gpu, target: &RenderTarget) -> Vec<u8> {
    let reading = gpu
        .read_render_target_later(target)
        .expect("the GPU has memory for them");
    gpu.wait_idle().expect("the GPU finishes");
    let read = reading.try_read(gpu).expect("the wait is over");
    read.expect("the device is not lost")
}

/// What `backend` draws into a target of each format: a display list over a gray, then a canvas over it.
fn drawn(backend: GpuBackend) -> Vec<Vec<u8>> {
    let gpu = Gpu::new_by(backend).expect("a driver of Vulkan 1.3 must be there");
    let mut fonts = fonts();
    let mut list = DisplayList::new();
    let panel = BoxPrimitive {
        rect: Rect::new(3.5, 2.25, 600.0, 250.5),
        radii: [4.0, 9.0, 16.0, 0.0],
        fill: Color::linear(0.02, 0.05, 0.2).with_alpha(0.7),
        border_width: 1.5,
        border: Color::linear(0.9, 0.4, 0.1),
    };
    list.push(panel, None);
    for (line, &script) in SCRIPTS.iter().enumerate() {
        let text = TextPrimitive {
            origin: [10.0, 8.0 + 30.0 * line as f32],
            layout: Arc::new(sentence(&mut fonts, script, 1.0)),
            color: Color::linear(0.8, 0.9, 1.0),
        };
        list.push(text, None);
    }
    for (key, kind) in [(1, ImageKind::Color), (2, ImageKind::Coverage)] {
        let image = ImagePrimitive {
            rect: Rect::new(500.0, 40.0 * key as f32, 50.0, 30.0),
            image: ImageKey(key),
            part: Rect::new(0.0, 0.0, 1.0, 1.0),
            kind,
            color: Color::linear(0.3, 0.9, 0.2),
        };
        list.push(image, None);
    }
    let view = target(&gpu, "view", (16, 16), TextureFormat::Rgba8UnormSrgb);
    clear(&gpu, &view, LinearColor::rgb(0.7, 0.2, 0.4));
    let coverage: Vec<u8> = (0..64).map(|texel| texel * 4).collect();
    let shape = gpu.create_texture_with_levels("shape", 8, 8, TextureFormat::R8Unorm, &[&coverage]);
    let shape = shape.expect("the GPU has memory for it");
    let mut pictures = Vec::new();
    for format in FORMATS {
        let into = target(&gpu, "into", SIZE, format);
        clear(&gpu, &into, LinearColor::rgb(0.2, 0.2, 0.2));
        let made = InterfaceRenderer::new(&gpu, format);
        let mut renderer = made.expect("the GPU has memory for it");
        let give = |ImageKey(key)| match key {
            1 => Some(InterfaceImage::Target(&view)),
            _ => Some(InterfaceImage::Texture(&shape)),
        };
        let stats = renderer.draw(&gpu, &fonts, &list, give, &into);
        let stats = stats.expect("drawn");
        assert_eq!(
            (stats.canvas.left_out, stats.canvas.passes),
            (0, 1),
            "{stats:?}"
        );
        let images = [
            InterfaceImage::Target(&view),
            InterfaceImage::Texture(&shape),
        ];
        let stats = renderer.draw_canvas(&gpu, &canvas(), &images, &into);
        assert_eq!(stats.expect("drawn").items, 5);
        pictures.push(texels(&gpu, &into));
    }
    pictures
}

/// A box, a gradient, a shadow and two images, clipped, faded and turned.
fn canvas() -> Canvas {
    let mut canvas = Canvas::new();
    let clip = Some(PixelRect::new(30.0, 255.0, 560.0, 50.0));
    let place = |x| PixelRect::new(x, 250.5, 90.0, 60.0);
    canvas.draw_shadow(&CanvasShadow {
        rect: place(20.0),
        radii: [12.0; 4],
        color: Color::BLACK.with_alpha(0.6),
        offset: [3.0, 5.0],
        blur: 14.0,
        spread: 2.0,
        covered: false,
        clip: None,
    });
    canvas.draw_box(&CanvasBox {
        rect: place(20.0),
        radii: [12.0; 4],
        fill: Color::linear(0.9, 0.9, 0.7).with_alpha(0.5),
        border_width: 2.0,
        border: Color::linear(0.0, 0.3, 0.9),
        clip,
    });
    canvas.draw_gradient(&CanvasGradient {
        rect: place(140.0),
        radii: [0.0, 20.0, 5.0, 30.0],
        corners: [
            Color::linear(1.0, 0.0, 0.0),
            Color::linear(0.0, 1.0, 0.0).with_alpha(0.2),
            Color::linear(0.0, 0.0, 1.0),
            Color::WHITE,
        ],
        clip,
    });
    for (x, image, kind) in [
        (260.0, ImageId(0), uwui_render::canvas::ImageKind::Color),
        (380.0, ImageId(1), uwui_render::canvas::ImageKind::Coverage),
    ] {
        canvas.draw_image(&ImageQuad {
            rect: place(x),
            image,
            part: ImagePart {
                x: 0.1,
                y: 0.2,
                width: 0.7,
                height: 0.6,
            },
            kind,
            color: Color::linear(1.0, 0.6, 0.3).with_alpha(0.8),
            clip,
        });
    }
    canvas
}

/// The largest difference between two channels, and how many differ: of 8 bits, or of half floats, whose
/// numbers follow one another as those of integers do.
fn difference(format: TextureFormat, ours: &[u8], theirs: &[u8]) -> (u32, usize) {
    assert_eq!(ours.len(), theirs.len());
    let differences: Vec<u32> = if format == TextureFormat::Rgba16Float {
        let numbers = |texels: &[u8]| -> Vec<u16> {
            let halves = texels.as_chunks().0.iter();
            halves.map(|&half| u16::from_le_bytes(half)).collect()
        };
        let both = numbers(ours).into_iter().zip(numbers(theirs));
        both.map(|(a, b)| u32::from(a.abs_diff(b))).collect()
    } else {
        let both = ours.iter().zip(theirs);
        both.map(|(a, b)| u32::from(a.abs_diff(*b))).collect()
    };
    let off = differences.iter().filter(|&&off| off > 0).count();
    (differences.into_iter().max().unwrap_or(0), off)
}

#[test]
fn both_ways_draw_the_same_pictures() {
    let (ours, theirs) = (drawn(GpuBackend::Own), drawn(GpuBackend::Wgpu));
    for ((format, ours), theirs) in FORMATS.into_iter().zip(&ours).zip(&theirs) {
        let first = &ours[..ours.len() / (SIZE.0 * SIZE.1) as usize];
        let changed = ours.chunks(first.len()).filter(|texel| *texel != first);
        assert!(changed.count() > 50_000, "{format:?}: an empty picture");
        let (largest, off) = difference(format, ours, theirs);
        assert_eq!(
            (largest, off),
            (0, 0),
            "{format:?}: the largest, and how many"
        );
    }
}
