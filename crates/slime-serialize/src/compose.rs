//! Documents of several values, each a value of a registered type at its place in the document:
//! what a world's documents and saves are. [`write`](crate::write) and [`read`](crate::read) write
//! and read a document of one value through them.

use std::cell::{Cell, OnceCell, RefCell};
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

use slime_reflect::{Path, Problem, ReflectError, Registry, Step, Value};

use crate::comments::keep_comments_moved;
use crate::document::{Failure, Reader, Writer};
use crate::error::{ReadError, ReadProblem};
use crate::{
    MAX_DEPTH, MAX_SIZE, MAX_VALUES, MAX_WARNINGS, Mode, References, binary, format, text,
};

/// The root's key of the version of the format.
const FORMAT: &str = "$format";
/// The root's key of the versions of the types past version 1.
const VERSIONS: &str = "$versions";
/// The root's key of a value that is not written as a table.
const VALUE: &str = "$value";
/// How many errors and warnings a document places in its text or its bytes. Each placement walks
/// the document along the path of what it places, and a text's line from the last placement on it,
/// or from its start: past these, an error or a warning says no place, so that a document that
/// holds many costs time in proportion with its size.
const PLACED: usize = 1000;

/// The most keys of a table that a lookup compares one after the other: up to them, an index costs
/// more than it saves.
const SCANNED: usize = 16;

/// Writes a document of several values, each a value of a registered type at its place: the keys
/// of the tables that lead to it from the root, made where missing. One `$versions` holds the
/// versions of the types of all of them. Putting a value costs a lookup per key of its place,
/// whatever how many the document holds.
///
/// ```
/// use slime_reflect::{Registry, Value};
/// use slime_serialize::Composer;
///
/// let mut registry = Registry::new();
/// registry.register::<f32>();
/// let mut composer = Composer::new(&registry);
/// composer.put(&["lamps", "porch"], "f32", &Value::F32(30.0)).expect("a number");
/// composer.put(&["lamps", "gate"], "f32", &Value::F32(12.0)).expect("a number");
/// assert_eq!(composer.finish().expect("small"), "lamps = { porch = 30.0, gate = 12.0 }\n");
/// ```
pub struct Composer<'a> {
    writer: Writer<'a>,
    /// The versions of the types past version 1 that the top of the document says.
    versions: BTreeMap<String, u32>,
    root: Vec<(String, Value)>,
    /// Each place that holds something, by its keys from the root: where it is in its table, and
    /// whether it is a table that the composer made to lead to a value, which a value can go into.
    places: HashMap<Vec<String>, (usize, bool)>,
    /// The versions that each table holds of its own, by the table's keys from the root
    /// ([`Composer::versions_at`]).
    held_versions: HashMap<Vec<String>, HeldVersions>,
    /// The tables whose tables each go under a header of their own ([`Composer::with_headers`]).
    headed: Vec<Vec<String>>,
}

/// The versions of the types of the values put within a table, which holds them itself.
struct HeldVersions {
    /// The key that they go under.
    key: String,
    /// Where they go in the table, once they are known: before what is put in it after them.
    index: usize,
    versions: BTreeMap<String, u32>,
}

impl<'a> Composer<'a> {
    /// A document that holds nothing yet, of values of the types of `registry`.
    pub fn new(registry: &'a Registry) -> Self {
        Self {
            writer: Writer {
                registry,
                references: None,
                transient: true,
                versions: BTreeMap::new(),
                partial: false,
                defaults: true,
            },
            versions: BTreeMap::new(),
            root: Vec::new(),
            places: HashMap::new(),
            held_versions: HashMap::new(),
            headed: Vec::new(),
        }
    }

    /// Names the entities that values refer to as `references` does, rather than refuse them.
    #[must_use]
    pub fn naming(mut self, references: &'a dyn References) -> Self {
        self.writer.references = Some(references);
        self
    }

    /// Leaves out the fields marked transient, as a save does: a reader gives them their defaults.
    #[must_use]
    pub fn without_transient(mut self) -> Self {
        self.writer.transient = false;
        self
    }

    /// Leaves out the fields of whole values that hold their defaults, as a scene file does: a reader
    /// gives them their defaults again. The fields of parts are written, as they say what changed.
    #[must_use]
    pub fn without_defaults(mut self) -> Self {
        self.writer.defaults = false;
        self
    }

    /// Writes each table that the table at `place` holds under a header of its own, however small:
    /// one that grows then changes the lines of no other, as the entities of a scene file must
    /// ([`format`](mod@crate::format)).
    #[must_use]
    pub fn with_headers(mut self, place: &[&str]) -> Self {
        self.headed
            .push(place.iter().map(|&key| key.to_owned()).collect());
        self
    }

