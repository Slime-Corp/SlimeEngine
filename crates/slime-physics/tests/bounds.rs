//! What a world refuses, what it holds, and what the worst that it takes does to it.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use std::time::Duration;

use common::{Body, Random, World, at, boxed, ground, run, world};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Part, Refused, Settings, Shape, Surface, Wall, Walls};

/// Bodies each wrong in one way, and what is said of them.
fn wrong() -> Vec<(Body, Refused)> {
    let good = Body::default();
    let mut bodies = Vec::new();
    for x in [f64::NAN, f64::INFINITY, -1.1e12] {
        let position = DVec3::new(0.0, x, 0.0);
        bodies.push((
            Body {
                position,
                ..good.clone()
            },
            Refused::Position,
        ));
    }
    for x in [f64::NAN, f64::NEG_INFINITY, 1.1e5] {
        let linear_velocity = DVec3::new(0.0, 0.0, x);
        let body = Body {
            linear_velocity,
            ..good.clone()
        };
        bodies.push((body, Refused::Velocity));
    }
    for x in [f32::NAN, f32::INFINITY, -1.1e4] {
        let angular_velocity = Vec3::new(x, 0.0, 0.0);
        let body = Body {
            angular_velocity,
            ..good.clone()
        };
        bodies.push((body, Refused::Velocity));
    }
    for rotation in [[0.0; 4], [f32::NAN, 0.0, 0.0, 1.0], [f32::INFINITY; 4]] {
        let rotation = Quat::from_array(rotation);
        bodies.push((
            Body {
                rotation,
                ..good.clone()
            },
            Refused::Rotation,
        ));
    }
    for x in [f32::NAN, 0.0, -1.0, 0.000_9, 1001.0, f32::INFINITY] {
        for shape in [
            boxed(Vec3::new(0.5, 0.5, x)),
            Shape::Ball { radius: x },
            Shape::Capsule {
                half_length: 0.5,
                radius: x,
            },
            Shape::Capsule {
                half_length: x,
                radius: 0.5,
            },
        ] {
            bodies.push((Body { shape, ..good }, Refused::Size));
        }
    }
    for mass in [f32::NAN, 0.0, -1.0, 0.9e-6, 1.1e9, f32::INFINITY] {
        bodies.push((
            Body {
                mass,
                ..good.clone()
            },
            Refused::Mass,
        ));
    }
    let surfaces = [
        (f32::NAN, 0.0, 0.0),
        (-0.1, 0.0, 0.0),
        (1001.0, 0.0, 0.0),
        (0.5, f32::NAN, 0.0),
        (0.5, -0.1, 0.0),
        (0.5, 1.1, 0.0),
        (0.5, 0.0, f32::NAN),
        (0.5, 0.0, -0.1),
        (0.5, 0.0, 1001.0),
    ];
    for (friction, restitution, rolling) in surfaces {
        let surface = Surface {
            friction,
            restitution,
            rolling,
        };
        bodies.push((
            Body {
                surface,
                ..good.clone()
            },
            Refused::Surface,
        ));
    }
    bodies
}

#[test]
fn what_is_wrong_is_refused_and_changes_nothing() {
    let mut world = world();
    let id = world.add(Body::default()).unwrap();
    let before = world.hash();
    for (body, refused) in wrong() {
        assert_eq!(world.add(body.clone()), Err(refused), "{body:?}");
        assert_eq!(world.set(id, body.clone()), Err(refused), "{body:?}");
        if !matches!(refused, Refused::Mass | Refused::Velocity) {
            let wall = |body: Body| Wall {
                position: body.position,
                rotation: body.rotation,
                shape: body.shape,
                surface: body.surface,
                ..Wall::default()
            };
            let walls = Walls::new([wall(Body::default()), wall(body.clone())]);
            assert_eq!(walls.err(), Some((1, refused)), "{body:?}");
        }
    }
    assert_eq!(world.hash(), before);
}

#[test]
fn a_world_is_refused_a_pull_or_a_step_out_of_bounds() {
    let refused = |pull, step| World::new(Settings { pull, step }).err();
    let step = Duration::from_millis(10);
    for x in [f32::NAN, f32::INFINITY, -1.1e4] {
        assert_eq!(refused(Vec3::splat(x), step), Some(Refused::Pull));
    }
    for step in [
        Duration::ZERO,
        Duration::from_micros(99),
        Duration::from_millis(101),
    ] {
        assert_eq!(refused(Vec3::ZERO, step), Some(Refused::Step));
    }
    assert_eq!(refused(Vec3::splat(1e4), Duration::from_micros(100)), None);
    assert_eq!(refused(Vec3::ZERO, Duration::from_millis(100)), None);
}

