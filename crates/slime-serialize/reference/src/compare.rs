//! Both readers on the same texts.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use toml_edit::{Document, Item, Value};

use crate::DEEPEST;
use crate::drawn::{self, Random};
use crate::toml::{self, Node, Problem, Table};

/// How many documents are drawn at random, and how many copies of each document are damaged.
const DRAWN: u64 = 20_000;
const DAMAGED: usize = 40;

/// What damages a copy: the marks of TOML, and texts near to right ones.
const PIECES: &[&str] = &[
    "\"",
    "'",
    "\"\"\"",
    "'''",
    "[",
    "]",
    "[[",
    "]]",
    "{",
    "}",
    "=",
    ".",
    ",",
    "#",
    "\n",
    "\r\n",
    "\r",
    " ",
    "\t",
    "\\",
    "\\u00e9",
    "\\xZ",
    "_",
    "-",
    "+",
    "0",
    "00",
    "1",
    "0x",
    "0b1",
    "1e5",
    ".5",
    "true",
    "inf",
    "nan",
    "a",
    "key",
    "é",
    "\u{0}",
    "\u{7f}",
    "\u{feff}",
    "a = 1",
    "\na.b = 1\n",
    "\n[a]\n",
    "\n[a.b]\n",
    "\n[[a]]\n",
    "\n[[a.b]]\n",
    "\nb.c.d = 1\n",
    "{ a = 1 }",
    "{ a.b = 1, a.c = 2 }",
    "1979-05-27",
    "07:32:00Z",
    "[[[[[[[[[[[[[[[[",
    "{a={a={a={a={a={a={a={a={",
    "[1, 2]",
];

/// What the engine's reader alone refuses, on purpose. Anything else that one reader reads and the other refuses is a fault.
const REFUSED: [&str; 3] = [
    "a date or a time, which the engine's values do not hold",
    "values nested deeper than the engine's, less deep than toml_edit's",
    "a line break beside the `=` of a table in braces, which the format's grammar does not have",
];

/// What the engine's reader refuses on purpose too, and no damaged copy comes to: a dotted key that adds to an array of tables, which the
/// format forbids and toml_edit takes.
const ADDS_TO_SECTIONS: &str = "[[a.b]]\n[a]\nb.c.d = 1\n";

/// How many texts came to each end.
#[derive(Default)]
struct Counts {
    alike: usize,
    both_refuse: usize,
    /// Of those, whose errors are on the same line.
    same_line: usize,
    /// How many for each of [`REFUSED`].
    refused: [usize; REFUSED.len()],
}

/// The threads that read damaged copies.
const THREADS: usize = 4;

pub fn run(folders: &[String]) -> Result<(), String> {
    if toml::parse(ADDS_TO_SECTIONS, DEEPEST).is_ok() || Document::parse(ADDS_TO_SECTIONS).is_err()
    {
        return Err(
            "the readers no longer differ on a dotted key that adds to an array of tables"
                .to_owned(),
        );
    }
    let mut files = Vec::new();
    for folder in folders {
        documents(Path::new(folder), &mut files)?;
    }
    let mut texts = Vec::new();
    let mut counts = Counts::default();
    for file in &files {
        let refused = |error: String| format!("{}: {error}", file.display());
        let text = std::fs::read_to_string(file).map_err(|error| refused(error.to_string()))?;
        // A journal of the editor's is several documents, each from a comment of its own.
        let journal = file.extension().is_some_and(|end| end == "journal");
        let parts = if journal {
            let starts = text.match_indices("\n# ").map(|(at, _)| at + 1);
            let starts: Vec<usize> = [0].into_iter().chain(starts).chain([text.len()]).collect();
            starts
                .windows(2)
                .map(|part| &text[part[0]..part[1]])
                .collect()
        } else {
            vec![text.as_str()]
        };
        for text in parts {
            let alike = counts.alike;
            judge(text, &mut counts).map_err(refused)?;
            if counts.alike == alike {
                return Err(refused("it is not read".to_owned()));
            }
            texts.push(text.to_owned());
        }
    }
    if texts.is_empty() {
        return Err("the folders hold no document".to_owned());
    }
    println!("{} documents of the folders", texts.len());
    counts.print();
    times(&texts);

    let mut counts = Counts::default();
    for seed in 0..DRAWN {
        let (text, _) = drawn::document(seed);
        judge(&text, &mut counts)
            .map_err(|error| format!("the document {seed} drawn: {error}\n{text}"))?;
        // Every fourth is damaged below.
        if seed % 4 == 0 {
            texts.push(text);
        }
    }
    println!("{DRAWN} documents drawn at random");
    counts.print();

    // Large files are damaged as the small ones are: those suffice.
    texts.retain(|text| text.len() < 20_000);
    let counts = std::thread::scope(|scope| {
        let threads: Vec<_> = texts
            .chunks(texts.len().div_ceil(THREADS))
            .map(|texts| scope.spawn(|| judge_damaged(texts)))
            .collect();
        let mut all = Counts::default();
        for thread in threads {
            all.add(&thread.join().expect("no reader panics")?);
        }
        Ok::<_, String>(all)
    })?;
    println!("copies damaged at random");
    counts.print();
    Ok(())
}