    /// Holds the versions of the types of the values put within the table at `holder`, from now on,
    /// in that table, under `key`, rather than at the top of the document: at the place that they
    /// have in it now, or nowhere if every type stays at version 1. A reader is told the same
    /// ([`Document::versions_at`]). What the table holds can then move to another document, or be
    /// merged into one, without a version that the other gives its types.
    ///
    /// ```
    /// use slime_reflect::{Path, Reflect, Registry, Value};
    /// use slime_serialize::{Composer, Document, Mode};
    ///
    /// /// A door, whose opening was in degrees at version 1.
    /// #[derive(Reflect)]
    /// #[reflect(name = "Door", version = 2, upgrade = upgrade)]
    /// struct Door {
    ///     opening: f32,
    /// }
    ///
    /// fn upgrade(_from: u32, mut value: Value, _partial: bool) -> Result<Value, String> {
    ///     if let Some(Value::F64(opening)) = value.get_mut(&Path::default().field("opening")) {
    ///         *opening = opening.to_radians();
    ///     }
    ///     Ok(value)
    /// }
    ///
    /// let mut registry = Registry::new();
    /// registry.register::<Door>();
    /// let mut composer = Composer::new(&registry);
    /// composer.versions_at(&["gate"], "versions").expect("a table");
    /// let door = Door { opening: 1.5 }.to_value();
    /// composer.put(&["gate", "door"], "Door", &door).expect("a door");
    /// let text = composer.finish().expect("small");
    /// assert_eq!(text, "[gate]\nversions = { Door = 2 }\ndoor = { opening = 1.5 }\n");
    ///
    /// let mut document = Document::parse(&registry, &text, Mode::Strict).expect("TOML");
    /// document.versions_at(&["gate"], "versions").expect("versions");
    /// let read = document.read(&["gate", "door"], "Door", None).expect("a door");
    /// assert_eq!(read, Some(door));
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Composer::table`], for `holder`; and when it holds something under `key` already, or its
    /// versions under another.
    pub fn versions_at(&mut self, holder: &[&str], key: &str) -> Result<(), ReflectError> {
        let Some(&first) = holder.first() else {
            return Err(occupied(holder));
        };
        not_reserved(first)?;
        let (keys, table) =
            table_at(&mut self.root, &mut self.places, holder).ok_or_else(|| occupied(holder))?;
        let index = table.len();
        let mut place = keys.clone();
        place.push(key.to_owned());
        if self.held_versions.contains_key(&keys) || self.places.contains_key(&place) {
            return Err(occupied(&[holder, &[key]].concat()));
        }
        // No value goes there but the versions, which `finish` puts there, if there are any.
        self.places.insert(place, (index, false));
        self.held_versions.insert(
            keys,
            HeldVersions {
                key: key.to_owned(),
                index,
                versions: BTreeMap::new(),
            },
        );
        Ok(())
    }

    /// Puts `value`, a whole value of the type named `ty`, at `place`, as [`write`](crate::write)
    /// writes it; at the root, for an empty `place`.
    ///
    /// # Errors
    ///
    /// As [`write`](crate::write), the path of the part at fault from the root; when `place` goes
    /// through a value put, or holds one already; and when its first key starts with `$`, which the
    /// format keeps for itself.
    pub fn put(&mut self, place: &[&str], ty: &str, value: &Value) -> Result<(), ReflectError> {
        self.put_value(place, ty, value, false)
    }

    /// Puts `value`, a part of a value of the type named `ty`, at `place`, as
    /// [`write_partial`](crate::write_partial) writes it.
    ///
    /// # Errors
    ///
    /// As [`Composer::put`].
    pub fn put_part(
        &mut self,
        place: &[&str],
        ty: &str,
        value: &Value,
    ) -> Result<(), ReflectError> {
        self.put_value(place, ty, value, true)
    }

    /// Makes the tables that lead to `place`, and `place`, a table that holds nothing yet, where
    /// missing, as a scene file's entity that holds nothing needs: the values put at places within
    /// it go into it.
    ///
    /// # Errors
    ///
    /// When `place` is empty, holds a value put, or goes through one, or when its first key starts
    /// with `$`.
    pub fn table(&mut self, place: &[&str]) -> Result<(), ReflectError> {
        let Some(&first) = place.first() else {
            return Err(occupied(place));
        };
        not_reserved(first)?;
        table_at(&mut self.root, &mut self.places, place).ok_or_else(|| occupied(place))?;
        Ok(())
    }

    fn put_value(
        &mut self,
        place: &[&str],
        ty: &str,
        value: &Value,
        partial: bool,
    ) -> Result<(), ReflectError> {
        let within = |error: ReflectError| {
            place.iter().rev().fold(error, |error, key| {
                error.within(Step::Field((*key).to_owned()))
            })
        };
        self.writer.partial = partial;
        let document = self
            .writer
            .value(ty, value, &Path::default(), None)
            .map_err(within)?;
        if !self.writer.versions.is_empty() {
            let keys: Vec<String> = place.iter().map(|&key| key.to_owned()).collect();
            let holder = (1..keys.len())
                .rev()
                .find(|&length| self.held_versions.contains_key(&keys[..length]));
            let held = holder.and_then(|length| self.held_versions.get_mut(&keys[..length]));
            held.map_or(&mut self.versions, |held| &mut held.versions)
                .append(&mut self.writer.versions);
        }
        let occupied = || occupied(place);
        let Some((last, parents)) = place.split_last() else {
            if !self.root.is_empty() {
                return Err(occupied());
            }
            match document {
                Value::Struct(fields) => {
                    for (key, _) in &fields {
                        not_reserved(key)?;
                    }
                    self.root = fields;
                }
                other => self.root.push((VALUE.to_owned(), other)),
            }
            for (index, (key, _)) in self.root.iter().enumerate() {
                self.places.insert(vec![key.clone()], (index, false));
            }
            return Ok(());
        };
        not_reserved(place[0])?;
        let (mut keys, table) =
            table_at(&mut self.root, &mut self.places, parents).ok_or_else(occupied)?;
        keys.push((*last).to_owned());
        if self.places.contains_key(&keys) {
            return Err(occupied());
        }
        table.push(((*last).to_owned(), document));
        self.places.insert(keys, (table.len() - 1, false));
        Ok(())
    }

    /// The document's text: `$versions` first, if a type past version 1 is in it, then the values in
    /// the order they were put.
    ///
    /// # Errors
    ///
    /// When the text would be larger than [`MAX_SIZE`], hold more than [`MAX_VALUES`] values, or
    /// nest deeper than [`MAX_DEPTH`], which a reader refuses: what is written can be read.
    pub fn finish(mut self) -> Result<String, ReflectError> {
        // The innermost first: versions put in a table move the places in it alone.
        let mut held: Vec<_> = self
            .held_versions
            .into_iter()
            .filter(|(_, held)| !held.versions.is_empty())
            .collect();
        held.sort_by_key(|(holder, _)| Reverse(holder.len()));
        for (holder, held) in held {
            let mut table = &mut self.root;
            for length in 1..=holder.len() {
                let (index, _) = self.places[&holder[..length]];
                let Value::Struct(inner) = &mut table[index].1 else {
                    unreachable!("the holder is a table that the composer made");
                };
                table = inner;
            }
            table.insert(held.index, (held.key, versions_table(held.versions)));
        }
        let mut root = Vec::new();
        if !self.versions.is_empty() {
            root.push((VERSIONS.to_owned(), versions_table(self.versions)));
        }
        root.extend(self.root);
        let depth = 1 + root
            .iter()
            .map(|(_, value)| depth(value))
            .max()
            .unwrap_or(0);
        if depth > MAX_DEPTH {
            return Err(ReflectError::new(Problem::Invalid(format!(
                "the document would nest {depth} levels deep, past the {MAX_DEPTH} that a reader reads"
            ))));
        }
        let text = text::print(&root, &self.headed);
        if text.len() > MAX_SIZE {
            return Err(ReflectError::new(Problem::Invalid(format!(
                "the document would be {} bytes, past the {MAX_SIZE} that a reader reads",
                text.len()
            ))));
        }
        let values = counted_values(&text);
        if values > MAX_VALUES {
            return Err(ReflectError::new(Problem::Invalid(format!(
                "the document would hold {values} values, as a reader counts them, past the \
                 {MAX_VALUES} that it reads"
            ))));
        }
        Ok(text)
    }
}

/// What a table holds, by its keys, in their order.
type Fields = Vec<(String, Value)>;

/// The table of `root` that the keys `place` lead to, and `place` as `places` knows it
/// ([`Composer::places`]), the tables made where missing; `None` when a value is put on the way.
fn table_at<'t>(
    root: &'t mut Fields,
    places: &mut HashMap<Vec<String>, (usize, bool)>,
    place: &[&str],
) -> Option<(Vec<String>, &'t mut Fields)> {
    let mut table = root;
    // Room for the key of what goes in the table.
    let mut keys = Vec::with_capacity(place.len() + 1);
    for key in place {
        keys.push((*key).to_owned());
        let index = match places.get(&keys) {
            Some(&(index, true)) => index,
            Some(&(_, false)) => return None,
            None => {
                table.push(((*key).to_owned(), Value::Struct(Vec::new())));
                places.insert(keys.clone(), (table.len() - 1, true));
                table.len() - 1
            }
        };
        table = match &mut table[index].1 {
            Value::Struct(inner) => inner,
            _ => return None,
        };
    }
    Some((keys, table))
}

/// The error of a value put at `place`, which holds one already, or goes through one.
fn occupied(place: &[&str]) -> ReflectError {
    place.iter().rev().fold(
        ReflectError::new(Problem::Invalid(
            "the place holds a value already, or goes through one".to_owned(),
        )),
        |error, key| error.within(Step::Field((*key).to_owned())),
    )
}

/// The table that a document says `versions` in.
fn versions_table(versions: BTreeMap<String, u32>) -> Value {
    Value::Struct(
        versions
            .into_iter()
            .map(|(name, version)| (name, Value::Int(i64::from(version))))
            .collect(),
    )
}

/// Refuses `key`, one of the root's, if a reader keeps it for the format: those that start with `$`.
fn not_reserved(key: &str) -> Result<(), ReflectError> {
    if !key.starts_with('$') {
        return Ok(());
    }
    Err(ReflectError::new(Problem::Invalid(
        "the keys of a document's root that start with `$` are the format's".to_owned(),
    ))
    .within(Step::Field(key.to_owned())))
}

/// `text`, a document of an earlier layout of the program that reads it, brought to its layout now;
/// `None` once `upgrade` says so, for one that is of it already, which is not written again: its root's
/// fields, `$format` and `$versions` among them, as `upgrade` gives them back, which takes and gives values as [`Document::upgrade`] says, written as a [`Composer`] writes them, the
/// tables that a table of `headed` holds each under a header of its own
/// ([`Composer::with_headers`]). The comments of `text` are kept
/// ([`keep_comments`](crate::keep_comments)), each where `moved` says that the place it went with is
/// now, both named by their keys from the root. No type is needed: the values are left as they are,
/// but for the digits of a float, written the shortest way that reads back the same.
///
/// ```
/// use slime_reflect::Value;
/// use slime_serialize::upgrade_text;
///
/// let porch = "# By the door.\nporch = 30.0\n";
/// let text = upgrade_text(
///     porch,
///     &[],
///     |fields| Ok(Some(vec![("lamps".to_owned(), Value::Struct(fields))])),
///     |keys| [&["lamps".to_owned()], keys].concat(),
/// );
/// let text = text.expect("TOML").expect("upgraded");
/// assert_eq!(text, "# By the door.\nlamps = { porch = 30.0 }\n");
/// ```
///
/// # Errors
///
/// As [`Document::parse`] of a text too large, of too many values, too deep or not TOML; the problem
/// that `upgrade` returns, at the document's root; and a problem there when what is written would
/// not be read, or would not read back as what `upgrade` gave.
pub fn upgrade_text(
    text: &str,
    headed: &[&[&str]],
    upgrade: impl FnOnce(Vec<(String, Value)>) -> Result<Option<Vec<(String, Value)>>, Problem>,
    moved: impl Fn(&[String]) -> Vec<String>,
) -> Result<Option<String>, ReadError> {
    let refused = |problem| ReadError::new(None, Path::default(), ReadProblem::Value(problem));
    let headed: Vec<Vec<String>> = headed
        .iter()
        .map(|place| place.iter().map(|&key| key.to_owned()).collect())
        .collect();
    let Some(root) = upgrade(parsed(text)?.root).map_err(refused)? else {
        return Ok(None);
    };
    let written = keep_comments_moved(text, &text::print(&root, &headed), moved);
    if !same_document(&Value::Struct(parsed(&written)?.root), &Value::Struct(root)) {
        return Err(refused(Problem::Invalid(
            "written in its layout now, the document would not read back the same".to_owned(),
        )));
    }
    Ok(Some(written))
}

/// Whether `a` and `b` are one document's values: tables of the same keys and values, their tables in
/// the same order; the numbers and texts beside them, which a writer puts first, in any order.
fn same_document(a: &Value, b: &Value) -> bool {
    let (Value::Struct(a), Value::Struct(b)) = (a, b) else {
        return match (a, b) {
            (Value::List(a), Value::List(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_document(a, b))
            }
            _ => a.same(b),
        };
    };
    fn tables(fields: &[(String, Value)]) -> impl Iterator<Item = &String> {
        fields
            .iter()
            .filter(|(_, value)| matches!(value, Value::Struct(_)))
            .map(|(key, _)| key)
    }
    let others: HashMap<&String, &Value> = b.iter().map(|(key, value)| (key, value)).collect();
    a.len() == b.len()
        && tables(a).eq(tables(b))
        && a.iter().all(|(key, value)| {
            others
                .get(key)
                .is_some_and(|other| same_document(value, other))
        })
}

/// How deep `value` nests, as a reader counts it: 1 for a value that holds no other, one more for
/// each table or array that holds it.
fn depth(value: &Value) -> usize {
    match value {
        Value::Struct(fields) => {
            1 + fields
                .iter()
                .map(|(_, field)| depth(field))
                .max()
                .unwrap_or(0)
        }
        Value::List(elements) => 1 + elements.iter().map(depth).max().unwrap_or(0),
        _ => 1,
    }
}

/// What a document was read from, which places its errors.
enum Source<'a> {
    /// A text, and the parser's document, which knows where each part lies in it.
    Text {
        text: &'a str,
        parsed: Box<toml_edit::Document<&'a str>>,
        /// The offsets of the text's line breaks, found when the first error is placed, so that
        /// placing many costs the text once.
        breaks: OnceCell<Vec<usize>>,
        /// The last offset placed, its line and its column, from which the next placement on the
        /// same line, further on, counts its column: errors come mostly in the text's order.
        last: Cell<Option<(usize, usize, usize)>>,
    },
    /// The engine's binary encoding, and what places parts in it, made when the first error is
    /// placed: `None` inside for bytes that a reading would refuse.
    Binary {
        bytes: &'a [u8],
        locator: OnceCell<Option<binary::Locator<'a>>>,
    },
}

