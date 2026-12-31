//! TOML 1.1 read (<https://toml.io/en/v1.1.0>): a text into its tables, each key and each value with
//! its place in the text.
//!
//! The text is gone through once, and the first fault found ends the reading. Dates and times are the
//! one kind of value not read: the engine's values hold none, so one is refused where it stands
//! ([`Problem::Date`]), whether it is a right one or not.
//!
//! This file names nothing else of the crate: the program that compares it with the library whose place
//! it took includes it (`reference/`).

use std::borrow::Cow;
use std::collections::HashMap;

/// Why a text cannot be read, and the byte where.
#[derive(Debug, PartialEq)]
pub(crate) struct Error {
    pub at: usize,
    pub problem: Problem,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Problem {
    /// It is not TOML: what is wrong, for the person who wrote it.
    Syntax(String),
    /// Values nested deeper than the caller allows.
    TooDeep,
    /// A date or a time.
    Date,
}

/// A table: its entries in the order of the text, each by its key's place. A table that a header defines
/// after another named it, as `[a]` after `[a.b]`, stands where its own header does.
#[derive(Debug)]
pub(crate) struct Table<'a> {
    pub entries: Vec<Entry<'a>>,
    /// The index of each key in `entries`, past [`SCANNED`] of them.
    #[expect(
        clippy::box_collection,
        reason = "few tables have one, and a table holds its place for it"
    )]
    index: Option<Box<HashMap<Cow<'a, str>, usize>>>,
    made: Made,
}

/// A key of a table, and its value.
#[derive(Debug)]
pub(crate) struct Entry<'a> {
    pub name: Cow<'a, str>,
    /// The byte where the key starts, its quote included.
    pub key_at: u32,
    /// The byte where the value starts: the header of a table that has one, the key of one that
    /// has none, the first header of an array of tables.
    pub at: u32,
    pub node: Node<'a>,
}

