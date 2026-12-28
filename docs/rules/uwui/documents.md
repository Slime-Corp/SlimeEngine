# uwui's documents in KDL, and their versions

Concerns: `crates/uwui-kdl`, `crates/uwui/src/document.rs`, `crates/uwui-agent-channel/src/grants.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

The files of an interface that are not code: how they are written, what reads them, and what a change of their format must respect.
Today they are themes, style sheets, tables of shortcuts, docks' layouts, and the *grants* by which a person lets an agent in. The
crates are `uwui`, `uwui-kdl`, `uwui-macros` and `uwui-agent-channel`.

KDL is a language for documents made of nodes. Each node has a name, arguments, properties and a block of children:

```kdl
version 1
menu {
    select kind=Menu
    paint background=$raised border_width=1 {
        radii 4 4 4 4
    }
    transition duration=(ms)120
}
```

## One notation, one reader

- **Every document of uwui is in KDL 2.0,** an application's settings too when they come, and [a game's screens](screens.md). The
  engine's own text [stays in TOML](../engine/serialization.md).
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md),
  [ADR-0333](../../adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md))
- **uwui reads them with a reader of its own, `uwui-kdl`:** not with `serde` or `toml`, nor with the crate `kdl`, which recurses
  without a bound, so that a bad file could end the program.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **`uwui-kdl` depends on no crate,** and stands below `uwui` and `uwui-macros`, so that a macro can read a document while a program
  is built. It knows the syntax alone; what a node means belongs to the code that calls it.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **It reads within limits,** which its caller may lower: the text's size, the depth of its blocks, its count of nodes and entries.
  It never recurses, and its time grows with the text alone.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **An error has its line, its column and what is wrong.** The reader stops at the first error of syntax; `uwui`, above it, gathers its
  own, up to a cap. ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **`uwui-kdl` alone writes KDL's values,** names, texts and numbers, for whatever writes a document. A number is written so that it
  reads back to the same `f32`. ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **KDL's official tests check the reader.** They are kept with their own licence, CC BY-SA 4.0, their authors credited, out of
  uwui's published package. Where they differ from KDL's specification, the specification wins.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **So do hostile inputs,** at each `cargo test`: damaged files, random inputs from a seed that a failure prints, and what was read
  written, then read again to the same tree.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))

## How a document is written

Agents' grants, which `uwui-agent-channel` reads apart, do not follow all of these.

- **Types map onto KDL by one set of rules:**
  - a value is a property, `border_width=1`;
  - a struct is a child node named by its field, `padding start=4 end=4`;
  - an array or a list of values is a child node whose arguments are its elements, `radii 4 4 4 4`;
  - a list of structs is one child node for each of them;
  - a variant of an enum is an identifier, `direction=Column`, or, if it holds a struct, a child node named by the variant.

  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **An option left out is left as it is; `#null` empties it.** An option that holds a struct is set whole: `shadow color=$shadow`
  resets the shadow's offset, blur and spread.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **An annotation is a unit,** `(ms)120`, `(%)50`. A length without one is in logical pixels; a duration always writes its own.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **`$name` names a theme's value,** wherever a value goes, a text included; a text that starts with `$` writes `$$`. It never stands
  for a name, as a class, a key or a command: a name that starts with `$` is refused, without an escape.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **A theme gives each value's kind by its group:** `color`, `length`, `duration`, `number` or `text`. A name is given once across the
  groups. So a rule that names a value of another kind is refused. ([Themes](themes.md) says what the values are for.)
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **What means once and is given twice is refused:** a name, a rule, a scope, a group, a field. `uwui-kdl` keeps both, as KDL allows;
  the code above it refuses them. ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **What a person writes by hand is read strictly:** a field that the reader does not know is an error.
  ([ADR-0229](../../adr/0229-styles-typed-as-declarations.md), [M6d.3](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d3--documents-in-kdl))
- **What a program saves, as a dock's layout, is read leniently:** what the reader does not know is left out, with a warning. The
  program writes the version in it. ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **Two extensions name a file,** `dark.theme.kdl`, `editor.style.kdl`, `editor.keys.kdl`, `editor.layout.kdl`: text editors see KDL,
  and the engine's cooker sees the kind. `.gitattributes` fixes the ends of its lines.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))

## Versions

- **Each document starts with its format's version,** the node `version 1`. One without it reads as version 1, but for
  [a dock's layout](dock.md#a-layout-kept), which must have it.
  ([ADR-0286](../../adr/0286-every-document-of-uwui-versioned-as-dock-layouts-are.md))
- **A node `version` anywhere but first is refused.** So no rule of a style sheet is named `version`.
  ([ADR-0286](../../adr/0286-every-document-of-uwui-versioned-as-dock-layouts-are.md))
- **A change of what a format means is a new version.** It comes with its migration, done as an older document is read, and each
  version has a fixture in the reader's tests, read and migrated. A dock's layout follows
  [a rule of its own](dock.md#a-layout-kept).
  ([ADR-0286](../../adr/0286-every-document-of-uwui-versioned-as-dock-layouts-are.md))
- **A document of a later version than the reader knows is refused,** with a message that names both versions. A whole number above
  the reader's is a later version, whatever else its node holds. A file that a program writes is never written over then: a later
  program's work is not lost. ([ADR-0286](../../adr/0286-every-document-of-uwui-versioned-as-dock-layouts-are.md))

## Not built yet

- **One macro names an application's files,** `files!("ui")`, at [uwui's Stage 1](stages.md). It reads a folder of themes and style
  sheets, and of [a game's screens](screens.md) once these are built. It embeds every file in every build, development builds
  included, since the web and Android cannot see the author's files; under [`uwui dev`](reload.md), the text sent replaces the
  embedded one. A file that does not read fails the build.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **Two things are shown as it is built:** a plain `cargo build` ships each file as saved, one added or removed included, which stable
  Rust does not track by itself; and a save under `uwui dev` does not make `dx`, which reloads Rust's code, build again.
  ([ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **A fuzzer guided by coverage** runs on the reader in uwui's CI, at its Stage 1. It calls the function that the random inputs call
  today, unchanged. ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **A tool that edits a file** changes its text there alone, and keeps the order, the comments and the formatting of the rest. It
  waits for the engine's visual editor, before the engine's Stage 11.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md),
  [ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))

## See also

- [Style sheets, an element's own style, transitions](styles.md) and [Input and focus](input.md): what a rule and a shortcut do
- [Who lets an agent in](agent-rights.md): the grants
- [uwui's colour](colour.md): the colours outside sRGB that themes will write
- [The asset pipeline](../engine/cooking.md): a document is cooked as its text
