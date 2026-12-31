# slime-cook

The cooker: it turns *source assets*, the files that people make or download, into the *cooked
data* that games load, before they run ([ADR-0069](../../docs/adr/0069-the-asset-pipeline.md)). A
library, and its program, `slime-cook`.

## Status

Started in M4a.2. It gives every source file an asset ID that survives a move, kept in a metadata
file beside it, and checks the metadata files of a directory. It imports PNG and JPEG images and
cooks them into textures, their levels of detail computed and compressed in BC7 or BC5, an image
whose sides are not multiples of 4 stretched to whole blocks first
([ADR-0071](../../docs/adr/0071-cooked-textures.md),
[ADR-0106](../../docs/adr/0106-the-measured-quick-wins.md)), into a directory of cooked data with
its manifest, cooking again only what changed. It imports glTF files, `.gltf` with their buffers and
images beside them or GLB, into meshes, with MikkTSpace tangents when they have none, materials and
scenes, and cooks the textures their materials read in the roles they read them; their nodes'
`slime:<type name>` properties become typed components. It cooks scene files into the engine's
binary encoding of documents, after it checks them
([ADR-0095](../../docs/adr/0095-cooked-scene-files.md)). It cooks the interface's style sheets,
themes and tables of shortcuts, `.style.kdl`, `.theme.kdl` and `.keys.kdl` files, as their text,
their syntax and limits checked by uwui's reader of KDL, so that an error keeps its line; one of
TOML, `.style`, `.theme` or `.keys`, is refused by its name
([ADR-0141](../../docs/adr/0141-style-sheets-and-themes.md),
[ADR-0142](../../docs/adr/0142-input-and-focus.md),
[ADR-0241](../../docs/adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)). It cooks a directory again each time
one of its files changes, for games that load their data again while they run
([ADR-0076](../../docs/adr/0076-hot-reload-of-cooked-data.md)).

## Role

- Holds an importer for each kind of source file, the one place that names its extensions, its
  version and what it makes
  ([ADR-0351](../../docs/adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)): glTF
  scenes (`.gltf`, `.glb`), PNG and JPEG images, the interface's documents (`.style.kdl`,
  `.theme.kdl`, `.keys.kdl`), and scene files (`.scene`), an extension holding a dot where the end of
  a name has two parts. Takes those that a game or another crate adds, for kinds of its own.
- Gives each source file a random ID the first time it meets it, in a *metadata file* beside it,
  `<file>.meta`, committed with it: a file moved or renamed with its metadata file keeps its ID.
- Reports a metadata file left without its source, a file with an ID that no importer reads, and two
  metadata files that hold one ID, as a file copied with its metadata has; the checks refuse a source
  file without metadata, and a cook refuses two files with one ID.
- Refuses what an importer gets wrong and would lose or mix assets: two under one ID, two that nothing
  tells apart, one that needs an asset that nothing makes.
- Derives the IDs of a file's *sub-assets*, its meshes, materials, scenes and embedded images, from
  the file's ID, their kind and their name.
- Cooks a texture for its *role*, colors, data or normals, which sets how its levels are averaged
  and how it is compressed: each image in the roles that materials read it in, or as colors under
  its own ID if none reads it.
- Imports glTF files: each primitive a mesh of only the vertices it names, flat normals and
  MikkTSpace tangents where the file has none; each material with its textures by ID; each scene's
  nodes with their transforms, meshes, lights and `extras`, the `slime:<type name>` ones as typed
  components, checked as written, at the versions that `slime:$versions` gives. It refuses what it
  cannot read right with a message that says what and where, and warns about what it leaves out.
- Cooks scene files: reads their layout without the types of their values, through `slime-world`;
  refuses, by file and line, an asset of their table that the sources do not make, a prefab that is
  not a scene, a parent missing, entities that would be each other's ancestors and scene files that
  place each other; checks the files of a level together
  ([ADR-0362](../../docs/adr/0362-levels-of-several-files.md)): a part is a scene file that holds
  entities alone, of one level, which nothing places, and an ID is of one entity in all of them;
  refuses a level beside which an editor left the record of a save cut half-way
  ([ADR-0383](../../docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md));
  warns of a path that a table gives where the source is not; writes their
  binary encoding, which needs the assets of their table.
- Converts, when asked, the scene files of an earlier layout where they are, their comments kept and
  what each held kept beside it; a cook reads them as they are, and its errors on them name no line.
- Cooks the interface's style sheets, themes and tables of shortcuts as their text, refusing by
  file and line one that is not KDL or exceeds the reader's limits, and one of TOML by its name;
  `uwui` checks their types when it reads them.