/// A value.
#[derive(Debug)]
pub(crate) enum Node<'a> {
    Text(Cow<'a, str>),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    /// An array in brackets: each element, and the byte where it starts.
    Array(Vec<(u32, Node<'a>)>),
    Table(Table<'a>),
    /// An array of tables under headers, `[[a]]`, of one at least: each table, and the byte where its
    /// header starts.
    Sections(Vec<(u32, Table<'a>)>),
}

/// How a table was made, which says what may be added to it later.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Made {
    /// Named on the way to another, by `[a.b]` for `a`: a header of its own may still define it.
    Named,
    /// By its header, once: later headers add tables to it, dotted keys nothing.
    Header,
    /// By a dotted key, `a.b = 1` for `a`: other dotted keys add to it, and headers add tables.
    Dotted,
    /// In braces, whole: nothing adds to it.
    Inline,
}

/// The most keys of a table that a lookup compares one after the other: up to them, an index costs
/// more than it saves.
const SCANNED: usize = 16;

impl<'a> Table<'a> {
    fn new(made: Made) -> Self {
        // A table on the way to another holds that one alone, most often. One that its own header
        // makes, `Named` until then, gets the room too: many hold a single key.
        let entries = match made {
            Made::Named | Made::Dotted => Vec::with_capacity(1),
            Made::Header | Made::Inline => Vec::new(),
        };
        Self {
            entries,
            index: None,
            made,
        }
    }

    /// Where the key `name` is in `entries`, if the table has it.
    pub fn find(&self, name: &str) -> Option<usize> {
        match &self.index {
            Some(index) => index.get(name).copied(),
            None => self.entries.iter().position(|entry| entry.name == name),
        }
    }

    /// Adds `entry`, whose key the table does not have, and gives its index.
    fn push(&mut self, entry: Entry<'a>) -> usize {
        let place = self.entries.len();
        if let Some(index) = &mut self.index {
            index.insert(entry.name.clone(), place);
        }
        self.entries.push(entry);
        if place == SCANNED {
            self.index_keys();
        }
        place
    }

    fn index_keys(&mut self) {
        let entries = self.entries.iter().enumerate();
        self.index = Some(Box::new(
            entries
                .map(|(place, entry)| (entry.name.clone(), place))
                .collect(),
        ));
    }

    /// Puts the entries of this table, and of those that headers can reach from it, in the order of
    /// their keys in the text.
    fn sort(&mut self) {
        if !self.entries.is_sorted_by_key(|entry| entry.key_at) {
            self.entries.sort_by_key(|entry| entry.key_at);
            if self.index.is_some() {
                self.index_keys();
            }
        }
        for entry in &mut self.entries {
            match &mut entry.node {
                Node::Table(table) => table.sort(),
                Node::Sections(tables) => tables.iter_mut().for_each(|(_, table)| table.sort()),
                _ => {}
            }
        }
    }
}

/// Reads `text`, whose values nest at most `deepest` levels, its root's being the first and each table or
/// array on the way to a value one more. Its calls nest as deep as the values.
///
/// The caller bounds the size of `text`, and so the time and the memory taken, linear in it, to less
/// than 4 GiB.
pub(crate) fn parse(text: &str, deepest: usize) -> Result<Table<'_>, Error> {
    debug_assert!(u32::try_from(text.len()).is_ok());
    let mut reader = Reader {
        text,
        bytes: text.as_bytes(),
        at: 0,
        deepest,
        moved: false,
    };
    // A mark of the byte order, which some editors put first, is no part of the text.
    if text.starts_with('\u{feff}') {
        reader.at = '\u{feff}'.len_utf8();
    }
    let mut root = Table::new(Made::Header);
    reader.body(&mut root, 1)?;
    while reader.peek() == Some(b'[') {
        let (table, depth) = reader.header(&mut root)?;
        reader.body(table, depth)?;
    }
    if reader.moved {
        root.sort();
    }
    Ok(root)
}

/// A key, one part of a dotted one, and the byte where it starts.
struct Key<'a> {
    name: Cow<'a, str>,
    at: usize,
}

struct Reader<'a> {
    text: &'a str,
    bytes: &'a [u8],
    /// The next byte to read. It is never within a character: only ASCII is stepped over alone.
    at: usize,
    deepest: usize,
    /// Whether a header defined a table that others had named before, which stands where that header
    /// does: [`Table::sort`] puts it there.
    moved: bool,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn rest(&self) -> &'a [u8] {
        &self.bytes[self.at..]
    }

    /// Steps over `byte` if it is next.
    fn take(&mut self, byte: u8) -> bool {
        let next = self.peek() == Some(byte);
        self.at += usize::from(next);
        next
    }

    /// Steps over a line break if one is next, `\n` or `\r\n`.
    fn take_line_break(&mut self) -> bool {
        let length = match self.rest() {
            [b'\n', ..] => 1,
            [b'\r', b'\n', ..] => 2,
            _ => 0,
        };
        self.at += length;
        length > 0
    }

    fn spaces(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.at += 1;
        }
    }

    /// Steps over a comment if one is next, up to its line's end.
    fn comment(&mut self) -> Result<(), Error> {
        if self.peek() != Some(b'#') {
            return Ok(());
        }
        while let Some(byte) = self.peek() {
            match byte {
                b'\n' => break,
                b'\r' if self.rest().starts_with(b"\r\n") => break,
                _ if is_control(byte) => return Err(self.control(byte)),
                _ => self.at += 1,
            }
        }
        Ok(())
    }

    /// Steps over spaces, comments and line breaks.
    fn blank(&mut self) -> Result<(), Error> {
        loop {
            self.spaces();
            self.comment()?;
            if !self.take_line_break() {
                return Ok(());
            }
        }
    }

    /// Steps over what may end the line of `what`: spaces, a comment, a line break or the text's end.
    fn line_end(&mut self, what: &str) -> Result<(), Error> {
        self.spaces();
        self.comment()?;
        if self.take_line_break() || self.peek().is_none() {
            return Ok(());
        }
        Err(syntax(
            self.at,
            format!("nothing but a comment may follow {what} on its line"),
        ))
    }

    /// Reads the entries of a table under its header, or of the root, up to the next header or the
    /// text's end. `depth` is the table's.
    fn body(&mut self, table: &mut Table<'a>, depth: usize) -> Result<(), Error> {
        loop {
            self.blank()?;
            if matches!(self.peek(), None | Some(b'[')) {
                return Ok(());
            }
            self.entry(table, depth)?;
            self.line_end("a value")?;
        }
    }

    /// Reads a key, dotted or not, and its value, into `table`, whose depth is `depth`.
    fn entry(&mut self, table: &mut Table<'a>, depth: usize) -> Result<(), Error> {
        let (path, key) = self.keys(depth)?;
        if !self.take(b'=') {
            return Err(syntax(self.at, "`=` and a value are expected after a key"));
        }
        self.spaces();
        let at = self.at;
        let node = self.value(depth + path.len() + 1)?;
        let table = self.dotted(table, path)?;
        if let Some(first) = table.find(&key.name) {
            return Err(self.given(key.at, table.entries[first].key_at));
        }
        table.push(entry(key, at, node));
        Ok(())
    }

    /// Reads a key: its parts, the last apart, in a table of depth `depth`, and the spaces after it.
    fn keys(&mut self, depth: usize) -> Result<(Vec<Key<'a>>, Key<'a>), Error> {
        let mut path = Vec::new();
        loop {
            let at = self.at;
            // The value of the key is one level deeper than the table that holds it.
            if depth + path.len() >= self.deepest {
                return Err(too_deep(at));
            }
            let name = match self.peek() {
                Some(quote @ (b'"' | b'\'')) => self.quoted(quote, false)?,
                _ => Cow::Borrowed(self.bare_key()?),
            };
            let key = Key { name, at };
            self.spaces();
            if !self.take(b'.') {
                return Ok((path, key));
            }
            self.spaces();
            path.push(key);
        }
    }

    fn bare_key(&mut self) -> Result<&'a str, Error> {
        let start = self.at;
        while matches!(self.peek(), Some(byte) if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
        {
            self.at += 1;
        }
        if self.at == start {
            return Err(syntax(
                start,
                "a key is expected: letters from a to z, digits, `_` and `-`, or any text in quotes",
            ));
        }
        Ok(&self.text[start..self.at])
    }

    /// The table that the keys `path` lead to from `table`, for a key and its value: each is made where
    /// missing.
    fn dotted<'t>(
        &self,
        mut table: &'t mut Table<'a>,
        path: Vec<Key<'a>>,
    ) -> Result<&'t mut Table<'a>, Error> {
        for key in path {
            let at = key.at;
            let place = match table.find(&key.name) {
                Some(place) => place,
                None => table.push(entry(key, at, Node::Table(Table::new(Made::Dotted)))),
            };
            let Entry { key_at, node, .. } = &mut table.entries[place];
            table = match node {
                Node::Table(inner) if matches!(inner.made, Made::Named | Made::Dotted) => {
                    inner.made = Made::Dotted;
                    inner
                }
                _ => return Err(self.closed(at, *key_at)),
            };
        }
        Ok(table)
    }

    /// Reads a header, `[a.b]` or `[[a.b]]`, and its line's end: the table that it opens, made in the
    /// tables of `root`, and its depth.
    fn header<'t>(&mut self, root: &'t mut Table<'a>) -> Result<(&'t mut Table<'a>, usize), Error> {
        let at = self.at;
        let array = self.rest().starts_with(b"[[");
        self.at += if array { 2 } else { 1 };
        self.spaces();
        let (path, key) = self.keys(1)?;
        let close = if array { "]]" } else { "]" };
        if !self.rest().starts_with(close.as_bytes()) {
            return Err(syntax(
                self.at,
                format!("`{close}` is expected after a header's key"),
            ));
        }
        self.at += close.len();
        self.line_end("a header")?;

        let (mut table, mut depth) = (root, 1);
        for key in path {
            let key_at = key.at;
            if depth >= self.deepest {
                return Err(too_deep(key_at));
            }
            let place = match table.find(&key.name) {
                Some(place) => place,
                None => table.push(entry(key, key_at, Node::Table(Table::new(Made::Named)))),
            };
            let named = &mut table.entries[place];
            depth += 1;
            table = match &mut named.node {
                Node::Table(inner) if inner.made != Made::Inline => inner,
                Node::Sections(tables) => {
                    depth += 1;
                    let (_, last) = tables.last_mut().expect("made with its first table");
                    last
                }
                _ => return Err(self.closed(key_at, named.key_at)),
            };
        }
        // An array of tables is a level of its own.
        depth += if array { 2 } else { 1 };
        if depth > self.deepest {
            return Err(too_deep(key.at));
        }
        let table = if array {
            self.section(table, key, at)?
        } else {
            self.table(table, key, at)?
        };
        Ok((table, depth))
    }

    /// The table that the header at `at` defines as `key` of `parent`.
    fn table<'t>(
        &mut self,
        parent: &'t mut Table<'a>,
        key: Key<'a>,
        at: usize,
    ) -> Result<&'t mut Table<'a>, Error> {
        let key_at = key.at;
        let place = match parent.find(&key.name) {
            Some(place) => place,
            None => parent.push(entry(key, at, Node::Table(Table::new(Made::Named)))),
        };
        let last = parent.entries.len() - 1;
        let named = &mut parent.entries[place];
        match &mut named.node {
            Node::Table(table) if table.made == Made::Named => {
                table.made = Made::Header;
                named.key_at = place_of(key_at);
                named.at = place_of(at);
                self.moved |= place != last;
                Ok(table)
            }
            _ => Err(self.given(key_at, named.key_at)),
        }
    }

    /// The table that the header at `at` adds to the array of tables `key` of `parent`.
    fn section<'t>(
        &self,
        parent: &'t mut Table<'a>,
        key: Key<'a>,
        at: usize,
    ) -> Result<&'t mut Table<'a>, Error> {
        let key_at = key.at;
        let place = match parent.find(&key.name) {
            Some(place) => place,
            None => parent.push(entry(key, at, Node::Sections(Vec::with_capacity(1)))),
        };
        let named = &mut parent.entries[place];
        match &mut named.node {
            Node::Sections(tables) => {
                tables.push((place_of(at), Table::new(Made::Header)));
                let (_, last) = tables.last_mut().expect("one was just added");
                Ok(last)
            }
            _ => Err(self.given(key_at, named.key_at)),
        }
    }

    /// Reads a value, at the depth `depth`.
    fn value(&mut self, depth: usize) -> Result<Node<'a>, Error> {
        if depth > self.deepest {
            return Err(too_deep(self.at));
        }
        match self.peek() {
            Some(quote @ (b'"' | b'\'')) => Ok(Node::Text(self.quoted(quote, true)?)),
            Some(b'[') => self.array(depth),
            Some(b'{') => self.inline_table(depth),
            _ => self.word(),
        }
    }

    /// Reads an array in brackets, at the depth `depth`.
    fn array(&mut self, depth: usize) -> Result<Node<'a>, Error> {
        let open = self.at;
        self.at += 1;
        let mut elements = Vec::new();
        loop {
            self.blank()?;
            if self.take(b']') {
                break;
            }
            self.not_ended(open, "the array that starts here is not closed by `]`")?;
            let at = place_of(self.at);
            elements.push((at, self.value(depth + 1)?));
            self.blank()?;
            if !self.take(b',') {
                self.not_ended(open, "the array that starts here is not closed by `]`")?;
                if self.peek() != Some(b']') {
                    return Err(syntax(
                        self.at,
                        "`,` or `]` is expected after a value of an array",
                    ));
                }
            }
        }
        Ok(Node::Array(elements))
    }

    /// Reads a table in braces, at the depth `depth`.
    fn inline_table(&mut self, depth: usize) -> Result<Node<'a>, Error> {
        let open = self.at;
        self.at += 1;
        let mut table = Table::new(Made::Inline);
        loop {
            self.blank()?;
            if self.take(b'}') {
                break;
            }
            self.not_ended(open, "the table that starts here is not closed by `}`")?;
            self.entry(&mut table, depth)?;
            self.blank()?;
            if !self.take(b',') {
                self.not_ended(open, "the table that starts here is not closed by `}`")?;
                if self.peek() != Some(b'}') {
                    return Err(syntax(
                        self.at,
                        "`,` or `}` is expected after a value of a table in braces",
                    ));
                }
            }
        }
        Ok(Node::Table(table))
    }

    /// Refuses the text's end, for what is open since `open`.
    fn not_ended(&self, open: usize, what: &str) -> Result<(), Error> {
        match self.peek() {
            None => Err(syntax(open, what)),
            Some(_) => Ok(()),
        }
    }

    /// Reads a text in quotes, `quote` being the first: a basic one, with escapes, or a literal one;
    /// within three quotes, of several lines, where `lines` allows it, as it does but for a key.
    fn quoted(&mut self, quote: u8, lines: bool) -> Result<Cow<'a, str>, Error> {
        let open = self.at;
        let lines = lines && self.rest().starts_with(&[quote; 3]);
        self.at += if lines { 3 } else { 1 };
        if lines {
            // A line break right after the quotes is no part of the text.
            self.take_line_break();
        }
        // What was read up to `from`, which borrows from the document until an escape comes.
        let mut read = Cow::Borrowed("");
        let mut from = self.at;
        loop {
            let Some(byte) = self.peek() else {
                return Err(syntax(open, "the text that starts here has no end quote"));
            };
            if byte == quote {
                let mut end = self.at;
                if lines {
                    // Up to two quotes may stand right before the three that end the text.
                    let run = self
                        .rest()
                        .iter()
                        .take(5)
                        .take_while(|&&byte| byte == quote);
                    let run = run.count();
                    self.at += run;
                    if run < 3 {
                        continue;
                    }
                    end = self.at - 3;
                } else {
                    self.at += 1;
                }
                let last = &self.text[from..end];
                return Ok(match read {
                    Cow::Borrowed(_) => Cow::Borrowed(last),
                    Cow::Owned(read) => Cow::Owned(read + last),
                });
            }
            if byte == b'\\' && quote == b'"' {
                let read = read.to_mut();
                read.push_str(&self.text[from..self.at]);
                self.escape(read, lines)?;
                from = self.at;
            } else if is_control(byte) && !(lines && self.take_line_break()) {
                return Err(match byte {
                    b'\n' | b'\r' if !lines => syntax(
                        open,
                        "the text that starts here has no end quote on its line",
                    ),
                    _ => self.control(byte),
                });
            } else if !is_control(byte) {
                self.at += 1;
            }
        }
    }

    /// Reads an escape of a basic text, from its `\`, onto `read`; a `\` that ends a line, where `lines`
    /// allows it, steps over all the blank up to the next character.
    fn escape(&mut self, read: &mut String, lines: bool) -> Result<(), Error> {
        let start = self.at;
        self.at += 1;
        let after = self.peek();
        if lines && matches!(after, Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.spaces();
            if !self.take_line_break() {
                return Err(syntax(
                    start,
                    "a `\\` before a space must be the last of its line",
                ));
            }
            loop {
                self.spaces();
                if !self.take_line_break() {
                    return Ok(());
                }
            }
        }
        let digits = match after {
            Some(b'x') => 2,
            Some(b'u') => 4,
            Some(b'U') => 8,
            _ => 0,
        };
        let c = match after {
            Some(b'b') => Some('\u{8}'),
            Some(b't') => Some('\t'),
            Some(b'n') => Some('\n'),
            Some(b'f') => Some('\u{c}'),
            Some(b'r') => Some('\r'),
            Some(b'e') => Some('\u{1b}'),
            Some(b'"') => Some('"'),
            Some(b'\\') => Some('\\'),
            Some(b'x' | b'u' | b'U') => self
                .bytes
                .get(self.at + 1..self.at + 1 + digits)
                .filter(|code| code.iter().all(u8::is_ascii_hexdigit))
                .and_then(|code| std::str::from_utf8(code).ok())
                .and_then(|code| u32::from_str_radix(code, 16).ok())
                .and_then(char::from_u32),
            _ => {
                return Err(syntax(
                    start,
                    "`\\` starts none of TOML's escapes here: `\\\\` writes it, or text in single quotes",
                ));
            }
        };
        let Some(c) = c else {
            return Err(syntax(
                start,
                format!("{digits} hexadecimal digits that name a character are expected here"),
            ));
        };
        self.at += 1 + digits;
        read.push(c);
        Ok(())
    }

    /// Reads a value of one word: a number or a boolean.
    fn word(&mut self) -> Result<Node<'a>, Error> {
        let start = self.at;
        while matches!(self.peek(), Some(byte) if byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'_' | b'.' | b':'))
        {
            self.at += 1;
        }
        let word = &self.text[start..self.at];
        match word {
            "" => Err(syntax(start, "a value is expected")),
            "true" => Ok(Node::Boolean(true)),
            "false" => Ok(Node::Boolean(false)),
            _ => number(word).map_err(|problem| Error { at: start, problem }),
        }
    }

    /// The error of a character that TOML has only as an escape, `byte`, the next one.
    fn control(&self, byte: u8) -> Error {
        syntax(
            self.at,
            format!("the control character U+{byte:04X}, which TOML does not allow unescaped"),
        )
    }

    /// The error of the key at `at`, given before at `first`.
    fn given(&self, at: usize, first: u32) -> Error {
        let line = self.line(first);
        syntax(at, format!("this key is given already, on line {line}"))
    }

    /// The error of the key at `at`, whose value, given at `first`, is not a table that grows.
    fn closed(&self, at: usize, first: u32) -> Error {
        let line = self.line(first);
        syntax(
            at,
            format!("nothing can be added here to what this key holds, given on line {line}"),
        )
    }

    /// The line of the byte `at`, from 1.
    fn line(&self, at: u32) -> usize {
        let before = self.bytes.iter().take(at as usize);
        1 + before.filter(|&&byte| byte == b'\n').count()
    }
}