/// Reads a document of several values, one place at a time, each as the value of a registered type
/// that the reader names, at its type's version now: what [`Composer`] writes.
pub struct Document<'a> {
    registry: &'a Registry,
    source: Source<'a>,
    root: Vec<(String, Value)>,
    /// The versions of the types that the document says at its top, by the names it gives them.
    versions: HashMap<String, u32>,
    /// Whether it says some at its top, of types that the registry does not hold included.
    says_versions: bool,
    /// Those that its tables say of what they hold, by the tables' keys from the root
    /// ([`Document::versions_at`]).
    held_versions: VersionsWithin,
    mode: Mode,
    /// The first [`MAX_WARNINGS`] warnings.
    warnings: Vec<ReadError>,
    /// How many warnings came past [`MAX_WARNINGS`], counted rather than kept.
    left_out: usize,
    /// How many errors and warnings were placed, up to [`PLACED`].
    placed: Cell<usize>,
    /// The place of each key of each table of more than [`SCANNED`] that a lookup went through, by
    /// the keys that lead to the table.
    index: RefCell<HashMap<Vec<String>, HashMap<String, usize>>>,
    /// Whether the document's values were brought to a later layout ([`Document::upgrade`]),
    /// which places its errors nowhere.
    upgraded: bool,
}

/// The versions that a table of a document says of the types of its values, and those that the tables
/// within it say ([`Document::versions_at`]): a value finds its own along its path, at the cost of
/// a lookup per table that leads to one that says some.
#[derive(Default)]
struct VersionsWithin {
    /// `None` for a table that says none of its own.
    versions: Option<HashMap<String, u32>>,
    tables: HashMap<String, VersionsWithin>,
}

