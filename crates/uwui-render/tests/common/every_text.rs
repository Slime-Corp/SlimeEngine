//! The display list that wgpu's path and another one both draw, on one GPU, and what is compared of the
//! two images: the texts of every writing system of uwui's tests, emoji among them, images of colors
//! and of coverage, boxes, a gradient and a shadow, over a black target and within a window.

use std::sync::Arc;

use slime_color::LinearColor;
use uwui::Rect;
use uwui::display::{
    BoxPrimitive, DisplayList, GradientPrimitive, ImageKey, ImageKind, ImagePrimitive, Primitive,
    ShadowPrimitive, TextPrimitive, WindowPrimitive,
};
use uwui::text::Fonts;
use uwui_render::UiStats;

use crate::images::f16s;
use crate::texts::{SCRIPTS, sentence};

pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 480;

/// The images that the list draws: 4 × 2 texels of coverage, and 2 × 2 of colors.
pub const COVERAGE: [u8; 8] = [0, 64, 128, 255, 255, 128, 64, 0];
pub const COLORS: [u8; 16] = [
    255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 200, 200, 200, 255,
];

/// The list over black, and within a window, each with its name.
pub fn scenes(fonts: &mut Fonts) -> [(&'static str, DisplayList); 2] {
    let over_black = every_text(fonts);
    let in_a_window = windowed(&over_black);
    [("over black", over_black), ("in a window", in_a_window)]
}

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

/// Fails unless the two paths say the same of what they drew, a page of coverage and one of colors that
/// hold every glyph, and drew the same image, `expected` by wgpu, within one step of 8 bits a channel;
/// says how many bytes differ, and gives their number. The images are of floats, or of 8 bits a
/// channel.
pub fn compared(
    scene: &str,
    floats: bool,
    (expected, of_wgpu): (Vec<u8>, UiStats),
    (drawn, stats): (Vec<u8>, UiStats),
) -> usize {
    assert_eq!(expected.len(), drawn.len());
    assert_eq!(stats, of_wgpu);
    assert_eq!(stats.atlas_bytes, 5 << 20);
    assert_eq!((stats.left_out_glyphs, stats.missing_images), (0, 1));
    let channels = |bytes: &[u8]| -> Vec<f32> {
        if floats {
            f16s(bytes)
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
        "{scene}: {bytes} bytes of {} differ, the largest gap {gap} of 1, {} glyphs, {} items",
        drawn.len(),
        stats.glyphs,
        stats.canvas.items
    );
    assert!(gap <= 1.0 / 255.0 + 1e-6, "{scene}: {gap}");
    bytes
}
