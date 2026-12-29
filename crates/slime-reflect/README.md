# slime-reflect

The engine's reflection: types described at run time, their values as plain data, read and
changed by path through a registry (`docs/adr/0080-reflection-and-serialization.md`,
`docs/adr/0085-reflection.md`).

## Status

Reflection describes, reads and changes values; `slime-serialize` writes them to files and reads
them back, through the same values. Maps, generic types and functions come when something needs
them.

## Role

- `Reflect`, the trait of a type whose values reflection handles, and its derive,
  `#[derive(Reflect)]`, which requires a stable name: bare for the engine's types (`Transform`),
  `<crate>::<Type>` for a game's (`hunnawood::Collider`). Attributes give aliases, a version and
  the upgrade that brings earlier values to it, defaults, skipped and transient fields, ranges of
  finite numbers, units, and a check of the rules between fields, which refuses the values that
  break them. The standard types the engine
  uses (booleans, integers, floats, `String`, `Option`, `Vec`, arrays, pairs, `Duration`, in
  seconds), `slime-math`'s `Vec3`, `DVec3` and `Quat`, and `slime-color`'s `LinearColor` are described
  here, by hand, with the helpers of `support`: the orphan rule allows it nowhere else, and
  `slime-math` and `slime-color` depend on nothing
  ([ADR-0241](../../docs/adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
  `tests/reference/linear_color.txt` keeps `LinearColor`'s description and values as its derive
  gave them, which scenes and the dev overlay read.
- `Value`, plain data, which passes between reflection, files, saves and the editors: references to
  assets and to entities are kinds of their own, and floats keep their width.
- `TypeInfo`, the description of a type: its kind, its fields or variants, with their names, types
  and attributes, and the values that data which leaves them out gives.
- `Registry`, the types a program describes, by name and alias, registered explicitly, each
  registration registering the types its values hold; it can hold a type with no Rust type behind
  it. It checks values against their types, sets their parts by `Path` within the fields' ranges,
  says the type of the part at a path (`Registry::type_at`), lists their leaves, and brings values
  of earlier versions of a type to its version through the type's upgrade.
  `Registry::difference` gives what changed of a value as a part of it, its transient fields left
  out, and `Registry::overlay` sets a part back: what a save holds.
- `diff` and `apply`: what differs between two values, path by path, and those differences set.

A crate that owns a value type implements reflection where the type is defined: `slime-assets`
for `AssetId` and the custom values of nodes, `slime-world` for
its entities and components, `slime-render` for its materials' values, its views' settings and
statistics and its asset cache's report, `slime-channel` for the development channel's messages,
`slime-cook` for its metadata files.

## Entry points

```rust
use slime_reflect::{Reflect, Registry, Value, apply, diff};

/// A lantern on a post.
#[derive(Debug, PartialEq, Reflect)]
#[reflect(name = "hunnawood::Lantern")]
struct Lantern {
    /// How strong its light is.
    #[reflect(range(min = 0.0), unit = "cd")]
    intensity: f32,
    /// Whether it is lit.
    lit: bool,
}

let mut registry = Registry::new();
registry.register::<Lantern>();
let lit = Lantern { intensity: 30.0, lit: true }.to_value();
let mut dimmed = lit.clone();
registry
    .set("hunnawood::Lantern", &mut dimmed, &"intensity".parse().unwrap(), Value::F32(12.0))
    .expect("in its range");
assert_eq!(Lantern::from_value(&dimmed), Ok(Lantern { intensity: 12.0, lit: true }));
let mut again = lit.clone();
apply(&mut again, &diff(&lit, &dimmed)).expect("the paths are in the value");
assert_eq!(again, dimmed);
```

The rustdoc holds the contracts: what the derive takes and refuses, what each operation checks,
and the errors, which name the path of the part at fault.

## Dependencies

`slime-math` and `slime-color`, whose types it describes, and `slime-reflect-derive`, its derive macro,
which it re-exports. No other crate of the engine: those that own a value type depend on it.

## Must not

- Depend on another crate of the engine than its derive macro, `slime-reflect-derive`, and
  `slime-color`, or on a GPU, a window or a file format.
- Name a type by its module path: names are stable, and files and saves hold them.
- Register a type before `main` runs, by code that runs on its own: a program registers what it
  uses.
