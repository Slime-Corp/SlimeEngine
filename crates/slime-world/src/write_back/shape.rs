//! Parts of values, by the places that they hold.

use slime_reflect::Value;

/// The places of `a` and `b`, two parts of values of one type: the fields that either gives, at any
/// depth.
pub(super) fn shape_union(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Struct(a), Value::Struct(b)) => Value::Struct(union_fields(a, b)),
        (Value::Enum(a_name, a), Value::Enum(b_name, b)) if a_name == b_name => {
            Value::Enum(a_name.clone(), union_fields(a, b))
        }
        (_, b) => b.clone(),
    }
}

/// The fields of `a` and of `b`, each the union of both where both give it.
fn union_fields(a: &[(String, Value)], b: &[(String, Value)]) -> Vec<(String, Value)> {
    let mut fields = a.to_vec();
    for (name, value) in b {
        match fields.iter_mut().find(|(held, _)| held == name) {
            Some((_, held)) => *held = shape_union(held, value),
            None => fields.push((name.clone(), value.clone())),
        }
    }
    fields
}

/// The part of `value` that has the places of `shape`, a part of a value of the same type: each
/// field that `shape` gives, `value`'s, at any depth; `value` whole where `shape` holds another
/// variant than `value`, or a value that is not a struct's or a variant's fields.
pub(super) fn part_like(value: &Value, shape: &Value) -> Value {
    let fields_like = |fields: &[(String, Value)], shape: &[(String, Value)]| {
        shape
            .iter()
            .filter_map(|(name, place)| {
                fields
                    .iter()
                    .find(|(held, _)| held == name)
                    .map(|(_, field)| (name.clone(), part_like(field, place)))
            })
            .collect()
    };
    match (value, shape) {
        (Value::Struct(fields), Value::Struct(shape)) => Value::Struct(fields_like(fields, shape)),
        (Value::Enum(name, fields), Value::Enum(shape_name, shape)) if name == shape_name => {
            Value::Enum(name.clone(), fields_like(fields, shape))
        }
        _ => value.clone(),
    }
}
