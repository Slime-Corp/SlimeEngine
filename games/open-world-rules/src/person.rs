//! The person that the player plays: where they look, how they walk.

use std::f32::consts::{PI, TAU};

use slime_math::{DVec2, Quat, Vec2, atan2, sin_cos};
use slime_reflect::Reflect;
use slime_world::{Component, Entity, Transform, World};

use crate::ground::{self, Obstacle};

/// The person that the player plays, whose front is the entity's +Z axis. One entity of the place
/// holds it, standing where a run starts.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "open_world::Person")]
pub struct Person {
    /// How fast they walk, in metres a second.
    #[reflect(range(min = 0.0, max = 20.0), unit = "m/s")]
    pub speed: f32,
    /// How wide they are, a circle's radius on the ground, in metres.
    #[reflect(range(above = 0.0), unit = "m")]
    pub radius: f32,
    /// How tall they are, in metres: they walk under what hangs higher.
    #[reflect(range(above = 0.0), unit = "m")]
    pub height: f32,
    /// How far from their middle they use a thing, in metres.
    #[reflect(range(min = 0.0), unit = "m")]
    pub reach: f32,
}

impl Component for Person {}

/// Where the player looks, on the person's entity: they walk relative to it, and the camera follows
/// it. The player turns it at real time, whatever the speed of game time: it is an input
/// ([`LOOK`](crate::actions::LOOK)), which each step writes here as it was then.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "open_world::Look")]
pub struct Look {
    /// Which way the player looks, in radians: 0 looks along −z, and it grows turning to the left.
    #[reflect(unit = "rad")]
    pub yaw: f32,
}

impl Component for Look {}

/// How fast a person turns to where they walk, in radians a second.
const TURN: f32 = 12.0;
/// The times that a person is pushed out of what they walked into before the step is given up: two
/// walls that meet need two.
const PUSHES: usize = 8;
/// How far around a person a step looks for what stands in their way, in metres: more than a step
/// and its pushes move them.
const NEAR: f64 = 3.0;
/// The highest step that a person goes up without a jump, in metres: a kerb, a stair.
const STEP_UP: f64 = 0.36;
/// How fast they rise to a step, in metres a second, so that stairs are climbed and not jumped. A
/// slope of the ground is followed as it is.
const RISE: f64 = 2.5;
/// How fast they come down to what is lower, in metres a second.
const FALL: f64 = 6.0;

impl Look {
    /// The directions on the ground, x and z, of where the player looks and of its right.
    pub fn ground_axes(&self) -> (Vec2, Vec2) {
        let (sin, cos) = sin_cos(self.yaw);
        (Vec2::new(-sin, -cos), Vec2::new(cos, -sin))
    }

    /// The direction on the ground that `movement` asks for, x to the right of where the player
    /// looks and y forward, no longer than 1.
    pub(crate) fn on_ground(&self, movement: Vec2) -> Vec2 {
        let (forward, right) = self.ground_axes();
        let direction = right * movement.x + forward * movement.y;
        direction / direction.length().max(1.0)
    }
}

/// The person of `world`.
pub fn person(world: &World) -> Option<(Entity, Person)> {
    let (entity, person) = world.query::<&Person>().next()?;
    Some((entity, *person))
}

/// Where the player looks in `world`.
pub fn look(world: &World) -> Look {
    person(world)
        .and_then(|(entity, _)| world.get::<Look>(entity).copied())
        .unwrap_or(Look { yaw: 0.0 })
}

/// Whether a circle of the size of `person`, at `at` and standing at the height `feet`, overlaps one
/// of `obstacles`.
pub(crate) fn overlaps(
    person: &Person,
    at: DVec2,
    feet: f64,
    obstacles: &[Obstacle],
) -> Option<DVec2> {
    let (radius, head) = (f64::from(person.radius), feet + f64::from(person.height));
    obstacles
        .iter()
        .filter(|obstacle| obstacle.meets(feet, head))
        .find_map(|obstacle| obstacle.push_out(at, radius))
}

/// How high `person`, standing at the height `feet`, would stand one step away at `at`: on the highest
/// of `obstacles` that is no wall to them, or on the ground, at the height `ground`. `None` where a
/// wall leaves them no room.
pub fn step_to(
    person: &Person,
    obstacles: &[Obstacle],
    ground: f64,
    at: DVec2,
    feet: f64,
) -> Option<f64> {
    let (radius, head) = (f64::from(person.radius), feet + f64::from(person.height));
    let mut stands = ground;
    for obstacle in obstacles {
        if obstacle.meets(f64::NEG_INFINITY, head) && obstacle.push_out(at, radius).is_some() {
            if obstacle.meets(feet + STEP_UP, head) {
                return None;
            }
            stands = stands.max(obstacle.top());
        }
    }
    Some(stands)
}