impl<'a> Document<'a> {
    /// Parses `text`, a document of values of the types of `registry`, read in `mode`: its format's
    /// version and its types' versions are checked here, its values as they are read.
    ///
    /// # Errors
    ///
    /// As [`read`](crate::read): a text too large, of too many values, too deep or not TOML, a
    /// later version of the
    /// format or of a type, a type that the registry does not hold under `$versions` in
    /// [`Mode::Strict`].
    pub fn parse(registry: &'a Registry, text: &'a str, mode: Mode) -> Result<Self, ReadError> {
        let text::Parsed { document, root } = parsed(text)?;
        Self::checked(
            registry,
            Source::Text {
                text,
                parsed: Box::new(document),
                breaks: OnceCell::new(),
                last: Cell::new(None),
            },
            root,
            mode,
        )
    }

    /// Reads `bytes`, a document in the engine's binary encoding of values of the types of `registry`,
    /// in `mode`, as [`Document::parse`] reads a text: the same document reads to the same values.
    /// What [`encode`](crate::encode) writes, of a text, or of the text that a [`Composer`] writes.
    ///
    /// Measured in a release build on the owner's machine, on a document of 543 entities, the zone's
    /// count of nodes, each with a name and a struct of three fields, one in ten with a struct of 26
    /// fields of every kind: its 53 kB are decoded in 0.7 ms, where its text, 143 kB, is parsed in
    /// 4.2 ms; reading every value then takes 7 ms more, from either. The first thousand errors and
    /// warnings that the document places are placed along their paths, the strings read once and
    /// each table or array walked through once, its entries kept; those after say no place.
    ///
    /// # Errors
    ///
    /// As [`Document::parse`], but for bytes that are not the binary encoding of a document, or of a
    /// later version of it, where a text would not be TOML; errors name the byte, from 0, where a
    /// text's name the line and the column ([`ReadError::byte`]). It never panics.
    pub fn parse_binary(
        registry: &'a Registry,
        bytes: &'a [u8],
        mode: Mode,
    ) -> Result<Self, ReadError> {
        if bytes.len() > MAX_SIZE {
            return Err(too_large(bytes.len()));
        }
        let root = binary::decode(bytes)
            .map_err(|(at, path, problem)| ReadError::at_byte(at, path, problem))?;
        Self::checked(
            registry,
            Source::Binary {
                bytes,
                locator: OnceCell::new(),
            },
            root,
            mode,
        )
    }

