//! The texts that the tests of display lists draw, on every graphics interface alike: those of uwui's
//! tests, one for each writing system, with their fonts.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use slime_color::LinearColor;
use uwui::display::{DisplayList, TextPrimitive};
use uwui::text::{Fonts, TextBounds, TextLayout, TextStyle};

/// Each writing system of uwui's tests: its text's file, its stack, its language.
pub const SCRIPTS: &[(&str, [&str; 2], &str)] = &[
    ("english", ["Noto Sans", "Noto Sans"], "en"),
    ("arabic", ["Noto Sans Arabic", "Noto Sans"], "ar"),
    ("hebrew", ["Noto Sans Hebrew", "Noto Sans"], "he"),
    ("hindi", ["Noto Sans Devanagari", "Noto Sans"], "hi"),
    ("thai", ["Noto Sans Thai", "Noto Sans"], "th"),
    ("japanese", ["Noto Sans CJK JP", "Noto Sans"], "ja"),
    ("chinese", ["Noto Sans CJK SC", "Noto Sans"], "zh-CN"),
    ("emoji", ["Noto Sans", "Noto Color Emoji"], "en"),
];

pub fn tests() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../uwui/tests")
}

/// The fonts of uwui's tests.
pub fn fonts() -> Fonts {
    let mut fonts = Fonts::new();
    for entry in std::fs::read_dir(tests().join("fonts")).expect("the fonts are there") {
        let path = entry.expect("a file").path();
        if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("ttf" | "otf")
        ) {
            fonts
                .register(std::fs::read(&path).expect("readable"))
                .expect("a font");
        }
    }
    fonts
}

/// The first sentence of a writing system's text, laid out 600 logical pixels wide at `scale`.
pub fn sentence(
    fonts: &mut Fonts,
    (name, stack, locale): (&str, [&str; 2], &str),
    scale: f32,
) -> TextLayout {
    let text = std::fs::read_to_string(tests().join(format!("texts/{name}.txt"))).expect("a text");
    let style = TextStyle {
        fonts: stack.iter().map(|&family| family.to_owned()).collect(),
        size: 16.0,
        locale: Some(locale.to_owned()),
        ..TextStyle::default()
    };
    let sentence = text.lines().next().expect("a sentence");
    fonts.lay_out(sentence, &style, scale, TextBounds::width(600.0 / scale))
}

/// A list of one white text at `origin`.
pub fn text_list(layout: &Arc<TextLayout>, origin: [f32; 2]) -> DisplayList {
    let mut list = DisplayList::new();
    list.push(
        TextPrimitive {
            origin,
            layout: Arc::clone(layout),
            color: LinearColor::WHITE,
        },
        None,
    );
    list
}
