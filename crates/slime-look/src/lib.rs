#![doc = include_str!("../README.md")]
//!
//! # The fonts and the icons
//!
//! Its fonts are Geist, for text, and Geist Mono, for text of fixed width, numbers and code, both
//! variable in their weight, under the SIL Open Font License 1.1, whose file a program that embeds
//! them ships beside it (`docs/adr/0133-font-files-under-the-open-font-license.md`). They hold
//! the Latin script, Vietnamese included, and Cyrillic: the editor falls back on the system's
//! fonts for the other writing systems ([`Fonts::with_system_fonts`]); the overlay, which ships in
//! games, does not. Its icons are Lucide's font of icons, whole, under the ISC license and, for the
//! icons that it took from Feather, the MIT license, whose file a program ships beside it too
//! (`docs/adr/0150-layers.md`): the controls draw their ticks and chevrons from it, and a program
//! draws any of its icons by name ([`icon`]).
//!
//! # The style sheet and the themes
//!
//! Its style sheet styles labels, buttons, fields and widgets by their kind and their states, boxes
//! by the classes `panel`, `bar` and `window`, labels of the class `muted` in a quieter color, and
//! text in Geist Mono where an element holds the class `fixed`; it leaves boxes of no class and
//! images as their builder gives them. Its digits are of one width, so that numbers line up, and its
//! changes move over a short time, a section opening over a longer one. The elements that take the
//! focus show it to the keyboard by the color of a border of one pixel that they always keep,
//! transparent until then for those that show none otherwise, so that the focus moves nothing; a
//! field shows it however it was given; the handle between two panels, by its fill.
//!
//! Its themes stack ([`themes`]): a base theme of the scales that every theme shares, spacings on a
//! grid of 4 pixels, radii, sizes of text and durations, and the core's roles, which uwui's
//! components read by default, named after the colors that a theme of colors gives
//! (`docs/adr/0230-the-cores-roles-and-each-kinds-defaults.md`); a theme of colors, dark, light or high
//! contrast ([`Colors`]), a palette and the colors that the sheet names, computed from it; and, for a
//! denser layout, a compact theme ([`Density`]). A program stacks a theme of its own after them: one
//! that gives `accent` changes every color that follows the accent. All are documents of the
//! repository, in `crates/slime-look/look/`, built into the program as text; a program puts a sheet of
//! its own after the look's, whose rules then win, and which names the themes' values
//! (`docs/adr/0141-style-sheets-and-themes.md`, `docs/adr/0149-the-looks-foundations.md`).
//!
//! ```
//! use slime_look::{self as look, Colors, Density};
//! use uwui::text::Fonts;
//! use uwui::theme::Theme;
//! use uwui::tree::Ui;
//!
//! let mut fonts = Fonts::new();
//! look::register_fonts(&mut fonts);
//! let mut ui = Ui::new(fonts);
//! let mut themes = look::themes(Colors::Dark, Density::Comfortable);
//! // A project's accent, which the hovers, the soft fills and the focus follow.
//! themes.push(Theme::from_text(
//!     "project.theme.kdl",
//!     "version 1\ncolor { accent \"#2BB673\" }\n",
//! ));
//! ui.set_style(&[look::style_sheet()], &themes)
//!     .expect("the look's documents are valid");
//! ```

// A public enumeration may gain cases without breaking a program; one closed by nature says why
// it is not marked (ADR-0282).
#![warn(clippy::exhaustive_enums)]

use std::collections::HashMap;
use std::sync::OnceLock;

use uwui::text::Fonts;
use uwui::theme::{StyleSheet, Theme};

/// The family of the look's text, by which a stack names it.
pub const TEXT_FAMILY: &str = "Geist";
/// The family of the look's text of fixed width.
pub const FIXED_FAMILY: &str = "Geist Mono";
/// The family of the look's icons, Lucide's.
pub const ICON_FAMILY: &str = "lucide";

/// Geist 1.7.0 and Geist Mono 1.7.0, their variable fonts of upright faces, and Lucide 1.61.0's
/// font of icons, as their releases give them (`crates/slime-look/look/README.md`).
const FONTS: [&[u8]; 3] = [
    include_bytes!("../look/Geist.ttf"),
    include_bytes!("../look/GeistMono.ttf"),
    include_bytes!("../look/Lucide.ttf"),
];

/// The character of Lucide's icon `name`, as Lucide names its icons, `chevron-down`, which a text
/// in [`ICON_FAMILY`] draws; none for a name that Lucide does not give. The look's 2191 icons are
/// those of Lucide 1.61.0; the first call reads their names, which the next ones keep.
///
/// ```
/// let check = slime_look::icon("check").expect("Lucide draws a check");
/// assert_eq!(check, '\u{E06C}');
/// assert_eq!(slime_look::icon("no-such-icon"), None);
/// ```
pub fn icon(name: &str) -> Option<char> {
    static ICONS: OnceLock<HashMap<&'static str, char>> = OnceLock::new();
    ICONS
        .get_or_init(|| {
            // Lucide's file of codepoints holds a name and its codepoint on each line,
            // `  "check": 57452,`.
            include_str!("../look/Lucide.codepoints.json")
                .lines()
                .filter_map(|line| {
                    let (name, code) = line.trim().trim_end_matches(',').split_once(':')?;
                    let name = name.trim().strip_prefix('"')?.strip_suffix('"')?;
                    Some((name, char::from_u32(code.trim().parse().ok()?)?))
                })
                .collect()
        })
        .get(name)
        .copied()
}

/// Registers the look's fonts, Geist, Geist Mono and Lucide, with `fonts`, which keep them without
/// a copy.
///
/// # Panics
///
/// If the look's files held no font, which its tests rule out.
pub fn register_fonts(fonts: &mut Fonts) {
    for font in FONTS {
        fonts
            .register(font)
            .expect("the look's files hold fonts, which its tests check");
    }
}

/// The look's style sheet, named in errors by its file.
pub fn style_sheet() -> StyleSheet {
    StyleSheet::from_text(
        "crates/slime-look/look/editor.style.kdl",
        include_str!("../look/editor.style.kdl"),
    )
}

/// The look's themes of colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Colors {
    /// Light text on dark surfaces, the look's own.
    #[default]
    Dark,
    /// Dark text on light surfaces.
    Light,
    /// White text on black surfaces, every surface bordered.
    HighContrast,
}

/// How much the look lays out on a screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Density {
    /// The look's own spacing.
    #[default]
    Comfortable,
    /// Smaller text, controls and padding.
    Compact,
}

/// The look's themes in the order that they stack: its base, its theme of `colors`, and its compact
/// theme for [`Density::Compact`], each named in errors by its file.
pub fn themes(colors: Colors, density: Density) -> Vec<Theme> {
    let theme =
        |name: &str, text: &str| Theme::from_text(format!("crates/slime-look/look/{name}"), text);
    let mut themes = vec![
        theme("base.theme.kdl", include_str!("../look/base.theme.kdl")),
        match colors {
            Colors::Dark => theme("dark.theme.kdl", include_str!("../look/dark.theme.kdl")),
            Colors::Light => theme("light.theme.kdl", include_str!("../look/light.theme.kdl")),
            Colors::HighContrast => theme(
                "contrast.theme.kdl",
                include_str!("../look/contrast.theme.kdl"),
            ),
        },
    ];
    if density == Density::Compact {
        themes.push(theme(
            "compact.theme.kdl",
            include_str!("../look/compact.theme.kdl"),
        ));
    }
    themes
}
