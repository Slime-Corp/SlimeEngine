//! The place that the game is played in: a scene file, spawned under a key, and what it must hold.

use slime_assets::AssetId;
use slime_world::{Component, Entity, PersistentId, SceneLibrary, World};

use crate::ground::{Bounds, Collider, Relief};
use crate::person::{Look, Person};
use crate::simulation::Notice;
use crate::station::{self, Cable, Door, Hoist, ShownWhen, Station, Use};

/// The place's scene file, `games/open-world/assets/place.scene`.
pub const PLACE: AssetId = AssetId::from_u128(0x5e1f_7c0a_93b2_4d68_8a41_c7d9_20e6_b35f);

/// The key that the place is spawned under: its entities' identities start with it.
const KEY: &str = "place";

/// Registers the game's component types in `world`: what its scene files are read with, by the
/// game and by its editor.
pub fn register(world: &mut World) {
    world.register::<Bounds>();
    world.register::<Cable>();
    world.register::<Collider>();
    world.register::<Door>();
    world.register::<Hoist>();
    world.register::<Look>();
    world.register::<Notice>();
    world.register::<Person>();
    world.register::<Relief>();
    world.register::<ShownWhen>();
    world.register::<Station>();
    world.register::<Use>();
}

/// A new run in the place of `scenes`, as its scene files say it, settled (`World::settle`): the
/// world that saves differ from.
///
/// # Errors
///
/// When the place cannot be spawned, or cannot be played: it needs one person, one station and one
/// ground, no more.
pub fn start(scenes: &mut SceneLibrary) -> Result<World, String> {
    let mut world = World::new();
    register(&mut world);
    let place = scenes
        .resolve(world.registry(), PLACE)
        .map_err(|error| slime_sim::error_chain(&error))?;
    world
        .spawn_scene(KEY, &place)
        .map_err(|error| slime_sim::error_chain(&error))?;
    check(&world)?;
    world.update_transforms();
    station::settle(&mut world);
    world.settle();
    Ok(world)
}

/// Whether `world` can be played, or what it lacks.
pub(crate) fn check(world: &World) -> Result<(), String> {
    if world.find(&PersistentId::new([KEY])).is_none() {
        return Err(format!("it has no entity `{KEY}`"));
    }
    let person = one::<Person>(world, "person")?;
    if world.global_transform(person).is_none() || world.get::<Look>(person).is_none() {
        return Err("its person stands nowhere, or looks nowhere".to_owned());
    }
    one::<Station>(world, "station")?;
    one::<Bounds>(world, "ground")?;
    let reliefs: Vec<&Relief> = world.query::<&Relief>().map(|(_, relief)| relief).collect();
    if reliefs.len() > 1 {
        return Err(format!("it has {} reliefs, not one at most", reliefs.len()));
    }
    let numbers = |relief: &&Relief| relief.heights.iter().all(|height| height.is_finite());
    if !reliefs.iter().all(numbers) {
        return Err("its relief has a height that is not a number".to_owned());
    }
    Ok(())
}

/// The one entity of `world` that holds a `T`, called `what` in messages.
fn one<T: Component>(world: &World, what: &str) -> Result<Entity, String> {
    let mut held = world.query::<&T>().map(|(entity, _)| entity);
    match (held.next(), held.count()) {
        (Some(entity), 0) => Ok(entity),
        (first, more) => Err(format!(
            "it has {} entities that are its {what}, not one",
            usize::from(first.is_some()) + more
        )),
    }
}

#[cfg(test)]
mod tests {
    use slime_world::testing::every_leaf_is_set_and_read_back;

    use super::*;
    use crate::station::{Fuse, Opens, Time};

    #[test]
    fn every_part_of_every_component_is_edited_through_its_path() {
        let mut world = World::new();
        register(&mut world);
        let entity = world.spawn();
        world.insert(
            entity,
            Bounds {
                half_x: 3.0,
                half_z: 4.0,
            },
        );
        every_leaf_is_set_and_read_back::<Bounds>(&mut world, entity);
        world.insert(entity, Cable);
        every_leaf_is_set_and_read_back::<Cable>(&mut world, entity);
        for collider in [
            Collider::Box {
                half_x: 3.0,
                half_z: 4.0,
                height: 5.0,
            },
            Collider::Cylinder {
                radius: 3.0,
                height: 4.0,
            },
        ] {
            world.insert(entity, collider);
            every_leaf_is_set_and_read_back::<Collider>(&mut world, entity);
        }
        world.insert(
            entity,
            Relief {
                step: 2.0,
                columns: 2,
                heights: vec![0.5, -0.5],
            },
        );
        every_leaf_is_set_and_read_back::<Relief>(&mut world, entity);
        world.insert(
            entity,
            Hoist {
                raised: false,
                height: 1.5,
                lowest: 0.0,
                highest: 4.0,
                speed: 3.0,
            },
        );
        every_leaf_is_set_and_read_back::<Hoist>(&mut world, entity);
        world.insert(
            entity,
            Door {
                open: false,
                turned: 0.5,
                swing: 1.6,
                opens: Opens::Negative,
            },
        );
        every_leaf_is_set_and_read_back::<Door>(&mut world, entity);
        world.insert(entity, Look { yaw: 3.0 });
        every_leaf_is_set_and_read_back::<Look>(&mut world, entity);
        world.insert(entity, Notice::default());
        every_leaf_is_set_and_read_back::<Notice>(&mut world, entity);
        world.insert(
            entity,
            Person {
                speed: 3.0,
                radius: 0.3,
                height: 1.8,
                reach: 1.5,
            },
        );
        every_leaf_is_set_and_read_back::<Person>(&mut world, entity);
        world.insert(entity, ShownWhen::Day);
        every_leaf_is_set_and_read_back::<ShownWhen>(&mut world, entity);
        // With the fuse in its panel, where both the power's values are accepted.
        world.insert(
            entity,
            Station {
                time: Time::Night,
                power: true,
                fuse: Fuse::InPanel,
            },
        );
        every_leaf_is_set_and_read_back::<Station>(&mut world, entity);
        world.insert(entity, Use::Panel);
        every_leaf_is_set_and_read_back::<Use>(&mut world, entity);
    }
}