/// Walks the person of `world` for a step of `seconds` where `movement` asks, relative to where the
/// player looks: they turn to it, slide along what they walk into, and stay where they were when it
/// leaves them no room. They go up what is no higher than a step, and come down to what is lower.
pub(crate) fn walk(world: &mut World, movement: Vec2, seconds: f32) {
    let Some((entity, person)) = person(world) else {
        return;
    };
    let Some(before) = world.get::<Transform>(entity).copied() else {
        return;
    };
    let direction = look(world).on_ground(movement);
    let from = DVec2::new(before.translation.x, before.translation.z);
    let feet = before.translation.y;
    let head = feet + f64::from(person.height);
    let (walls, floors): (Vec<_>, Vec<_>) = ground::obstacles_near(world, from, NEAR)
        .into_iter()
        .filter(|obstacle| obstacle.meets(f64::NEG_INFINITY, head))
        .partition(|obstacle| obstacle.meets(feet + STEP_UP, head));
    let radius = f64::from(person.radius);
    let mut to = from + direction.as_dvec2() * f64::from(person.speed * seconds);
    for _ in 0..PUSHES {
        let kept = ground::within_bounds(world, to, radius);
        match overlaps(&person, kept, feet, &walls) {
            // A hair farther than the side: the next step's rounding does not find them inside.
            Some(out) => to = out + (out - kept).normalize_or_zero() * 1e-6,
            None if kept == to => break,
            None => to = kept,
        }
    }
    let stuck = overlaps(&person, to, feet, &walls).is_some();
    if stuck && overlaps(&person, from, feet, &walls).is_none() {
        to = from;
    }
    // The highest of what they stand over, and the ground.
    let ground = ground::ground_height(world, to);
    let floor = floors
        .iter()
        .filter(|floor| floor.push_out(to, radius).is_some())
        .map(Obstacle::top)
        .chain(ground)
        .reduce(f64::max)
        .unwrap_or(feet);
    let seconds_long = f64::from(seconds);
    let mut after = before;
    after.translation.y += (floor - feet).clamp(-FALL * seconds_long, RISE * seconds_long);
    // Rising takes time on stairs, never on a bank: one would be inside it.
    after.translation.y = after.translation.y.max(ground.unwrap_or(f64::NEG_INFINITY));
    (after.translation.x, after.translation.z) = (to.x, to.y);
    if direction != Vec2::ZERO {
        after.rotation = turned(before.rotation, direction, TURN * seconds);
    }
    if let Some(mut held) = world.get_mut::<Transform>(entity) {
        held.set_if_differs(after);
    }
}

/// `rotation`, about the vertical, turned by at most `most` radians, so that +Z comes nearer to
/// `direction` on the ground.
fn turned(rotation: Quat, direction: Vec2, most: f32) -> Quat {
    let front = rotation * slime_math::Vec3::Z;
    let now = atan2(front.x, front.z);
    let wanted = atan2(direction.x, direction.y);
    let left = (wanted - now + PI).rem_euclid(TAU) - PI;
    Quat::from_rotation_y(now + left.clamp(-most, most))
}

#[cfg(test)]
mod tests {
    use slime_math::{DVec3, Vec3};

    use super::*;
    use crate::ground::{Bounds, Collider, Relief};

    const STEP: f32 = 1.0 / 60.0;
    const WALKER: Person = Person {
        speed: 3.0,
        radius: 0.3,
        height: 1.8,
        reach: 1.5,
    };

    /// A world whose person stands at the origin, looking along −z, among `colliders`.
    fn world(colliders: &[(DVec3, Collider)]) -> (World, Entity) {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert(entity, Transform::IDENTITY);
        world.insert(entity, WALKER);
        world.insert(entity, Look { yaw: 0.0 });
        for &(at, collider) in colliders {
            let wall = world.spawn();
            world.insert(wall, Transform::from_translation(at));
            world.insert(wall, collider);
        }
        world.update_transforms();
        (world, entity)
    }

    fn at(world: &World, entity: Entity) -> DVec3 {
        world.get::<Transform>(entity).expect("a place").translation
    }

