//! The fonts that text is laid out with, and the faces that laid-out text names.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use icu_properties::CodePointMapData;
use icu_properties::props::Script;
use parley::fontique::{Blob, Collection, CollectionOptions, SourceCache};
use parley::{FontContext, FontData, LayoutContext};
use swash::StringId;

use super::layout::GlyphRun;

/// The fonts that text is laid out with: those registered from their bytes
/// ([`Fonts::register`]), and the system's when the program asks for them
/// ([`Fonts::with_system_fonts`]). It holds what laying text out reuses from one text to the next,
/// and the faces that laid-out text names by [`FontId`]: a [`TextLayout`](super::TextLayout), and
/// the keys of its glyphs, are to be used with the `Fonts` that laid it out.
///
/// A style names its fonts in a stack ([`TextStyle::fonts`](super::TextStyle::fonts)): a character
/// takes the first font of the stack that has it. A family that these fonts do not have is left out
/// of the stack, with a warning in the log the first time. Without the system's fonts, a character
/// that no font of the stack has is the first font's missing glyph, glyph 0, and a text whose stack
/// names no family that these fonts have draws nothing. With the system's fonts, the system finds a
/// font for the characters that the stack does not cover; the font found for a writing system and a
/// language is named for that writing system's characters from then on, after the stack's own, so
/// that the system's fallback, slow for some scripts, is asked once for each.
pub struct Fonts {
    pub(crate) context: FontContext,
    pub(crate) layouts: LayoutContext<()>,
    /// The faces that laid-out text uses, by [`FontId`]: a few, one per font and weight drawn,
    /// which a search finds faster than a map whose key would be allocated for each run.
    faces: Vec<Face>,
    /// The families registered, by name, in the order registered.
    registered: Vec<String>,
    /// With the system's fonts, the families that their fallback found.
    found: Option<Found>,
    /// The families named in a stack that these fonts do not have, warned of once.
    unknown: HashSet<String>,
}

/// For a writing system and a language, the family that the system's fallback drew its characters
/// with first.
type Found = HashMap<(Script, Option<String>), String>;

/// A face of a font, as laid-out text names it: one font of a file, at one point of its
/// variations, a variable font's weight among them. Two runs of text in the same face have the same
/// `FontId`; a `FontId` is valid with the [`Fonts`] that gave it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FontId(pub(crate) u32);

/// What a [`FontId`] names.
pub(crate) struct Face {
    pub(crate) data: Blob<u8>,
    pub(crate) index: u32,
    /// The point of the variations, normalized as the font's tables give them.
    pub(crate) coords: Vec<i16>,
    /// Whether the face holds color glyphs: bitmaps (`CBDT`, `sbix`) or layers (`COLR`).
    pub(crate) color: bool,
    /// The family's name, as fontique, and so a stack, names it.
    pub(crate) family: String,
    /// How far its glyphs may draw from their origins.
    pub(crate) reach: Reach,
}

/// How far the glyphs of a face may draw from their origins, for a size of 1: past the box that the
/// face says holds all its glyphs (its table `head`), by a quarter, since a variable face says it of
/// one weight, and by 1 at least, since a color bitmap may leave it; by 2 for a face that says none.
/// A wide glyph grows with its weight by more than that: [`Reach::right_of`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reach {
    pub(crate) left: f32,
    pub(crate) right: f32,
    pub(crate) up: f32,
    pub(crate) down: f32,
}

impl Reach {
    /// That of a face whose table `head` is `head`.
    fn of(head: Option<&[u8]>) -> Self {
        let at = |place: usize| {
            let bytes = head?.get(place..place + 2)?;
            Some([bytes[0], bytes[1]])
        };
        let em = at(18).map_or(0.0, |bytes| f32::from(u16::from_be_bytes(bytes)));
        let edge = |place| at(place).map_or(0.0, |bytes| f32::from(i16::from_be_bytes(bytes)));
        let [left, bottom, right, top] = [36, 38, 40, 42].map(edge);
        if em <= 0.0 || left >= right || bottom >= top {
            return Self {
                left: 2.0,
                right: 2.0,
                up: 2.0,
                down: 2.0,
            };
        }
        let past = |edge: f32| (edge / em + 0.25).max(1.0);
        Self {
            left: past(-left),
            down: past(-bottom),
            right: past(right),
            up: past(top),
        }
    }

    /// How far right of its origin a glyph of `advance` may draw, for a size of 1: past its advance,
    /// which its weight widens, by a quarter at least.
    pub(crate) fn right_of(&self, advance: f32) -> f32 {
        self.right.max(advance + 0.25)
    }
}