    /// The document read from `source`, whose root table holds `root`, its format's version and its
    /// types' versions checked.
    fn checked(
        registry: &'a Registry,
        source: Source<'a>,
        root: Vec<(String, Value)>,
        mode: Mode,
    ) -> Result<Self, ReadError> {
        let mut read = Self {
            registry,
            source,
            root,
            versions: HashMap::new(),
            says_versions: false,
            held_versions: VersionsWithin::default(),
            mode,
            warnings: Vec::new(),
            left_out: 0,
            placed: Cell::new(0),
            index: RefCell::default(),
            upgraded: false,
        };
        read.format()?;
        read.versions()?;
        Ok(read)
    }

    /// Checks `$format`, and takes it out of the root.
    fn format(&mut self) -> Result<(), ReadError> {
        let Some(found) = take(&mut self.root, FORMAT) else {
            return Ok(());
        };
        let problem = match found {
            Value::Int(version) if (1..=i64::from(format::VERSION)).contains(&version) => {
                return Ok(());
            }
            Value::Int(version) if version > i64::from(format::VERSION) => {
                ReadProblem::NewerFormat {
                    found: version,
                    known: format::VERSION,
                }
            }
            _ => ReadProblem::Value(Problem::Invalid(
                "the format's version is an integer from 1".to_owned(),
            )),
        };
        Err(self.locate(Failure {
            path: Path::default(),
            at: Path::default().field(FORMAT),
            problem,
        }))
    }

    /// Reads `$versions`, and takes it out of the root.
    fn versions(&mut self) -> Result<(), ReadError> {
        if let Some(table) = take(&mut self.root, VERSIONS) {
            self.says_versions = !matches!(&table, Value::Struct(types) if types.is_empty());
            self.versions = self.read_versions(table, &Path::default().field(VERSIONS))?;
        }
        Ok(())
    }

    /// Whether the document says types' versions at its top, under `$versions`, rather than in its
    /// tables ([`Document::versions_at`]).
    pub fn has_versions(&self) -> bool {
        self.says_versions
    }

    /// Reads the versions of the types of the values within the table at `holder` that it says
    /// under `key`, as [`Composer::versions_at`] writes them: the values within it are read with
    /// them from now on, a type that they leave out at version 1, whatever the document says at its
    /// top.
    ///
    /// # Errors
    ///
    /// What [`Document::parse`] refuses of the versions at a document's top.
    pub fn versions_at(&mut self, holder: &[&str], key: &str) -> Result<(), ReadError> {
        let mut place = holder.to_vec();
        place.push(key);
        let versions = match self.at(&place).cloned() {
            Some(table) => {
                let at = place.iter().fold(Path::default(), |at, key| at.field(*key));
                self.read_versions(table, &at)?
            }
            None => HashMap::new(),
        };
        let held = holder.iter().fold(&mut self.held_versions, |held, &key| {
            held.tables.entry(key.to_owned()).or_default()
        });
        held.versions = Some(versions);
        Ok(())
    }

