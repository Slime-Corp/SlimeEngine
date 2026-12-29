# Reflection: types described at run time

Concerns: `crates/slime-reflect`, `crates/slime-reflect-derive`

How a type says its name, its fields and its rules, so that files, saves, the dev overlay and the editor read and change
its values without its Rust type. It concerns whoever adds or changes a component, or any type whose values a file
holds. The crate is `slime-reflect`, with its derive macro, `#[derive(Reflect)]`; the rustdoc of `Reflect` lists the
attributes.

## A type's description

- **One description serves all.** A type derives `Reflect` once. Files, saves, the tools and, later, scripts pass its
  values to each other in one type of plain data, `Value`. ([ADR-0080](../../adr/0080-reflection-and-serialization.md))
- **A name for good.** The derive requires a stable name: bare for the engine's types (`Transform`),
  `<crate>::<Type>` for a game's or a plugin's. It is never the path of a module, so that moving a type breaks no file.
  ([ADR-0080](../../adr/0080-reflection-and-serialization.md))
- **A rename keeps the former name as an alias,** for a type, a field or a variant: older files are read by it.
  ([ADR-0080](../../adr/0080-reflection-and-serialization.md))
- **An alias belongs to one field, or one variant.** One that another beside it has, as its name or as an alias, is
  refused: an older value would be read as the other's. When another field or variant already took the name, the type
  needs a new version and an upgrade. ([ADR-0101](../../adr/0101-saves-and-identities-that-never-mislead.md))
- **A change of meaning takes a new version of the type, and an upgrade:** a function that brings a value from each
  version to the next. The derive refuses a version past 1 without it. It works on the value as the file holds it,
  before the type reads it, so that the type's shape may have changed too.
  ([ADR-0080](../../adr/0080-reflection-and-serialization.md), [ADR-0086](../../adr/0086-serialization.md))
- **An upgrade takes a part of a value as well as a whole one,** and is told which: a save, and what a level changes of
  a prefab, hold only the fields that changed. It adds the new fields to a whole value, and nothing to a part.
  ([ADR-0086](../../adr/0086-serialization.md))
- **A field that a file leaves out is an error,** unless the field or its type declares a default; an option left out
  holds none. ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0086](../../adr/0086-serialization.md))
- **A transient field,** left out of saves and of the scene files that the world writes, has a default, its own, its
  struct's or its type's: a load gives it. A tuple's field cannot be one, since a save writes a tuple whole.
  ([ADR-0087](../../adr/0087-the-worlds-documents.md), [ADR-0089](../../adr/0089-scenes-and-prefabs.md))

## Where types are described and registered

- **A type is described in the crate that defines it.** `slime-reflect` describes by hand the standard library's types
  that the engine uses, `slime-math`'s, and [the engine's colour](colour.md); it depends on `slime-math`, `slime-color` and its derive,
  nothing else. ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **A program registers its types itself:** no code runs before `main` to do it. Registering a type registers those of
  its fields; a type never registered fails, with its name. A component registers itself when [the world](world.md)
  first stores one. ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0085](../../adr/0085-reflection.md))
- **A type may have no Rust type behind it** (`Registry::register_dynamic`), for the scripts and plugins to come. It is
  read, written and edited through the same code as the others.
  ([ADR-0080](../../adr/0080-reflection-and-serialization.md), [ADR-0085](../../adr/0085-reflection.md))

## Values and their rules

- **A type declares the rules of its values:** a `range` on a field that holds numbers, finite ones only, and a `check`
  for what ranges cannot say, such as a light's inner cone, narrower than its outer one. A value read
  that breaks one is refused. So is an edit through reflection, and the component stays as it was.
  ([ADR-0085](../../adr/0085-reflection.md))
- **Every check of a range goes through `Range::holds`,** which compares a number in its own type. Compared in 64 bits,
  the 32-bit `0.7` would lie outside a range that starts at 0.7.
  ([ADR-0101](../../adr/0101-saves-and-identities-that-never-mislead.md))
- **A panic in a game's check or upgrade** refuses the value, as its error would, and the world goes on loading.
  ([ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))
- **Code that changes a component through its Rust type** runs no check: it keeps the value valid itself.
  ([ADR-0085](../../adr/0085-reflection.md))
- **An edit through reflection makes the whole component again.** A field that the type skips takes its `Default` value,
  and a rotation is edited whole. So a system that changes components at every frame does it through their Rust types.
  ([ADR-0085](../../adr/0085-reflection.md))
- **A reference to an entity,** in a `Value`, is its handle, which means something only in its world while it runs: a
  file [names the entity](serialization.md#references) instead. ([ADR-0085](../../adr/0085-reflection.md))

## See also

- [Documents: text, binary, versions, bounds](serialization.md)
- [The world](world.md): what a type must be to be a component
- [What a save holds](saves.md), and [what an update of a game keeps](save-files.md#from-a-games-first-release)