/// Why a font cannot be registered.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum FontError {
    /// The bytes hold no font that the engine reads: an OpenType or TrueType font, or a collection
    /// of them.
    #[error("the data holds no font: an OpenType or TrueType font, or a collection of them")]
    NoFont,
}

impl Fonts {
    /// Fonts without any of the system's: only those that [`Fonts::register`] gives, as a game
    /// draws with the fonts that it ships.
    pub fn new() -> Self {
        Self::with(false)
    }

    /// Fonts that fall back on the system's for what the registered fonts do not cover, as the
    /// editor does for the writing systems that it does not ship. The system's fonts are found
    /// through fontconfig on Linux, loaded as the program runs: without it, there are none. On
    /// Windows, through DirectWrite. They are read here, part of a program's start, which a trace
    /// shows as the span `system_fonts`.
    pub fn with_system_fonts() -> Self {
        Self::with(true)
    }

    fn with(system: bool) -> Self {
        // Reading the system's fonts is part of a program's start, which a trace shows apart
        // (`docs/adr/0189-first-measures-of-time.md`).
        let span = system.then(|| tracing::trace_span!("system_fonts").entered());
        let collection = Collection::new(CollectionOptions {
            shared: false,
            system_fonts: system,
        });
        drop(span);
        Self {
            context: FontContext {
                collection,
                source_cache: SourceCache::default(),
            },
            layouts: LayoutContext::new(),
            faces: Vec::new(),
            registered: Vec::new(),
            found: system.then(HashMap::new),
            unknown: HashSet::new(),
        }
    }

