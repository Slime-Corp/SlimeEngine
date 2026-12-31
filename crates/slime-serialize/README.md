# slime-serialize

The engine's serialization: values of reflected types written to TOML documents, or to the engine's
binary encoding of the same documents, and read back, from earlier versions of their types too
(`docs/adr/0080-reflection-and-serialization.md`, `docs/adr/0086-serialization.md`,
`docs/adr/0094-the-binary-encoding-of-documents.md`).

## Status

The cooker's metadata files and the world's saves (`docs/adr/0087-the-worlds-documents.md`) are
read and written through it as text, and the world reads and writes scene files through it
(`docs/adr/0091-scene-documents-and-placements.md`,
`docs/adr/0092-a-world-written-back-as-a-scene.md`). The cooker writes scene files, and the typed
properties of glTF nodes, in the binary encoding, which a world reads when it resolves them
(`docs/adr/0095-cooked-scene-files.md`); saves stay text.
The world's commands and the editor's journal are text documents of it, and the editor keeps the
comments of the levels that it writes again (`crates/slime-editor`,
`docs/adr/0134-the-editors-core.md`).

## Role

- `write` and `write_partial`: a value of a registered type, or a part of one, as a document, by
  the engine's own writer: the same value gives the same bytes, with LF line endings, on every
  platform, and what could not be read back is refused.
  TOML lacks enum variants, absent values and the largest integers: the module `format` says how
  a document holds every kind of value, and is the home of those conventions.
- `read`, `read_partial` and `read_file`: the value of a registered type that a document holds,
  whole or in part, brought from the version of its type that the document says to the type's
  version through the type's upgrade (`slime_reflect::Upgrade`). A source is read strictly, a save
  leniently (`Mode`). Errors name the file, the line, the column and the path of the part at fault;
  documents larger, of more values or deeper than a limit (`MAX_SIZE`, `MAX_VALUES`, `MAX_DEPTH`)
  are refused, a text's values counted before it is parsed, so that reading takes memory and time
  bounded by the limits; reading never panics. `read_as` and `write_as` do so for a Rust type's
  value, through a registry of its own.
- `Composer` and `Document`: a document of several values, each at its place, written and read one
  at a time, as the world's saves and scene files hold one per component. Given `References`, they
  write and read references to entities as the names it gives them, and to assets as it names
  them, their IDs unless it says otherwise; without, a reference to an entity is refused.
  `Document::keys`, `is_table` and `error_at` let a program read a document's layout itself, and
  place what it finds wrong at its line and column, as a world reads a scene file;
  `Document::upgrade` brings a document of an earlier layout to the reader's before it is read, as
  a world reads a save of an earlier layout, after which its errors name their path and no line;
  `upgrade_text` does so for a text, and gives the text of its layout now, as a cooker converts scene
  files. `Composer::versions_at` writes the versions of the types that a table holds in that table
  rather than at the document's top, so that two people's changes stay apart, and
  `Document::versions_at` reads them; `Document::has_versions` tells whether some are at the top.
  `Composer::with_headers` gives each table of a table a header of its own.
  `Composer::table` makes a table that holds nothing yet, and `Composer::without_defaults` leaves
  out the fields that hold their defaults, as a world writes a scene file.
- `encode` and `Document::parse_binary`: the same documents in the engine's binary encoding,
  without their types, encoded from a text, a composer's too, by a program that knows no type such
  as a cooker, and read through the same reader as text, strict and lenient alike; errors name the
  byte. `is_binary` tells them from a text. The module `format` lays out its bytes.
- `keep_comments`: the comments of a document written by hand, put back where they were in the
  document that a program writes in its place, as the editor writes a level again
  (`docs/adr/0134-the-editors-core.md`). `keep_comments_among` does so for a document whose tables may
  come from others, as an entity moved from one file of a level to another keeps its comments.

## Entry points

```rust
use slime_reflect::{Reflect, Registry};
use slime_serialize::{Mode, read, write};

/// A door, which an earlier version called `closed`.
#[derive(Debug, PartialEq, Reflect)]
#[reflect(name = "my_game::Door")]
struct Door {
    #[reflect(alias = "closed")]
    open: bool,
}

let mut registry = Registry::new();
registry.register::<Door>();
let text = write(&registry, "my_game::Door", &Door { open: true }.to_value()).expect("a door");
assert_eq!(text, "open = true\n");
let read = read(&registry, "my_game::Door", "closed = false", Mode::Strict).expect("by its alias");
assert_eq!(Door::from_value(&read.value), Ok(Door { open: false }));
```

The rustdoc holds the contracts: the format, what each function refuses, and the limits.

## Dependencies

`slime-reflect`, whose descriptions lead both ways; `thiserror`, for its error type.

## The reader of TOML, and what judges it

`src/toml.rs` reads version 1.1 of TOML whole, but for dates and times, which the engine's values do not hold: it refuses one at its place, whatever it says.
`tests/toml.rs` holds it to each rule of the format, on documents drawn at random too, at every run.

`reference/`, a workspace apart, holds `toml_edit`, the library whose place it took, which no crate of the engine's sees through it. Its program compares the two on every
document of the folders that it is given, on 20,000 drawn at random and on copies of them damaged at random: the same keys, values, order and places, and the same texts refused,
but for what it names, where the engine's reader refuses more. It is the decoder of [`toml-test`](https://github.com/toml-lang/toml-test) too, the format's own suite. From the
repository's root, in the shell of `nix develop`, which holds `toml-test`:

```sh
cargo build --release --locked --manifest-path crates/slime-serialize/reference/Cargo.toml --target-dir target/slime-serialize-reference
target/slime-serialize-reference/release/slime-serialize-reference compare .
crates/slime-serialize/reference/suite.sh target/slime-serialize-reference/release/slime-serialize-reference
```

`scripts/check.sh` runs the suite, in its part `headless`. `suite.sh` names one by one the 23 valid documents that hold a date or a time, and are refused for it; the other
191 are read to the right values, and the 467 that are not TOML refused (`toml-test` 2.2.0, 2026-12-31).

## Must not

- Write TOML through another writer: the bytes of a document must not depend on a library's
  version.
- Write or read an entity's handle, which holds within one run only: a document names entities as
  its `References` do.
- Depend on `serde`: reflection describes every type that it writes
  (`docs/adr/0080-reflection-and-serialization.md`).
