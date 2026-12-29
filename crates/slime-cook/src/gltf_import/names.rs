//! The names of the objects of a glTF file, in messages and in what is cooked.

use crate::ids::SubAssetId;

/// The most characters of an object's name that a message, or the label of a mesh, holds: a name of
/// megabytes would be copied into that of each primitive.
const MAX_SHOWN_NAME: usize = 128;

/// The object's own name, or its kind and index.
pub(super) fn full_name(name: Option<&str>, kind: &str, index: usize) -> String {
    name.map_or_else(|| format!("{kind} {index}"), str::to_owned)
}

/// A name for messages: the object's own, cut at [`MAX_SHOWN_NAME`], or its kind and index.
pub(super) fn named(name: Option<&str>, kind: &str, index: usize) -> String {
    match name.and_then(|name| Some((name, name.char_indices().nth(MAX_SHOWN_NAME)?.0))) {
        Some((name, end)) => format!("{}…", &name[..end]),
        None => full_name(name, kind, index),
    }
}

/// The label of `primitive` of `mesh`, in messages and in the cooked mesh.
pub(super) fn primitive_label(mesh: &gltf::Mesh<'_>, primitive: &gltf::Primitive<'_>) -> String {
    format!(
        "{} primitive {}",
        named(mesh.name(), "mesh", mesh.index()),
        primitive.index()
    )
}

/// Warns about the `what` of a file, of IDs `ids`, whose names are missing or repeated: those take
/// their index in their IDs, which change when objects are added or removed before them.
pub(super) fn warn_about_names(what: &str, ids: &[SubAssetId], warnings: &mut Vec<String>) {
    let by_index = ids.iter().filter(|id| id.by_index).count();
    if by_index > 0 {
        warnings.push(format!(
            "{by_index} {what} of the file have no name of their own: their IDs follow their \
             order in the file, and change when {what} are added or removed before them"
        ));
    }
}
