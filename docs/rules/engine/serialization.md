# Documents: text, binary, versions, bounds

Concerns: `crates/slime-serialize`

How the engine writes values to files and reads them back. A *document* is a file of such values, as text or in the
engine's binary encoding. It concerns whoever adds a kind of file, or changes a type or a layout that files hold. The
crate is `slime-serialize`; how a type is described, and brought from an older version, is in
[Reflection](reflection.md).

## One way to write a file

- **A document is written and read through reflection,** never `serde`: a type is described once, and types without a
  Rust type behind them are written too. `serde` is for the messages of agents.
  ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md))
- **Some files are not documents.** What the cooker makes of images and glTF files, and its manifest, have
  [formats of their own](cooking.md). The themes, style sheets, shortcuts and layouts of the interface are
  [KDL](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/documents.md). ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0089](../../adr/0089-scenes-and-prefabs.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **Text is TOML:** what people write, such as scene files and metadata files, and saves, until
  [their new file](save-files.md#not-built-yet) replaces the text.
  ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **Only `slime-serialize` reads and writes TOML,** by code of its own: the same value gives the same bytes on every
  system, and a text is read alike everywhere. It reads version 1.1 of the format whole, but for dates and times, which
  no value of the engine's holds. [What judges it](../../../crates/slime-serialize/README.md#the-reader-of-toml-and-what-judges-it)
  runs again before a change of the reader is merged. ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0086](../../adr/0086-serialization.md))
- **A table stands where its own header does,** even when another header named it before, as `[a.b]` names `a`; one without
  a header, where it is first named. TOML gives tables no order, but a scene file's entities have one, and what is cooked
  from it keeps it.
- **What TOML lacks,** an enum's variants, an absent value, the largest integers, has one convention, in the rustdoc of
  `slime_serialize::format`. Keys that start with `$` are the format's: no field, variant or alias takes one.
  ([ADR-0086](../../adr/0086-serialization.md))
- **A writer refuses what a reader would refuse,** a number out of its field's range or a document too large, so that
  what is written can be read. ([ADR-0086](../../adr/0086-serialization.md),
  [ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))
- **The comments of a file that people wrote** are kept when the editor or `slime-cook upgrade` writes it again:
  `keep_comments_among` and `upgrade_text` put them back, since the writer writes none. Those of what the file no
  longer holds go with it; those within a value written on several lines are lost ([known debt](../../debt.md)).
  ([ADR-0134](../../adr/0134-the-editors-core.md), [ADR-0362](../../adr/0362-levels-of-several-files.md))

## Versions

- **A document says the version of its format, and of each type that it holds.** A version left out is 1: a document
  whose types never changed says none. ([ADR-0086](../../adr/0086-serialization.md))
- **The types' versions stand at its top,** under `$versions`, or in the table that holds the values
  (`Composer::versions_at`). A scene file has them in each entity's block: at the top, merging two branches could read
  one's values at the other's version, without a word. ([ADR-0086](../../adr/0086-serialization.md),
  [ADR-0362](../../adr/0362-levels-of-several-files.md))
- **An earlier version of a type is still read,** through its [upgrade](reflection.md#a-types-description). Files of
  earlier versions are committed, and tests load them. ([ADR-0080](../../adr/0080-reflection-and-serialization.md))
- **A later version is refused,** of the format, of a type or of the binary encoding.
  ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0094](../../adr/0094-the-binary-encoding-of-documents.md))

## Reading

- **Strict for what people write, lenient for saves** (`Mode`). A field that the type does not have is an error in the
  first; in a save, it is left out with a warning. ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0086](../../adr/0086-serialization.md))
- **Reading never panics.** An error names the file, the path of the property, and the line and column in a text, or the
  byte in the binary encoding. ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0094](../../adr/0094-the-binary-encoding-of-documents.md))
- **Memory is bounded before it is taken.** A document has a largest size, count of values and depth (`MAX_SIZE`,
  `MAX_VALUES`, `MAX_DEPTH`), the same as text and in binary; a text's values are counted before it is parsed. A lenient
  reading keeps its first warnings (`MAX_WARNINGS`) and counts the rest.
  ([ADR-0086](../../adr/0086-serialization.md), [ADR-0094](../../adr/0094-the-binary-encoding-of-documents.md),
  [ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))

## References

- **An entity is written by a name, never by its handle,** which means nothing in another run. Who reads or writes the
  document gives the names (`References`): [identities](identities.md) in a save, paths from the scene's root in a scene
  file, and `""` for no entity. Without names, a reference to an entity is refused.
  ([ADR-0086](../../adr/0086-serialization.md), [ADR-0087](../../adr/0087-the-worlds-documents.md),
  [ADR-0091](../../adr/0091-scene-documents-and-placements.md))
- **An asset is written by its ID,** unless the document names it otherwise, as a scene file does through its table of
  assets. ([ADR-0086](../../adr/0086-serialization.md),
  [ADR-0091](../../adr/0091-scene-documents-and-placements.md))

## The binary encoding

- **For cooked data:** scene files are cooked into it, to be read without parsing text.
  ([ADR-0080](../../adr/0080-reflection-and-serialization.md), [ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **It holds what the text holds,** read through the same code, to the same values, with the same upgrades, warnings
  and strictness. ([ADR-0094](../../adr/0094-the-binary-encoding-of-documents.md))
- **It holds no types,** so that the cooker encodes a game's files without knowing its types.
  ([ADR-0089](../../adr/0089-scenes-and-prefabs.md), [ADR-0094](../../adr/0094-the-binary-encoding-of-documents.md))
- **It is made from a text alone** (`encode`), even when a program made the document: so one document has one encoding,
  the same on every system. ([ADR-0089](../../adr/0089-scenes-and-prefabs.md),
  [ADR-0094](../../adr/0094-the-binary-encoding-of-documents.md))
- **A change of its layout raises its version** (`format::BINARY_VERSION`), which older programs refuse. Cooked data is
  cooked again from its sources. ([ADR-0094](../../adr/0094-the-binary-encoding-of-documents.md))

## Not built yet

- **What a program does not know,** a component or a field, will be kept whole and written back, by the same means in
  two places: in the levels that the editor opens, at
  [M6c.6a3](../../plan/m6c.6a3.md), while a game goes on refusing the scene; and in
  saves, at [M7.6](../../plan/m7.6.md). Until then, the editor refuses such a level, and a
  save written again loses it. ([ADR-0155](../../adr/0155-the-editors-design.md),
  [ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))

## See also

- [Scenes, prefabs and levels of several files](scenes.md), and [a save's file](save-files.md): their layouts, each
  with a version of its own
- [The files read and written](files-read.md): damaged files, and how a file is written safely