    /// The versions that `table`, at `at` in the document, says of types, by the names that it gives
    /// them.
    fn read_versions(
        &mut self,
        table: Value,
        at: &Path,
    ) -> Result<HashMap<String, u32>, ReadError> {
        let Value::Struct(entries) = table else {
            return Err(self.locate(Failure {
                path: Path::default(),
                at: at.clone(),
                problem: ReadProblem::Value(Problem::Invalid(
                    "the types' versions are a table".to_owned(),
                )),
            }));
        };
        let mut versions = HashMap::new();
        // The name that the document gives each type, which may have several.
        let mut said: HashMap<String, String> = HashMap::new();
        for (name, version) in entries {
            let at = at.clone().field(name.clone());
            let fail = |problem| Failure {
                path: Path::default(),
                at: at.clone(),
                problem: ReadProblem::Value(problem),
            };
            let Value::Int(version) = version else {
                return Err(self.locate(fail(Problem::Invalid(format!(
                    "the version of `{name}` is not an integer"
                )))));
            };
            let Some(registration) = self.registry.get(&name) else {
                let unknown = self.locate(fail(Problem::NotRegistered(name)));
                match self.mode {
                    Mode::Strict => return Err(unknown),
                    Mode::Lenient => {
                        self.warn(unknown);
                        continue;
                    }
                }
            };
            let known = registration.info().version;
            let version = match u32::try_from(version) {
                Ok(version) if version >= 1 => version,
                Err(_) if version > 0 => {
                    return Err(self.locate(fail(Problem::Invalid(format!(
                        "the version of `{name}` is {version}, past any version a type has"
                    )))));
                }
                _ => {
                    return Err(self.locate(fail(Problem::Invalid(format!(
                        "the version of `{name}` is {version}: versions start at 1"
                    )))));
                }
            };
            if version > known {
                return Err(self.locate(fail(Problem::NewerVersion {
                    found: version,
                    known,
                })));
            }
            if let Some(other) = said.insert(registration.info().name.clone(), name.clone()) {
                return Err(self.locate(fail(Problem::Invalid(format!(
                    "`{name}` and `{other}` are one type, whose version is said twice"
                )))));
            }
            versions.insert(name, version);
        }
        Ok(versions)
    }

    /// The keys of the table at `place`, in the document's order: the root's, but `$format` and
    /// `$versions`, for an empty `place`; none where it holds no table.
    pub fn keys(&self, place: &[&str]) -> Vec<String> {
        let fields = if place.is_empty() {
            &self.root
        } else {
            match self.at(place) {
                Some(Value::Struct(fields)) => fields,
                _ => return Vec::new(),
            }
        };
        fields.iter().map(|(name, _)| name.clone()).collect()
    }

    /// Replaces the document's values by what `upgrade` makes of them: how a reader that reads the
    /// layout of its documents itself, such as a world reading a save, brings a document of an
    /// earlier layout to its own before reading it, one layout at a time. `upgrade` is given the
    /// root's fields as the document holds them, `$format` and `$versions` taken out; the types'
    /// versions that the document says still apply to what it gives back. It gives them back as a
    /// parsed text holds them, each key once: tables as [`Value::Struct`], arrays as
    /// [`Value::List`], integers as [`Value::Int`], floats as [`Value::F64`], strings and booleans
    /// as [`Value::Text`] and [`Value::Bool`]; a reading refuses another kind, a `Value::UInt` read
    /// as a `u64` among them. Errors and warnings placed afterwards name their path alone, no line
    /// or byte: a part that the upgrade moved has no place in what was read, and another part of it
    /// may hold the same path; those placed before keep their place.
    ///
    /// ```
    /// use slime_reflect::{Registry, Value};
    /// use slime_serialize::{Document, Mode};
    ///
    /// let mut registry = Registry::new();
    /// registry.register::<f32>();
    /// // Layout 1 wrote the porch's lamp as `porch`; the reader's layout writes it under `lamps`.
    /// let mut document =
    ///     Document::parse(&registry, "porch = 30.0\n", Mode::Strict).expect("TOML");
    /// document
    ///     .upgrade(|fields| {
    ///         Ok(vec![("lamps".to_owned(), Value::Struct(fields))])
    ///     })
    ///     .expect("upgraded");
    /// let porch = document.read(&["lamps", "porch"], "f32", None).expect("a number");
    /// assert_eq!(porch, Some(Value::F32(30.0)));
    /// ```
    ///
    /// # Errors
    ///
    /// The problem that `upgrade` returns, at the document's root; the document then holds nothing.
    pub fn upgrade(
        &mut self,
        upgrade: impl FnOnce(Vec<(String, Value)>) -> Result<Vec<(String, Value)>, Problem>,
    ) -> Result<(), ReadError> {
        self.upgraded = true;
        self.index.get_mut().clear();
        let root = std::mem::take(&mut self.root);
        self.root = upgrade(root).map_err(|problem| self.error_at(&[], problem))?;
        Ok(())
    }

    /// Whether the document holds a table at `place`: the root, for an empty `place`.
    pub fn is_table(&self, place: &[&str]) -> bool {
        place.is_empty() || matches!(self.at(place), Some(Value::Struct(_)))
    }

    /// The error `problem` at `place`, placed in the text as a reading places its own: at the key
    /// of a field unknown or given twice, at the value otherwise. It tells what a program that reads
    /// a document's layout itself, such as a world reading a scene file, finds wrong with it.
    pub fn error_at(&self, place: &[&str], problem: Problem) -> ReadError {
        let at = place.iter().fold(Path::default(), |at, key| at.field(*key));
        self.locate(Failure {
            path: at.clone(),
            at,
            problem: ReadProblem::Value(problem),
        })
    }

    /// Reads the whole value of the type named `ty` at `place`, as [`read`](crate::read) reads it,
    /// the entities that it refers to named as `references` names them; `None` where the document
    /// holds nothing.
    ///
    /// # Errors
    ///
    /// As [`read`](crate::read), the path of the part at fault from the root.
    pub fn read(
        &mut self,
        place: &[&str],
        ty: &str,
        references: Option<&dyn References>,
    ) -> Result<Option<Value>, ReadError> {
        self.read_value(place, ty, references, false)
    }

    /// Reads a part of a value of the type named `ty` at `place`, as
    /// [`read_partial`](crate::read_partial) reads it; `None` where the document holds nothing.
    ///
    /// # Errors
    ///
    /// As [`Document::read`], but for missing fields.
    pub fn read_part(
        &mut self,
        place: &[&str],
        ty: &str,
        references: Option<&dyn References>,
    ) -> Result<Option<Value>, ReadError> {
        self.read_value(place, ty, references, true)
    }

