//! Bodies made of several shapes: they weigh, fall, slide and pile as what they are made of says, hold what stands in them, and change while they run.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use std::f32::consts::TAU;
use std::time::Duration;

use common::{
    G, Random, STEP, boxed, cradle, floor, furniture, ground, loaded_table, nothing, piece, table,
    whole_and_cut,
};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Body, BodyId, Part, Refused, Settings, Shape, Surface, Wall, Walls, World};

/// A world under the Earth's pull, so many steps a second.
fn world(rate: u32) -> World {
    World::new(Settings {
        step: Duration::from_secs(1) / rate,
        ..Settings::default()
    })
    .unwrap()
}

fn weightless() -> World {
    World::new(Settings {
        pull: Vec3::ZERO,
        ..Settings::default()
    })
    .unwrap()
}

fn at(x: f64, y: f64, z: f64) -> Body {
    Body {
        position: DVec3::new(x, y, z),
        ..Body::default()
    }
}

fn run(world: &mut World, walls: &Walls, steps: u32) {
    for _ in 0..steps {
        world.step(walls);
    }
}

fn places(world: &World, ids: &[BodyId]) -> Vec<DVec3> {
    let place = |&id: &BodyId| world.body(id).unwrap().position;
    ids.iter().map(place).collect()
}

/// The farthest that one of these places is from its own among the others.
fn farthest(places: &[DVec3], others: &[DVec3]) -> f64 {
    let ways = places.iter().zip(others).map(|(a, b)| a.distance(*b));
    ways.fold(0.0, f64::max)
}

#[test]
fn a_crate_cut_in_eight_falls_and_slides_as_the_crate() {
    for rate in [30, 60, 120] {
        for (height, restitution) in [(2.0, 0.0), (5.0, 0.0), (20.0, 0.0), (5.0, 0.5)] {
            let surface = Surface {
                restitution,
                ..Surface::default()
            };
            let [whole, cut] =
                whole_and_cut(Vec3::new(0.5, 0.4, 0.6), 100.0, surface).map(|parts| {
                    let mut world = world(rate);
                    let id = world.add(at(0.0, 0.4 + height, 0.0), &parts).unwrap();
                    let body = |_| {
                        world.step(&ground());
                        world.body(id).unwrap().position
                    };
                    (0..5 * rate).map(body).collect::<Vec<_>>()
                });
            let off = farthest(&whole, &cut);
            assert!(off < 1e-3, "{off} m, from {height} m at {rate} Hz");
        }
        for heading in [0.0, 0.4, 2.0, 4.0] {
            for friction in [0.0, 0.2, 0.45, 0.56] {
                let surface = Surface {
                    friction,
                    ..Surface::default()
                };
                let slope = Quat::from_rotation_y(heading) * Quat::from_rotation_z(-0.5);
                let start = Body {
                    position: slope.as_dquat() * DVec3::Y * 0.5,
                    rotation: slope,
                    ..Body::default()
                };
                let [whole, cut] = whole_and_cut(Vec3::splat(0.5), 100.0, surface).map(|parts| {
                    let mut world = world(rate);
                    let id = world.add(start, &parts).unwrap();
                    run(&mut world, &floor(slope, surface), 2 * rate);
                    world.body(id).unwrap().position
                });
                let off = whole.distance(cut);
                assert!(off < 1.2e-3, "{off} m, {friction}, {heading}, {rate} Hz");
            }
        }
    }
}

