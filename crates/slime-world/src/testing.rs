//! What the tests of every crate that has components share, in builds of tests alone (the feature
//! `test-support`): the check that each part of a component is edited through its path.

use std::fmt::Debug;

use slime_math::Quat;
use slime_reflect::{Kind, Leaf, Path, Problem, Range, Reflect, Registry, Value};

use crate::entity::Entity;
use crate::error::WorldError;
use crate::world::{Component, World};

/// The numbers of `range` other than `not`, in the order an edit tries them.
fn picks(range: Range, not: f64) -> Vec<f64> {
    [1.0, 0.5, 2.0, 0.25, range.min + 1.0, range.max - 0.125]
        .into_iter()
        .filter(|&candidate| candidate != not && range.holds(slime_reflect::Number::F64(candidate)))
        .collect()
}

/// A value of the type named `ty`, within `range`, for an option that holds none.
fn sample(registry: &Registry, ty: &str, range: Range) -> Option<Value> {
    let first = || picks(range, f64::NAN).first().copied();
    match &registry.get(ty)?.info().kind {
        Kind::F32 => Some(Value::F32(first()? as f32)),
        Kind::F64 => Some(Value::F64(first()?)),
        Kind::Struct(fields) => fields
            .iter()
            .map(|field| Some((field.name.clone(), sample(registry, &field.ty, Range::ALL)?)))
            .collect::<Option<Vec<_>>>()
            .map(Value::Struct),
        _ => None,
    }
}

/// Other values for `leaf`, which holds `value`, of its type and within its field's range, in
/// the order an edit tries them, until its type accepts one. None for a leaf that holds an
/// entity, or an empty list.
fn others(registry: &Registry, leaf: &Leaf, value: &Value) -> Vec<Value> {
    let range = leaf
        .field
        .as_ref()
        .and_then(|f| f.range)
        .unwrap_or(Range::ALL);
    let one = match value {
        Value::Bool(value) => Value::Bool(!value),
        Value::Int(value) => Value::Int(value + 1),
        Value::UInt(value) => Value::UInt(value + 1),
        Value::F32(value) => {
            return picks(range, f64::from(*value))
                .into_iter()
                .map(|number| Value::F32(number as f32))
                .collect();
        }
        Value::F64(value) => return picks(range, *value).into_iter().map(Value::F64).collect(),
        Value::Text(text) => Value::Text(format!("{text}!")),
        Value::Asset(id) => Value::Asset(id + 1),
        Value::Option(Some(_)) => Value::Option(None),
        Value::Option(None) => {
            let Some(Kind::Option(inner)) = registry.get(&leaf.ty).map(|r| &r.info().kind) else {
                return Vec::new();
            };
            match sample(registry, inner, range) {
                Some(inner) => Value::Option(Some(Box::new(inner))),
                None => return Vec::new(),
            }
        }
        Value::Enum(variant, _) => {
            let Some(Kind::Enum(variants)) = registry.get(&leaf.ty).map(|r| &r.info().kind) else {
                return Vec::new();
            };
            match variants
                .iter()
                .find(|other| &other.name != variant && other.fields.is_empty())
            {
                Some(next) => Value::Enum(next.name.clone(), Vec::new()),
                None => return Vec::new(),
            }
        }
        _ => return Vec::new(),
    };
    vec![one]
}

/// Sets each leaf of `entity`'s component of `T` to another value, through its path as an editor or a
/// tool does, and checks that it reads back, through reflection and typed. A value that the type's
/// check refuses is followed by the next; a rotation, which is one only whole, is set whole.
///
/// # Panics
///
/// If `entity` holds no `T`, or a leaf of it cannot be set, or reads back otherwise: the test fails.
pub fn every_leaf_is_set_and_read_back<T: Component + Debug>(world: &mut World, entity: Entity) {
    let name = T::type_name();
    let value = world.component_value(entity, &name).expect("held");
    let leaves = world
        .registry()
        .leaves(&name, &value)
        .expect("a value of its type");
    let rotation: Path = "rotation".parse().expect("a path");
    for leaf in leaves {
        let before = world.component_value(entity, &name).expect("held");
        let at = before.get(&leaf.path).expect("a leaf of the value").clone();
        let mut candidates = others(world.registry(), &leaf, &at);
        // Only what no component holds yet is left alone.
        assert!(
            !candidates.is_empty() || leaf.ty == "Entity" || at == Value::List(Vec::new()),
            "{name}.{}: no other value for {at:?}",
            leaf.path
        );
        let mut path = leaf.path.clone();
        if name == "Transform" && leaf.path.to_string().starts_with("rotation.") {
            let refused = world.set_property(entity, &name, &leaf.path, candidates[0].clone());
            assert!(
                matches!(&refused, Err(WorldError::Refused { error, .. })
                    if matches!(error.problem(), Problem::Invalid(_))),
                "{name}.{}: {refused:?}",
                leaf.path
            );
            let held = Quat::from_value(before.get(&rotation).expect("a rotation"));
            candidates = vec![(Quat::from_rotation_y(0.25) * held.expect("one")).to_value()];
            path = rotation.clone();
        }
        let accepted = candidates.into_iter().find(|new| {
            match world.set_property(entity, &name, &path, new.clone()) {
                Ok(()) => true,
                Err(WorldError::Refused { error, .. })
                    if matches!(error.problem(), Problem::Invalid(_)) =>
                {
                    false
                }
                Err(error) => panic!("{name}.{path}: {error}"),
            }
        });
        let Some(new) = accepted else {
            assert!(
                leaf.ty == "Entity" || at == Value::List(Vec::new()),
                "{name}.{path}"
            );
            continue;
        };
        let after = world.component_value(entity, &name).expect("held");
        assert_eq!(after.get(&path), Some(&new), "{name}.{path}");
        let typed = world.get::<T>(entity).expect("held").to_value();
        assert_eq!(typed, after, "{name}.{path}: the typed component");
    }
}