fn syntax(at: usize, what: impl Into<String>) -> Error {
    Error {
        at,
        problem: Problem::Syntax(what.into()),
    }
}

fn too_deep(at: usize) -> Error {
    Error {
        at,
        problem: Problem::TooDeep,
    }
}

fn entry<'a>(key: Key<'a>, at: usize, node: Node<'a>) -> Entry<'a> {
    Entry {
        name: key.name,
        key_at: place_of(key.at),
        at: place_of(at),
        node,
    }
}

/// The byte `at`, as an [`Entry`] keeps it: the text is smaller than 4 GiB ([`parse`]).
fn place_of(at: usize) -> u32 {
    at as u32
}

/// Whether `byte` is a control character that a line of TOML cannot hold: all but the tabulation.
fn is_control(byte: u8) -> bool {
    byte.is_ascii_control() && byte != b'\t'
}

/// What is wrong with a word that starts as a number does.
const MALFORMED: &str = "not a number: digits, each `_` between two of them, a point, an exponent";

/// The number that `word` writes. `word` is not empty.
fn number(word: &str) -> Result<Node<'static>, Problem> {
    let refused = |what: &str| Problem::Syntax(what.to_owned());
    let bytes = word.as_bytes();
    let unsigned = bytes.strip_prefix(b"+").or(bytes.strip_prefix(b"-"));
    if matches!(unsigned.unwrap_or(bytes), b"inf" | b"nan") {
        return float(word);
    }
    match bytes {
        [b'0', b'x', digits @ ..] => return integer(digits, 16, u8::is_ascii_hexdigit),
        [b'0', b'o', digits @ ..] => return integer(digits, 8, |byte| matches!(byte, b'0'..=b'7')),
        [b'0', b'b', digits @ ..] => return integer(digits, 2, |byte| matches!(byte, b'0' | b'1')),
        _ => {}
    }
    // `1979-05-27` and `07:32`, which start alike whatever follows.
    let leading = bytes.iter().take_while(|byte| byte.is_ascii_digit());
    match (leading.count(), bytes) {
        (4, [_, _, _, _, b'-', ..]) | (2, [_, _, b':', ..]) => return Err(Problem::Date),
        _ => {}
    }
    let whole = unsigned.unwrap_or(bytes);
    // What follows the digits of a part of the number, whose lack `missing` tells.
    let after = |part, missing| {
        digits(part, u8::is_ascii_digit).ok_or_else(|| match part {
            [b'0'..=b'9', ..] => refused(MALFORMED),
            _ => refused(missing),
        })
    };
    let mut rest = match whole {
        [b'0', b'0'..=b'9' | b'_', ..] => {
            return Err(refused("a number starts with no needless zero"));
        }
        [b'.', ..] => return Err(refused("digits are expected before a number's point")),
        _ => after(
            whole,
            "neither a number nor a boolean: text is written in quotes",
        )?,
    };
    let mut whole_number = true;
    if let [b'.', fraction @ ..] = rest {
        whole_number = false;
        rest = after(fraction, "digits are expected after a number's point")?;
    }
    if let [b'e' | b'E', exponent @ ..] = rest {
        whole_number = false;
        let unsigned = exponent.strip_prefix(b"+").or(exponent.strip_prefix(b"-"));
        rest = after(
            unsigned.unwrap_or(exponent),
            "digits are expected after a number's exponent mark",
        )?;
    }
    if !rest.is_empty() {
        return Err(refused(MALFORMED));
    }
    let plain = without_underscores(word);
    if !whole_number {
        return float(&plain);
    }
    let read = plain.parse().map(Node::Integer);
    read.map_err(|_| refused("an integer past those of 64 bits"))
}

