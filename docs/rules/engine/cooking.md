# The asset pipeline: source files, cooking, textures

Concerns: `crates/slime-cook`, `crates/slime-assets`

How a file that people make, a model or an image, becomes data that a game loads. The *cooker*, `slime-cook`, a library and
its program, turns one into the other; `slime-assets` reads what it writes.

## The identity of an asset

- **Each source file has a metadata file beside it,** `<file>.meta`, committed with it: its *asset ID*, a random UUID
  that the cooker gives when it first meets the file. Move or rename the two together, and the ID stays. Never copy the
  metadata with a file: two files of one ID stop the cook. `scripts/check.sh` refuses a source without metadata.
  ([ADR-0069](../../adr/0069-the-asset-pipeline.md))
- **A metadata file** is TOML, read strictly, with the ID alone until an importer needs a setting. Those that exist stay
  valid. ([ADR-0080](../../adr/0080-reflection-and-serialization.md),
  [ADR-0086](../../adr/0086-serialization.md))
- **An asset inside a file,** a mesh or a material of a glTF file, has an ID derived from the file's ID, its kind and its name:
  renamed in Blender, it changes its ID. Without a name, or with one given twice, its index serves, with a warning.
  ([ADR-0069](../../adr/0069-the-asset-pipeline.md))
- **Cooked data names other assets by their IDs, never by a path.** ([ADR-0069](../../adr/0069-the-asset-pipeline.md))

## Kinds of asset

- **A kind of asset is a name:** bare for the engine's, `texture`; another crate's starts with that crate's name,
  `hunnawood::dialogue`. ([ADR-0351](../../adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md))
- **A kind is made in one place, its importer** (`slime_cook::Importer`), with its version and the extensions of its
  source files, which no other importer has. None registers itself: a game with a kind of its own cooks with its own
  program, which adds the importer (`Cooker::with`).
  ([ADR-0351](../../adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md))
- **The crate that owns a kind** holds its name and what reads its bytes, for `CookedAssets::load`, and does not link the
  cooker. ([ADR-0351](../../adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md))
- **An importer's version is raised** whenever the same source would give other bytes: all it makes is cooked again.
  ([ADR-0071](../../adr/0071-cooked-textures.md))
- **A program refuses only the asset whose kind it does not know,** when it asks for it, naming the kind; it loads the
  rest. A new kind leaves the version of the *manifest*, the list of what was cooked, as it is.
  ([ADR-0351](../../adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md))
- **What would lose or mix assets stops the cook:** two under one ID, two that nothing tells apart, a cooked file whose
  extension the manifest does not allow, an asset that needs one that the cook does not make. A file that has an ID and no
  importer is left alone, and reported.
  ([ADR-0351](../../adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md))

## Cooking

- **Cooking comes before a game runs.** No game links the cooker, which never depends on the GPU. A game whose cooked data
  is missing names the command that cooks it. ([ADR-0069](../../adr/0069-the-asset-pipeline.md))
- **Cooked data is never committed, nor converted.** Each format has a version: a program refuses one that it does not
  know, and names the command that cooks again. ([ADR-0069](../../adr/0069-the-asset-pipeline.md),
  [ADR-0368](../../adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md))
- **A cooked file is named by the hash of all that made it.** A source that did not change, or only moved with its metadata,
  is not cooked again, if its cooked file is whole: its kind's reader reads it, at the size recorded for what a glTF file
  gave; a scene file's is, byte for byte, what the cook would write.
  ([ADR-0069](../../adr/0069-the-asset-pipeline.md), [ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))
- **Each file is written whole or not at all; the manifest last,** and only when its content changes: a running game may
  watch it. Two cooks at once leave the data whole if they are two processes; in one process, one may fail
  ([known debt](../../debt.md)). ([ADR-0076](../../adr/0076-hot-reload-of-cooked-data.md),
  [ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))
- **The engine reads cooked textures, KTX2 files, and writes them, by its own code.** Refused: the crate `ktx2`, which panicked on a
  damaged one. Tests of `crates/slime-assets/src/texture.rs` hold their bytes, the description of each format as Khronos's own
  tool writes it: a layout changed there raises the importers' versions. ([ADR-0102](../../adr/0102-a-damaged-file-gives-an-error.md))
