//! What the canvas's tests draw on every graphics interface alike.

use uwui::color::Color;
use uwui_render::canvas::{
    Canvas, CanvasBox, CanvasGradient, CanvasShadow, CanvasWindow, ImageId, ImageKind, ImagePart,
    ImageQuad, PixelRect,
};

/// The width and the height of the tests' targets, in pixels.
pub const SIZE: u32 = 64;
pub const BLUE: Color = Color::linear(0.0, 0.0, 1.0);
pub const RED: Color = Color::linear(1.0, 0.0, 0.0);
pub const GREY: Color = Color::linear(0.5, 0.5, 0.5);

/// A canvas of every kind of item, `count` small boxes among them, some clipped, laid over
/// `SIZE` × `SIZE` pixels: its images are a texture of coverage and one of colors.
pub fn every_kind(count: usize, images: [ImageId; 2]) -> Canvas {
    let mut canvas = Canvas::new();
    draw_every_kind(&mut canvas, count, images);
    canvas
}

/// [`every_kind`]'s items within a window, whose margins hold its shadows alone and which rounds what
/// follows it, over a shadow drawn around an opaque box alone.
pub fn every_kind_in_a_window(count: usize, images: [ImageId; 2]) -> Canvas {
    let mut canvas = Canvas::new();
    let shadow = |offset, blur, alpha| CanvasShadow {
        rect: PixelRect::new(20.0, 22.0, 24.0, 18.5),
        radii: [5.0; 4],
        offset: [0.0, offset],
        blur,
        spread: 0.5,
        covered: true,
        color: Color::linear(0.0, 0.0, 0.1).with_alpha(alpha),
        clip: None,
    };
    canvas.draw_window(&CanvasWindow {
        rect: PixelRect::new(8.0, 7.0, 47.0, 46.0),
        radii: [9.5, 9.5, 4.0, 0.0],
        background: Color::linear(0.2, 0.25, 0.3).with_alpha(0.8),
        shadows: &[shadow(3.0, 9.0, 0.6), shadow(1.0, 2.0, 0.3)],
        bounds: PixelRect::new(0.0, 0.0, SIZE as f32, SIZE as f32),
    });
    draw_every_kind(&mut canvas, count, images);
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

/// Draws [`every_kind`]'s items on `canvas`.
pub fn draw_every_kind(canvas: &mut Canvas, count: usize, images: [ImageId; 2]) {
    canvas.draw_gradient(&CanvasGradient {
        rect: PixelRect::new(2.0, 2.0, 60.0, 60.0),
        radii: [12.0, 4.0, 0.0, 20.0],
        corners: [
            RED,
            BLUE,
            GREY,
            Color::linear(0.0, 1.0, 0.0).with_alpha(0.5),
        ],
        clip: None,
    });
    canvas.draw_shadow(&CanvasShadow {
        rect: PixelRect::new(10.0, 10.0, 30.0, 20.0),
        radii: [6.0; 4],
        offset: [3.0, 4.0],
        blur: 8.0,
        spread: 1.0,
        covered: false,
        color: Color::linear(0.0, 0.0, 0.0).with_alpha(0.6),
        clip: None,
    });
    canvas.draw_shadow(&CanvasShadow {
        rect: PixelRect::new(40.0, 36.0, 12.0, 12.0),
        radii: [0.0; 4],
        offset: [1.5, 1.5],
        blur: 0.0,
        spread: 0.0,
        covered: false,
        color: Color::linear(0.2, 0.0, 0.4).with_alpha(0.8),
        clip: Some(PixelRect::new(0.0, 0.0, 48.5, 64.0)),
    });
    canvas.draw_box(&CanvasBox {
        rect: PixelRect::new(8.5, 30.25, 40.0, 24.0),
        radii: [8.0, 2.0, 10.0, 0.0],
        fill: Color::linear(0.9, 0.8, 0.1).with_alpha(0.7),
        border_width: 2.5,
        border: Color::linear(0.1, 0.3, 0.9).with_alpha(0.9),
        clip: Some(PixelRect::new(4.0, 4.0, 50.5, 50.0)),
    });
    for index in 0..count {
        let (x, y) = ((index % 60) as f32, (index / 60 % 60) as f32);
        canvas.draw_box(&CanvasBox {
            rect: PixelRect::new(x + 0.25, y + 0.5, 1.5, 1.25),
            radii: [0.5; 4],
            fill: Color::linear(x / 60.0, y / 60.0, 0.5).with_alpha(0.25),
            border_width: 0.0,
            border: Color::BLACK,
            clip: (index % 3 == 0).then(|| PixelRect::new(0.0, 0.0, 30.5, 64.0)),
        });
    }
    canvas.draw_image(&ImageQuad {
        rect: PixelRect::new(20.0, 4.0, 24.0, 12.0),
        image: images[0],
        part: ImagePart {
            x: 0.25,
            y: 0.0,
            width: 0.5,
            height: 1.0,
        },
        kind: ImageKind::Coverage,
        color: Color::linear(1.0, 1.0, 1.0).with_alpha(0.9),
        clip: None,
    });
    canvas.draw_image(&ImageQuad {
        rect: PixelRect::new(44.0, 44.0, 16.0, 16.0),
        image: images[1],
        part: ImagePart::WHOLE,
        kind: ImageKind::Color,
        color: Color::linear(1.0, 1.0, 1.0).with_alpha(0.75),
        clip: Some(PixelRect::new(0.0, 0.0, 56.0, 58.5)),
    });
}
