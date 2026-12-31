//! The reader of TOML 1.1 by itself (`src/toml.rs`): documents drawn at random are read as they were
//! written, each rule of the format refuses what breaks it at its place, and no text makes it panic,
//! run out of its stack, or take a time out of proportion with its size.
//!
//! `toml-test`, the format's own suite, judges it too, and it is compared with the library whose place
//! it took, by the program of `reference/`.

mod drawn;
#[path = "../src/toml.rs"]
mod toml;

use std::time::{Duration, Instant};

use drawn::Random;
use toml::{Error, Node, Problem, Table, parse};

/// The depth that the tests read to, unless they test it: that of the engine's documents.
const DEEPEST: usize = 64;

/// The document `text` as a line of text: keys in quotes, `:` for `=`, a table in braces, an array of tables
/// under headers in brackets marked by a `*`.
fn read(text: &str) -> String {
    let root = parse(text, DEEPEST).unwrap_or_else(|error| panic!("{text:?}: {error:?}"));
    table(&root)
}

fn table(table: &Table<'_>) -> String {
    let entries = table.entries.iter();
    let entries: Vec<String> = entries
        .map(|entry| format!("{:?}: {}", entry.name, node(&entry.node)))
        .collect();
    format!("{{{}}}", entries.join(", "))
}

fn node(value: &Node<'_>) -> String {
    match value {
        Node::Text(text) => format!("{text:?}"),
        Node::Integer(number) => format!("{number}"),
        Node::Float(number) => format!("{number:?}"),
        Node::Boolean(boolean) => format!("{boolean}"),
        Node::Array(elements) => {
            let elements: Vec<String> = elements.iter().map(|(_, value)| node(value)).collect();
            format!("[{}]", elements.join(", "))
        }
        Node::Table(inner) => table(inner),
        Node::Sections(tables) => {
            let tables: Vec<String> = tables.iter().map(|(_, inner)| table(inner)).collect();
            format!("*[{}]", tables.join(", "))
        }
    }
}

/// Holds `read` to what was `drawn`: names, values, order and places.
fn same_table(read: &Table<'_>, drawn: &[drawn::Entry], text: &str) {
    let names = |entry: &drawn::Entry| entry.name.clone();
    assert_eq!(
        read.entries
            .iter()
            .map(|entry| entry.name.to_string())
            .collect::<Vec<_>>(),
        drawn.iter().map(names).collect::<Vec<_>>(),
        "{text}"
    );
    for (place, (read_entry, drawn)) in read.entries.iter().zip(drawn).enumerate() {
        let name = &drawn.name;
        assert_eq!(read_entry.key_at as usize, drawn.key_at, "{name}:\n{text}");
        assert_eq!(read_entry.at as usize, drawn.at, "{name}:\n{text}");
        assert_eq!(read.find(name), Some(place), "{name}:\n{text}");
        same(&read_entry.node, &drawn.node, text);
    }
}

fn same(read: &Node<'_>, drawn: &drawn::Node, text: &str) {
    match (read, drawn) {
        (Node::Text(a), drawn::Node::Text(b)) => assert_eq!(a, b, "{text}"),
        (Node::Integer(a), drawn::Node::Integer(b)) => assert_eq!(a, b, "{text}"),
        (Node::Float(a), drawn::Node::Float(b)) => assert_eq!(a.to_bits(), b.to_bits(), "{text}"),
        (Node::Boolean(a), drawn::Node::Boolean(b)) => assert_eq!(a, b, "{text}"),
        (Node::Array(a), drawn::Node::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{text}");
            for ((at, a), (drawn_at, b)) in a.iter().zip(b) {
                assert_eq!(*at as usize, *drawn_at, "{text}");
                same(a, b, text);
            }
        }
        (Node::Table(a), drawn::Node::Table(b)) => same_table(a, b, text),
        (Node::Sections(a), drawn::Node::Sections(b)) => {
            assert_eq!(a.len(), b.len(), "{text}");
            for ((at, a), (drawn_at, b)) in a.iter().zip(b) {
                assert_eq!(*at as usize, *drawn_at, "{text}");
                same_table(a, b, text);
            }
        }
        _ => panic!("{read:?} is not {drawn:?}:\n{text}"),
    }
}

