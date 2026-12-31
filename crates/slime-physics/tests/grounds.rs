//! What rests, slides, rolls and falls on grounds of triangles.
//!
//! A level ground is held against a slab, which holds by other code; a hilly one against how deep a body is in it, worked out from its triangles alone.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use common::hills::Hills;
use common::{
    Body, G, Random, World, at, boxed, floor, furniture, heap, mixed, nothing, run, world,
};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Ground, Part, Settings, Shape, Surface, Triangles, Walls};

/// These grounds alone.
fn on(grounds: impl IntoIterator<Item = Ground>) -> Walls {
    nothing().with_grounds(grounds).unwrap()
}

/// Level, some 40 m wide around the origin, of cells of this size.
fn level(spacing: f32) -> Ground {
    let columns = ((40.0 / spacing).ceil() as usize).max(1) + 1;
    let half = 0.5 * f64::from(spacing) * (columns - 1) as f64;
    Ground {
        position: DVec3::new(-half, 0.0, -half),
        ..Triangles::from_heights(columns, spacing, &vec![0.0; columns * columns])
            .unwrap()
            .into()
    }
}

/// A box, a plank, a ball, a rod that lies and one that stands.
fn shapes() -> [(&'static str, Shape, Quat); 6] {
    let rod = Shape::Capsule {
        half_length: 0.5,
        radius: 0.2,
    };
    [
        ("crate", boxed(Vec3::splat(0.5)), Quat::IDENTITY),
        (
            "turned crate",
            boxed(Vec3::new(0.5, 0.4, 0.3)),
            Quat::from_rotation_y(0.4),
        ),
        (
            "plank",
            boxed(Vec3::new(1.5, 0.05, 0.2)),
            Quat::from_rotation_y(1.0),
        ),
        ("ball", Shape::Ball { radius: 0.3 }, Quat::IDENTITY),
        ("rod", rod, Quat::from_rotation_z(1.570_796_4)),
        (
            "rod that rolls",
            rod,
            Quat::from_rotation_y(1.2) * Quat::from_rotation_z(1.570_796_4),
        ),
    ]
}

/// How far under its centre the lowest place of a shape is, so turned.
fn lowest(shape: Shape, rotation: Quat) -> f64 {
    let up = rotation.inverse() * Vec3::Y;
    f64::from(match shape {
        Shape::Box { half_size } => up.abs().dot(half_size),
        Shape::Ball { radius } => radius,
        Shape::Capsule {
            half_length,
            radius,
        } => up.y.abs() * half_length + radius,
    })
}

/// How hard a shape of a kilogram is to turn around each of its axes.
fn inertia(shape: Shape) -> Vec3 {
    match shape {
        Shape::Box { half_size: h } => {
            let s = h * h;
            Vec3::new(s.y + s.z, s.x + s.z, s.x + s.y) / 3.0
        }
        Shape::Ball { radius } => Vec3::splat(0.4 * radius * radius),
        Shape::Capsule {
            half_length,
            radius,
        } => {
            // As a rod, near enough.
            let (along, whole) = (0.5 * radius * radius, half_length + radius);
            Vec3::new(whole * whole / 3.0, along, whole * whole / 3.0)
        }
    }
}

/// How much a body may give, in J for each kilogram, by its height and its speeds.
fn energy(body: &Body) -> f64 {
    let spin = body.rotation.inverse() * body.angular_velocity;
    let turning = (spin * spin).dot(inertia(body.shape));
    body.position.y * G + 0.5 * body.linear_velocity.length_squared() + 0.5 * f64::from(turning)
}

/// Where a body is after each step on these walls.
fn goes(body: Body, walls: &Walls, steps: usize) -> Vec<Body> {
    let mut world = world();
    let id = world.add(body).unwrap();
    let step = |_| {
        world.step(walls);
        world.body(id).unwrap()
    };
    (0..steps).map(step).collect()
}

/// How far apart, in metres and in radians, two bodies ever are.
fn apart(one: &[Body], other: &[Body]) -> (f64, f32) {
    let mut most = (0.0_f64, 0.0_f32);
    for (one, other) in one.iter().zip(other) {
        most.0 = most.0.max(one.position.distance(other.position));
        most.1 = most.1.max(one.rotation.angle_between(other.rotation));
    }
    most
}

#[test]
fn what_slides_over_level_triangles_goes_as_on_a_slab() {
    let slab = common::ground();
    for (name, shape, rotation) in shapes() {
        for friction in [0.0, 0.3] {
            let body = Body {
                shape,
                rotation,
                linear_velocity: DVec3::new(4.0, 0.0, 1.7),
                surface: Surface {
                    friction,
                    ..Surface::default()
                },
                ..at(-6.0, lowest(shape, rotation), -3.0)
            };
            let expected = goes(body, &slab, 150);
            for spacing in [0.1, 0.37, 1.0, 3.0, 40.0, 1000.0] {
                let found = goes(body, &on([level(spacing)]), 150);
                let (far, turned) = apart(&found, &expected);
                assert!(
                    far < 0.01 && turned < 0.02,
                    "{name}, friction {friction}, cells of {spacing} m: {far} m and {turned} rad apart"
                );
            }
        }
    }
}

#[test]
fn nothing_stops_at_the_seam_of_two_grounds() {
    let tiles = |step: f64| {
        on((0..20).map(|rank| {
            let ground = Ground::from(Triangles::from_heights(2, 2.0, &[0.0; 4]).unwrap());
            let along = DVec3::new(f64::from(rank % 10) - 5.0, 0.0, f64::from(rank / 10) - 1.0);
            Ground {
                position: along * 2.0 - DVec3::Y * step * f64::from(rank),
                ..ground
            }
        }))
    };
    let slab = common::ground();
    for (name, shape, rotation) in shapes() {
        let body = Body {
            shape,
            rotation,
            linear_velocity: DVec3::new(4.0, 0.0, 0.3),
            surface: Surface {
                friction: 0.0,
                ..Surface::default()
            },
            ..at(-7.0, lowest(shape, rotation), -0.4)
        };
        let expected = goes(body, &slab, 180);
        // Each lower than the last by what floats apart when places are rounded.
        for step in [0.0, 1e-6] {
            let (far, turned) = apart(&goes(body, &tiles(step), 180), &expected);
            assert!(
                far < 0.01 && turned < 0.02,
                "{name}, {step} m lower at each: {far} m and {turned} rad apart"
            );
        }
    }
}

/// A body of any shape and size, turned any way, which falls near the middle of these hills.
fn thrown(random: &mut Random, hills: &Hills, friction: f32) -> Body {
    let mut size = || 0.05 + 0.5 * (random.within(0.5) + 0.5) as f32;
    let sizes = Vec3::new(size(), size(), size());
    let shape = match random.next() % 4 {
        0 | 1 => boxed(sizes),
        2 => Shape::Ball { radius: sizes.x },
        _ => Shape::Capsule {
            half_length: sizes.x,
            radius: 0.5 * sizes.y,
        },
    };
    let mut turn = || random.within(3.0) as f32;
    let rotation = Quat::from_scaled_axis(Vec3::new(turn(), turn(), turn()));
    let speed = 6.0 * hills.spacing.min(1.0);
    let middle = 0.5 * (hills.columns - 1) as f64 * hills.spacing;
    Body {
        shape,
        rotation,
        surface: Surface {
            friction,
            ..Surface::default()
        },
        linear_velocity: DVec3::new(random.within(speed), 0.0, random.within(speed)),
        ..at(middle, 1.5 + hills.spacing, middle)
    }
}

/// On hills whose cells are far smaller than a body, as wide, or far wider: it does not go under them, nor deep in them, and is not thrown up by them.
#[test]
fn what_falls_on_hills_is_held_by_them_and_not_thrown() {
    for seed in 0..if cfg!(debug_assertions) { 8 } else { 240 } {
        let mut random = Random(seed);
        let spacing = [0.1, 0.3, 1.0, 3.0][(random.next() % 4) as usize];
        let (steepest, friction) =
            [(0.6, 0.6), (1.0, 0.3), (0.8, 0.0)][(random.next() % 3) as usize];
        let hills = Hills::new(&mut random, 41, 41, spacing, steepest);
        let body = thrown(&mut random, &hills, friction);
        let mut before = energy(&body);
        for (step, body) in goes(body, &on([hills.triangles().into()]), 200)
            .iter()
            .enumerate()
        {
            if !hills.is_within(body.position) {
                break;
            }
            let (depth, now) = (hills.depth(body), energy(body));
            assert!(
                depth < 0.1,
                "seed {seed}: {depth} m deep at step {step}, {body:?}"
            );
            assert!(
                now - before < 2.0,
                "seed {seed}: {} J/kg given at step {step}, {body:?}",
                now - before
            );
            before = now;
        }
    }
}

/// How fast the fastest place of a body goes, near enough.
fn speed(body: &slime_physics::Body) -> f64 {
    body.linear_velocity.length() + f64::from(body.angular_velocity.length())
}

#[test]
fn heaps_come_to_rest_on_hills() {
    for (spacing, steepest) in [(1.0_f32, 0.5), (4.0, 0.3), (0.2, 0.5)] {
        if cfg!(debug_assertions) && spacing < 1.0 {
            break;
        }
        let mut random = Random(7);
        let count = (60.0 / spacing) as usize + 1;
        let hills = Hills::new(&mut random, count, count, spacing, steepest);
        let ground = Ground {
            position: DVec3::new(-30.0, 0.0, -30.0),
            ..hills.triangles().into()
        };
        let walls = on([ground]);
        let mut world = world();
        for body in heap(30) {
            world.add(body).unwrap();
        }
        for (mut body, parts) in furniture(30) {
            body.position += DVec3::X * 6.0;
            slime_physics::World::add(&mut world, body, &parts).unwrap();
        }
        run(&mut world, &walls, 900);
        let mut moving = 0;
        for (_, body) in slime_physics::World::bodies(&world) {
            let place = body.position + DVec3::new(30.0, 0.0, 30.0);
            assert!(
                hills.is_within(place),
                "one went out of the ground: {body:?}"
            );
            assert!(
                place.y > hills.plane(place, place) - 0.05,
                "one is under the ground: {body:?}"
            );
            moving += usize::from(speed(&body) > 0.05);
        }
        // A ball or a rod may still roll in its hollow.
        assert!(moving <= 3, "cells of {spacing} m: {moving} still move");
    }
}

/// A closed box of this half-size, each of its faces cut in so many squares a side; its front is inside, or out.
fn closed(half: f32, cuts: u32, is_front_inside: bool) -> Triangles {
    let (mut corners, mut triangles) = (Vec::new(), Vec::new());
    for axis in 0..3 {
        for sign in [-1.0, 1.0] {
            let place = |a: u32, b: u32| {
                let along = |cut: u32| half * (2.0 * cut as f32 / cuts as f32 - 1.0);
                let mut at = [0.0; 3];
                at[axis] = sign * half;
                at[(axis + 1) % 3] = along(a);
                at[(axis + 2) % 3] = along(b);
                Vec3::from_array(at)
            };
            for a in 0..cuts {
                for b in 0..cuts {
                    let first = corners.len() as u32;
                    corners.extend([
                        place(a, b),
                        place(a + 1, b),
                        place(a + 1, b + 1),
                        place(a, b + 1),
                    ]);
                    let (one, other) = if (sign > 0.0) == is_front_inside {
                        ([0, 2, 1], [0, 3, 2])
                    } else {
                        ([0, 1, 2], [0, 2, 3])
                    };
                    triangles.extend([one, other].map(|ranks| ranks.map(|rank| first + rank)));
                }
            }
        }
    }
    Triangles::new(&corners, &triangles).unwrap()
}

#[test]
fn nothing_goes_out_of_a_closed_room_of_triangles() {
    for cuts in [1, 3, 16] {
        let room = Ground {
            position: DVec3::Y * 4.0,
            rotation: Quat::from_scaled_axis(Vec3::new(0.3, 0.2, -0.5)),
            ..closed(4.0, cuts, true).into()
        };
        let rotation = room.rotation.as_dquat();
        let walls = on([room]);
        let mut world = world();
        let mut random = Random(u64::from(cuts));
        for mut body in mixed(60) {
            let mut any = |most: f64| random.within(most);
            body.position = DVec3::new(any(2.5), any(2.5) + 4.0, any(2.5));
            body.linear_velocity = DVec3::new(any(15.0), any(15.0), any(15.0));
            world.add(body).unwrap();
        }
        for step in 0..600 {
            world.step(&walls);
            for (_, body) in world.bodies() {
                let from = rotation.inverse() * (body.position - DVec3::Y * 4.0);
                assert!(
                    from.abs().max_element() < 4.0,
                    "{cuts} squares a side: out at step {step}, {body:?}"
                );
            }
        }
    }
}

#[test]
fn a_rock_of_triangles_is_held_from_and_struck_on_every_side() {
    let rock = |rotation| {
        on([Ground {
            rotation,
            ..closed(1.0, 4, false).into()
        }])
    };
    // On its top, each shape rests.
    for (name, shape, rotation) in shapes() {
        let body = Body {
            shape,
            rotation,
            ..at(0.1, 1.0 + lowest(shape, rotation) + 0.2, 0.15)
        };
        let last = *goes(body, &rock(Quat::IDENTITY), 240).last().unwrap();
        let over = last.position.y - 1.0 - lowest(shape, last.rotation);
        assert!(over.abs() < 0.003, "{name}: {over} m over the rock");
        assert!(
            last.linear_velocity.length() < 0.01,
            "{name} slides: {last:?}"
        );
    }
    // Thrown at it from everywhere, none ends in it.
    let mut random = Random(3);
    for _ in 0..200 {
        let mut any = || DVec3::new(random.within(1.0), random.within(1.0), random.within(1.0));
        let (from, turn) = (any().normalize() * 4.0, any() * 3.0);
        let [(_, shape, _), ..] = shapes();
        let shape = [shape, Shape::Ball { radius: 0.3 }][usize::from(turn.x > 0.0)];
        let body = Body {
            shape,
            position: from,
            rotation: Quat::from_scaled_axis(turn.as_vec3()),
            linear_velocity: from * -8.0 + any() * 3.0,
            ..Body::default()
        };
        let turned = Quat::from_scaled_axis(any().as_vec3());
        let last = goes(body, &rock(turned), 60);
        for body in last {
            let inside = turned.as_dquat().inverse() * body.position;
            assert!(inside.abs().max_element() > 1.0, "in the rock: {body:?}");
        }
    }
}

/// A plate far wider than the triangles, which touches hundreds of them. Under loads six times heavier than it, it trembles, as on a slab.
#[test]
fn a_plate_on_triangles_bears_what_lies_on_it() {
    for (mass, trembles) in [(10.0, 0.002), (50.0, 0.3)] {
        let mut world = world();
        let plate = Body {
            shape: boxed(Vec3::new(3.0, 0.1, 3.0)),
            mass: 300.0,
            ..at(0.0, 0.1, 0.0)
        };
        let plate = world.add(plate).unwrap();
        for rank in 0..36 {
            let (x, z) = (f64::from(rank % 6) - 2.5, f64::from(rank / 6) - 2.5);
            world
                .add(Body {
                    mass,
                    ..at(x, 0.7, z)
                })
                .unwrap();
        }
        run(&mut world, &on([level(0.25)]), 600);
        let its = world.body(plate).unwrap();
        let moved = its.position - DVec3::Y * 0.1;
        assert!(moved.length() < 0.01, "the plate moved by {moved}");
        for (id, body) in world.bodies() {
            assert!(
                speed(&body.apart().0) < trembles,
                "one still moves: {body:?}"
            );
            assert!(id == plate || body.position.y > 0.68, "one fell: {body:?}");
        }
    }
}

/// Turned with its pull, a ground holds as it does unturned.
#[test]
fn a_slope_of_triangles_holds_what_a_slab_does() {
    for (angle, friction) in [(0.3_f32, 0.6), (0.3, 0.1), (0.7, 0.3)] {
        let rotation = Quat::from_scaled_axis(Vec3::new(0.0, 0.0, -angle));
        let surface = Surface {
            friction,
            ..Surface::default()
        };
        let slab = floor(rotation, surface);
        let level = level(0.7);
        let triangles = on([Ground {
            position: rotation.as_dquat() * level.position,
            rotation,
            surface,
            ..level
        }]);
        for (name, shape, turned) in shapes() {
            let turned = rotation * turned;
            let up = rotation.as_dquat() * DVec3::Y;
            let body = Body {
                shape,
                rotation: turned,
                position: up * lowest(shape, rotation.inverse() * turned),
                surface,
                ..Body::default()
            };
            let (found, expected) = (goes(body, &triangles, 120), goes(body, &slab, 120));
            let (far, angle) = apart(&found, &expected);
            assert!(
                far < 0.02 && angle < 0.05,
                "{name} on a slope of {angle} rad, friction {friction}: {far} m apart"
            );
        }
    }
}

/// Ten million kilometres away, an `f64` tells two micrometres: the same world goes there as here, but for that.
#[test]
fn a_ground_holds_ten_million_kilometres_away() {
    let mut random = Random(5);
    let hills = Hills::new(&mut random, 41, 41, 1.0, 0.8);
    let far = DVec3::new(1e10, -1e10, 1e10);
    let goes_at = |from: DVec3, seed| {
        let mut random = Random(seed);
        let body = thrown(&mut random, &hills, 0.8);
        let ground = Ground {
            position: from,
            ..hills.triangles().into()
        };
        let body = Body {
            position: from + body.position,
            linear_velocity: DVec3::ZERO,
            ..body
        };
        *goes(body, &on([ground]), 40).last().unwrap()
    };
    for seed in 0..40 {
        let (near, away) = (goes_at(DVec3::ZERO, seed), goes_at(far, seed));
        let between = (away.position - far).distance(near.position);
        assert!(between < 0.02, "seed {seed}: {between} m apart");
    }
}

/// A triangle of two thousand kilometres holds as one of a metre.
#[test]
fn a_triangle_as_wide_as_a_country_holds() {
    let half = 9e5;
    let corners = [
        Vec3::new(-half, 0.0, -half),
        Vec3::new(-half, 0.0, half),
        Vec3::new(half, 0.0, 0.0),
    ];
    let walls = on([Triangles::new(&corners, &[[0, 1, 2]]).unwrap().into()]);
    for (name, shape, rotation) in shapes() {
        for place in [DVec3::ZERO, DVec3::new(-8e5, 0.0, 5e5)] {
            let height = lowest(shape, rotation);
            let body = Body {
                shape,
                rotation,
                position: place + DVec3::Y * (height + 0.1),
                ..Body::default()
            };
            let last = *goes(body, &walls, 120).last().unwrap();
            let moved = last.position - place - DVec3::Y * height;
            assert!(moved.length() < 0.005, "{name} at {place}: {moved}");
        }
    }
}

#[test]
fn a_ground_holds_on_its_front_alone() {
    let ground = level(1.0);
    let walls = on([ground.clone()]);
    // From under, it lets through.
    let rising = Body {
        linear_velocity: DVec3::Y * 12.0,
        ..at(0.2, -2.0, 0.1)
    };
    let top = goes(rising, &walls, 40);
    assert!(top.iter().any(|body| body.position.y > 1.0));
    // And holds what falls back.
    let last = *goes(rising, &walls, 400).last().unwrap();
    assert!((last.position.y - 0.5).abs() < 0.005, "{last:?}");
}

#[test]
fn what_is_thrown_fast_does_not_go_through() {
    let walls = on([level(0.5)]);
    for speed in [30.0, 70.0, 140.0] {
        for seed in 0..if cfg!(debug_assertions) { 6 } else { 60 } {
            let mut random = Random(seed);
            let mut any = |most: f64| {
                let mut any = || random.within(most);
                DVec3::new(any(), any(), any()).as_vec3()
            };
            let (turn, size) = (any(3.0), any(0.3).abs() + Vec3::splat(0.05));
            let rod = Shape::Capsule {
                half_length: 2.0 * size.x,
                radius: size.y,
            };
            for shape in [boxed(Vec3::new(1.5, 0.05, 0.2)), boxed(size), rod] {
                let body = Body {
                    shape,
                    rotation: Quat::from_scaled_axis(turn),
                    linear_velocity: DVec3::new(3.0, -speed, 2.0),
                    ..at(0.0, 3.0, 0.0)
                };
                let last = *goes(body, &walls, 20).last().unwrap();
                assert!(
                    last.position.y > 0.0,
                    "seed {seed}, {speed} m/s: went through, {last:?}"
                );
            }
        }
    }
}

/// The hash of the world after each of these steps on so many threads.
fn hashes(world: &mut World, walls: &Walls, threads: usize, steps: usize) -> Vec<u64> {
    let step = |_| {
        world.step_on(threads, walls);
        world.hash()
    };
    (0..steps).map(step).collect()
}

/// Bodies of several shapes that fall on hills, over a slab that they meet too.
fn hilly() -> (World, Walls) {
    let hills = Hills::new(&mut Random(9), 61, 61, 0.5, 0.8);
    let ground = Ground {
        position: DVec3::new(-15.0, 0.1, -15.0),
        ..hills.triangles().into()
    };
    let walls = common::ground().with_grounds([ground]).unwrap();
    let mut world = world();
    for (rank, (mut body, parts)) in furniture(if cfg!(debug_assertions) { 40 } else { 200 })
        .into_iter()
        .enumerate()
    {
        let (column, row) = (rank % 10, rank / 10 % 10);
        body.position = DVec3::new(
            2.0 * column as f64 - 9.0,
            1.5 + 1.5 * (rank / 100) as f64,
            2.0 * row as f64 - 9.0,
        );
        slime_physics::World::add(&mut world, body, &parts).unwrap();
    }
    (world, walls)
}

#[test]
fn any_count_of_threads_gives_the_same_bits() {
    let (mut world, walls) = hilly();
    let start = world.snapshot();
    let steps = if cfg!(debug_assertions) { 60 } else { 120 };
    let expected = hashes(&mut world, &walls, 1, steps);
    for threads in [2, 5, 16] {
        world.restore(&start);
        assert_eq!(
            hashes(&mut world, &walls, threads, steps),
            expected,
            "{threads} threads"
        );
    }
}

#[test]
fn a_copy_put_back_runs_on_to_the_same_bits() {
    let (mut one, walls) = hilly();
    run(&mut one, &walls, 60);
    let copy = one.snapshot();
    let expected = hashes(&mut one, &walls, 1, 60);
    let (mut other, _) = hilly();
    run(&mut other, &walls, 10);
    for mut world in [one, other] {
        world.restore(&copy);
        assert_eq!(hashes(&mut world, &walls, 1, 60), expected);
    }
}

/// Given back as it was read, a body or a part moves nothing; removed, it leaves nothing of what held it.
#[test]
fn bodies_and_parts_come_and_go_on_a_ground() {
    let (mut world, walls) = hilly();
    run(&mut world, &walls, 90);
    let copy = world.snapshot();
    let expected = hashes(&mut world, &walls, 1, 30);
    world.restore(&copy);
    let ids: Vec<_> = slime_physics::World::bodies(&world).collect();
    for (id, body) in ids {
        slime_physics::World::set(&mut world, id, body).unwrap();
        let parts: Vec<_> = world.parts(id).collect();
        for (id, part) in parts {
            world.set_part(id, part).unwrap();
        }
    }
    assert_eq!(hashes(&mut world, &walls, 1, 30), expected);
    common::change_parts(&mut world);
    run(&mut world, &walls, 30);
    let ids: Vec<_> = slime_physics::World::bodies(&world)
        .map(|(id, _)| id)
        .collect();
    for id in ids {
        slime_physics::World::remove(&mut world, id).unwrap();
        world.step(&walls);
    }
    let added = world.add(at(0.0, 3.0, 0.0)).unwrap();
    run(&mut world, &walls, 300);
    assert!(speed(&world.body(added).unwrap().apart().0) < 0.01);
}

/// Without its ground, what rested on it falls at once.
#[test]
fn what_a_ground_held_falls_once_it_is_gone() {
    let mut world = world();
    let id = world.add(at(0.0, 0.5, 0.0)).unwrap();
    run(&mut world, &on([level(1.0)]), 60);
    run(&mut world, &nothing(), 60);
    let fallen = 0.5 - world.body(id).unwrap().position.y;
    assert!(
        (fallen - 0.5 * G).abs() < 0.1,
        "fell {fallen} m in a second"
    );
}

/// A body cut in eight goes as the whole one: its parts are held together, by one footing for each direction.
#[test]
fn a_crate_cut_in_eight_goes_as_the_whole_one() {
    let surface = Surface {
        friction: 0.4,
        ..Surface::default()
    };
    let walls = on([level(0.3)]);
    let ends =
        common::whole_and_cut(Vec3::new(0.5, 0.4, 0.3), 80.0, surface).map(|parts: Vec<Part>| {
            let mut world = slime_physics::World::new(Settings::default()).unwrap();
            let body = slime_physics::Body {
                position: DVec3::Y * 0.4,
                linear_velocity: DVec3::new(3.0, 0.0, 1.0),
                ..slime_physics::Body::default()
            };
            let id = world.add(body, &parts).unwrap();
            for _ in 0..120 {
                world.step(&walls);
            }
            world.body(id).unwrap()
        });
    let far = ends[0].position.distance(ends[1].position);
    assert!(far < 0.01, "{far} m apart");
}
