//! The custom properties of a glTF file's nodes, their `extras`.

use slime_assets::Extra;

use super::{TYPED_PROPERTY, names::named};

/// Custom values of a node, by name.
pub(super) type Extras = Vec<(String, Extra)>;

/// Custom values of a node whose names start with [`TYPED_PROPERTY`], by name, as they are.
pub(super) type Typed = Vec<(String, gltf::json::Value)>;

/// The bytes that a custom value takes in a scene, its name with it.
pub(super) fn bytes_of((name, value): &(String, Extra)) -> usize {
    let text = match value {
        Extra::Text(text) => text.len(),
        Extra::Bool(_) | Extra::Number(_) => 0,
    };
    size_of::<(String, Extra)>() + name.len() + text
}

/// The custom values of `node`, its `extras`: an object of booleans, numbers and texts, by name,
/// other values left out with a warning; then, apart, the values of those whose names start with
/// [`TYPED_PROPERTY`], whatever they are.
pub(super) fn extras(node: &gltf::Node<'_>, warnings: &mut Vec<String>) -> (Extras, Typed) {
    let Some(raw) = node.extras() else {
        return (Vec::new(), Vec::new());
    };
    let label = named(node.name(), "node", node.index());
    let value: gltf::json::Value = match gltf::json::deserialize::from_str(raw.get()) {
        Ok(value) => value,
        Err(error) => {
            warnings.push(format!("{label}'s extras cannot be read: {error}"));
            return (Vec::new(), Vec::new());
        }
    };
    let gltf::json::Value::Object(object) = value else {
        warnings.push(format!(
            "{label}'s extras are not an object of named values: left out"
        ));
        return (Vec::new(), Vec::new());
    };
    let mut extras = Vec::new();
    let mut typed = Vec::new();
    let mut left_out = Vec::new();
    for (name, value) in object {
        if name.starts_with(TYPED_PROPERTY) {
            typed.push((name, value));
            continue;
        }
        let extra = match value {
            gltf::json::Value::Bool(value) => Extra::Bool(value),
            gltf::json::Value::Number(number) => match number.as_f64() {
                Some(value) => Extra::Number(value),
                None => continue,
            },
            gltf::json::Value::String(value) => Extra::Text(value),
            _ => {
                left_out.push(format!("`{name}`"));
                continue;
            }
        };
        extras.push((name, extra));
    }
    if !left_out.is_empty() {
        warnings.push(format!(
            "{label}'s extras that are not booleans, numbers or texts are left out: {}",
            left_out.join(", ")
        ));
    }
    (extras, typed)
}
