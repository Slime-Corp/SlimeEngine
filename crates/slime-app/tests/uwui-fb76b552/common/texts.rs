//! The texts that the tests of display lists draw, on every graphics interface alike: those of uwui's
//! tests, one for each writing system, with their fonts. The tests hold them, for one that runs in a
//! browser reads no file.

use std::sync::Arc;

use uwui::color::Color;
use uwui::display::{DisplayList, TextPrimitive};
use uwui::text::{Fonts, TextBounds, TextLayout, TextStyle};

/// Each writing system of uwui's tests: its text's [name](text), its stack, its language.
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

/// The fonts of uwui's tests.
const FONTS: &[&[u8]] = &[
    include_bytes!("../../../../../examples/fonts/NotoColorEmoji.ttf"),
    include_bytes!("../../../../../examples/fonts/NotoSans.ttf"),
    include_bytes!("../../../../../examples/fonts/NotoSansArabic.ttf"),
    include_bytes!("../../../../../examples/fonts/NotoSansCJKjp.otf"),
    include_bytes!("../../../../../examples/fonts/NotoSansCJKsc.otf"),
    include_bytes!("../../../../../examples/fonts/NotoSansDevanagari.ttf"),
    include_bytes!("../../../../../examples/fonts/NotoSansHebrew.ttf"),
    include_bytes!("../../../../../examples/fonts/NotoSansThai.ttf"),
];

/// The text of the writing system `name`.
pub fn text(name: &str) -> &'static str {
    match name {
        "english" => include_str!("../../../../../examples/texts/english.txt"),
        "arabic" => include_str!("../../../../../examples/texts/arabic.txt"),
        "hebrew" => include_str!("../../../../../examples/texts/hebrew.txt"),
        "hindi" => include_str!("../../../../../examples/texts/hindi.txt"),
        "thai" => include_str!("../../../../../examples/texts/thai.txt"),
        "japanese" => include_str!("../../../../../examples/texts/japanese.txt"),
        "chinese" => include_str!("../../../../../examples/texts/chinese.txt"),
        "emoji" => include_str!("../../../../../examples/texts/emoji.txt"),
        _ => panic!("no text of {name}"),
    }
}

/// The fonts of uwui's tests.
pub fn fonts() -> Fonts {
    let mut fonts = Fonts::new();
    for font in FONTS {
        fonts.register(font.to_vec()).expect("a font");
    }
    fonts
}

/// The first sentence of a writing system's text, laid out 600 logical pixels wide at `scale`.
pub fn sentence(
    fonts: &mut Fonts,
    (name, stack, locale): (&str, [&str; 2], &str),
    scale: f32,
) -> TextLayout {
    let style = TextStyle {
        fonts: stack.iter().map(|&family| family.to_owned()).collect(),
        size: 16.0,
        locale: Some(locale.to_owned()),
        ..TextStyle::default()
    };
    let sentence = text(name).lines().next().expect("a sentence");
    fonts.lay_out(sentence, &style, scale, TextBounds::width(600.0 / scale))
}

/// A list of one white text at `origin`.
pub fn text_list(layout: &Arc<TextLayout>, origin: [f32; 2]) -> DisplayList {
    let mut list = DisplayList::new();
    list.push(
        TextPrimitive {
            origin,
            layout: Arc::clone(layout),
            color: Color::WHITE,
        },
        None,
    );
    list
}