#[test]
fn documents_drawn_at_random_are_read_as_they_were_written() {
    let mut longest = 0;
    for seed in 0..3000 {
        let (text, drawn) = drawn::document(seed);
        let read = parse(&text, DEEPEST)
            .unwrap_or_else(|error| panic!("the document {seed}, {error:?}:\n{text}"));
        same_table(&read, &drawn, &text);
        longest = longest.max(text.len());
    }
    assert!(longest > 5000, "documents of every size: {longest}");
}

#[test]
fn values_are_read_as_the_format_says() {
    for (text, values) in [
        ("", "{}"),
        ("\u{feff}a = 1", r#"{"a": 1}"#),
        ("\r\n \t# é\n", "{}"),
        // Numbers.
        (
            "a = +0\nb = -0\nc = -9_223_372_036_854_775_808",
            r#"{"a": 0, "b": 0, "c": -9223372036854775808}"#,
        ),
        (
            "a = 0xDEAD_beef\nb = 0o0755\nc = 0b0_1",
            r#"{"a": 3735928559, "b": 493, "c": 1}"#,
        ),
        (
            "a = 1e06\nb = -2E-2\nc = 6.626e-34\nd = 9_224.6_5\ne = -0.0",
            r#"{"a": 1000000.0, "b": -0.02, "c": 6.626e-34, "d": 9224.65, "e": -0.0}"#,
        ),
        (
            "a = inf\nb = +inf\nc = -inf\nd = nan\ne = 1e-999",
            r#"{"a": inf, "b": inf, "c": -inf, "d": NaN, "e": 0.0}"#,
        ),
        // Texts.
        (
            r#"a = "\b\t\n\f\r\e\"\\\x7f\u00e9\U0001F600""#,
            r#"{"a": "\u{8}\t\n\u{c}\r\u{1b}\"\\\u{7f}é😀"}"#,
        ),
        (
            "a = 'C:\\n\"'\nb = ''\nc = \"\"",
            r#"{"a": "C:\\n\"", "b": "", "c": ""}"#,
        ),
        (
            "a = \"\"\"\n\n1\r\n2\"\"\"\nb = '''\r\n'\\'''''",
            r#"{"a": "\n1\r\n2", "b": "'\\''"}"#,
        ),
        (
            "a = \"\"\"\"\"1\"\"2\"\"\"\"\"\nb = \"\"\"\"\"\"",
            r#"{"a": "\"\"1\"\"2\"\"", "b": ""}"#,
        ),
        ("a = \"\"\"1 \\  \r\n\n \t 2\\\n\"\"\"", r#"{"a": "1 2"}"#),
        // Arrays and tables in braces, on several lines, with a comma at their end.
        (
            "a = [\n# one\n1 # two\n, [ ], [2,],\n]",
            r#"{"a": [1, [], [2]]}"#,
        ),
        (
            "a = { b = 1, # one\n c.d = 2,\r\n c . 'e' = {}, }",
            r#"{"a": {"b": 1, "c": {"d": 2, "e": {}}}}"#,
        ),
        // Keys.
        (
            "1.2 = 3\n\"\" = 1\n'é \"' = 2\ninf = 1\n-_ = 2",
            r#"{"1": {"2": 3}, "": 1, "é \"": 2, "inf": 1, "-_": 2}"#,
        ),
        (
            "a.b = 1\n\"a\" . 'c' = 2\n[a.d]\ne = 3",
            r#"{"a": {"b": 1, "c": 2, "d": {"e": 3}}}"#,
        ),
        // Headers.
        (
            "[ a . b ] # c\nx = 1\n\t[a]\nc = 1",
            r#"{"a": {"b": {"x": 1}, "c": 1}}"#,
        ),
        (
            "[a.b]\nx = 1\n[a]\nc = 2",
            r#"{"a": {"b": {"x": 1}, "c": 2}}"#,
        ),
        (
            "[a.b.c]\n[a]\nb.d = 1",
            r#"{"a": {"b": {"c": {}, "d": 1}}}"#,
        ),
        (
            "[[a]]\nx = 1\n[a.b]\ny = 2\n[[a.c]]\n[[a]]\n[a.b]\n[[a.c]]\n[[a.c]]",
            r#"{"a": *[{"x": 1, "b": {"y": 2}, "c": *[{}]}, {"b": {}, "c": *[{}, {}]}]}"#,
        ),
        // A table that its header defines after others named it stands where that header does.
        (
            "[a.x]\n[b]\n[a]\ny = 1\n[c]",
            r#"{"b": {}, "a": {"x": {}, "y": 1}, "c": {}}"#,
        ),
        ("[a.x]\n[b]\n[a.y]", r#"{"a": {"x": {}, "y": {}}, "b": {}}"#),
    ] {
        assert_eq!(read(text), values, "{text:?}");
    }
}

/// Each text is refused at the mark `¦`, which is no part of it, with a message that holds what is
/// beside it.
#[test]
fn each_rule_refuses_what_breaks_it_at_its_place() {
    for (marked, message) in [
        // Keys and what follows a value.
        ("a = 1\n¦= 2", "a key is expected"),
        ("¦é = 1", "a key is expected"),
        ("a. ¦= 1", "a key is expected"),
        ("a¦", "`=` and a value"),
        ("a ¦\n= 1", "`=` and a value"),
        ("\"\"¦\"a\"\"\" = 1", "`=` and a value"),
        ("a = { b ¦\n= 1 }", "`=` and a value"),
        ("a = 1 ¦b = 2", "nothing but a comment may follow a value"),
        (
            "a = ''''1'''''¦'",
            "nothing but a comment may follow a value",
        ),
        ("[a] ¦b = 2", "nothing but a comment may follow a header"),
        ("a = 1 ¦\r", "nothing but a comment"),
        // Headers.
        ("[¦]", "a key is expected"),
        ("[ ¦[a]]", "a key is expected"),
        ("[a¦\n]", "`]` is expected"),
        ("[[a¦] ]", "`]]` is expected"),
        // Values.
        ("a = ¦", "a value is expected"),
        ("a = ¦\n1", "a value is expected"),
        ("a = [¦,]", "a value is expected"),
        ("a = ¦é", "a value is expected"),
        ("a = [1, 2 ¦3]", "`,` or `]`"),
        ("a = [1, 2 ¦}", "`,` or `]`"),
        ("a = { b = 1 ¦c = 2 }", "`,` or `}`"),
        ("a = { b = 1, ¦, }", "a key is expected"),
        ("a = ¦[1, [2]", "not closed by `]`"),
        ("a = ¦[1, #", "not closed by `]`"),
        ("a = [¦{ b = 1 ", "not closed by `}`"),
        ("a = ¦{ b = 1,", "not closed by `}`"),
        // Numbers and words.
        ("a = ¦True", "text is written in quotes"),
        ("a = ¦+true", "text is written in quotes"),
        ("a = ¦_1", "text is written in quotes"),
        ("a = ¦infinity", "text is written in quotes"),
        ("a = ¦.5", "before a number's point"),
        ("a = ¦-.5", "before a number's point"),
        ("a = ¦5.", "after a number's point"),
        ("a = ¦5._1", "after a number's point"),
        ("a = ¦5e", "exponent mark"),
        ("a = ¦5e+-1", "exponent mark"),
        ("a = ¦5.1_", "not a number"),
        ("a = ¦1__2", "not a number"),
        ("a = ¦1.2.3", "not a number"),
        ("a = ¦1a", "not a number"),
        ("a = ¦0X1", "not a number"),
        ("a = ¦-0x1", "not a number"),
        ("a = ¦01", "needless zero"),
        ("a = ¦-0_1.5", "needless zero"),
        ("a = ¦0x", "digits of base 16"),
        ("a = ¦0x_1", "digits of base 16"),
        ("a = ¦0o8", "digits of base 8"),
        ("a = ¦0b12", "digits of base 2"),
        ("a = ¦9223372036854775808", "past those of 64 bits"),
        ("a = ¦0x8000000000000000", "past those of 64 bits"),
        ("a = ¦-1e999", "past those of a 64-bit float"),
        // Texts.
        ("a = ¦\"b", "no end quote"),
        ("a = ¦\"b\n\"", "no end quote on its line"),
        ("¦'b\r\n' = 1", "no end quote on its line"),
        ("a = ¦\"\"\"b\n\"\"", "no end quote"),
        ("a = ¦'''b\\'", "no end quote"),
        ("a = \"¦\\a\"", "none of TOML's escapes"),
        ("a = \"b¦\\", "none of TOML's escapes"),
        ("a = \"¦\\\n\"", "none of TOML's escapes"),
        ("a = \"\"\"¦\\ b\"\"\"", "the last of its line"),
        ("a = \"¦\\x1\"", "2 hexadecimal digits"),
        ("a = \"¦\\u+123\"", "4 hexadecimal digits"),
        ("a = \"¦\\ud800\"", "4 hexadecimal digits"),
        ("a = \"¦\\U00110000\"", "8 hexadecimal digits"),
        ("a = \"¦\\U0010FFF", "8 hexadecimal digits"),
        ("a = \"é¦\u{1}\"", "control character U+0001"),
        ("a = '¦\u{7f}'", "control character U+007F"),
        ("a = '''¦\r'''", "control character U+000D"),
        ("# é ¦\u{0}", "control character U+0000"),
        ("#¦\r", "control character U+000D"),
        // A key given twice, however it is written.
        ("\na = 1\n¦'a' = 2", "given already, on line 2"),
        ("a.b = 1\na.¦b = 2", "given already, on line 1"),
        ("a = { b = 1, ¦b = 2 }", "given already, on line 1"),
        ("a.b = 1\n¦a = 2", "given already, on line 1"),
        ("[a]\n[b]\n[¦a]", "given already, on line 1"),
        ("[a.b]\n[a]\n[¦a]", "given already, on line 2"),
        ("[a.b]\n[a]\n¦b = 1", "given already, on line 1"),
        ("[a]\nb.c = 1\n[a.¦b]", "given already, on line 2"),
        ("[a.b.c]\n[a]\nb.d = 1\n[a.¦b]", "given already, on line 1"),
        ("[a]\n[[¦a]]", "given already, on line 1"),
        ("[a.b]\n[[¦a]]", "given already, on line 1"),
        ("[[a]]\n[¦a]", "given already, on line 1"),
        ("a = [{}]\n[[¦a]]", "given already, on line 1"),
        ("a = {}\n[¦a]", "given already, on line 1"),
        // What nothing is added to.
        ("a = 1\n¦a.b = 2", "nothing can be added here"),
        ("a = {}\n¦a.b = 2", "nothing can be added here"),
        ("a = { b = {}, ¦b.c = 2 }", "nothing can be added here"),
        ("a = {}\n[¦a.b]", "nothing can be added here"),
        ("a = { b.c = 1 }\n[¦a.b.d]", "nothing can be added here"),
        ("a = [{}]\n[¦a.b]", "nothing can be added here"),
        ("[a.b.c]\n[a]\nb.¦c.d = 1", "nothing can be added here"),
        ("[[a.b]]\n[a]\n¦b.c = 1", "nothing can be added here"),
        ("[[a.b]]\n[a]\n¦b.c.d = 1", "nothing can be added here"),
    ] {
        let at = marked.find('¦').expect("a mark");
        let text = marked.replacen('¦', "", 1);
        let error = parse(&text, DEEPEST).expect_err(marked);
        let Problem::Syntax(what) = &error.problem else {
            panic!("{marked:?}: {error:?}");
        };
        assert!(what.contains(message), "{marked:?}: {what}");
        assert_eq!(error.at, at, "{marked:?}: {what}");
    }
}

#[test]
fn a_date_or_a_time_is_refused_where_it_stands() {
    for (text, at) in [
        ("a = 1979-05-27", 4),
        ("a = 1979-05-27T07:32:00Z", 4),
        ("a = [1, 07:32]", 8),
        // Right or not: none is read.
        ("a = 1979-99-99 x", 4),
    ] {
        let error = parse(text, DEEPEST).expect_err(text);
        let problem = Problem::Date;
        assert_eq!(error, Error { at, problem }, "{text}");
    }
}

/// Each way to nest values, the deepest at the level `levels`, 4 at least, the root's being the first;
/// and the byte where the last level starts.
fn nested(levels: usize) -> [(String, usize); 6] {
    let within = levels - 2;
    let keys = "a.".repeat(within);
    // An array of tables is a level, and so is each table in it.
    let below = "a.".repeat(within - 1);
    let (open, close) = ("[".repeat(within), "]".repeat(within));
    let (brace, end) = ("{b=".repeat(within), "}".repeat(within));
    [
        (format!("a = {open}1{close}"), 4 + within),
        (format!("a = {brace}1{end}"), 2 + 3 * within),
        (format!("{keys}a = 1"), 2 * within),
        (format!("[{keys}a]"), 1 + 2 * within),
        (format!("[[{below}a]]"), 2 * within),
        (format!("[[a]]\n[{below}a]"), 5 + 2 * within),
    ]
}

#[test]
fn values_nest_as_deep_as_allowed_and_no_deeper() {
    for deepest in [4, 5, DEEPEST] {
        for (text, _) in nested(deepest) {
            parse(&text, deepest).unwrap_or_else(|error| panic!("{text}: {error:?}"));
        }
        for (text, at) in nested(deepest + 1).into_iter().chain(nested(100_000)) {
            let error = parse(&text, deepest).expect_err(&text);
            assert_eq!(error.problem, Problem::TooDeep, "{deepest}, {text:.300}");
            assert!(
                error.at == at || text.len() > 1000,
                "{deepest}, {text}: {}, not {at}",
                error.at
            );
        }
    }
}

/// The stack that reading the deepest document may take, in a debug build, whose calls take the most.
const STACK: usize = 256 << 10;

#[test]
fn the_deepest_document_is_read_on_a_small_stack() {
    let reading = std::thread::Builder::new().stack_size(STACK).spawn(|| {
        for (text, _) in nested(DEEPEST) {
            assert!(parse(&text, DEEPEST).is_ok());
        }
    });
    let read = reading.expect("a thread").join();
    read.expect("the stack suffices");
}

/// Drawn documents cut at every byte, and changed at random by pieces of TOML, are read or refused at a
/// place within them.
#[test]
fn damaged_documents_are_refused_or_read_never_a_panic() {
    const PIECES: [&str; 24] = [
        "\"", "'", "\"\"\"", "'''", "[", "]", "[[", "]]", "{", "}", "=", ".", ",", "#", "\n", "\r",
        "\\", "\\u", "_", "-", "0x", "e", "\u{0}", "é",
    ];
    let check = |text: &str| {
        if let Err(error) = parse(text, DEEPEST) {
            assert!(text.is_char_boundary(error.at), "{error:?}:\n{text}");
        }
    };
    let mut random = Random::new(1);
    for seed in 0..150 {
        let (text, _) = drawn::document(seed);
        if text.len() > 3000 {
            continue;
        }
        let ends: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
        for &end in &ends {
            check(&text[..end]);
            // Two pieces, the later one first, so that the other's place stays right.
            let other = ends[random.below(ends.len())];
            let mut changed = text.clone();
            for at in [end.max(other), end.min(other)] {
                changed.insert_str(at, random.of(&PIECES));
            }
            check(&changed);
        }
    }
}

/// Texts of a few megabytes that would take minutes if a part of the reading went over the same bytes or
/// entries again and again.
#[test]
fn the_time_is_linear_in_the_size_of_the_text() {
    let many =
        |count: usize, line: &dyn Fn(usize) -> String| -> String { (0..count).map(line).collect() };
    let count = 100_000;
    let texts = [
        many(count, &|index| format!("k{index} = 1\n")),
        // Each table named before its header, which moves it to its end, the last one first.
        many(count, &|index| format!("[k{index}.a]\n"))
            + &many(count, &|index| format!("[k{}]\n", count - 1 - index)),
        many(count, &|_| "[[a]]\n[a.b]\n".to_owned()),
        many(count, &|index| format!("a.b.k{index} = 1\n")),
        format!("a = '''{}'''", "'' ".repeat(count)),
        format!("a = \"\"\"{}\"\"\"", "\\\n\\\\".repeat(count)),
        format!("\"{}\" = 1", "é".repeat(10 * count)),
        format!("{} = 1", "a.".repeat(10 * count)),
        format!("a = {}", "[".repeat(10 * count)),
        format!("a = 0{}", "_0".repeat(10 * count)),
    ];
    for text in texts {
        let start = Instant::now();
        let _ = parse(&text, DEEPEST);
        let took = start.elapsed();
        assert!(took < Duration::from_secs(5), "{took:?}: {text:.40}");
    }
}