/// Crates each on the last, whole then cut in eight, each turned by `turn` more: how far apart the two piles are once settled, and how far
/// the one that is cut then moves.
fn piles(count: usize, turn: f32, rate: u32, seconds: u32) -> (f64, f64) {
    let walls = ground();
    let parts = whole_and_cut(Vec3::splat(0.5), 100.0, Surface::default());
    let [(whole, _), (cut, moved)] = parts.map(|parts| {
        let mut world = world(rate);
        let crates = (0..count).map(|rank| {
            let body = Body {
                rotation: Quat::from_rotation_y(turn * rank as f32),
                ..at(0.0, 0.5 + rank as f64, 0.0)
            };
            world.add(body, &parts).unwrap()
        });
        let ids: Vec<_> = crates.collect();
        run(&mut world, &walls, 5 * rate);
        let settled = places(&world, &ids);
        let mut moved = 0.0_f64;
        for _ in 0..seconds * rate {
            world.step(&walls);
            moved = moved.max(farthest(&places(&world, &ids), &settled));
        }
        (settled, moved)
    });
    (farthest(&whole, &cut), moved)
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn crates_cut_in_eight_pile_as_the_crates() {
    for turn in [0.0, 0.1, 0.7] {
        for rate in [30, 60, 120] {
            let (apart, moved) = piles(5, turn, rate, 20);
            assert!(apart < 1e-3, "{apart} m apart, turned by {turn}, {rate} Hz");
            assert!(moved < 1e-4, "{moved} m, turned by {turn}, {rate} Hz");
        }
        let (_, moved) = piles(10, turn, 60, 30);
        assert!(moved < 1e-3, "ten: {moved} m, turned by {turn}");
        let (_, moved) = piles(20, turn, 60, 30);
        assert!(moved < 0.03, "twenty: {moved} m, turned by {turn}");
    }
}

#[test]
fn a_table_and_a_cradle_hold_what_stands_in_them() {
    let crate_of = |half: Vec3| vec![piece(Vec3::ZERO, half, 15.0)];
    let round = |shape| {
        vec![Part {
            shape,
            mass: 15.0,
            ..Part::default()
        }]
    };
    let capsule = Shape::Capsule {
        half_length: 0.2,
        radius: 0.15,
    };
    // What it is, the height of its middle over what bears it, and how it is turned.
    let things = [
        (crate_of(Vec3::splat(0.2)), 0.2, Quat::IDENTITY),
        (crate_of(Vec3::new(0.59, 0.1, 0.4)), 0.1, Quat::IDENTITY),
        (round(Shape::Ball { radius: 0.2 }), 0.2, Quat::IDENTITY),
        (round(capsule), 0.15, Quat::from_rotation_z(1.570_796_4)),
        (cradle(), 0.0, Quat::from_rotation_y(0.4)),
        (table(), 0.0, Quat::IDENTITY),
    ];
    for (name, holder, bottom, holds) in [
        ("table", table(), 0.8, 0..6),
        ("cradle", cradle(), 0.1, 0..4),
    ] {
        for thing in holds {
            let (parts, height, rotation) = &things[thing];
            for rate in [30, 60] {
                let mut world = world(rate);
                let held = Body {
                    rotation: *rotation,
                    ..at(0.0, bottom + height, 0.0)
                };
                let ids = [
                    world.add(Body::default(), &holder).unwrap(),
                    world.add(held, parts).unwrap(),
                ];
                run(&mut world, &ground(), 3 * rate);
                let settled = places(&world, &ids);
                let sunk = farthest(&settled, &[DVec3::ZERO, held.position]);
                assert!(sunk < 3e-3, "{name}, {thing}: {sunk} m at {rate} Hz");
                run(&mut world, &ground(), 10 * rate);
                let moved = farthest(&places(&world, &ids), &settled);
                assert!(moved < 2e-4, "{name}, {thing}: {moved} m at {rate} Hz");
            }
        }
    }
}

#[test]
fn a_cradle_that_is_thrown_takes_along_what_is_in_it() {
    let mut world = world(60);
    let cradle = world.add(Body::default(), &cradle()).unwrap();
    let ball = Part {
        shape: Shape::Ball { radius: 0.2 },
        mass: 2.0,
        ..Part::default()
    };
    let ball = world.add(at(0.0, 0.3, 0.0), &[ball]).unwrap();
    run(&mut world, &ground(), 30);
    let body = world.body(cradle).unwrap();
    let thrown = Body {
        linear_velocity: DVec3::new(5.0, 3.0, 0.0),
        ..body
    };
    world.set(cradle, thrown).unwrap();
    for step in 0..300 {
        world.step(&ground());
        let [cradle, ball] = [cradle, ball].map(|id| world.body(id).unwrap());
        let seen = cradle.rotation.inverse().as_dquat() * (ball.position - cradle.position);
        assert!(
            seen.x.abs() < 0.41 && seen.y > 0.29,
            "{seen:?} after {step} steps"
        );
    }
    assert!(world.body(ball).unwrap().position.x > 1.0);
}

#[test]
fn a_body_on_round_feet_stands() {
    let feet = |shape: Shape, height: f32| {
        let mut parts = vec![piece(Vec3::Y * 0.6, Vec3::new(0.4, 0.05, 0.4), 10.0)];
        for turn in [0.0_f32, 1.0, 2.0, 3.0] {
            let turned = Quat::from_rotation_y(turn * std::f32::consts::FRAC_PI_2);
            parts.push(Part {
                position: turned * Vec3::new(0.3, height, 0.3),
                shape: shape.clone(),
                mass: 1.0,
                ..Part::default()
            });
        }
        parts
    };
    let ball = Shape::Ball { radius: 0.1 };
    let leg = Shape::Capsule {
        half_length: 0.225,
        radius: 0.05,
    };
    for parts in [feet(ball, 0.1), feet(leg, 0.275)] {
        for rate in [30, 60, 120] {
            let mut world = world(rate);
            let id = world.add(Body::default(), &parts).unwrap();
            run(&mut world, &ground(), 2 * rate);
            let settled = world.body(id).unwrap().position;
            assert!(settled.length() < 2e-3, "{settled:?} at {rate} Hz");
            run(&mut world, &ground(), 20 * rate);
            let moved = world.body(id).unwrap().position.distance(settled);
            assert!(moved < 1e-4, "{moved} m at {rate} Hz");
        }
    }
}

#[test]
fn a_plate_on_a_foot_stands_on_its_foot() {
    // Its plate, wide, is 5 mm above what bears its foot: near enough to be looked at, and not where it stands.
    let plate = [
        piece(Vec3::Y * 0.1, Vec3::new(0.25, 0.1, 0.25), 10.0),
        piece(Vec3::Y * 0.055, Vec3::new(1.0, 0.05, 1.0), 10.0),
    ];
    let stand = [piece(Vec3::Y * 0.5, Vec3::new(1.5, 0.5, 1.5), 1_000.0)];
    // On the floor, then on another body, given before it and after it.
    for (height, order) in [(0.0, [0, 9]), (1.0, [1, 0]), (1.0, [0, 1])] {
        let mut world = world(60);
        let mut ids = Vec::new();
        for given in order {
            match given {
                0 => ids.push(world.add(at(0.0, height, 0.0), &plate).unwrap()),
                1 => {
                    world.add(Body::default(), &stand).unwrap();
                }
                _ => {}
            }
        }
        run(&mut world, &ground(), 300);
        let body = world.body(ids[0]).unwrap();
        let sunk = body.position.distance(DVec3::Y * height);
        let leans = (body.rotation * Vec3::Y).cross(Vec3::Y).length();
        assert!(sunk < 1e-3 && leans < 1e-4, "{order:?}: {sunk} m, {leans}");
    }
}

#[test]
fn a_table_loaded_on_one_side_stays_where_it_is() {
    // On a level floor, then on a slope of 15 degrees, where what holds the feet must be shared among them.
    for (slope, legs) in [(0.0_f32, 3..=8), (15.0, 5..=8)] {
        let settings = Settings {
            pull: Quat::from_rotation_z(slope.to_radians()) * Settings::default().pull,
            ..Settings::default()
        };
        for (legs, ring) in legs.flat_map(|legs| [(legs, 1.0), (legs, 1.5)]) {
            for turn in 0..8 {
                let mut world = World::new(settings).unwrap();
                let parts = loaded_table(legs, ring, turn as f32 / 8.0 * TAU);
                let id = world.add(Body::default(), &parts).unwrap();
                run(&mut world, &ground(), 120);
                let before = world.body(id).unwrap();
                run(&mut world, &ground(), 300);
                let after = world.body(id).unwrap();
                let moved = before.position.distance(after.position);
                assert!(
                    moved < 1e-3,
                    "{moved} m, on {legs} legs {ring} m away, {turn}/8 of a turn, {slope} degrees"
                );
            }
        }
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn a_heap_of_furniture_comes_to_rest() {
    let side = |x: f64, z: f64| Wall {
        position: DVec3::new(x, 38.0, z),
        rotation: Quat::IDENTITY,
        shape: boxed(Vec3::new(5.0, 40.0, 5.0)),
        surface: Surface::default(),
        ..Wall::default()
    };
    let bottom = Wall {
        position: DVec3::Y * -5.0,
        shape: boxed(Vec3::new(20.0, 5.0, 20.0)),
        ..side(0.0, 0.0)
    };
    let pen = [
        side(9.0, 0.0),
        side(-9.0, 0.0),
        side(0.0, 9.0),
        side(0.0, -9.0),
        bottom,
    ];
    let pen = Walls::new(pen).unwrap();
    let mut world = world(60);
    let ids: Vec<_> = furniture(100)
        .into_iter()
        .map(|(body, parts)| world.add(body, &parts).unwrap())
        .collect();
    run(&mut world, &pen, 20 * 60);
    let settled = places(&world, &ids);
    run(&mut world, &pen, 10 * 60);
    let now = places(&world, &ids);
    let moved = farthest(&now, &settled);
    assert!(moved < 2e-4, "{moved} m in ten seconds");
    for place in now {
        // The origin of a table or of a cradle is on its lowest side.
        assert!((-5e-3..5.0).contains(&place.y), "{place:?}");
    }
}

/// What a body of these parts keeps as it moves alone: its momentum, its angular momentum around the origin, its energy, and where its centre of
/// mass is. Of balls, whose own inertia is told at once.
fn kept(body: &Body, parts: &[Part]) -> (DVec3, DVec3, f64, DVec3) {
    let rotation = body.rotation.as_dquat().normalize();
    let spin = body.angular_velocity.as_dvec3();
    let mass: f64 = parts.iter().map(|part| f64::from(part.mass)).sum();
    let place = |part: &Part| body.position + rotation * part.position.as_dvec3();
    let centre = parts.iter().map(|part| place(part) * f64::from(part.mass));
    let centre = centre.fold(DVec3::ZERO, |a, b| a + b) / mass;
    let (mut momentum, mut angular, mut energy) = (DVec3::ZERO, DVec3::ZERO, 0.0);
    for part in parts {
        let Shape::Ball { radius } = part.shape else {
            panic!("a ball: {part:?}");
        };
        let mass = f64::from(part.mass);
        let speed = body.linear_velocity + spin.cross(place(part) - centre);
        let own = 0.4 * mass * f64::from(radius).powi(2);
        momentum += speed * mass;
        angular += place(part).cross(speed * mass) + spin * own;
        energy += 0.5 * (mass * speed.length_squared() + own * spin.length_squared());
    }
    (momentum, angular, energy, centre)
}

/// A body of a few balls anywhere around its origin, unlike each other.
fn cluster(random: &mut Random, count: usize) -> Vec<Part> {
    let ball = |_| {
        let mut within = |most: f64| random.within(most) as f32;
        Part {
            position: Vec3::new(within(0.6), within(0.6), within(0.6)),
            shape: Shape::Ball {
                radius: 0.15 + within(0.1),
            },
            mass: 5.0 + within(4.0),
            ..Part::default()
        }
    };
    (0..count).map(ball).collect()
}

fn vector(random: &mut Random, most: f64) -> DVec3 {
    DVec3::new(
        random.within(most),
        random.within(most),
        random.within(most),
    )
}

#[test]
fn what_spins_alone_keeps_all_that_it_should() {
    for seed in 0..30 {
        let mut random = Random(seed);
        let parts = cluster(&mut random, 2 + seed as usize % 4);
        let body = Body {
            position: vector(&mut random, 3.0),
            rotation: Quat::from_scaled_axis(vector(&mut random, 3.0).as_vec3()),
            linear_velocity: vector(&mut random, 2.0),
            angular_velocity: vector(&mut random, 8.0).as_vec3(),
        };
        let mut world = weightless();
        let id = world.add(body, &parts).unwrap();
        let (momentum, angular, energy, centre) = kept(&body, &parts);
        for step in 1..=if cfg!(debug_assertions) { 120 } else { 1_200 } {
            world.step(&nothing());
            let now = world.body(id).unwrap();
            let (momentum_now, angular_now, energy_now, centre_now) = kept(&now, &parts);
            let lost = momentum.distance(momentum_now) / momentum.length();
            assert!(lost < 1e-5, "{seed}, {step}: {lost} of the momentum");
            let lost = angular.distance(angular_now) / angular.length();
            assert!(
                lost < 2e-4,
                "{seed}, {step}: {lost} of the angular momentum"
            );
            let ratio = energy_now / energy;
            assert!((ratio - 1.0).abs() < 2e-3, "{seed}, {step}: {ratio}");
            let expected = centre + body.linear_velocity * (f64::from(step) * STEP);
            let off = centre_now.distance(expected);
            assert!(off < 1e-5 + 2e-6 * f64::from(step), "{off} m, {step}");
        }
    }
}

#[test]
fn a_blow_between_bodies_of_several_shapes_keeps_momentum() {
    let mut struck = 0;
    for seed in 0..200 {
        let mut random = Random(seed);
        let bodies = [-1.0, 1.0].map(|side| {
            let parts = cluster(&mut random, 3);
            let body = Body {
                position: DVec3::X * (1.4 * side) + vector(&mut random, 0.2),
                rotation: Quat::from_scaled_axis(vector(&mut random, 3.0).as_vec3()),
                linear_velocity: DVec3::X * (-3.0 * side) + vector(&mut random, 1.0),
                angular_velocity: vector(&mut random, 3.0).as_vec3(),
            };
            (body, parts)
        });
        let mut world = weightless();
        let ids = [0, 1].map(|rank| world.add(bodies[rank].0, &bodies[rank].1).unwrap());
        let sum = |world: &World| {
            let [one, two] =
                [0, 1].map(|rank| kept(&world.body(ids[rank]).unwrap(), &bodies[rank].1));
            (one.0 + two.0, one.1 + two.1, one.2 + two.2)
        };
        let before = sum(&world);
        run(&mut world, &nothing(), 60);
        let after = sum(&world);
        let now = world.body(ids[0]).unwrap();
        struck += u32::from(now.linear_velocity.distance(bodies[0].0.linear_velocity) > 0.1);
        assert!(
            before.0.distance(after.0) < 1e-3,
            "{seed}: {before:?}, {after:?}"
        );
        // The arms are those of the step's start, while the bodies move on within it.
        let lost = before.1.distance(after.1);
        assert!(lost < 2.0, "{seed}: {lost} of {:?}", before.1);
        assert!(after.2 < before.2 * 1.001, "{seed}: {before:?}, {after:?}");
    }
    assert!(struck > 100, "{struck} of 200 struck each other");
}

/// The speed of a place of a body, told from its origin and along its axes.
fn speed_of(body: &Body, parts: &[Part], place: Vec3) -> DVec3 {
    let rotation = body.rotation.as_dquat();
    let mass: f32 = parts.iter().map(|part| part.mass).sum();
    let centre = parts.iter().map(|part| part.position * part.mass);
    let centre = centre.fold(Vec3::ZERO, |a, b| a + b) / mass;
    let arm = rotation * (place - centre).as_dvec3();
    body.linear_velocity + body.angular_velocity.as_dvec3().cross(arm)
}

#[test]
fn what_is_left_of_a_body_goes_on_as_it_went() {
    let mut random = Random(4);
    for _ in 0..50 {
        let parts = cluster(&mut random, 4);
        let body = Body {
            position: vector(&mut random, 3.0),
            rotation: Quat::from_scaled_axis(vector(&mut random, 3.0).as_vec3()),
            linear_velocity: vector(&mut random, 2.0),
            angular_velocity: vector(&mut random, 8.0).as_vec3(),
        };
        let mut world = weightless();
        let id = world.add(body, &parts).unwrap();
        let of = |world: &World| {
            let parts: Vec<_> = world.parts(id).map(|(_, part)| part).collect();
            (world.body(id).unwrap(), parts)
        };
        let (first, _) = of(&world);
        let ids: Vec<_> = world.parts(id).map(|(id, _)| id).collect();
        let moved = Part {
            position: Vec3::new(0.9, -0.8, 0.0),
            ..parts[2].clone()
        };
        for change in 0..3 {
            match change {
                0 => assert_eq!(world.remove_part(ids[1]), Ok(Some(parts[1].clone()))),
                1 => assert_eq!(world.set_part(ids[2], moved.clone()), Ok(true)),
                _ => assert!(world.add_part(id, parts[1].clone()).unwrap().is_some()),
            }
            let (now, left) = of(&world);
            assert!(now.position.distance(first.position) < 1e-5, "{now:?}");
            assert_eq!(now.rotation, first.rotation);
            assert_eq!(now.angular_velocity, first.angular_velocity);
            for place in [Vec3::ZERO, Vec3::X, Vec3::new(0.3, -2.0, 1.0)] {
                let (before, after) = (
                    speed_of(&first, &parts, place),
                    speed_of(&now, &left, place),
                );
                assert!(before.distance(after) < 1e-5, "{before:?}, {after:?}");
            }
        }
        let (_, left) = of(&world);
        assert_eq!(
            left,
            [parts[0].clone(), moved, parts[3].clone(), parts[1].clone()]
        );
    }
}

#[test]
fn a_part_removed_moved_or_added_counts_from_the_next_step() {
    // A crate on a shelf that a heavy foot holds.
    let foot = piece(Vec3::Y * 0.25, Vec3::new(1.0, 0.25, 1.0), 1_000.0);
    let shelf = piece(Vec3::Y * 1.05, Vec3::new(0.6, 0.05, 0.6), 10.0);
    let begun = || {
        let mut world = world(60);
        let body = world
            .add(Body::default(), &[foot.clone(), shelf.clone()])
            .unwrap();
        let on_it = piece(Vec3::ZERO, Vec3::splat(0.2), 10.0);
        let on_it = world.add(at(0.0, 1.3, 0.0), &[on_it]).unwrap();
        run(&mut world, &ground(), 60);
        let resting = world.body(on_it).unwrap();
        assert!((resting.position.y - 1.3).abs() < 1e-3, "{resting:?}");
        (world, body, on_it, resting.position)
    };
    let falls = |world: &mut World, on_it: BodyId, from: DVec3| {
        for step in 1..=10 {
            world.step(&ground());
            let fallen = from.y - world.body(on_it).unwrap().position.y;
            let expected = 0.5 * G * (f64::from(step) * STEP).powi(2);
            assert!((fallen - expected).abs() < 1e-4, "{fallen}, {expected}");
        }
    };
    let (mut world, body, on_it, from) = begun();
    let shelf_id = world.parts(body).nth(1).unwrap().0;
    assert_eq!(world.remove_part(shelf_id), Ok(Some(shelf.clone())));
    falls(&mut world, on_it, from);

    let (mut world, body, on_it, from) = begun();
    let shelf_id = world.parts(body).nth(1).unwrap().0;
    let aside = Part {
        position: shelf.position + Vec3::X * 2.0,
        ..shelf.clone()
    };
    assert_eq!(world.set_part(shelf_id, aside), Ok(true));
    falls(&mut world, on_it, from);

    // Raised by a centimetre, it lifts what rests on it.
    let (mut world, body, on_it, from) = begun();
    let shelf_id = world.parts(body).nth(1).unwrap().0;
    let raised = Part {
        position: shelf.position + Vec3::Y * 0.01,
        ..shelf.clone()
    };
    assert_eq!(world.set_part(shelf_id, raised), Ok(true));
    world.step(&ground());
    let speed = world.body(on_it).unwrap().linear_velocity.y;
    assert!(speed > 0.1, "{speed} m/s up");
    run(&mut world, &ground(), 60);
    let lifted = world.body(on_it).unwrap().position.y - from.y;
    assert!((lifted - 0.01).abs() < 1e-3, "{lifted} m");

    // One added in the way of what falls stops it; one added into what rests pushes it out.
    let (mut world, body, on_it, from) = begun();
    let shelf_id = world.parts(body).nth(1).unwrap().0;
    world.remove_part(shelf_id).unwrap();
    run(&mut world, &ground(), 6);
    let lower = Part {
        position: shelf.position - Vec3::Y * 0.2,
        ..shelf.clone()
    };
    assert!(world.add_part(body, lower).unwrap().is_some());
    run(&mut world, &ground(), 60);
    let fallen = from.y - world.body(on_it).unwrap().position.y;
    assert!((fallen - 0.2).abs() < 1e-3, "{fallen} m");
    let beside = piece(Vec3::new(0.29, 1.05, 0.0), Vec3::splat(0.1), 1.0);
    assert!(world.add_part(body, beside).unwrap().is_some());
    world.step(&ground());
    let speed = world.body(on_it).unwrap().linear_velocity.x;
    assert!(speed < -0.1, "{speed} m/s aside");
}

#[test]
fn each_part_holds_and_bounces_by_its_own_surface() {
    let surface = |friction, restitution| Surface {
        friction,
        restitution,
        ..Surface::default()
    };
    // Ice under wood: which is down says how it slides.
    let half = Vec3::new(0.5, 0.1, 0.5);
    let sheet = |y: f32, friction| Part {
        surface: surface(friction, 0.0),
        ..piece(Vec3::Y * y, half, 10.0)
    };
    let walls = floor(Quat::IDENTITY, surface(0.4, 0.0));
    for (turn, friction) in [(0.0, 0.1_f64), (std::f32::consts::PI, 0.9)] {
        let mut world = world(60);
        let body = Body {
            rotation: Quat::from_rotation_x(turn),
            linear_velocity: DVec3::X * 3.0,
            ..at(0.0, 0.2, 0.0)
        };
        let id = world
            .add(body, &[sheet(-0.1, 0.1), sheet(0.1, 0.9)])
            .unwrap();
        run(&mut world, &walls, 300);
        let way = world.body(id).unwrap().position.x;
        let expected = 9.0 / (2.0 * (friction * 0.4).sqrt() * G);
        assert!((way / expected - 1.0).abs() < 0.02, "{way} for {expected}");
    }
    // Two feet of a trestle side by side, one of rubber: that one alone is sent back.
    let foot = |x: f32, restitution| Part {
        surface: surface(0.6, restitution),
        ..piece(Vec3::X * x, Vec3::splat(0.1), 10.0)
    };
    let mut world = world(60);
    let id = world
        .add(at(0.0, 1.1, 0.0), &[foot(-0.5, 0.0), foot(0.5, 0.8)])
        .unwrap();
    run(&mut world, &floor(Quat::IDENTITY, surface(0.6, 0.0)), 32);
    let spin = world.body(id).unwrap().angular_velocity.z;
    assert!(spin > 0.5, "it turns towards the foot that stays: {spin}");
}

#[test]
fn an_axle_and_its_wheels_roll_over_a_floor_in_several_pieces() {
    // Two balls held a metre apart, which the spin of their body takes around as they roll.
    let wheels = [-0.5_f32, 0.5].map(|z| Part {
        position: Vec3::Z * z,
        shape: Shape::Ball { radius: 0.3 },
        mass: 10.0,
        ..Part::default()
    });
    let slab = |rank: i32, half: f32| Wall {
        position: DVec3::new(2.0 * f64::from(rank), -0.5, 0.0),
        rotation: Quat::IDENTITY,
        shape: boxed(Vec3::new(half, 0.5, 50.0)),
        surface: Surface::default(),
        ..Wall::default()
    };
    let whole = Walls::new([slab(0, 500.0)]).unwrap();
    let pieces = Walls::new((-2..12).map(|rank| slab(rank, 1.0))).unwrap();
    for speed in [0.5, 5.0, 15.0] {
        for start in 0..20 {
            let body = Body {
                linear_velocity: DVec3::X * speed,
                angular_velocity: Vec3::Z * (-speed as f32 / 0.3),
                ..at(0.3 - 0.007 * f64::from(start), 0.3, 0.0)
            };
            let [there, expected] = [&pieces, &whole].map(|walls| {
                let mut world = world(60);
                let id = world.add(body, &wheels).unwrap();
                run(&mut world, walls, 60);
                world.body(id).unwrap().position
            });
            let off = there.distance(expected);
            assert!(off < 5e-3, "{off} m, {speed} m/s, {start}");
        }
    }
}

#[test]
fn how_thick_the_slabs_of_a_floor_are_hardly_matters() {
    // All level on top. A crate cut in eight slides askew over where they meet: what it does there follows neither their middles nor how many parts it has.
    let floor = |half_heights: [f32; 2]| {
        let slab = |rank: i32| {
            let half = half_heights[rank.rem_euclid(2) as usize];
            Wall {
                position: DVec3::new(2.0 * f64::from(rank), -f64::from(half), 0.0),
                rotation: Quat::IDENTITY,
                shape: boxed(Vec3::new(1.0, half, 50.0)),
                surface: Surface::default(),
                ..Wall::default()
            }
        };
        Walls::new((-2..12).map(slab)).unwrap()
    };
    let [_, cut] = whole_and_cut(Vec3::splat(0.5), 100.0, Surface::default());
    let floors = [[0.5, 0.5], [0.5, 2.0]].map(floor);
    let mut farthest = 0.0_f64;
    for start in 0..20 {
        let body = Body {
            rotation: Quat::from_rotation_y(0.1 * start as f32),
            linear_velocity: DVec3::X * 6.0,
            ..at(0.1 * f64::from(start), 0.5, 0.0)
        };
        let [alike, unlike] = floors.each_ref().map(|walls| {
            let mut world = world(60);
            let id = world.add(body, &cut).unwrap();
            run(&mut world, walls, 60);
            world.body(id).unwrap().position
        });
        farthest = farthest.max(alike.distance(unlike));
    }
    // After 5 m or so. Parts on two slabs solved as if on one would be 2 cm off.
    assert!(farthest < 5e-3, "{farthest} m");
}

#[test]
fn a_ball_that_swings_around_its_body_strikes_where_it_goes() {
    // At the end of an arm of 2 m, a ball comes round to a crate, at 1/6 of a turn or less a step.
    for spin in [2.0_f32, 10.0, 40.0] {
        for phase in 0..80 {
            // As the first of the two, then as the other.
            let (phase, last) = (phase / 2, phase % 2 == 1);
            let hub = Part {
                shape: Shape::Ball { radius: 0.3 },
                mass: 1_000.0,
                ..Part::default()
            };
            let ball = Part {
                position: Vec3::X * 2.0,
                shape: Shape::Ball { radius: 0.2 },
                mass: 1.0,
                ..Part::default()
            };
            let mut world = weightless();
            let begun = -1.0 - spin * STEP as f32 * phase as f32 / 40.0;
            let body = Body {
                rotation: Quat::from_rotation_y(begun),
                angular_velocity: Vec3::Y * spin,
                ..Body::default()
            };
            if !last {
                world.add(body, &[hub.clone(), ball.clone()]).unwrap();
            }
            // One in its way, one out of its reach by a little more than what it goes aside of the straight way in a step.
            let small = Part {
                shape: Shape::Ball { radius: 0.2 },
                mass: 0.1,
                ..Part::default()
            };
            let struck = world
                .add(at(2.0, 0.0, 0.0), std::slice::from_ref(&small))
                .unwrap();
            let turn = f64::from(spin) * STEP;
            let beside = -2.41 - turn * turn;
            let spared = world.add(at(beside, 0.0, 0.0), &[small]).unwrap();
            if last {
                world.add(body, &[hub, ball]).unwrap();
            }
            let steps = (4.5 / f64::from(spin) / STEP) as u32 + 2;
            run(&mut world, &nothing(), steps);
            let speed = |id| world.body(id).unwrap().linear_velocity.length();
            assert!(
                speed(struck) > f64::from(spin),
                "{spin}, {phase}, {last}: missed"
            );
            assert!(
                speed(spared) == 0.0,
                "{spin}, {phase}, {last}: it was not there"
            );
        }
    }
}

#[test]
fn a_body_given_from_another_origin_does_the_same() {
    // Its shape turned and put aside in it, the body turned and put back: the same crate.
    let half = Vec3::new(0.5, 0.2, 0.3);
    let (turn, aside) = (
        Quat::from_scaled_axis(Vec3::new(0.0, 1.2, 0.0)),
        Vec3::new(3.0, -4.0, 1.0),
    );
    let plain = piece(Vec3::ZERO, half, 20.0);
    let moved = Part {
        position: aside,
        rotation: turn,
        ..plain.clone()
    };
    let start = Body {
        rotation: Quat::from_rotation_x(0.4),
        angular_velocity: Vec3::new(1.0, 2.0, 0.0),
        linear_velocity: DVec3::X,
        ..at(0.0, 1.5, 0.0)
    };
    let rotation = start.rotation * turn.inverse();
    let elsewhere = Body {
        position: start.position - (rotation * aside).as_dvec3(),
        rotation,
        ..start
    };
    let mut worlds = [(start, plain), (elsewhere, moved)].map(|(body, part)| {
        let mut world = world(60);
        let id = world.add(body, std::slice::from_ref(&part)).unwrap();
        (world, id, part)
    });
    for step in 0..40 {
        let [one, two] = worlds.each_mut().map(|(world, id, part)| {
            world.step(&ground());
            let body = world.body(*id).unwrap();
            body.position + body.rotation.as_dquat() * part.position.as_dvec3()
        });
        assert!(one.distance(two) < 1e-3, "{one:?}, {two:?} at {step}");
    }
}

#[test]
fn a_body_set_elsewhere_goes_on_as_one_added_there() {
    let slow = |x: f64| Body {
        linear_velocity: DVec3::new(0.001, 0.0002, 0.0),
        ..at(x, 0.0, 0.0)
    };
    let crate_alone = [piece(Vec3::ZERO, Vec3::splat(0.5), 10.0)];
    let mut worlds = [0.0, 3.0].map(|x| {
        let mut world = weightless();
        let id = world.add(slow(x), &crate_alone).unwrap();
        (world, id)
    });
    let [(moved, id), (added, other)] = &mut worlds;
    run(moved, &nothing(), 7);
    moved.set(*id, slow(3.0)).unwrap();
    for _ in 0..60 {
        run(moved, &nothing(), 1);
        run(added, &nothing(), 1);
        assert_eq!(moved.body(*id), added.body(*other));
    }
}

#[test]
fn a_body_added_at_the_edge_of_the_world_does_not_leap() {
    // Its centre of mass would be past the farthest place.
    let far = piece(Vec3::X * 500.0, Vec3::splat(0.5), 10.0);
    let mut world = weightless();
    let id = world.add(at(1e12, 0.0, 0.0), &[far]).unwrap();
    let before = world.body(id).unwrap().position;
    assert_eq!(before.x, 1e12 - 500.0);
    run(&mut world, &nothing(), 1);
    assert_eq!(world.body(id).unwrap().position, before);
}

#[test]
fn a_body_moved_or_turned_is_where_it_was_put() {
    // Far from their origin, the parts would show the least turn: that of a rounding, when the rotation is given back as it was read.
    let mut random = Random(15);
    let mut vector = || Vec3::from_array([(); 3].map(|()| random.within(1.0) as f32));
    for far in [0.0, 1.0, 900.0] {
        for _ in 0..500 {
            let body = Body {
                position: vector().as_dvec3() * 1e3,
                rotation: Quat::from_scaled_axis(vector() * 3.0),
                ..Body::default()
            };
            let parts = [0.5, 1.0].map(|share| Part {
                position: Vec3::new(share, 0.3, -share) * far,
                ..Part::default()
            });
            let mut world = World::new(Settings::default()).unwrap();
            let id = world.add(body, &parts).unwrap();
            for turned in [false, true, false] {
                let was = world.body(id).unwrap();
                let mut asked = was;
                if turned {
                    asked.rotation = Quat::from_scaled_axis(vector() * 3.0);
                } else {
                    asked.position += vector().as_dvec3();
                }
                assert!(world.set(id, asked).unwrap());
                let now = world.body(id).unwrap();
                let off = now.position.distance(asked.position);
                assert!(off < 3e-6, "{off} m aside, {far} m from its origin");
                assert!(turned || now.rotation == was.rotation);
            }
        }
    }
}

#[test]
fn a_body_set_as_it_is_goes_on_as_it_was() {
    let mut worlds = [false, true].map(|_| {
        let mut world = world(60);
        let ids = [
            world.add(Body::default(), &table()).unwrap(),
            world.add(at(0.1, 0.85, 0.0), &cradle()).unwrap(),
        ];
        (world, ids)
    });
    for _ in 0..600 {
        let (world, ids) = &mut worlds[1];
        for &id in &*ids {
            let body = world.body(id).unwrap();
            assert_eq!(world.set(id, body), Ok(true));
        }
        for (world, _) in &mut worlds {
            world.step(&ground());
        }
    }
    let [one, two] = worlds.map(|(world, ids)| places(&world, &ids));
    assert!(farthest(&one, &two) < 1e-4, "{one:?}, {two:?}");
    // One that goes slowly goes as far.
    let mut world = weightless();
    let slow = Body {
        linear_velocity: DVec3::X * 0.000_5,
        rotation: Quat::from_rotation_y(0.3),
        ..Body::default()
    };
    let id = world.add(slow, &table()).unwrap();
    for _ in 0..600 {
        let body = world.body(id).unwrap();
        world.set(id, body).unwrap();
        world.step(&nothing());
    }
    let way = world.body(id).unwrap().position.x;
    assert!((way - 0.005).abs() < 5e-6, "{way} m for 5 mm");
    // One whose centre is half a kilometre from its origin, which any rounding of its turn would move.
    let mut world = weightless();
    let turning = Body {
        angular_velocity: Vec3::new(0.3, 0.2, 0.1),
        ..Body::default()
    };
    let far = piece(Vec3::new(300.0, 400.0, 100.0), Vec3::splat(0.5), 10.0);
    let id = world.add(turning, std::slice::from_ref(&far)).unwrap();
    let centre = |world: &World| {
        let body = world.body(id).unwrap();
        body.position + body.rotation.as_dquat() * far.position.as_dvec3()
    };
    let before = centre(&world);
    for _ in 0..6_000 {
        world.step(&nothing());
        let body = world.body(id).unwrap();
        world.set(id, body).unwrap();
    }
    let moved = centre(&world).distance(before);
    assert!(moved < 1e-4, "{moved} m, turning on the spot");
}

#[test]
fn a_part_that_is_wrong_is_refused_and_changes_nothing() {
    let good = Part::default();
    let mut wrong = Vec::new();
    for x in [f32::NAN, f32::INFINITY, -1_000.1] {
        let position = Vec3::new(0.0, x, 0.0);
        wrong.push((
            Part {
                position,
                ..good.clone()
            },
            Refused::Position,
        ));
    }
    let rotation = Quat::from_array([0.0; 4]);
    wrong.push((
        Part {
            rotation,
            ..good.clone()
        },
        Refused::Rotation,
    ));
    let shape = Shape::Ball { radius: 0.0 };
    wrong.push((Part { shape, ..good }, Refused::Size));
    wrong.push((
        Part {
            mass: 0.0,
            ..good.clone()
        },
        Refused::Mass,
    ));
    let surface = Surface {
        friction: -1.0,
        ..Surface::default()
    };
    wrong.push((
        Part {
            surface,
            ..good.clone()
        },
        Refused::Surface,
    ));
    let mut world = world(60);
    let id = world
        .add(Body::default(), &[good.clone(), good.clone()])
        .unwrap();
    let part = world.parts(id).next().unwrap().0;
    let before = world.hash();
    for (wrong, refused) in wrong {
        assert_eq!(
            world.add(Body::default(), &[good.clone(), wrong.clone()]),
            Err(refused)
        );
        assert_eq!(world.add_part(id, wrong.clone()), Err(refused));
        assert_eq!(world.set_part(part, wrong), Err(refused));
    }
    assert_eq!(world.add(Body::default(), &[]), Err(Refused::Empty));
    assert_eq!(world.hash(), before);
}

#[test]
fn a_part_is_named_for_as_long_as_it_is_there() {
    let mut world = world(60);
    let of = |x: f32| piece(Vec3::X * x, Vec3::splat(0.1), 1.0 + x);
    let first = world
        .add(at(0.0, 5.0, 0.0), &[of(0.0), of(1.0), of(2.0)])
        .unwrap();
    let second = world.add(at(0.0, 9.0, 0.0), &[of(3.0), of(4.0)]).unwrap();
    let ids: Vec<_> = [first, second]
        .into_iter()
        .flat_map(|id| world.parts(id).collect::<Vec<_>>())
        .collect();
    let parts = |world: &World, id| world.parts(id).map(|(_, part)| part).collect::<Vec<_>>();
    // The first, one in the middle, the last: the others are still found, each its own, in their order.
    assert_eq!(world.remove_part(ids[0].0), Ok(Some(of(0.0))));
    assert_eq!(world.remove_part(ids[0].0), Ok(None));
    assert_eq!(world.part(ids[0].0), None);
    assert_eq!(world.set_part(ids[0].0, of(7.0)), Ok(false));
    let added = world.add_part(second, of(5.0)).unwrap().unwrap();
    assert_eq!(world.part(ids[0].0), None, "the slot is another's");
    assert_eq!(parts(&world, first), [of(1.0), of(2.0)]);
    assert_eq!(parts(&world, second), [of(3.0), of(4.0), of(5.0)]);
    assert_eq!(world.remove_part(ids[4].0), Ok(Some(of(4.0))));
    assert_eq!(world.remove_part(added), Ok(Some(of(5.0))));
    assert_eq!(world.remove_part(ids[3].0), Err(Refused::Empty));
    assert_eq!(parts(&world, second), [of(3.0)]);
    run(&mut world, &ground(), 10);
    assert!(world.remove(first).is_some());
    assert_eq!(world.part(ids[2].0), None, "gone with its body");
    assert_eq!(parts(&world, first), []);
    assert_eq!(world.add_part(first, of(0.0)), Ok(None));
    assert_eq!(world.part(ids[3].0), Some(of(3.0)));
    run(&mut world, &ground(), 10);
}

#[test]
fn a_heap_far_from_the_origin_does_the_same_to_the_last_bit() {
    let far = DVec3::new(100_000.0, 20_000.0, -70_000.0);
    let mut worlds = [DVec3::ZERO, far].map(|origin| {
        let mut world = world(60);
        for (body, parts) in furniture(20) {
            let position = body.position + origin;
            world.add(Body { position, ..body }, &parts).unwrap();
        }
        let wall = Wall {
            position: origin - DVec3::Y,
            rotation: Quat::IDENTITY,
            shape: boxed(Vec3::new(20.0, 1.0, 20.0)),
            surface: Surface::default(),
            ..Wall::default()
        };
        (world, Walls::new([wall]).unwrap())
    });
    for step in 0..300 {
        let [near, away] = worlds.each_mut().map(|(world, walls)| {
            world.step(walls);
            world.bodies().collect::<Vec<_>>()
        });
        for ((_, near), (_, away)) in near.iter().zip(&away) {
            // The origin of a body is told from its centre of mass, and the farther, the more it is rounded.
            let off = near.position.distance(away.position - far);
            assert!(off < 1e-10, "{off} m after {step} steps");
            let position = near.position;
            assert_eq!(*near, Body { position, ..*away }, "after {step} steps");
        }
    }
}