- Names each cooked file by the hash of all that made it, so that what is already cooked, and
  reads back whole, is not cooked again, and the same sources cook into the same bytes on every
  system. Writes its files, and the metadata files it gives, under temporary names of the
  process's own, forced to the disk, then renames them, so that a cook stopped half-way and two
  cooks at once leave the cooked data whole, and the manifest only when what it lists changed.

## Entry points

The program:

```sh
cargo run -p slime-cook -- scan examples/assets              # gives an ID to each source without one
cargo run -p slime-cook -- check examples/assets             # writes nothing; fails on what is wrong
cargo run -p slime-cook -- cook <sources> target/cooked      # cooks the sources, with a manifest
cargo run -p slime-cook -- watch <sources> target/cooked     # cooks them again at each change
cargo run -p slime-cook -- upgrade <directory>               # converts scene files of layout 1
```

Cooking is slow in a debug build: cook with `cargo run --release -p slime-cook`;
`texture::cook_texture`'s documentation says what a texture costs. The program holds the engine's
importers alone.

To add a kind of asset, one of the engine's or another crate's: implement `Importer`, whose
documentation shows a whole one, and give it to a `Cooker`, by `Cooker::with` from outside, in
`Cooker::new` for the engine's, whose importers are the modules of `src/importer/`. A reader beside
`CookedAssets::load` (`slime-assets`) gives it to a game. `tests/outside.rs` does it from outside.
A source file of text needs its extension in the repository's `.gitattributes`, `eol=lf`: a checkout
on Windows would change its bytes, and so its cooked file's name. A kind that a glTF file gives is
also read back in `whole` (`src/importer/gltf.rs`), and a new format of image is one of
`ImageKind::ALL` (`src/image.rs`).

The library: `scan` (the module and its function) finds the source files of a directory and their
IDs, and what is wrong with their metadata; `metadata` reads and writes metadata files, documents
of a `Metadata` value, through `slime-serialize`; `ids` makes new IDs and derives those of
sub-assets and textures; `tangents` computes those of a mesh; `image` decodes images; `texture::cook_texture` makes a cooked texture of
an image for a role; `gltf_import::GltfFile` opens and imports a glTF file; `cook` (the module and
its function) cooks a directory, and `watch` cooks it again at each change, with the engine's
importers, as `Cooker`'s methods do with those that it holds. Their rustdoc gives
the formats and the rules.

## Dependencies

[`slime-assets`](../slime-assets/README.md), for the asset ID and the cooked formats;
[`slime-color`](../slime-color/README.md), for the sRGB transfer function of the mipmaps;
[`slime-files`](../slime-files/README.md), which writes its files whole or not at all;
[`slime-serialize`](../slime-serialize/README.md), which reads and writes metadata files and
encodes scene files, and [`slime-reflect`](../slime-reflect/README.md), which describes what
metadata files hold; [`slime-world`](../slime-world/README.md), which reads the layout of the scene
files that it checks; [`slime-tasks`](../slime-tasks/README.md), the engine's task pool, on which
it encodes textures; [`uwui-kdl`](https://github.com/Slime-Corp/uwui/blob/main/crates/uwui-kdl/README.md), which checks the syntax of themes. `getrandom` for the system's
random bytes, of which IDs are made, `blake3` to derive the IDs of sub-assets and name cooked files, `png` and `zune-jpeg` to decode
images, `block_compression` to compress textures, `gltf` to read glTF files,
[`slime-math`](../slime-math/README.md) for the vectors and the arc cosine of tangents, `thiserror` for its error types.

## Beside the libraries replaced

`reference/`, a workspace apart, holds `ktx2`, `uuid` and `bevy_mikktspace`, the libraries whose place the engine's own code took, which no crate of the engine's sees
through it. Its program compares the files of textures and the IDs that each makes, byte for byte, then has Khronos's validator, `ktx validate`, judge the files, and those
of the folders that it is given. It compares the tangents of drawn meshes, and of the cooked ones of those folders, with those of MikkTSpace's own code in C, bit for bit, and says
how long the engine and `bevy_mikktspace` take for the cooked ones.

The code in C is not in the repository: take `mikktspace.c` and `mikktspace.h` from [its own](https://github.com/mmikk/MikkTSpace). The SHA-256 of the two that judged
begin with `de87e74107df766c` and `17fc433894f24c73`. From the repository's root, in the development shell, for its compiler of C:

```sh
cargo run --locked -p slime-cook -- cook examples/assets target/cooked/examples
cargo build --release --locked --manifest-path crates/slime-cook/reference/Cargo.toml --target-dir target/slime-cook-reference
nix shell --inputs-from . nixpkgs#ktx-tools -c target/slime-cook-reference/release/slime-cook-reference <folder of mikktspace.c> target/cooked/examples
```

## Must not

- Be linked by a game: a shipped program holds no importer.
- Depend on the GPU or a window: it runs headless, in the checks and in CI.