    fn read_value(
        &mut self,
        place: &[&str],
        ty: &str,
        references: Option<&dyn References>,
        partial: bool,
    ) -> Result<Option<Value>, ReadError> {
        let Some(document) = self.at(place).cloned() else {
            return Ok(None);
        };
        let at = place.iter().fold(Path::default(), |at, key| at.field(*key));
        self.value_at(document, at.clone(), at, ty, references, partial)
            .map(Some)
    }

    /// Reads the value of the type named `ty` that the whole document holds, as [`read`](crate::read)
    /// does: its root table, or its `$value`.
    pub(crate) fn root(&mut self, ty: &str, partial: bool) -> Result<Value, ReadError> {
        let mut root = std::mem::take(&mut self.root);
        self.index.get_mut().clear();
        let (document, at) = match take(&mut root, VALUE) {
            Some(value) => {
                if let Some((key, _)) = root.first() {
                    return Err(self.locate(Failure {
                        path: Path::default(),
                        at: Path::default().field(key.clone()),
                        problem: ReadProblem::Value(Problem::Invalid(format!(
                            "`{key}` beside `{VALUE}`, which is the whole value"
                        ))),
                    }));
                }
                (value, Path::default().field(VALUE))
            }
            None => (Value::Struct(root), Path::default()),
        };
        self.value_at(document, at, Path::default(), ty, None, partial)
    }

    /// The value of `ty` that `document`, at `at` in the document, holds, at `path` in what is read.
    fn value_at(
        &mut self,
        document: Value,
        at: Path,
        path: Path,
        ty: &str,
        references: Option<&dyn References>,
        partial: bool,
    ) -> Result<Value, ReadError> {
        let mut reader = Reader {
            registry: self.registry,
            references,
            versions: self.versions_of(&at),
            mode: self.mode,
            partial,
            warnings: Vec::new(),
        };
        let read = reader.value(ty, document, &path, &at, None);
        for warning in reader.warnings {
            if self.warnings.len() < MAX_WARNINGS {
                let warning = self.locate(warning);
                self.warnings.push(warning);
            } else {
                self.left_out += 1;
            }
        }
        read.map_err(|failure| self.locate(failure))
    }

    /// The versions of the types of the value at `at`: those that the innermost table that holds it
    /// says, if one does, those at the document's top otherwise.
    fn versions_of(&self, at: &Path) -> &HashMap<String, u32> {
        let mut held = &self.held_versions;
        let mut versions = held.versions.as_ref();
        for step in at.steps() {
            let Step::Field(key) = step else { break };
            let Some(inner) = held.tables.get(key) else {
                break;
            };
            held = inner;
            versions = held.versions.as_ref().or(versions);
        }
        versions.unwrap_or(&self.versions)
    }

    /// Adds `warning` to what the document warns of ([`Document::warnings`]), as a reader that
    /// reads the document's layout itself, such as a world reading a save, finds what it leaves out
    /// ([`Document::error_at`]).
    pub fn warn(&mut self, warning: ReadError) {
        if self.warnings.len() < MAX_WARNINGS {
            self.warnings.push(warning);
        } else {
            self.left_out += 1;
        }
    }

    /// What a lenient reading left out so far, taken out of the document: the first
    /// [`MAX_WARNINGS`], then, if more came, one that counts them ([`ReadProblem::MoreLeftOut`]).
    pub fn warnings(&mut self) -> Vec<ReadError> {
        let mut warnings = std::mem::take(&mut self.warnings);
        if self.left_out > 0 {
            let more = ReadProblem::MoreLeftOut(std::mem::take(&mut self.left_out));
            warnings.push(ReadError::new(None, Path::default(), more));
        }
        warnings
    }

    /// The document's value at `place`, if it holds one: a lookup per key, the keys of each table of
    /// more than [`SCANNED`] found once, the first time a place goes through it.
    fn at(&self, place: &[&str]) -> Option<&Value> {
        let mut index = self.index.borrow_mut();
        let mut find = |table: &[&str], fields: &[(String, Value)], key: &str| {
            if fields.len() <= SCANNED {
                return fields.iter().position(|(name, _)| name == key);
            }
            let table = table.iter().map(|&key| key.to_owned()).collect();
            let keys = index.entry(table).or_insert_with(|| {
                fields
                    .iter()
                    .enumerate()
                    .map(|(position, (name, _))| (name.clone(), position))
                    .collect()
            });
            keys.get(key).copied()
        };
        let mut fields = &self.root;
        let (last, parents) = place.split_last()?;
        for (depth, key) in parents.iter().enumerate() {
            match find(&place[..depth], fields, key).map(|position| &fields[position].1) {
                Some(Value::Struct(inner)) => fields = inner,
                _ => return None,
            }
        }
        find(parents, fields, last).map(|position| &fields[position].1)
    }

    /// The error that `failure` makes, placed in the text: at the key of a field unknown or given
    /// twice, at the value otherwise; nowhere once [`PLACED`] were.
    fn locate(&self, failure: Failure) -> ReadError {
        let at_key = matches!(
            failure.problem,
            ReadProblem::Value(Problem::UnknownField { .. } | Problem::DuplicateField(_))
        );
        if self.upgraded || self.placed.get() >= PLACED {
            return ReadError::new(None, failure.path, failure.problem);
        }
        self.placed.set(self.placed.get() + 1);
        match &self.source {
            Source::Text {
                text,
                parsed,
                breaks,
                last,
            } => {
                let span = text::locate(parsed, &failure.at, at_key);
                let breaks = breaks.get_or_init(|| line_breaks(text));
                let place = span.map(|span| {
                    let (offset, line, column) =
                        position_after(text, breaks, span.start, last.get());
                    last.set(Some((offset, line, column)));
                    (line + 1, column)
                });
                ReadError::new(place, failure.path, failure.problem)
            }
            Source::Binary { bytes, locator } => ReadError::at_byte(
                locator
                    .get_or_init(|| binary::Locator::new(bytes))
                    .as_ref()
                    .and_then(|locator| locator.locate(&failure.at, at_key))
                    .unwrap_or(0),
                failure.path,
                failure.problem,
            ),
        }
    }
}