/// The float that `word` writes, one of TOML's without its underscores.
fn float(word: &str) -> Result<Node<'static>, Problem> {
    match word.parse::<f64>() {
        Ok(read) if read.is_finite() || !word.contains(|c: char| c.is_ascii_digit()) => {
            Ok(Node::Float(read))
        }
        _ => Err(Problem::Syntax(
            "a number past those of a 64-bit float".to_owned(),
        )),
    }
}

/// The integer that `word` writes in base `radix`, whose digits `is_digit` tells, its prefix taken off.
fn integer(
    word: &[u8],
    radix: u32,
    is_digit: impl Fn(&u8) -> bool,
) -> Result<Node<'static>, Problem> {
    let whole = matches!(digits(word, is_digit), Some([]));
    let word = std::str::from_utf8(word).unwrap_or_default();
    if !whole {
        return Err(Problem::Syntax(format!(
            "digits of base {radix} are expected after the prefix, each `_` between two of them"
        )));
    }
    i64::from_str_radix(&without_underscores(word), radix)
        .map(Node::Integer)
        .map_err(|_| Problem::Syntax("an integer past those of 64 bits".to_owned()))
}

/// What follows the digits at the start of `bytes`, one at least, each `_` between two of them; `None`
/// if there are none.
fn digits(bytes: &[u8], is_digit: impl Fn(&u8) -> bool) -> Option<&[u8]> {
    let mut rest = bytes;
    loop {
        let count = rest.iter().take_while(|byte| is_digit(byte)).count();
        if count == 0 {
            return None;
        }
        rest = &rest[count..];
        match rest {
            [b'_', after @ ..] => rest = after,
            _ => return Some(rest),
        }
    }
}

fn without_underscores(word: &str) -> Cow<'_, str> {
    if word.contains('_') {
        Cow::Owned(word.replace('_', ""))
    } else {
        Cow::Borrowed(word)
    }
}
