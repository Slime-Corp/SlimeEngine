//! What bodies left to themselves do on each other: they stay, whatever they are and wherever that is.
//!
//! The long ones run in a release build alone, whose bits are those of a debug one, as `golden.rs` checks.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use common::{Body, World, at, boxed, ground, heap, mixed, run, world};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{BodyId, Shape, Surface, Wall, Walls};

/// Steps in a second.
const SECOND: usize = 60;

/// Adds crates of a metre on each other, each turned by `turn` more than the one below, from the ground up.
fn pile(world: &mut World, count: usize, turn: f32) -> Vec<BodyId> {
    (0..count)
        .map(|rank| {
            let body = Body {
                rotation: Quat::from_rotation_y(turn * rank as f32),
                ..at(0.0, 0.5 + rank as f64, 0.0)
            };
            world.add(body).unwrap()
        })
        .collect()
}

/// Where these bodies are.
fn places(world: &World, ids: &[BodyId]) -> Vec<DVec3> {
    ids.iter()
        .map(|&id| world.body(id).unwrap().position)
        .collect()
}

/// The farthest that one of these bodies is from where it was.
fn farthest(places: &[DVec3], before: &[DVec3]) -> f64 {
    let ways = places.iter().zip(before).map(|(a, b)| a.distance(*b));
    ways.fold(0.0, f64::max)
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn ten_crates_stay_piled_for_a_minute() {
    for turn in [0.0, 0.1, 0.7] {
        let (mut world, walls) = (world(), ground());
        let ids = pile(&mut world, 10, turn);
        // They settle: each sinks a little in the one below, by what bears those above it.
        run(&mut world, &walls, 3 * SECOND);
        let settled = places(&world, &ids);
        let mut below = -0.5;
        for place in &settled {
            let sunk = below + 1.0 - place.y;
            assert!((0.0..1e-3).contains(&sunk), "{sunk} m sunk, turn {turn}");
            below = place.y;
        }
        for step in 0..60 * SECOND {
            world.step(&walls);
            let moved = farthest(&places(&world, &ids), &settled);
            assert!(
                moved < 1e-3,
                "{moved} m off after {step} steps, turn {turn}"
            );
        }
        for id in ids {
            let body = world.body(id).unwrap();
            assert!(body.linear_velocity.length() < 1e-3, "{body:?}");
            assert!(body.angular_velocity.length() < 1e-3, "{body:?}");
        }
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn twenty_crates_stand_for_a_minute() {
    let (mut world, walls) = (world(), ground());
    let ids = pile(&mut world, 20, 0.7);
    let before = places(&world, &ids);
    for step in 0..60 * SECOND {
        world.step(&walls);
        let moved = farthest(&places(&world, &ids), &before);
        assert!(moved < 0.03, "{moved} m off after {step} steps");
    }
}

#[test]
fn a_pile_far_from_the_origin_does_the_same_to_the_last_bit() {
    // 100 km away, where an `f32` tells places apart by 8 mm.
    let far = DVec3::new(100_000.0, 20_000.0, -70_000.0);
    let mut worlds = [DVec3::ZERO, far].map(|origin| {
        let mut world = world();
        for body in mixed(20) {
            let position = body.position + origin;
            world.add(Body { position, ..body }).unwrap();
        }
        let wall = Wall {
            position: origin - DVec3::Y,
            rotation: Quat::IDENTITY,
            shape: boxed(Vec3::new(20.0, 1.0, 20.0)),
            surface: Surface::default(),
            ..Wall::default()
        };
        (world, Walls::new([wall]).unwrap(), origin)
    });
    for step in 0..5 * SECOND {
        let [near, away] = worlds.each_mut().map(|(world, walls, origin)| {
            world.step(walls);
            let bodies = world.bodies().map(|(id, body)| {
                let position = body.position - *origin;
                (id, Body { position, ..body })
            });
            bodies.collect::<Vec<_>>()
        });
        // Where they began is rounded to the grid, hence the same here and there but for a last place.
        for ((_, near), (_, away)) in near.iter().zip(&away) {
            assert_eq!(near, away, "after {step} steps");
        }
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn a_heap_comes_to_rest_on_the_ground() {
    // Of boxes, then of the three shapes, in a pen, higher than what falls, or they would roll far before they stop.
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
    for (bodies, walls, seconds) in [(heap(100), ground(), 30), (mixed(100), pen, 60)] {
        let mut world = world();
        for body in bodies {
            world.add(body).unwrap();
        }
        run(&mut world, &walls, seconds * SECOND);
        let before: Vec<_> = world.bodies().map(|(_, body)| body.position).collect();
        run(&mut world, &walls, 10 * SECOND);
        for ((_, body), before) in world.bodies().zip(before) {
            let moved = body.position.distance(before);
            assert!(moved < 0.01, "{moved} m in ten seconds: {body:?}");
            assert!(lowest(&body) > -5e-3, "it sinks in the ground: {body:?}");
            assert!(body.position.y < 10.0, "it was thrown up: {body:?}");
        }
    }
}

/// The height of the lowest place of a body.
fn lowest(body: &Body) -> f64 {
    let up = body.rotation.inverse() * Vec3::Y;
    let reached = match body.shape {
        Shape::Box { half_size } => up.abs().dot(half_size),
        Shape::Ball { radius } => radius,
        Shape::Capsule {
            half_length,
            radius,
        } => up.y.abs() * half_length + radius,
        Shape::Hull(ref hull) => {
            let under = hull.corners().map(|corner| -up.dot(corner));
            under.fold(f32::NEG_INFINITY, f32::max)
        }
    };
    body.position.y - f64::from(reached)
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn a_pyramid_of_bricks_stands() {
    // 210 bricks, each on two others.
    let (mut world, walls) = (world(), ground());
    let mut ids = Vec::new();
    for row in 0..20 {
        for column in 0..20 - row {
            let along = 0.42 * (f64::from(column) + 0.5 * f64::from(row));
            let brick = Body {
                shape: boxed(Vec3::new(0.2, 0.1, 0.1)),
                mass: 3.0,
                ..at(along, 0.1 + 0.2 * f64::from(row), 0.0)
            };
            ids.push(world.add(brick).unwrap());
        }
    }
    let before = places(&world, &ids);
    run(&mut world, &walls, 5 * SECOND);
    let settled = places(&world, &ids);
    let moved = farthest(&settled, &before);
    assert!(moved < 0.02, "{moved} m off as it settles");
    for step in 0..30 * SECOND {
        world.step(&walls);
        let moved = farthest(&places(&world, &ids), &settled);
        assert!(moved < 1e-3, "{moved} m off after {step} steps");
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn a_plate_on_a_hundred_crates_stands() {
    // More contacts on one body than there are colours to part them.
    let (mut world, walls) = (world(), ground());
    for x in 0..10 {
        for z in 0..10 {
            let small = Body {
                shape: boxed(Vec3::splat(0.1)),
                mass: 5.0,
                ..at(0.3 * f64::from(x), 0.1, 0.3 * f64::from(z))
            };
            world.add(small).unwrap();
        }
    }
    let plate = Body {
        shape: boxed(Vec3::new(1.6, 0.05, 1.6)),
        mass: 100.0,
        ..at(1.35, 0.25, 1.35)
    };
    let id = world.add(plate.clone()).unwrap();
    for step in 0..10 * SECOND {
        world.step(&walls);
        let moved = world.body(id).unwrap().position.distance(plate.position);
        assert!(moved < 2e-3, "{moved} m off after {step} steps");
    }
}

#[test]
fn what_nothing_bears_any_more_falls() {
    let (mut world, walls) = (world(), ground());
    let ids = pile(&mut world, 3, 0.0);
    run(&mut world, &walls, SECOND);
    world.remove(ids[0]).unwrap();
    run(&mut world, &walls, 2 * SECOND);
    let heights = places(&world, &ids[1..])
        .iter()
        .map(|p| p.y)
        .collect::<Vec<_>>();
    assert!((heights[0] - 0.5).abs() < 2e-3, "{heights:?}");
    assert!((heights[1] - 1.5).abs() < 2e-3, "{heights:?}");
    // The ground goes too.
    run(&mut world, &Walls::new([]).unwrap(), SECOND);
    let fallen = 0.5 - world.body(ids[1]).unwrap().position.y;
    // The two still touch: they fall by sub-steps, a little faster than the parabola.
    assert!(
        (fallen - common::G / 2.0).abs() < 0.02,
        "{fallen} m in a second"
    );
}

#[test]
fn a_pile_made_lighter_is_not_thrown_up() {
    // The whole, then its top alone.
    for lighter in [0..3, 2..3] {
        let (mut world, walls) = (world(), ground());
        let ids = pile(&mut world, 3, 0.0);
        let set_masses = |world: &mut World, ids: &[BodyId], mass: f32| {
            for &id in ids {
                let body = world.body(id).unwrap();
                assert_eq!(world.set(id, Body { mass, ..body }), Ok(true));
            }
        };
        set_masses(&mut world, &ids, 10_000.0);
        run(&mut world, &walls, 2 * SECOND);
        set_masses(&mut world, &ids[lighter], 1.0);
        for _ in 0..SECOND {
            world.step(&walls);
            let height = world.body(ids[2]).unwrap().position.y;
            assert!((height - 2.5).abs() < 0.01, "{height} m high");
        }
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn a_pile_that_empties_little_by_little_stays() {
    for changed in [1, 5] {
        let (mut world, walls) = (world(), ground());
        let ids = pile(&mut world, 5, 0.0);
        run(&mut world, &walls, 3 * SECOND);
        let before = places(&world, &ids);
        for _ in 0..60 * SECOND {
            for &id in &ids[..changed] {
                let body = world.body(id).unwrap();
                let mass = body.mass * 0.999_99;
                assert_eq!(world.set(id, Body { mass, ..body }), Ok(true));
            }
            world.step(&walls);
        }
        let moved = farthest(&places(&world, &ids), &before);
        assert!(
            moved < 1e-3,
            "{moved} m off, the mass of {changed} changing"
        );
    }
}

#[test]
fn a_body_set_as_it_is_goes_on_as_fast() {
    let mut world = common::weightless();
    let slow = Body {
        linear_velocity: DVec3::X * 0.000_5,
        ..Body::default()
    };
    let id = world.add(slow).unwrap();
    for _ in 0..10 * SECOND {
        let body = world.body(id).unwrap();
        world.set(id, body).unwrap();
        world.step(&common::nothing());
    }
    let way = world.body(id).unwrap().position.x;
    assert!((way - 0.005).abs() < 4e-6, "{way} m for 5 mm");
}

#[test]
fn what_is_taken_off_a_pile_is_gone() {
    let (mut world, walls) = (world(), ground());
    let ids = pile(&mut world, 3, 0.0);
    run(&mut world, &walls, SECOND);
    world.remove(ids[2]).unwrap();
    run(&mut world, &walls, 10);
    // The next body added takes the place of the one removed in the world's lists: nothing holds it.
    let added = world.add(at(5.0, 5.0, 0.0)).unwrap();
    run(&mut world, &walls, 10);
    let fallen = 5.0 - world.body(added).unwrap().position.y;
    assert!((fallen - common::G / 2.0 / 36.0).abs() < 1e-4, "{fallen} m");
    assert!((world.body(ids[1]).unwrap().position.y - 1.5).abs() < 1e-3);
}

#[test]
fn a_wall_added_elsewhere_moves_no_pile() {
    let level = Wall {
        position: DVec3::Y * -0.5,
        rotation: Quat::IDENTITY,
        shape: boxed(Vec3::new(5.0, 0.5, 5.0)),
        surface: Surface::default(),
        ..Wall::default()
    };
    let elsewhere = Wall {
        position: DVec3::Y * 100.0,
        ..level.clone()
    };
    let (one, two) = (
        Walls::new([level.clone()]).unwrap(),
        Walls::new([level, elsewhere]).unwrap(),
    );
    let places_after = |second: &Walls| {
        let mut world = world();
        let ids = pile(&mut world, 4, 0.1);
        run(&mut world, &one, 10);
        run(&mut world, second, 10);
        places(&world, &ids)
    };
    assert_eq!(places_after(&one), places_after(&two));
}

#[test]
fn a_still_body_meets_what_is_put_on_it() {
    // It did not move, and nothing was near it: a wall, then another body, put a centimetre into it push it away.
    let mut world = common::weightless();
    let id = world.add(at(0.0, 0.0, 0.0)).unwrap();
    let far = world.add(at(9.0, 0.0, 0.0)).unwrap();
    run(&mut world, &common::nothing(), 10);
    let wall = Wall {
        position: DVec3::Y * -0.99,
        rotation: Quat::IDENTITY,
        shape: boxed(Vec3::splat(0.5)),
        surface: Surface::default(),
        ..Wall::default()
    };
    run(&mut world, &Walls::new([wall]).unwrap(), SECOND);
    assert!(world.body(id).unwrap().position.y > 0.009);
    let place = |x: f64| {
        let mut body = at(x, 0.0, 0.0);
        body.position.y = 5.0;
        body
    };
    world.set(id, place(0.0)).unwrap();
    run(&mut world, &common::nothing(), 10);
    world.set(far, place(0.99)).unwrap();
    run(&mut world, &common::nothing(), SECOND);
    let apart = world.body(far).unwrap().position.x - world.body(id).unwrap().position.x;
    assert!(apart > 0.999, "{apart} m between two crates of a metre");
}

#[test]
fn what_slips_more_easily_slides_farther() {
    // Friction is the mean of the two surfaces': √(μ₁·μ₂). Thrown at 3 m/s, a crate stops after v²/2μg.
    let walls = common::floor(
        Quat::IDENTITY,
        Surface {
            friction: 0.9,
            restitution: 0.0,
            ..Surface::default()
        },
    );
    for friction in [0.1_f32, 0.4] {
        let mut world = world();
        let id = world
            .add(Body {
                shape: boxed(Vec3::new(0.5, 0.1, 0.5)),
                linear_velocity: DVec3::X * 3.0,
                surface: Surface {
                    friction,
                    restitution: 0.0,
                    ..Surface::default()
                },
                ..at(0.0, 0.1, 0.0)
            })
            .unwrap();
        run(&mut world, &walls, 5 * SECOND);
        let way = world.body(id).unwrap().position.x;
        let expected = 9.0 / (2.0 * f64::from(friction * 0.9).sqrt() * common::G);
        assert!((way / expected - 1.0).abs() < 0.02, "{way} for {expected}");
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn a_crate_bears_another_a_hundred_times_heavier() {
    let (mut world, walls) = (world(), ground());
    let light = Body {
        mass: 10.0,
        ..at(0.0, 0.5, 0.0)
    };
    let heavy = Body {
        mass: 1000.0,
        ..at(0.0, 1.5, 0.0)
    };
    let ids = [light.clone(), heavy.clone()].map(|body| world.add(body).unwrap());
    for step in 0..60 * SECOND {
        world.step(&walls);
        let moved = farthest(&places(&world, &ids), &[light.position, heavy.position]);
        assert!(moved < 0.015, "{moved} m off after {step} steps");
    }
}