/// `text` parsed, as a document holds values.
///
/// # Errors
///
/// When `text` is larger than [`MAX_SIZE`], holds more than [`MAX_VALUES`] values, counted before
/// it is parsed, nests deeper than [`MAX_DEPTH`] or is not TOML, at its line and column.
pub(crate) fn parsed(text: &str) -> Result<text::Parsed<'_>, ReadError> {
    within_limits(text)?;
    text::parse(text).map_err(|(span, problem)| {
        ReadError::new(
            span.map(|span| position(text, &line_breaks(text), span.start)),
            Path::default(),
            problem,
        )
    })
}

/// Refuses `text` if a reader would for its size alone: for a program that adds to a text written
/// within them, as comments, before it writes what could not be read again.
///
/// # Errors
///
/// When `text` is larger than [`MAX_SIZE`], or holds more than [`MAX_VALUES`] values, as they are
/// counted before it is parsed.
pub fn within_limits(text: &str) -> Result<(), ReadError> {
    if text.len() > MAX_SIZE {
        return Err(too_large(text.len()));
    }
    if counted_values(text) > MAX_VALUES {
        return Err(ReadError::new(
            None,
            Path::default(),
            ReadProblem::TooMany { limit: MAX_VALUES },
        ));
    }
    Ok(())
}

/// The values that `text` holds, at most, as [`MAX_VALUES`] counts them: each value but the root
/// follows a `=`, a `,`, a `[`, a `{` or a `.`, which a key, a text or a comment may hold too.
fn counted_values(text: &str) -> usize {
    1 + text
        .bytes()
        .filter(|byte| matches!(byte, b'=' | b',' | b'[' | b'{' | b'.'))
        .count()
}

/// The error of a document of `size` bytes, past [`MAX_SIZE`].
pub(crate) fn too_large(size: usize) -> ReadError {
    ReadError::new(
        None,
        Path::default(),
        ReadProblem::TooLarge {
            size: size as u64,
            limit: MAX_SIZE,
        },
    )
}

/// Takes the root's entry under `key` out of it.
fn take(root: &mut Vec<(String, Value)>, key: &str) -> Option<Value> {
    let index = root.iter().position(|(name, _)| name == key)?;
    Some(root.remove(index).1)
}

/// The offsets of the line breaks of `text`, in order, by which [`position`] places a byte.
pub(crate) fn line_breaks(text: &str) -> Vec<usize> {
    text.match_indices('\n').map(|(at, _)| at).collect()
}

/// The line and the column, from 1, of the byte `offset` in `text`, whose line breaks are at
/// `breaks` ([`line_breaks`]), the column in characters; the end of `text` for an offset past it,
/// or inside a character.
pub(crate) fn position(text: &str, breaks: &[usize], offset: usize) -> (usize, usize) {
    let (_, line, column) = position_after(text, breaks, offset, None);
    (line + 1, column)
}

/// The byte `offset` of `text`, as [`position`] places it, its line from 0 and its column from 1,
/// the column counted from `last`, the offset, line and column of a byte placed before, when it
/// lies on the same line before `offset`, rather than from the line's start.
fn position_after(
    text: &str,
    breaks: &[usize],
    offset: usize,
    last: Option<(usize, usize, usize)>,
) -> (usize, usize, usize) {
    let offset = if text.is_char_boundary(offset) {
        offset
    } else {
        text.len()
    };
    let line = breaks.partition_point(|&at| at < offset);
    let (from, column) = match last {
        Some((at, on, column)) if on == line && at <= offset => (at, column),
        _ => (if line == 0 { 0 } else { breaks[line - 1] + 1 }, 1),
    };
    (offset, line, column + text[from..offset].chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_document_has_its_tables_in_one_order() {
        let number = |key: &str| (key.to_owned(), Value::Int(1));
        let table = |key: &str| (key.to_owned(), Value::Struct(vec![number("x")]));
        let same = |a: Vec<_>, b: Vec<_>| same_document(&Value::Struct(a), &Value::Struct(b));
        let wall = vec![table("wall"), number("height"), table("gate")];
        assert!(same(
            wall.clone(),
            vec![number("height"), table("wall"), table("gate")]
        ));
        assert!(!same(
            wall.clone(),
            vec![number("height"), table("gate"), table("wall")]
        ));
        assert!(!same(wall.clone(), vec![table("wall"), table("gate")]));
        let other = ("height".to_owned(), Value::Int(2));
        assert!(!same(wall, vec![other, table("wall"), table("gate")]));
    }

    #[test]
    fn a_document_that_would_not_read_back_the_same_is_not_given() {
        // A text holds floats of 64 bits alone.
        let narrower = |_| Ok(Some(vec![("lamp".to_owned(), Value::F32(0.1))]));
        let error = upgrade_text("lamp = 0.1\n", &[], narrower, <[String]>::to_vec);
        let error = error.expect_err("lost").to_string();
        assert!(error.contains("would not read back the same"), "{error}");
    }
}