fn judge_damaged(texts: &[String]) -> Result<Counts, String> {
    let mut counts = Counts::default();
    for text in texts {
        // The same copies whatever the thread.
        let mut random = Random::new(text.len() as u64);
        for _ in 0..DAMAGED {
            let copy = damaged(text, &mut random);
            judge(&copy, &mut counts)
                .map_err(|error| format!("a damaged copy: {error}\n{copy}"))?;
        }
    }
    Ok(counts)
}

/// The documents of `folder` and of the folders in it, by their names.
fn documents(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let refused = |error: std::io::Error| format!("{}: {error}", folder.display());
    let mut entries: Vec<PathBuf> = std::fs::read_dir(folder)
        .map_err(refused)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()
        .map_err(refused)?;
    entries.sort();
    for path in entries {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            if name != "target" && name != ".git" {
                documents(&path, files)?;
            }
        } else if [".toml", ".scene", ".meta", ".layout", ".journal"]
            .iter()
            .any(|end| name.ends_with(end))
        {
            files.push(path);
        }
    }
    Ok(())
}

fn damaged(text: &str, random: &mut Random) -> String {
    let mut copy = text.to_owned();
    for _ in 0..=random.below(3) {
        let place = |copy: &str, random: &mut Random| {
            let mut at = random.below(copy.len() + 1);
            while !copy.is_char_boundary(at) {
                at -= 1;
            }
            at
        };
        let (at, piece) = (place(&copy, random), random.of(PIECES));
        match random.below(4) {
            0 => {
                let mut end = (at + random.below(12)).min(copy.len());
                while !copy.is_char_boundary(end) {
                    end += 1;
                }
                copy.replace_range(at..end, piece);
            }
            1 => {
                // A line said again elsewhere: keys and headers twice.
                let line = copy[..at].rfind('\n').map_or(0, |end| end + 1);
                let end = copy[at..].find('\n').map_or(copy.len(), |end| at + end);
                let line = format!("\n{}\n", &copy[line..end]);
                let to = place(&copy, random);
                copy.insert_str(to, &line);
            }
            _ => copy.insert_str(at, piece),
        }
    }
    copy
}

/// Has both readers read `text`; an error if both read it and one thing differs, or if one alone reads it, but for [`REFUSED`].
fn judge(text: &str, counts: &mut Counts) -> Result<(), String> {
    let ours = toml::parse(text, DEEPEST);
    let theirs = Document::parse(text);
    match (ours, theirs) {
        (Ok(ours), Ok(theirs)) => {
            same_table(&ours, theirs.as_table())?;
            counts.alike += 1;
        }
        (Err(ours), Err(theirs)) => {
            counts.both_refuse += 1;
            let theirs = theirs.span().map(|span| line(text, span.start));
            counts.same_line += usize::from(theirs == Some(line(text, ours.at)));
        }
        (Err(error), Ok(_)) => {
            let next = text.as_bytes().get(error.at);
            let known = match &error.problem {
                Problem::Date => 0,
                Problem::TooDeep => 1,
                Problem::Syntax(what)
                    if (what.starts_with("`=`") || what.starts_with("a value is expected"))
                        && matches!(next, Some(b'\n' | b'\r' | b'#')) =>
                {
                    2
                }
                Problem::Syntax(what) => {
                    let line = line(text, error.at);
                    return Err(format!("the engine's alone refuses line {line}: {what}"));
                }
            };
            counts.refused[known] += 1;
        }
        (Ok(_), Err(error)) => {
            let line = error.span().map(|span| line(text, span.start));
            let what = error.message();
            return Err(format!("toml_edit alone refuses line {line:?}: {what}"));
        }
    }
    Ok(())
}

/// The line of the byte `at`, from 1.
pub fn line(text: &str, at: usize) -> usize {
    1 + text.bytes().take(at).filter(|&byte| byte == b'\n').count()
}

impl Counts {
    fn add(&mut self, other: &Self) {
        self.alike += other.alike;
        self.both_refuse += other.both_refuse;
        self.same_line += other.same_line;
        for (count, other) in self.refused.iter_mut().zip(other.refused) {
            *count += other;
        }
    }