    const FORWARD: Vec2 = Vec2::new(0.0, 1.0);

    #[test]
    fn a_person_walks_where_the_player_looks_and_faces_it() {
        let (mut world, person) = world(&[]);
        for (yaw, forward) in [
            (0.0, Vec3::NEG_Z),
            (std::f32::consts::FRAC_PI_2, Vec3::NEG_X),
        ] {
            world.insert(person, Look { yaw });
            let from = at(&world, person);
            for _ in 0..60 {
                walk(&mut world, FORWARD, STEP);
            }
            let walked = (at(&world, person) - from).as_vec3();
            assert!(walked.abs_diff_eq(forward * 3.0, 1e-3), "{walked}");
            let front = world.get::<Transform>(person).expect("one").rotation * Vec3::Z;
            assert!(front.abs_diff_eq(forward, 1e-3), "{front}");
        }
        // Two keys at once walk no faster than one.
        let from = at(&world, person);
        for _ in 0..60 {
            walk(&mut world, Vec2::new(1.0, 1.0), STEP);
        }
        assert!((at(&world, person).distance(from) - 3.0).abs() < 1e-3);
    }

    #[test]
    fn a_person_slides_along_a_wall_and_stops_in_a_corner() {
        let wall = |half_x, half_z| Collider::Box {
            half_x,
            half_z,
            height: 3.0,
        };
        // A wall across the way, and one that closes its right.
        let (mut world, person) = world(&[
            (DVec3::new(0.0, 0.0, -2.0), wall(5.0, 0.5)),
            (DVec3::new(2.0, 0.0, 0.0), wall(0.5, 5.0)),
        ]);
        for _ in 0..600 {
            walk(&mut world, Vec2::new(0.7, 0.7), STEP);
            let stands = at(&world, person);
            let stands = DVec2::new(stands.x, stands.z);
            let inside = overlaps(&WALKER, stands, 0.0, &ground::obstacles(&world));
            assert_eq!(inside, None, "{stands}");
        }
        let corner = at(&world, person);
        assert!(
            corner.abs_diff_eq(DVec3::new(1.2, 0.0, -1.2), 1e-3),
            "{corner}"
        );
    }

    #[test]
    fn a_person_without_room_stays_where_they_were() {
        let block = Collider::Box {
            half_x: 0.5,
            half_z: 5.0,
            height: 3.0,
        };
        // A gap that narrows from the person's width to less: two walls that lean on each other.
        let (mut world, person) = world(&[
            (DVec3::new(-0.75, 0.0, -6.0), block),
            (DVec3::new(0.75, 0.0, -6.0), block),
        ]);
        for _ in 0..300 {
            walk(&mut world, FORWARD, STEP);
        }
        let stands = at(&world, person);
        assert!(stands.z > -1.1 && stands.x.abs() < 0.2, "{stands}");
        assert!(stands.is_finite());
    }

    #[test]
    fn a_person_walks_under_what_hangs_higher_than_their_head() {
        for (height, passes) in [(1.7, false), (1.9, true)] {
            let hanging = Collider::Box {
                half_x: 5.0,
                half_z: 0.5,
                height: 1.0,
            };
            let (mut world, person) = world(&[(DVec3::new(0.0, height, -2.0), hanging)]);
            for _ in 0..120 {
                walk(&mut world, FORWARD, STEP);
            }
            assert_eq!(at(&world, person).z < -4.0, passes, "{height} m");
        }
    }

    /// Stairs of `rise` metres a step, each a full block, from 1 m ahead; and the floor they lead to.
    fn stairs(rise: f32) -> (World, Entity) {
        let block = |half_z, height| Collider::Box {
            half_x: 1.0,
            half_z,
            height,
        };
        let steps = (1..=10).map(|step| {
            let ahead = 1.0 + 0.28 * f64::from(step);
            let height = rise * step as f32;
            (DVec3::new(0.0, 0.0, -ahead), block(0.14, height))
        });
        let floor = DVec3::new(0.0, f64::from(rise) * 10.0 - 0.2, -5.94);
        let mut all: Vec<_> = steps.collect();
        all.push((floor, block(2.0, 0.2)));
        let (mut world, person) = world(&all);
        let ground = world.spawn();
        world.insert(ground, Transform::IDENTITY);
        world.insert(
            ground,
            Bounds {
                half_x: 20.0,
                half_z: 20.0,
            },
        );
        world.update_transforms();
        (world, person)
    }