    /// Registers the fonts that `bytes` hold, a font file or a collection of fonts, and returns
    /// the names of their families, by which a stack names them. Fonts registered are kept as long
    /// as these fonts are.
    ///
    /// # Errors
    ///
    /// [`FontError::NoFont`] if the bytes hold no font.
    pub fn register(
        &mut self,
        bytes: impl AsRef<[u8]> + Send + Sync + 'static,
    ) -> Result<Vec<String>, FontError> {
        let registered = self
            .context
            .collection
            .register_fonts(Blob::new(Arc::new(bytes)), None);
        if registered.is_empty() {
            return Err(FontError::NoFont);
        }
        let mut names = Vec::new();
        for (family, _) in registered {
            if let Some(info) = self.context.collection.family(family) {
                let name = info.name().to_owned();
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        for name in &names {
            if !self.registered.contains(name) {
                self.registered.push(name.clone());
            }
        }
        Ok(names)
    }

    /// The families registered, by name, in the order registered.
    pub(crate) fn registered(&self) -> &[String] {
        &self.registered
    }

    /// Whether these fonts draw no text at all: none is registered, and the system's are left out.
    #[cfg(feature = "agents")]
    pub(crate) fn is_empty(&self) -> bool {
        self.registered.is_empty() && self.found.is_none()
    }

    /// The name of the family of the face `font`, as a stack names it.
    ///
    /// # Panics
    ///
    /// If `font` was not given by these fonts.
    pub fn family(&self, font: FontId) -> &str {
        &self.face(font).family
    }

    /// Whether the face `font` holds color glyphs, as emoji fonts do.
    ///
    /// # Panics
    ///
    /// If `font` was not given by these fonts.
    pub fn is_color(&self, font: FontId) -> bool {
        self.face(font).color
    }

    pub(crate) fn face(&self, font: FontId) -> &Face {
        &self.faces[font.0 as usize]
    }

    /// Warns, once for each, of the families of `stack` that these fonts do not have: they are
    /// left out of it, and a stack of none of them draws nothing.
    pub(crate) fn check(&mut self, stack: &[String]) {
        for family in stack {
            if !self.unknown.contains(family) && self.context.collection.family_id(family).is_none()
            {
                tracing::warn!(%family, "no font of this family: text that names it draws without it");
                self.unknown.insert(family.clone());
            }
        }
    }

    /// With the system's fonts, the pieces of `text` whose writing system, in `locale`, the
    /// system's fallback found a family for before, and that family, which `stack` does not name.
    pub(crate) fn found(
        &self,
        text: &str,
        stack: &[String],
        locale: Option<&str>,
    ) -> Vec<(Range<usize>, String)> {
        let Some(found) = self.found.as_ref().filter(|found| !found.is_empty()) else {
            return Vec::new();
        };
        scripts(text)
            .into_iter()
            .filter_map(|(range, script)| {
                let family = found.get(&(script, locale.map(str::to_owned)))?;
                (!stack.contains(family)).then(|| (range, family.clone()))
            })
            .collect()
    }

    /// Notes, with the system's fonts, the family of each run of `runs`, glyphs of `text`, that
    /// `stack` did not name: the system's fallback found it for the run's writing system in
    /// `locale`, which names it from then on.
    pub(crate) fn note_fallback(
        &mut self,
        text: &str,
        stack: &[String],
        locale: Option<&str>,
        runs: &[GlyphRun],
    ) {
        let Some(found) = self.found.as_mut() else {
            return;
        };
        let scripts = CodePointMapData::<Script>::new();
        for run in runs {
            let family = &self.faces[run.font.0 as usize].family;
            if stack.contains(family) {
                continue;
            }
            // The run's writing system: that of its first letter that has one.
            let script = text
                .get(run.text.clone())
                .unwrap_or_default()
                .chars()
                .map(|character| scripts.get(character))
                .find(|&script| script != Script::Common && script != Script::Inherited);
            if let Some(script) = script {
                found
                    .entry((script, locale.map(str::to_owned)))
                    .or_insert_with(|| family.clone());
            }
        }
    }

    /// The id of the face of `font` at the point `coords` of its variations, given a new one the
    /// first time.
    pub(crate) fn intern(&mut self, font: &FontData, coords: &[i16]) -> FontId {
        let blob = font.data.id();
        let found = self.faces.iter().position(|face| {
            face.data.id() == blob && face.index == font.index && face.coords == coords
        });
        let index = match found {
            Some(index) => index,
            None => {
                let (color, names, reach) = describe(font.data.data(), font.index);
                // The name that fontique knows, so that a stack names the family by it.
                let family = names
                    .iter()
                    .find(|name| self.context.collection.family_id(name).is_some())
                    .or(names.first())
                    .cloned()
                    .unwrap_or_default();
                self.faces.push(Face {
                    data: font.data.clone(),
                    index: font.index,
                    coords: coords.to_vec(),
                    color,
                    family,
                    reach,
                });
                self.faces.len() - 1
            }
        };
        FontId(u32::try_from(index).expect("fewer than 2³² faces"))
    }
}

impl Default for Fonts {
    fn default() -> Self {
        Self::new()
    }
}

/// The pieces of `text` by writing system: the characters common to all, spaces and punctuation,
/// and the marks that follow a letter, belong to the piece before them, or to the one after them
/// at the text's start.
fn scripts(text: &str) -> Vec<(Range<usize>, Script)> {
    let map = CodePointMapData::<Script>::new();
    let mut pieces: Vec<(Range<usize>, Script)> = Vec::new();
    for (index, character) in text.char_indices() {
        let script = map.get(character);
        let end = index + character.len_utf8();
        let common = script == Script::Common || script == Script::Inherited;
        match pieces.last_mut() {
            Some((range, last)) if common || *last == script => range.end = end,
            Some((range, last)) if *last == Script::Common => {
                *last = script;
                range.end = end;
            }
            _ => pieces.push((index..end, if common { Script::Common } else { script })),
        }
    }
    pieces
}

/// Whether the face `index` of `data` holds color glyphs, the names of its family, the
/// typographic family, then the family, and how far its glyphs reach.
fn describe(data: &[u8], index: u32) -> (bool, Vec<String>, Reach) {
    let Some(font) = swash::FontRef::from_index(data, index as usize) else {
        return (false, Vec::new(), Reach::of(None));
    };
    let reach = Reach::of(font.table(swash::tag_from_bytes(b"head")));
    let color = [b"CBDT", b"sbix", b"COLR"]
        .iter()
        .any(|tag| font.table(swash::tag_from_bytes(tag)).is_some());
    let name = |id| {
        font.localized_strings()
            .find_by_id(id, Some("en"))
            .or_else(|| font.localized_strings().find_by_id(id, None))
            .map(|name| name.chars().collect::<String>())
    };
    let names = [StringId::TypographicFamily, StringId::Family]
        .into_iter()
        .filter_map(name)
        .collect();
    (color, names, reach)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::raster::{GlyphKey, GlyphRasterizer, Representation};
    use crate::text::{TextBounds, TextStyle};

    /// `font`, a file of one font, whose table `head` says that its glyphs lie within `edges`: left,
    /// bottom, right, top.
    fn boxed(mut font: Vec<u8>, edges: [i16; 4]) -> Vec<u8> {
        let tables = usize::from(u16::from_be_bytes([font[4], font[5]]));
        let mut entries = (0..tables).map(|table| 12 + 16 * table);
        let head = entries.find(|&at| &font[at..at + 4] == b"head");
        let place = head.expect("a head") + 8;
        let bytes = font[place..place + 4].try_into().expect("four bytes");
        let head = u32::from_be_bytes(bytes) as usize;
        let edges = edges.map(i16::to_be_bytes);
        font[head + 36..head + 44].copy_from_slice(edges.as_flattened());
        font
    }

    /// Every glyph of the tests' faces draws within its face's reach: thin and black for Noto Sans,
    /// the only one whose weight varies; and each as if its box were empty, or told of narrow glyphs
    /// alone, as that of a wide glyph's thin face does.
    #[test]
    fn no_glyph_draws_past_its_face_s_reach() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts");
        let mut rasterizer = GlyphRasterizer::new();
        let mut drawn = 0;
        for entry in std::fs::read_dir(folder).expect("the tests' fonts") {
            let path = entry.expect("a file").path();
            if !path
                .extension()
                .is_some_and(|end| end == "ttf" || end == "otf")
            {
                continue;
            }
            let file = std::fs::read(&path).expect("readable");
            let empty = boxed(file.clone(), [0; 4]);
            let narrow = boxed(file.clone(), [0, 0, 1, 1]);
            for (file, weight) in [
                (&file, 100.0),
                (&file, 900.0),
                (&empty, 900.0),
                (&narrow, 900.0),
            ] {
                let mut fonts = Fonts::new();
                let names = fonts.register(file.clone()).expect("a font");
                let style = TextStyle {
                    fonts: names,
                    weight,
                    ..TextStyle::default()
                };
                fonts.lay_out("a", &style, 1.0, TextBounds::default());
                let face = fonts.face(FontId(0));
                let font = swash::FontRef::from_index(face.data.data(), face.index as usize)
                    .expect("a font");
                let glyphs = font.metrics(&[]).glyph_count;
                let advances = font.glyph_metrics(&face.coords).linear_scale(1.0);
                let representation = if face.color {
                    Representation::Color
                } else {
                    Representation::Coverage
                };
                const SIZE: f32 = 40.0;
                // A pixel more, which the edges of its outline cover in part.
                let within = |past: i32, reach: f32| past as f32 <= reach * SIZE + 1.0;
                for glyph in 0..glyphs {
                    let (key, _) =
                        GlyphKey::at(FontId(0), u32::from(glyph), SIZE, 0.0, representation);
                    let Some(image) = rasterizer.rasterize(&fonts, key) else {
                        continue;
                    };
                    drawn += 1;
                    let (width, height) = (image.width as i32, image.height as i32);
                    let reach = face.reach;
                    let right = reach.right_of(advances.advance_width(glyph));
                    assert!(
                        within(-image.left, reach.left)
                            && within(image.left + width, right)
                            && within(image.top, reach.up)
                            && within(height - image.top, reach.down),
                        "{}, glyph {glyph}: {} {} {width} {height} past {reach:?}",
                        path.display(),
                        image.left,
                        image.top
                    );
                }
            }
        }
        assert!(drawn > 1000, "{drawn} glyphs");
    }

    /// A text reaches as far as the advance of its last glyph asks, where the face's box is narrower.
    #[test]
    fn a_text_reaches_past_the_advance_of_its_last_glyph() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fonts/NotoColorEmoji.ttf"
        );
        let file = std::fs::read(path).expect("readable");
        let mut fonts = Fonts::new();
        let names = fonts.register(boxed(file, [0, 0, 1, 1])).expect("a font");
        let style = TextStyle {
            fonts: names,
            size: 100.0,
            ..TextStyle::default()
        };
        let layout = fonts.lay_out("🦊", &style, 1.0, TextBounds::default());
        let advance = layout.width();
        assert!(advance > 100.0, "wider than what a box gives: {advance}");
        let reach = layout.reach().expect("a glyph");
        assert!(reach.x + reach.width >= advance + 25.0, "{reach:?}");
    }

    /// A face that gives no box tells nothing of its glyphs: more room than any gets by default.
    #[test]
    fn a_face_without_a_box_reaches_two_ems_each_way() {
        let mut head = [0; 54];
        head[18..20].copy_from_slice(&1000_u16.to_be_bytes());
        for head in [None, Some(&head[..]), Some(&head[..20])] {
            let Reach {
                left,
                right,
                up,
                down,
            } = Reach::of(head);
            assert_eq!([left, right, up, down], [2.0; 4]);
        }
    }

    #[test]
    fn a_text_is_cut_into_pieces_by_writing_system_its_spaces_and_marks_with_them() {
        let text = "« Ελληνικά, 日本語 です。»";
        let pieces: Vec<(&str, Script)> = scripts(text)
            .into_iter()
            .map(|(range, script)| (&text[range], script))
            .collect();
        assert_eq!(
            pieces,
            [
                ("« Ελληνικά, ", Script::Greek),
                ("日本語 ", Script::Han),
                ("です。»", Script::Hiragana),
            ]
        );
        assert_eq!(scripts("…"), [(0..3, Script::Common)]);
    }
}