#[test]
fn a_name_given_again_is_not_that_of_the_body_removed() {
    let mut world = world();
    let ids = [0.0, 2.0, 4.0].map(|x| world.add(at(x, 0.0, 0.0)).unwrap());
    let removed = world.remove(ids[0]).unwrap();
    assert_eq!(removed, at(0.0, 0.0, 0.0));
    assert_eq!(world.remove(ids[0]), None);
    let added = world.add(at(6.0, 0.0, 0.0)).unwrap();
    assert_eq!(world.body(ids[0]), None);
    assert_eq!(world.set(ids[0], Body::default()), Ok(false));
    // The last took the place of the first: each name still leads to its own.
    for (id, x) in [(ids[1], 2.0), (ids[2], 4.0), (added, 6.0)] {
        assert_eq!(world.body(id), Some(at(x, 0.0, 0.0)));
    }
    let mut listed: Vec<_> = world.bodies().map(|(id, _)| id).collect();
    listed.sort_unstable();
    let mut expected = [ids[1], ids[2], added];
    expected.sort_unstable();
    assert_eq!(listed, expected);
}

#[test]
fn a_rotation_is_brought_back_to_a_length_of_one() {
    let mut world = world();
    let body = Body {
        rotation: Quat::from_array([0.0, 30.0, 0.0, 40.0]),
        ..Body::default()
    };
    let id = world.add(body).unwrap();
    let rotation = world.body(id).unwrap().rotation;
    assert!(rotation.angle_between(Quat::from_array([0.0, 0.6, 0.0, 0.8])) < 1e-3);
    assert!((rotation.length() - 1.0).abs() < 1e-6, "{rotation:?}");
}

#[test]
fn an_empty_world_steps() {
    let mut world = world();
    run(&mut world, &ground(), 3);
    run(&mut world, &common::nothing(), 3);
    assert_eq!(world.bodies().len(), 0);
}

#[test]
fn the_worst_that_is_taken_stays_within_bounds() {
    // Sizes, masses and speeds from one end of what is allowed to the other, all in each other.
    let mut other = world();
    let judged = other.add(Body::default()).unwrap();
    // A debug build takes a hundred times longer.
    for seed in 0..if cfg!(debug_assertions) { 6 } else { 200 } {
        let mut random = Random(seed);
        let settings = Settings {
            pull: Vec3::new(0.0, random.within(1e4) as f32, 0.0),
            step: Duration::from_millis(1 + seed * 13 % 100),
        };
        let mut world = World::new(settings).unwrap();
        let mut before = None;
        for rank in 0..30 {
            let mut power = |least: f64, most: f64| {
                let share = random.within(0.5) + 0.5;
                least * slime_math::pow(most / least, share)
            };
            let [a, b, c] = [(); 3].map(|()| power(0.001, 1000.0).clamp(0.001, 1000.0) as f32);
            let shape = match rank % 3 {
                0 => boxed(Vec3::new(a, b, c)),
                1 => Shape::Ball { radius: a },
                _ => Shape::Capsule {
                    half_length: a,
                    radius: b,
                },
            };
            let rolling = power(0.001, 1000.0).min(1000.0) as f32;
            let mass = power(1.01e-6, 0.99e9) as f32;
            let friction = power(0.01, 1000.0).min(1000.0) as f32;
            let spread = power(0.001, 1000.0).min(1000.0);
            let mut vector = |most: f64| {
                DVec3::new(
                    random.within(most),
                    random.within(most),
                    random.within(most),
                )
            };
            let body = Body {
                position: vector(3.0),
                rotation: Quat::from_scaled_axis(vector(3.0).as_vec3()),
                shape,
                mass,
                linear_velocity: vector(1e5),
                angular_velocity: vector(1e4).as_vec3(),
                surface: Surface {
                    friction,
                    restitution: 1.0,
                    rolling,
                },
            };
            let (body, part) = body.apart();
            // Of several parts, as unlike as the bodies, up to a kilometre from each other.
            let mut parts = vec![part.clone()];
            for _ in 0..rank % 4 {
                parts.push(Part {
                    position: vector(spread).as_vec3(),
                    rotation: Quat::from_scaled_axis(vector(3.0).as_vec3()),
                    ..before.clone().unwrap_or(part.clone())
                });
            }
            before = Some(part);
            slime_physics::World::add(&mut world, body, &parts).unwrap();
        }
        for step in 0..20 {
            world.step(&ground());
            for (_, body) in world.bodies() {
                // What a world gives back another takes: every number is one, and within its bounds.
                assert_eq!(
                    other.set(judged, body.clone()),
                    Ok(true),
                    "{seed}, {step}: {body:?}"
                );
            }
        }
    }
}
