//! SlimeEngine's cooker: it turns *source assets*, the files that people make or download, into
//! the *cooked data* that games load, before they run (`docs/adr/0069-the-asset-pipeline.md`). Its
//! program, `slime-cook`, runs it from the command line; the library serves the program and the
//! checks.
//!
//! It gives every source file an asset ID that survives a move ([`scan()`]), kept in a *metadata
//! file* beside the file ([`metadata`]), and derives the IDs of the assets inside a file from the
//! file's ([`ids`]). It imports PNG and JPEG images ([`image`]) and cooks them into textures whose
//! levels of detail it computes and compresses for the GPU ([`texture`]), and cooks a directory of
//! sources into a directory of cooked data and its manifest ([`cook()`]), once or each time a
//! source changes ([`watch`]). It imports glTF files ([`gltf_import`]) into meshes, whose missing
//! tangents it computes ([`tangents`]), materials and scenes, their nodes' typed properties into
//! components, and cooks scene files into the engine's binary encoding of documents, checked through
//! the world that reads them (`slime-world`), and the interface's style sheets, themes and tables of
//! shortcuts into their text, their syntax checked.
//! It converts the scene files of an earlier layout where they are, when asked ([`upgrade()`]).
//!
//! Each kind of source file has its [`Importer`], the one place where the kinds of asset it cooks are
//! made; a [`Cooker`] holds the engine's, and those that a game or another crate adds.
//!
//! A game never links this crate: a shipped program holds no importer.

pub mod cook;
pub mod gltf_import;
pub mod ids;
pub mod image;
mod importer;
pub mod metadata;
pub mod scan;
pub mod tangents;
pub mod texture;
mod upgrade;

pub use cook::{CookError, Cooked, Cooker, WATCH_INTERVAL, cook, watch};
pub use importer::{Cooking, Importer, NewAsset};
pub use scan::{Mode, Problem, Scan, ScanError, Source, scan};
pub use upgrade::{Upgraded, upgrade};
