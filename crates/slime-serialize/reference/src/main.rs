//! The engine's reader of TOML, `src/toml.rs`, judged beside the library whose place it took, and by the format's own suite, `toml-test`.
//!
//! - `slime-serialize-reference decode` reads a document from its standard input and writes the JSON that `toml-test` compares: its decoder.
//! - `slime-serialize-reference compare <folder>…` reads every document of the folders, others drawn at random, and copies of all of them
//!   damaged at random, by both readers. Those that both read must have the same keys, values, order and places.

#[expect(
    dead_code,
    reason = "the texts alone serve here: the library says what they hold"
)]
#[path = "../../tests/drawn/mod.rs"]
mod drawn;
#[path = "../../src/toml.rs"]
mod toml;

mod compare;

use std::io::Read as _;
use std::process::ExitCode;

use toml::{Node, Table};

/// The depth that the engine reads to: `slime_serialize::MAX_DEPTH`.
const DEEPEST: usize = 64;

fn main() -> ExitCode {
    let mut given = std::env::args().skip(1);
    let done = match given.next().as_deref() {
        Some("decode") => decode(),
        Some("compare") => compare::run(&given.collect::<Vec<_>>()),
        _ => Err("give `decode`, or `compare` and folders".to_owned()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn decode() -> Result<(), String> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    // As `slime_serialize::read_file`, which refuses what is not UTF-8 before it reads it.
    let text = String::from_utf8(bytes).map_err(|error| error.to_string())?;
    let root = toml::parse(&text, DEEPEST).map_err(|error| {
        let line = compare::line(&text, error.at);
        format!("line {line}: {:?}", error.problem)
    })?;
    println!("{}", table(&root));
    Ok(())
}

fn table(table: &Table<'_>) -> String {
    let entries = table.entries.iter();
    let entries: Vec<String> = entries
        .map(|entry| format!("{}:{}", quoted(&entry.name), node(&entry.node)))
        .collect();
    format!("{{{}}}", entries.join(","))
}

fn node(value: &Node<'_>) -> String {
    let scalar =
        |kind: &str, value: &str| format!(r#"{{"type":"{kind}","value":{}}}"#, quoted(value));
    match value {
        Node::Text(text) => scalar("string", text),
        Node::Integer(number) => scalar("integer", &number.to_string()),
        Node::Float(number) => scalar("float", &number.to_string().to_lowercase()),
        Node::Boolean(boolean) => scalar("bool", &boolean.to_string()),
        Node::Array(elements) => {
            let elements: Vec<String> = elements.iter().map(|(_, value)| node(value)).collect();
            format!("[{}]", elements.join(","))
        }
        Node::Table(inner) => table(inner),
        Node::Sections(tables) => {
            let tables: Vec<String> = tables.iter().map(|(_, inner)| table(inner)).collect();
            format!("[{}]", tables.join(","))
        }
    }
}

/// `text` as JSON writes it.
fn quoted(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
