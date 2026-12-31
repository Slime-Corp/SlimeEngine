//! What the readers of documents are tried on, by the tests of damaged files and by the fuzz targets
//! of `fuzz/`, which include it with `#[path]`: for each reader, the valid files that it starts from,
//! and a function that gives it any bytes, checks what it read, and tells whether it accepted them.

use slime_reflect::{Reflect, Registry};
use slime_serialize::{
    Composer, Document, Mode, encode, keep_comments, read, read_partial, write, write_partial,
};

/// A colour.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "test::Tint")]
struct Tint {
    r: f32,
    g: f32,
    b: f32,
}

/// How a lamp shines.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "test::Mode")]
enum Glow {
    Off,
    Steady { level: u8 },
    Flicker(f64, String),
}

/// A value of every kind that a document holds.
#[derive(Clone, Debug, PartialEq, Reflect)]
#[reflect(name = "test::Lamp")]
struct Lamp {
    name: String,
    #[reflect(range(min = 0.0, max = 100.0))]
    power: f32,
    tint: Tint,
    glows: Vec<Glow>,
    range: Option<f64>,
    lit: bool,
    count: i64,
    corners: [u16; 2],
}

const LAMP: &str = "test::Lamp";

fn registry() -> Registry {
    let mut registry = Registry::new();
    registry.register::<Lamp>();
    registry
}

fn lamp() -> Lamp {
    Lamp {
        name: "porch".to_owned(),
        power: 40.5,
        tint: Tint {
            r: 1.0,
            g: 0.8,
            b: 0.6,
        },
        glows: vec![
            Glow::Off,
            Glow::Steady { level: 3 },
            Glow::Flicker(0.5, "slow".to_owned()),
        ],
        range: Some(12.0),
        lit: true,
        count: -7,
        corners: [1, 65535],
    }
}

/// A lamp as the engine writes it, under a comment.
fn lamp_text() -> String {
    let text = write(&registry(), LAMP, &lamp().to_value()).expect("written");
    format!("# A lamp.\n{text}")
}

pub fn documents() -> Vec<Vec<u8>> {
    vec![lamp_text().into_bytes()]
}

/// A document as a text: a value read whole and in part, strictly and leniently, written back the
/// same, and its comments kept.
pub fn document(bytes: &[u8]) -> bool {
    let registry = registry();
    let text = String::from_utf8_lossy(bytes);
    for mode in [Mode::Strict, Mode::Lenient] {
        if let Ok(lamp) = read(&registry, LAMP, &text, mode) {
            let written = write(&registry, LAMP, &lamp.value).expect("what was read is written");
            let again = read(&registry, LAMP, &written, Mode::Strict).expect("and read again");
            assert_eq!(format!("{:?}", again.value), format!("{:?}", lamp.value));
        }
        if let Ok(part) = read_partial(&registry, LAMP, &text, mode) {
            let written = write_partial(&registry, LAMP, &part.value).expect("a part is written");
            let again = read_partial(&registry, LAMP, &written, Mode::Strict);
            let again = again.expect("and read again");
            assert_eq!(format!("{:?}", again.value), format!("{:?}", part.value));
        }
    }
    // Its comments kept, as the editor keeps a level's, whatever the text before,
    // and whatever the text that they are put back into.
    let lamp = lamp_text();
    let _ = keep_comments(&text, &lamp);
    let _ = keep_comments(&lamp, &text);
    read(&registry, LAMP, &text, Mode::Strict).is_ok()
}

/// A document of several values, as a save or a scene file is.
pub fn binary_documents() -> Vec<Vec<u8>> {
    let registry = registry();
    let mut composer = Composer::new(&registry);
    for place in ["porch", "gate"] {
        composer
            .put(&["lamps", place], LAMP, &lamp().to_value())
            .expect("put");
    }
    vec![encode(&composer.finish().expect("written")).expect("TOML")]
}

/// A document in the binary encoding, each of its values read, strictly and leniently.
pub fn binary_document(bytes: &[u8]) -> bool {
    let registry = registry();
    let mut accepted = false;
    for mode in [Mode::Strict, Mode::Lenient] {
        if let Ok(mut document) = Document::parse_binary(&registry, bytes, mode) {
            accepted = true;
            for place in document.keys(&["lamps"]) {
                let _ = document.read(&["lamps", &place], LAMP, None);
            }
            let _ = document.warnings();
        }
    }
    accepted
}