- **The same sources give the same bytes on every system:** no function of the system's mathematics but the square root.
  Checked on Linux and Windows, `x86-64` alone so far, by `tests/cook.rs`, on hashes, and `tests/tangents.rs`.
- **A mesh without tangents gets MikkTSpace's,** which normal textures are baked against, to the bit of its code in C, whose error in sorting is
  kept: corrected, a texture would be lit otherwise than where it was baked.
- **uwui's themes, style sheets and shortcuts** are cooked as their text, so that an error keeps its line. The cook
  checks their syntax and limits with uwui's reader; `uwui`, their types.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))

## Textures and materials

- **An image is cooked once for each role that materials read it in,** colours, data or normals (`TextureRole`): the role sets
  how its levels of detail are averaged and compressed for the GPU (BC7 or BC5). An image that no material reads is
  cooked as colours, under its own ID. ([ADR-0071](../../adr/0071-cooked-textures.md))
- **The cooker computes every level, down to one texel:** a game cannot average compressed ones.
  ([ADR-0071](../../adr/0071-cooked-textures.md))
- **An image whose sides are not multiples of 4 is stretched** to the next ones, for compression's blocks of 4 × 4 texels.
  One smaller than 4 texels along either side stays uncompressed. ([ADR-0106](../../adr/0106-the-measured-quick-wins.md))
- **A glTF material that [blends](materials.md)** (`BLEND`) is cooked as opaque, with a warning, not refused: plain exports
  often have some. ([ADR-0035](../../adr/0035-physically-based-materials.md))

## Components given in Blender

- **A glTF node carries a game's component** as a custom property, `slime:<type name>`, its value written as in a scene
  file: `slime:hunnawood::Collider` = `{ kind = "Cylinder", height = 2.6 }`. The cooker checks how it is written; the world
  reads it by its type, strictly. Other properties stay untyped, in `Extras`.
  ([ADR-0089](../../adr/0089-scenes-and-prefabs.md), [ADR-0095](../../adr/0095-cooked-scene-files.md))
- **What goes there** is what Blender shapes or places, or an export script makes with the geometry. What assembles the
  scenes, each placement's values and what Blender cannot say go in [scene files](scenes.md).
  ([ADR-0089](../../adr/0089-scenes-and-prefabs.md))
- **The node says the versions of those types,** in `slime:$versions`. A type left out is read at version 1: a script that
  writes a later notation writes its version too. ([ADR-0095](../../adr/0095-cooked-scene-files.md))

## The sample game's source assets

- **They are under CC0 only, for now, and not in git,** which keeps their metadata and their list,
  `games/hunnawood/assets/sources.tsv`; so are `games/open-world`'s. `scripts/fetch-assets.sh` refuses another licence, and fetches them from the
  *mirror*, immutable releases of a repository of their own. A new source asset, or release of the mirror, waits for the
  owner's agreement. ([ADR-0070](../../adr/0070-the-sample-games-source-assets.md),
  [ADR-0072](../../adr/0072-stage-4b-live-assets.md))
- **The game's zone, its level, is built by a script that Blender runs.** Its export is listed and mirrored too: everyone
  cooks the same file, and CI never needs Blender. No `.blend` file is committed.
  ([ADR-0070](../../adr/0070-the-sample-games-source-assets.md))

## Not built yet

- **Cooked files that no source makes any more are removed,** at
  [M7.6](../../plan/m7.6.md), part 2. Until then, deleting the directory of cooked data cleans
  it.
- **A game's [screens in files](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/screens.md),** KDL too, are read by the cooker from uwui's second stage.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md),
  [ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))
- **Clip loudness normalisation and game-configured incremental technical checks** extend the cooker (Stages 7 and 9b,
  owner, 2026-12-30); provenance manifests and editorial status stay outside `<file>.meta` ([solo
  production](solo-production.md#provenance-status-and-three-tier-checks)).

## See also

- [Assets asked for, loaded, copied and dropped](loading.md)
- [What a change of file does to a running program](hot-reload.md)
- [Scenes, prefabs and levels of several files](scenes.md)
- [The files read and written](files-read.md)
- [How content is made](worlds-content.md): the importers to come