    fn print(&self) {
        println!("  {} read alike by both", self.alike);
        println!(
            "  {} refused by both, {} of them on the same line",
            self.both_refuse, self.same_line
        );
        for (count, what) in self
            .refused
            .iter()
            .zip(REFUSED)
            .filter(|(count, _)| **count > 0)
        {
            println!("  {count} refused by the engine's alone: {what}");
        }
    }
}

fn same_table(ours: &Table<'_>, theirs: &toml_edit::Table) -> Result<(), String> {
    let entries = theirs
        .iter()
        .map(|(name, item)| (theirs.key(name), name, item));
    same_entries(ours, entries.collect())
}

fn same_entries(
    ours: &Table<'_>,
    theirs: Vec<(Option<&toml_edit::Key>, &str, &Item)>,
) -> Result<(), String> {
    let names: Vec<&str> = theirs.iter().map(|(_, name, _)| *name).collect();
    let our_names: Vec<&str> = ours.entries.iter().map(|entry| &*entry.name).collect();
    if names != our_names {
        return Err(format!(
            "the keys {our_names:?} are {names:?} for toml_edit"
        ));
    }
    for (entry, (key, name, item)) in ours.entries.iter().zip(theirs) {
        let key_at = key.and_then(|key| key.span()).map(|span| span.start);
        let at = item.span().map(|span| span.start).or(key_at);
        let places = (Some(entry.key_at as usize), Some(entry.at as usize));
        if places != (key_at, at) {
            return Err(format!(
                "the key {name:?} and its value are at {places:?}, and at {:?} for toml_edit",
                (key_at, at)
            ));
        }
        same(&entry.node, item).map_err(|error| format!("{name:?}, {error}"))?;
    }
    Ok(())
}

fn same(ours: &Node<'_>, theirs: &Item) -> Result<(), String> {
    match (ours, theirs) {
        (Node::Table(ours), Item::Table(theirs)) => same_table(ours, theirs),
        (Node::Sections(ours), Item::ArrayOfTables(theirs)) if ours.len() == theirs.len() => ours
            .iter()
            .zip(theirs.iter())
            .try_for_each(|((at, ours), theirs)| {
                same_place(*at, theirs.span())?;
                same_table(ours, theirs)
            }),
        (ours, Item::Value(theirs)) => same_value(ours, theirs),
        _ => Err(format!("{ours:?} is {theirs:?} for toml_edit")),
    }
}

fn same_value(ours: &Node<'_>, theirs: &Value) -> Result<(), String> {
    let alike = match (ours, theirs) {
        (Node::Text(ours), Value::String(theirs)) => ours == theirs.value(),
        (Node::Integer(ours), Value::Integer(theirs)) => ours == theirs.value(),
        (Node::Float(ours), Value::Float(theirs)) => ours.to_bits() == theirs.value().to_bits(),
        (Node::Boolean(ours), Value::Boolean(theirs)) => ours == theirs.value(),
        (Node::Array(ours), Value::Array(theirs)) if ours.len() == theirs.len() => {
            for ((at, ours), theirs) in ours.iter().zip(theirs.iter()) {
                same_place(*at, theirs.span())?;
                same_value(ours, theirs)?;
            }
            true
        }
        (Node::Table(ours), Value::InlineTable(theirs)) => {
            let entries = theirs.iter().map(|(name, _)| {
                let (key, item) = theirs.get_key_value(name).expect("its own key");
                (Some(key), name, item)
            });
            return same_entries(ours, entries.collect());
        }
        _ => false,
    };
    if alike {
        Ok(())
    } else {
        Err(format!("{ours:?} is {theirs:?} for toml_edit"))
    }
}

fn same_place(ours: u32, theirs: Option<std::ops::Range<usize>>) -> Result<(), String> {
    let theirs = theirs.map(|span| span.start);
    if theirs == Some(ours as usize) {
        return Ok(());
    }
    Err(format!(
        "a value is at {ours}, and at {theirs:?} for toml_edit"
    ))
}

/// Says how long each reader takes for all of `texts`, the best of ten times.
fn times(texts: &[String]) {
    let best = |read: &dyn Fn(&str)| {
        let time = |_| {
            let start = Instant::now();
            texts.iter().for_each(|text| read(text));
            start.elapsed()
        };
        (0..10).map(time).min().unwrap_or(Duration::ZERO)
    };
    let ours = best(&|text| drop(std::hint::black_box(toml::parse(text, DEEPEST))));
    let theirs = best(&|text| drop(std::hint::black_box(Document::parse(text))));
    let size: usize = texts.iter().map(String::len).sum();
    println!("  {size} bytes read in {ours:.1?}, and in {theirs:.1?} by toml_edit");
}
