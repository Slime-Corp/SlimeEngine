//! TOML documents drawn at random, the same at each run, each with what a right reading of it gives: its
//! tables, values and places. The tests of the engine's reader read them, and so does the program that
//! compares it with the library whose place it took (`reference/`).

/// A key drawn, and its value.
#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    /// The byte where the key starts.
    pub key_at: usize,
    /// The byte where the value starts, as `toml::Entry` says it.
    pub at: usize,
    pub node: Node,
}

/// A value drawn.
#[derive(Debug, Clone)]
pub enum Node {
    Text(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Array(Vec<(usize, Node)>),
    Table(Vec<Entry>),
    Sections(Vec<(usize, Vec<Entry>)>),
}

/// The document that `seed` draws, and what its root table holds, in order.
pub fn document(seed: u64) -> (String, Vec<Entry>) {
    let mut draw = Draw {
        random: Random::new(seed),
        text: String::new(),
        names: 0,
    };
    if draw.random.one_in(8) {
        draw.text.push('\u{feff}');
    }
    let mut root = draw.body(0);
    draw.sections(&mut root, &[], 0);
    if draw.random.one_in(4) {
        // The last line may end with the text.
        let end = draw.text.trim_end_matches(['\n', '\r']).len();
        draw.text.truncate(end);
    }
    (draw.text, root)
}

/// Numbers that look random, by Xorshift.
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        // Neighbouring seeds start far apart, none at 0, where Xorshift stays.
        Self(seed.wrapping_add(1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn below(&mut self, below: usize) -> usize {
        ((self.next() >> 16) % below as u64) as usize
    }

    pub fn one_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn of<T: Copy>(&mut self, among: &[T]) -> T {
        among[self.below(among.len())]
    }
}

struct Draw {
    random: Random,
    text: String,
    /// How many keys were named, so that none is named twice.
    names: usize,
}

impl Draw {
    fn spaces(&mut self) {
        let spaces = self.random.of(&["", "", " ", " ", "  ", "\t"]);
        self.text.push_str(spaces);
    }

    fn line_end(&mut self) {
        self.spaces();
        if self.random.one_in(4) {
            let comment = self.random.of(&["#", "# A = [comment] \"", "#\té 日 \\"]);
            self.text.push_str(comment);
        }
        let end = self.random.of(&["\n", "\n", "\r\n"]);
        self.text.push_str(end);
    }

    /// What may stand between the parts of an array or of a table in braces.
    fn blank(&mut self) {
        self.spaces();
        while self.random.one_in(4) {
            self.line_end();
            self.spaces();
        }
    }

    fn name(&mut self) -> String {
        self.names += 1;
        let names = self.names;
        match self.random.below(6) {
            0 => format!("{names}"),
            1 => format!("{names} \"é\"\\\n"),
            2 => format!("a.b.{names}"),
            _ => format!("key-{names}_"),
        }
    }

    /// Writes the key `name`, and gives where it starts.
    fn key(&mut self, name: &str) -> usize {
        let at = self.text.len();
        let bare = name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
        let literal = !name.contains(['\'', '\n']);
        match self.random.below(4) {
            0 if literal => self.text.push_str(&format!("'{name}'")),
            1.. if bare => self.text.push_str(name),
            _ => self.basic(name),
        }
        at
    }

    /// Writes keys joined by dots, and gives where each starts.
    fn dotted(&mut self, names: &[String]) -> Vec<usize> {
        let mut places = Vec::new();
        for (index, name) in names.iter().enumerate() {
            if index > 0 {
                self.spaces();
                self.text.push('.');
                self.spaces();
            }
            places.push(self.key(name));
        }
        places
    }

    /// The keys and values under a header, or at the top.
    fn body(&mut self, depth: usize) -> Vec<Entry> {
        let mut entries = Vec::new();
        let count = self.count();
        for _ in 0..count {
            while self.random.one_in(5) {
                self.line_end();
            }
            self.spaces();
            self.entry(&mut entries, depth);
            self.line_end();
        }
        entries
    }

    /// How many keys a table has: a few, or, sometimes, more than a table looks through one by one.
    fn count(&mut self) -> usize {
        if self.random.one_in(40) {
            30
        } else {
            self.random.below(4)
        }
    }

    /// Writes a key and its value, in a new table that a dotted key makes or in one that one made, or alone.
    fn entry(&mut self, entries: &mut Vec<Entry>, depth: usize) {
        let mut names = vec![self.name()];
        while names.len() < 4 && self.random.one_in(4) {
            names.insert(0, self.name());
        }
        // Of a table that a dotted key of this one made, if there is one.
        let made = entries.iter().rev().find_map(|entry| match &entry.node {
            Node::Table(_) if self.text.as_bytes()[entry.at] != b'{' => Some(entry.name.clone()),
            _ => None,
        });
        if let Some(made) = made
            && self.random.one_in(2)
        {
            names.insert(0, made);
        }
        let places = self.dotted(&names);
        self.spaces();
        self.text.push('=');
        self.spaces();
        let at = self.text.len();
        let node = self.value(depth + 1);
        put(entries, &names, &places, at, node);
    }

    fn value(&mut self, depth: usize) -> Node {
        match self.random.below(if depth > 4 { 8 } else { 10 }) {
            0..=2 => {
                let text = self.words();
                self.quoted(&text);
                Node::Text(text)
            }
            3 | 4 => self.integer(),
            5 | 6 => self.float(),
            7 => {
                let boolean = self.random.one_in(2);
                self.text.push_str(if boolean { "true" } else { "false" });
                Node::Boolean(boolean)
            }
            8 => {
                let mut elements = Vec::new();
                self.parts("[", "]", |draw| {
                    let at = draw.text.len();
                    let node = draw.value(depth + 1);
                    elements.push((at, node));
                });
                Node::Array(elements)
            }
            _ => {
                let mut entries = Vec::new();
                self.parts("{", "}", |draw| draw.entry(&mut entries, depth));
                Node::Table(entries)
            }
        }
    }

    fn parts(&mut self, open: &str, close: &str, mut part: impl FnMut(&mut Self)) {
        self.text.push_str(open);
        let count = self.random.below(4);
        for index in 0..count {
            self.blank();
            part(self);
            self.blank();
            if index + 1 < count || self.random.one_in(3) {
                self.text.push(',');
            }
        }
        self.blank();
        self.text.push_str(close);
    }

    fn integer(&mut self) -> Node {
        let shift = self.random.below(64);
        let number = (self.random.next() >> shift) as i64;
        let number = self.random.of(&[number, number, i64::MAX, i64::MIN, 0]);
        let written = match self.random.below(8) {
            0 if number >= 0 => format!("0x{number:x}"),
            1 if number >= 0 => format!("0x{number:X}"),
            2 if number >= 0 => format!("0o{number:o}"),
            3 if number >= 0 => format!("0b{number:b}"),
            4 if number >= 0 => format!("+{number}"),
            _ => format!("{number}"),
        };
        // A prefix takes no underscore.
        let prefix = if written.starts_with("0") && written.len() > 1 {
            2
        } else {
            0
        };
        self.text.push_str(&written[..prefix]);
        self.digits(&written[prefix..]);
        Node::Integer(number)
    }

    fn float(&mut self) -> Node {
        let number = match self.random.below(8) {
            0 => {
                let word = self
                    .random
                    .of(&["inf", "+inf", "-inf", "nan", "+nan", "-nan"]);
                self.text.push_str(word);
                return Node::Float(word.parse().expect("Rust's words are TOML's"));
            }
            1 => f64::from_bits(self.random.next()),
            2 => f64::MIN_POSITIVE / 8.0,
            _ => (self.random.below(2_000_000) as f64 - 1_000_000.0) / 1000.0,
        };
        let number = if number.is_finite() { number } else { f64::MAX };
        let written = match self.random.below(3) {
            0 => format!("{number:e}"),
            1 => format!("{number:E}").replace("E-", "E-0"),
            _ => format!("{number:?}"),
        };
        self.digits(&written);
        Node::Float(number)
    }

    /// Writes a number, with an underscore between some of its digits.
    fn digits(&mut self, written: &str) {
        let apart = self.random.one_in(3);
        let bytes = written.as_bytes();
        for (index, c) in written.chars().enumerate() {
            let within = index > 0
                && bytes[index - 1].is_ascii_digit()
                && c.is_ascii_digit()
                && bytes[index - 1] != b'0';
            if apart && within && self.random.one_in(3) {
                self.text.push('_');
            }
            self.text.push(c);
        }
    }

    fn words(&mut self) -> String {
        let count = self.random.below(8);
        (0..count)
            .map(|_| {
                self.random.of(&[
                    "a", "#", "é", "日", "😀", "\"", "\"\"", "'", "''", "\\", "\n", "\r\n", "\t",
                    "\u{1}", "\u{7f}", "\u{1b}", "\u{85}", "\\n", " ", "[", "]", "{", "}", ",",
                    "=",
                ])
            })
            .collect()
    }

    fn quoted(&mut self, text: &str) {
        let control = |c: char| c.is_ascii_control() && c != '\t';
        let lines = !text
            .replace("\r\n", "\n")
            .contains(|c| control(c) && c != '\n');
        match self.random.below(4) {
            0 if !text.contains(control) && !text.contains('\'') => {
                self.text.push_str(&format!("'{text}'"));
            }
            1 if lines && !text.contains("'''") => {
                self.text.push_str("'''");
                if text.starts_with(['\n', '\r']) || self.random.one_in(2) {
                    self.text.push('\n');
                }
                self.text.push_str(&format!("{text}'''"));
            }
            2 => {
                self.text.push_str("\"\"\"");
                if text.starts_with(['\n', '\r']) || self.random.one_in(2) {
                    self.text.push_str("\r\n");
                }
                self.escaped(text, true);
                self.text.push_str("\"\"\"");
            }
            _ => self.basic(text),
        }
    }

    fn basic(&mut self, text: &str) {
        self.text.push('"');
        self.escaped(text, false);
        self.text.push('"');
    }

    /// Writes `text` within quotes, escaped where it must be and in places where it need not.
    fn escaped(&mut self, text: &str, lines: bool) {
        let mut chars = text.chars().peekable();
        // How many quotes were written bare one after the other.
        let mut quotes = 0;
        while let Some(c) = chars.next() {
            if lines && self.random.one_in(8) {
                // A backslash that ends its line takes the blank after it away, up to the next
                // character, which must not be blank then.
                if !matches!(c, ' ' | '\t' | '\n' | '\r') {
                    let end = self.random.of(&["\\\n", "\\ \t\r\n  \n\t", "\\\r\n"]);
                    self.text.push_str(end);
                    quotes = 0;
                }
            }
            if c == '"' && lines && quotes < 2 && self.random.one_in(2) {
                self.text.push('"');
                quotes += 1;
                continue;
            }
            quotes = 0;
            let code = c as u32;
            match c {
                '\n' if lines => self.text.push('\n'),
                '\r' if lines && chars.peek() == Some(&'\n') => self.text.push('\r'),
                '"' => self.text.push_str("\\\""),
                '\\' => self.text.push_str("\\\\"),
                '\n' => self.text.push_str("\\n"),
                '\r' => self.text.push_str("\\r"),
                '\u{1b}' => self.text.push_str("\\e"),
                c if code < 0x100 && (c.is_ascii_control() || self.random.one_in(6)) => {
                    self.text.push_str(&format!("\\x{code:02x}"));
                }
                _ if self.random.one_in(6) && code < 0x1_0000 => {
                    self.text.push_str(&format!("\\u{code:04X}"));
                }
                _ if self.random.one_in(6) => self.text.push_str(&format!("\\U{code:08x}")),
                c => self.text.push(c),
            }
        }
    }

    /// Writes the headers within `table`, whose own names are `path`, and what stands under them.
    fn sections(&mut self, table: &mut Vec<Entry>, path: &[String], depth: usize) {
        if depth > 3 {
            return;
        }
        for _ in 0..self.random.below(4) {
            let name = self.name();
            let own = [path, std::slice::from_ref(&name)].concat();
            if self.random.one_in(3) {
                let mut tables = Vec::new();
                let mut key_at = None;
                for _ in 0..=self.random.below(3) {
                    let (at, places) = self.header("[[", &own, "]]");
                    key_at.get_or_insert(places[path.len()]);
                    let mut entries = self.body(depth + 1);
                    self.sections(&mut entries, &own, depth + 1);
                    tables.push((at, entries));
                }
                table.push(Entry {
                    name,
                    key_at: key_at.expect("one at least"),
                    at: tables[0].0,
                    node: Node::Sections(tables),
                });
                continue;
            }
            // What it holds may come before its own header, or it may have none.
            let mut inner = Vec::new();
            let before = self.text.len();
            if self.random.one_in(3) {
                self.sections(&mut inner, &own, depth + 1);
            }
            let named = !inner.is_empty();
            if named && self.random.one_in(2) {
                let key_at = first_key(&self.text, before, path.len());
                table.push(Entry {
                    name,
                    key_at,
                    at: key_at,
                    node: Node::Table(inner),
                });
                continue;
            }
            if named && self.random.one_in(2) {
                // Another table between the two: this one stands after it.
                let other = self.name();
                let (at, places) =
                    self.header("[", &[path, std::slice::from_ref(&other)].concat(), "]");
                let node = Node::Table(self.body(depth + 1));
                table.push(Entry {
                    name: other,
                    key_at: places[path.len()],
                    at,
                    node,
                });
            }
            let (at, places) = self.header("[", &own, "]");
            inner.extend(self.body(depth + 1));
            self.sections(&mut inner, &own, depth + 1);
            table.push(Entry {
                name,
                key_at: places[path.len()],
                at,
                node: Node::Table(inner),
            });
        }
    }

    fn header(&mut self, open: &str, names: &[String], close: &str) -> (usize, Vec<usize>) {
        self.spaces();
        let at = self.text.len();
        self.text.push_str(open);
        self.spaces();
        let places = self.dotted(names);
        self.spaces();
        self.text.push_str(close);
        self.line_end();
        (at, places)
    }
}

/// Where the key at the place `index` of the first header after the byte `from` starts.
fn first_key(text: &str, from: usize, index: usize) -> usize {
    let start = from + text[from..].find('[').expect("a header follows");
    let mut place = start
        + text[start..]
            .find(|c| !matches!(c, '[' | ' ' | '\t'))
            .expect("a key");
    for _ in 0..index {
        place = after_key(text, place);
    }
    place
}

/// Where the key after the one that starts at `at` starts, past the dot between them.
fn after_key(text: &str, at: usize) -> usize {
    let mut chars = text[at..].char_indices();
    let mut quote = None;
    while let Some((index, c)) = chars.next() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (None, '.') => {
                let after = at + index + 1;
                return after
                    + text[after..]
                        .find(|c| !matches!(c, ' ' | '\t'))
                        .expect("a key");
            }
            (Some('"'), '\\') => {
                chars.next();
            }
            (Some(open), c) if open == c => quote = None,
            _ => {}
        }
    }
    unreachable!("a key follows")
}

/// Puts `node`, written at `at`, at the end of the keys `names` from the table of `entries`, whose places
/// are `places`.
fn put(entries: &mut Vec<Entry>, names: &[String], places: &[usize], at: usize, node: Node) {
    let (name, rest) = names.split_first().expect("a key");
    let key_at = places[0];
    if rest.is_empty() {
        entries.push(Entry {
            name: name.clone(),
            key_at,
            at,
            node,
        });
        return;
    }
    let place = entries.iter().position(|entry| entry.name == *name);
    let place = place.unwrap_or_else(|| {
        entries.push(Entry {
            name: name.clone(),
            key_at,
            at: key_at,
            node: Node::Table(Vec::new()),
        });
        entries.len() - 1
    });
    let Node::Table(inner) = &mut entries[place].node else {
        unreachable!("a table was chosen or made");
    };
    put(inner, rest, &places[1..], at, node);
}