    #[test]
    fn a_person_climbs_stairs_to_a_floor_walks_under_it_and_comes_down() {
        let (mut world, person) = stairs(0.18);
        let mut highest = 0.0_f64;
        for _ in 0..90 {
            let before = at(&world, person).y;
            walk(&mut world, FORWARD, STEP);
            let after = at(&world, person).y;
            assert!((-1e-9..=RISE / 60.0 + 1e-6).contains(&(after - before)));
            highest = highest.max(after);
        }
        assert!((at(&world, person).y - 1.8).abs() < 1e-6, "{highest}");
        // Off the floor's end, they come down to the ground.
        for _ in 0..180 {
            walk(&mut world, FORWARD, STEP);
        }
        let below = at(&world, person);
        assert!(below.y == 0.0 && below.z < -8.0, "{below}");
    }

    #[test]
    fn a_person_does_not_climb_what_is_higher_than_a_step() {
        let (mut world, person) = stairs(0.4);
        for _ in 0..120 {
            walk(&mut world, FORWARD, STEP);
        }
        let stopped = at(&world, person);
        assert!(stopped.y == 0.0 && stopped.z > -0.9, "{stopped}");
    }

    #[test]
    fn a_person_follows_the_slopes_of_the_ground() {
        let (mut world, person) = world(&[]);
        let ground = world.spawn();
        world.insert(ground, Transform::IDENTITY);
        let (half_x, half_z) = (20.0, 20.0);
        world.insert(ground, Bounds { half_x, half_z });
        // Across their way, from 2 m to 8 m before them: a bank, then a hollow.
        let relief = world.spawn();
        let first = DVec3::new(-4.0, 0.0, -8.0);
        world.insert(relief, Transform::from_translation(first));
        world.insert(
            relief,
            Relief {
                step: 2.0,
                columns: 5,
                heights: [0.0, -1.0, 0.8, 0.0]
                    .iter()
                    .flat_map(|&row| [row; 5])
                    .collect(),
            },
        );
        world.update_transforms();
        let (mut lowest, mut highest) = (0.0_f64, 0.0_f64);
        for _ in 0..240 {
            walk(&mut world, FORWARD, STEP);
            world.update_transforms();
            let stands = at(&world, person);
            let under = ground::ground_height(&world, DVec2::new(stands.x, stands.z));
            assert!((stands.y - under.expect("a ground")).abs() < 1e-6);
            (lowest, highest) = (lowest.min(stands.y), highest.max(stands.y));
        }
        assert!((highest - 0.8).abs() < 0.03, "{highest}");
        assert!((lowest + 1.0).abs() < 0.03, "{lowest}");
        let beyond = at(&world, person);
        assert!(beyond.y == 0.0 && beyond.z < -9.0, "{beyond}");
    }

    #[test]
    fn a_person_never_sinks_into_a_bank_steeper_than_stairs() {
        let (mut world, person) = world(&[]);
        let ground = world.spawn();
        world.insert(ground, Transform::IDENTITY);
        let (half_x, half_z) = (20.0, 20.0);
        world.insert(ground, Bounds { half_x, half_z });
        let relief = world.spawn();
        let first = DVec3::new(-4.0, 0.0, -4.0);
        world.insert(relief, Transform::from_translation(first));
        world.insert(
            relief,
            Relief {
                step: 1.0,
                columns: 9,
                heights: [5.0, 5.0, 2.5, 0.0]
                    .iter()
                    .flat_map(|&row| [row; 9])
                    .collect(),
            },
        );
        world.update_transforms();
        for _ in 0..70 {
            walk(&mut world, FORWARD, STEP);
            world.update_transforms();
            let stands = at(&world, person);
            let under = ground::ground_height(&world, DVec2::new(stands.x, stands.z));
            assert!(stands.y >= under.expect("a ground") - 1e-9, "{stands}");
        }
        assert!(at(&world, person).y > 4.9);
    }

    #[test]
    fn a_person_stays_on_the_ground_there_is() {
        let (mut world, person) = world(&[]);
        let ground = world.spawn();
        world.insert(ground, Transform::IDENTITY);
        world.insert(
            ground,
            Bounds {
                half_x: 2.0,
                half_z: 2.0,
            },
        );
        world.update_transforms();
        for _ in 0..120 {
            walk(&mut world, FORWARD, STEP);
        }
        let stands = at(&world, person);
        assert!(
            stands.abs_diff_eq(DVec3::new(0.0, 0.0, -1.7), 1e-6),
            "{stands}"
        );
    }
}
