//! What the `application` example draws in: the look of uwui's tests, `crates/uwui/tests/look`. A
//! program writes its own, as uwui holds none.

use uwui::text::Fonts;
use uwui::theme::{StyleSheet, Theme};
use uwui_desktop::Look;

/// The look, dark.
pub fn look() -> Look {
    let mut fonts = Fonts::new();
    for font in [
        include_bytes!("../../../uwui/tests/look/Geist.ttf").as_slice(),
        include_bytes!("../../../uwui/tests/look/GeistMono.ttf"),
    ] {
        fonts.register(font).expect("a font that reads");
    }
    let base = include_str!("../../../uwui/tests/look/base.theme.kdl");
    let dark = include_str!("../../../uwui/tests/look/dark.theme.kdl");
    let sheet = include_str!("../../../uwui/tests/look/tests.style.kdl");
    Look {
        fonts,
        sheets: vec![StyleSheet::from_text("tests.style", sheet)],
        themes: vec![
            Theme::from_text("base.theme", base),
            Theme::from_text("dark.theme", dark),
        ],
    }
}
