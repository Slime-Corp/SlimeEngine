//! What rests, slides, rolls and falls on grounds of triangles.
//!
//! A level ground is held against a slab, which holds by other code; a hilly one against how deep a body is in it, worked out from its triangles alone.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use std::f32::consts::TAU;

use common::hills::Hills;
use common::{
    Body, G, Random, Weighed, World, at, boxed, floor, furniture, ground, heap, mixed, nothing,
    run, world,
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

/// A box, a plank, a ball, a rod that lies and one that rolls, then hulls: of the corners of a plank, and a wedge.
fn shapes() -> [(&'static str, Shape, Quat); 8] {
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
        ("rod", rod.clone(), Quat::from_rotation_z(1.570_796_4)),
        (
            "rod that rolls",
            rod,
            Quat::from_rotation_y(1.2) * Quat::from_rotation_z(1.570_796_4),
        ),
        (
            "hull of a plank",
            common::box_of_corners(Vec3::new(1.5, 0.05, 0.2)),
            Quat::from_rotation_y(1.0),
        ),
        ("wedge", wedge(), Quat::from_rotation_y(0.7)),
    ]
}

/// A hull a metre long, which lies on a face 0.6 m wide and whose crest is 0.4 m over it, to one side. Its origin is its centre of mass.
fn wedge() -> Shape {
    let corners = [-0.5, 0.5].map(|x| {
        let corner = |y, z| Vec3::new(x, y, z);
        [corner(-0.1, -0.3), corner(-0.1, 0.3), corner(0.3, 0.1)]
    });
    common::around_its_centre(corners.as_flattened())
}

/// How far under its centre the lowest place of a shape is, so turned.
fn lowest(shape: &Shape, rotation: Quat) -> f64 {
    let up = rotation.inverse() * Vec3::Y;
    f64::from(match *shape {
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
    })
}

/// How hard a shape of a kilogram is to turn around each of its axes.
fn inertia(shape: &Shape) -> Vec3 {
    match *shape {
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
        Shape::Hull(_) => unimplemented!("what a hull weighs"),
    }
}

/// How much a body may give, in J for each kilogram, by its height and its speeds.
fn energy(body: &Body) -> f64 {
    let spin = body.rotation.inverse() * body.angular_velocity;
    let turning = (spin * spin).dot(inertia(&body.shape));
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
                shape: shape.clone(),
                rotation,
                linear_velocity: DVec3::new(4.0, 0.0, 1.7),
                surface: Surface {
                    friction,
                    ..Surface::default()
                },
                ..at(-6.0, lowest(&shape, rotation), -3.0)
            };
            let expected = goes(body.clone(), &slab, 150);
            for spacing in [0.1, 0.37, 1.0, 3.0, 40.0, 1000.0] {
                let found = goes(body.clone(), &on([level(spacing)]), 150);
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
                ..ground.clone()
            }
        }))
    };
    let slab = common::ground();
    for (name, shape, rotation) in shapes() {
        let body = Body {
            shape: shape.clone(),
            rotation,
            linear_velocity: DVec3::new(4.0, 0.0, 0.3),
            surface: Surface {
                friction: 0.0,
                ..Surface::default()
            },
            ..at(-7.0, lowest(&shape, rotation), -0.4)
        };
        let expected = goes(body.clone(), &slab, 180);
        // Each lower than the last by what floats apart when places are rounded.
        for step in [0.0, 1e-6] {
            let (far, turned) = apart(&goes(body.clone(), &tiles(step), 180), &expected);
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
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn heaps_come_to_rest_on_hills() {
    for (spacing, steepest) in [(1.0_f32, 0.5), (4.0, 0.3), (0.2, 0.5)] {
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
        for (id, body) in slime_physics::World::bodies(&world) {
            // The middle of each of its parts: that of a table's feet may have a bump of the ground between them.
            for (_, part) in world.parts(id) {
                let place = body.position
                    + (body.rotation * part.position).as_dvec3()
                    + DVec3::new(30.0, 0.0, 30.0);
                assert!(
                    hills.is_within(place),
                    "one went out of the ground: {body:?}"
                );
                assert!(
                    place.y > hills.plane(place, place),
                    "one is under the ground: {body:?}"
                );
            }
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
        for step in 0..if cfg!(debug_assertions) { 120 } else { 600 } {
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
            shape: shape.clone(),
            rotation,
            ..at(0.1, 1.0 + lowest(&shape, rotation) + 0.2, 0.15)
        };
        let last = goes(body, &rock(Quat::IDENTITY), 240)
            .last()
            .unwrap()
            .clone();
        let over = last.position.y - 1.0 - lowest(&shape, last.rotation);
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
        let shape = [shape, Shape::Ball { radius: 0.3 }][usize::from(turn.x > 0.0)].clone();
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

/// How far apart a box of a metre by half-size, unturned, and another body are, at least; below zero, they may touch.
fn from_cube(body: &Body) -> f64 {
    let axes = [DVec3::X, DVec3::Y, DVec3::Z];
    let rotation = body.rotation.as_dquat().normalize();
    let outside = |place: DVec3| {
        let away = place.abs() - DVec3::ONE;
        away.max(DVec3::ZERO).length() + away.max_element().min(0.0)
    };
    match body.shape {
        Shape::Box { half_size } => {
            let own = axes.map(|axis| rotation * axis);
            let edges = axes
                .iter()
                .flat_map(|one| own.map(|other| one.cross(other)));
            let ways = axes.into_iter().chain(own).chain(edges);
            let gaps = ways.filter_map(DVec3::try_normalize).map(|way| {
                let wide = |axes: [DVec3; 3], half: DVec3| {
                    way.dot(axes[0]).abs() * half.x
                        + way.dot(axes[1]).abs() * half.y
                        + way.dot(axes[2]).abs() * half.z
                };
                way.dot(body.position).abs()
                    - wide(axes, DVec3::ONE)
                    - wide(own, half_size.as_dvec3())
            });
            gaps.fold(f64::NEG_INFINITY, f64::max)
        }
        Shape::Ball { radius } => outside(body.position) - f64::from(radius),
        Shape::Capsule {
            half_length,
            radius,
        } => {
            let half = rotation * (DVec3::Y * f64::from(half_length));
            let along = (-40..=40).map(|step| body.position + half * (f64::from(step) / 40.0));
            along.map(outside).fold(f64::INFINITY, f64::min) - f64::from(radius)
        }
        Shape::Hull(ref hull) => {
            let size = hull.corners().map(Vec3::length).fold(0.0, f32::max);
            let least = outside(body.position) - f64::from(size);
            if least > 0.0 {
                return least;
            }
            let corners: Vec<DVec3> = hull
                .corners()
                .map(|corner| body.position + rotation * corner.as_dvec3())
                .collect();
            let faces = Weighed::of(hull).faces;
            let own = faces.iter().map(|(normal, ..)| rotation * *normal);
            let between = (0..corners.len()).flat_map(|rank| {
                let from = corners[rank];
                corners[rank + 1..].iter().map(move |to| *to - from)
            });
            let edges: Vec<DVec3> = between.collect();
            let edges = edges
                .iter()
                .flat_map(|edge| axes.map(|axis| axis.cross(*edge)))
                .flat_map(|way| [way, -way]);
            let ways = axes
                .into_iter()
                .chain(axes.map(|axis| -axis))
                .chain(own)
                .chain(edges);
            // Out of the hull: how far along it the cube begins after the hull ends.
            let gaps = ways.filter_map(DVec3::try_normalize).map(|way| {
                let ends = corners.iter().map(|corner| way.dot(*corner));
                let wide = way.x.abs() + way.y.abs() + way.z.abs();
                -wide - ends.fold(f64::NEG_INFINITY, f64::max)
            });
            gaps.fold(f64::NEG_INFINITY, f64::max)
        }
    }
}

/// What goes by a rock without touching it goes on as if it were not there, however fast; what goes into it does not.
#[test]
fn what_passes_beside_a_rock_is_not_touched() {
    let rocks = [1, 5].map(|cuts| on([closed(1.0, cuts, false).into()]));
    let mut random = Random(17);
    let (mut passed, mut struck) = (0, 0);
    let count = if cfg!(debug_assertions) { 200 } else { 6_000 };
    for rank in 0..count {
        let mut any = |most: f64| {
            DVec3::new(
                random.within(most),
                random.within(most),
                random.within(most),
            )
        };
        let (aim, turn, way) = (any(1.8), any(3.0), any(1.0).normalize());
        let speed = [3.0, 30.0, 150.0][rank % 3];
        let body = Body {
            shape: shapes()[rank % shapes().len()].1.clone(),
            position: aim - way * 6.0,
            rotation: Quat::from_scaled_axis(turn.as_vec3()),
            linear_velocity: way * speed,
            ..Body::default()
        };
        let far = (0..=1_200).map(|step| {
            let position = body.position + way * (0.01 * f64::from(step));
            from_cube(&Body {
                position,
                ..body.clone()
            })
        });
        let nearest = far.fold(f64::INFINITY, f64::min);
        let mut world = common::weightless();
        let id = world.add(body.clone()).unwrap();
        run(
            &mut world,
            &rocks[rank % 2],
            (12.0 / speed * 60.0) as usize + 1,
        );
        let kept = world
            .body(id)
            .unwrap()
            .linear_velocity
            .distance(body.linear_velocity);
        if nearest > 0.01 {
            passed += 1;
            // What is round is met by planes looked for step by step: one may be a hair before it.
            assert!(
                kept < 1e-2 * speed,
                "{nearest} m aside, turned by {kept} m/s: {body:?}"
            );
        } else if nearest < -0.05 {
            struck += 1;
            assert!(kept > 1e-2 * speed, "went through by {nearest} m: {body:?}");
        }
    }
    assert!(
        passed.min(struck) > count / 10,
        "{passed} passed and {struck} struck"
    );
}

/// A plate far wider than the triangles, which touches hundreds of them. Under loads six times heavier than it, it trembles, as on a slab.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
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
                speed(&body.clone().apart().0) < trembles,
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
                shape: shape.clone(),
                rotation: turned,
                position: up * lowest(&shape, rotation.inverse() * turned),
                surface,
                ..Body::default()
            };
            let (found, expected) = (goes(body.clone(), &triangles, 120), goes(body, &slab, 120));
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
        goes(body, &on([ground]), 40).last().unwrap().clone()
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
            let height = lowest(&shape, rotation);
            let body = Body {
                shape: shape.clone(),
                rotation,
                position: place + DVec3::Y * (height + 0.1),
                ..Body::default()
            };
            let last = goes(body, &walls, 120).last().unwrap().clone();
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
    let top = goes(rising.clone(), &walls, 40);
    assert!(top.iter().any(|body| body.position.y > 1.0));
    // And holds what falls back.
    let last = goes(rising, &walls, 400).last().unwrap().clone();
    assert!((last.position.y - 0.5).abs() < 0.005, "{last:?}");
}

/// Whichever way the ground is turned.
#[test]
fn what_is_thrown_fast_does_not_go_through() {
    for speed in [30.0, 70.0, 140.0] {
        for seed in 0..if cfg!(debug_assertions) { 6 } else { 60 } {
            let mut random = Random(seed);
            let mut any = |most: f64| {
                let mut any = || random.within(most);
                DVec3::new(any(), any(), any()).as_vec3()
            };
            let (turn, size) = (any(3.0), any(0.3).abs() + Vec3::splat(0.05));
            let turned = Quat::from_scaled_axis(any(3.0));
            let floors = [Quat::IDENTITY, turned].map(|turned| {
                let level = level(0.5);
                let ground = Ground {
                    position: turned.as_dquat() * level.position,
                    rotation: turned,
                    ..level
                };
                (turned, on([ground]))
            });
            let rod = Shape::Capsule {
                half_length: 2.0 * size.x,
                radius: size.y,
            };
            for shape in [boxed(Vec3::new(1.5, 0.05, 0.2)), boxed(size), rod] {
                // Level, then turned with all that is on it.
                let ends = floors.each_ref().map(|(turned, walls)| {
                    let own = turned.as_dquat();
                    let mut world = common::weightless();
                    let body = Body {
                        shape: shape.clone(),
                        rotation: *turned * Quat::from_scaled_axis(turn),
                        linear_velocity: own * DVec3::new(3.0, -speed, 2.0),
                        position: own * DVec3::Y * 3.0,
                        ..Body::default()
                    };
                    let id = world.add(body).unwrap();
                    // Until it struck, and a little after. The faster it goes, the more what is rounded away turns it.
                    run(&mut world, walls, (180.0 / speed) as usize + 2);
                    let struck = world.body(id).unwrap().position;
                    run(&mut world, walls, 12);
                    (
                        own.inverse() * struck,
                        own.inverse() * world.body(id).unwrap().position,
                    )
                });
                assert!(
                    ends.iter().all(|(_, end)| end.y > 0.0),
                    "seed {seed}, {speed} m/s: went through, {ends:?}"
                );
                assert!(
                    speed > 30.0 || ends[0].0.distance(ends[1].0) < 0.1,
                    "seed {seed}, {speed} m/s: {ends:?}"
                );
            }
        }
    }
}

/// A sheet seen from both sides, each triangle there twice, holds from each side what is laid or thrown on it.
#[test]
fn a_sheet_of_two_sides_holds_from_both() {
    let (mut places, mut triangles) = (Vec::new(), Vec::new());
    for x in 0..10_u8 {
        for z in 0..10_u8 {
            let first = places.len() as u32;
            let (x, z) = (f32::from(x) - 5.0, f32::from(z) - 5.0);
            for (right, up) in [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)] {
                places.push(Vec3::new(x + right, 0.0, z + up));
            }
            for ranks in [[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]] {
                triangles.push(ranks.map(|rank| first + rank));
            }
        }
    }
    let sheet = on([Triangles::new(&places, &triangles).unwrap().into()]);
    for (name, shape, rotation) in shapes() {
        for side in [1.0, -1.0] {
            for speed in [0.0, 20.0] {
                let mut world = World::new(Settings {
                    pull: Vec3::NEG_Y * (G * side) as f32,
                    ..Settings::default()
                })
                .unwrap();
                // From under the sheet, it falls up.
                let over = if side > 0.0 {
                    Quat::IDENTITY
                } else {
                    Quat::from_array([1.0, 0.0, 0.0, 0.0])
                };
                let height = lowest(&shape, over * rotation);
                let body = Body {
                    shape: shape.clone(),
                    rotation,
                    linear_velocity: DVec3::NEG_Y * (side * speed),
                    ..at(0.2, side * (height + 0.5), 0.3)
                };
                let id = world.add(body).unwrap();
                run(&mut world, &sheet, 240);
                let last = world.body(id).unwrap();
                let over = last.position.y * side - lowest(&shape, over * last.rotation);
                assert!(
                    over.abs() < 0.005,
                    "{name}, {speed} m/s, side {side}: {over} m over"
                );
            }
        }
    }
}

/// A long plank that spins over the ground strikes it by its ends, which go far within a step: it is not in it by more than a slab lets it.
#[test]
fn a_plank_that_spins_strikes_by_its_ends() {
    let shape = boxed(Vec3::new(1.5, 0.05, 0.2));
    let deepest = |walls: &Walls, body| {
        let depths = goes(body, walls, 90);
        let depth = |body: &Body| lowest(&shape, body.rotation) - body.position.y;
        depths.iter().map(depth).fold(f64::NEG_INFINITY, f64::max)
    };
    let (slab, level) = (common::ground(), on([level(0.4)]));
    for rank in 0..24_u8 {
        let body = Body {
            shape: shape.clone(),
            rotation: Quat::from_rotation_y(0.3 * f32::from(rank)),
            angular_velocity: Quat::from_rotation_y(0.3 * f32::from(rank))
                * Vec3::new(0.0, 1.0, 6.0 + f32::from(rank)),
            ..at(0.0, 1.0 + 0.03 * f64::from(rank), 0.0)
        };
        let (found, expected) = (deepest(&level, body.clone()), deepest(&slab, body));
        assert!(
            found < expected.max(0.01) * 1.5,
            "{rank}: {found} m deep, {expected} in a slab"
        );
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

/// What stands on many legs is held by two contacts along one direction, which share what the last step's held it by.
#[test]
fn a_table_loaded_on_one_side_stays_on_a_slope_of_triangles() {
    for (slope, legs) in [(0.0_f32, 3..=8), (15.0, 5..=8)] {
        let settings = Settings {
            pull: Quat::from_rotation_z(slope.to_radians()) * Settings::default().pull,
            ..Settings::default()
        };
        let walls = on([level(0.3)]);
        for legs in legs {
            for turn in 0..if cfg!(debug_assertions) { 1 } else { 8 } {
                let mut world = slime_physics::World::new(settings).unwrap();
                let parts = common::loaded_table(legs, 1.0, turn as f32 / 8.0 * TAU);
                let id = world.add(slime_physics::Body::default(), &parts).unwrap();
                let mut place = |steps: usize| {
                    for _ in 0..steps {
                        world.step(&walls);
                    }
                    world.body(id).unwrap().position
                };
                let moved = place(120).distance(place(300));
                assert!(
                    moved < 1e-3,
                    "{moved} m, on {legs} legs, {turn}/8 of a turn, {slope} degrees"
                );
            }
        }
    }
}

/// What holds from rolling is carried from step to step, for each of the round parts of a body.
#[test]
fn what_is_round_stays_on_a_slope_of_triangles() {
    let surface = Surface {
        rolling: 0.3,
        ..Surface::default()
    };
    let ball = |x: f32, radius: f32| Part {
        position: Vec3::new(x, radius, 0.0),
        shape: Shape::Ball { radius },
        surface,
        ..Part::default()
    };
    let rod = Part {
        position: Vec3::Y * 0.2,
        rotation: Quat::from_rotation_z(1.570_796_4),
        shape: Shape::Capsule {
            half_length: 0.5,
            radius: 0.2,
        },
        surface,
        ..Part::default()
    };
    let settings = Settings {
        pull: Quat::from_rotation_x(0.2) * Settings::default().pull,
        ..Settings::default()
    };
    // Of the last body, a ball bears nine times what the other does.
    let heavy = Part {
        mass: 900.0,
        ..ball(0.5, 0.3)
    };
    for (rank, parts) in [
        vec![ball(0.0, 0.3)],
        vec![rod],
        vec![ball(-0.5, 0.3), heavy],
    ]
    .into_iter()
    .enumerate()
    {
        for walls in [common::ground(), on([level(0.3)])] {
            let mut world = slime_physics::World::new(settings).unwrap();
            let id = world.add(slime_physics::Body::default(), &parts).unwrap();
            let mut place = |steps: usize| {
                for _ in 0..steps {
                    world.step(&walls);
                }
                world.body(id).unwrap().position
            };
            let moved = place(120).distance(place(300));
            assert!(moved < 1e-3, "body {rank}: {moved} m");
        }
    }
}

/// A rod that lies across a ridge lower than what it is looked for within, and higher than what it may sink by, bears on it and not on its ends.
#[test]
fn a_rod_bears_on_the_bump_between_its_ends() {
    let (columns, spacing) = (41, 0.1);
    let mut heights = vec![0.0; columns * columns];
    for row in 0..columns {
        heights[row * columns + 20] = 0.015;
    }
    let ground = Triangles::from_heights(columns, spacing, &heights).unwrap();
    let half = 0.5 * f64::from(spacing) * (columns - 1) as f64;
    let walls = on([Ground {
        position: DVec3::new(-half, 0.0, -half),
        ..ground.into()
    }]);
    let rod = Body {
        shape: Shape::Capsule {
            half_length: 0.5,
            radius: 0.2,
        },
        rotation: Quat::from_rotation_z(1.570_796_4),
        ..at(0.0, 0.22, 0.03)
    };
    for (step, body) in goes(rod, &walls, 300).iter().enumerate() {
        let along = body.rotation * Vec3::Y;
        // How high over the ridge the middle of the rod is.
        let over = body.position.y - body.position.x * f64::from(along.y / along.x);
        assert!(over > 0.215 - 0.004, "{over} m at step {step}");
    }
}

/// A tank emptied is pushed no more than what is left of it weighs.
#[test]
fn what_gets_lighter_on_a_ground_is_not_thrown() {
    let walls = on([level(0.7)]);
    let mut world = world();
    let tank = Body {
        mass: 10_000.0,
        ..at(0.0, 0.5, 0.0)
    };
    let id = world.add(tank).unwrap();
    run(&mut world, &walls, 60);
    let (part, full) = world.parts(id).next().unwrap();
    let emptied = Part { mass: 1.0, ..full };
    world.set_part(part, emptied).unwrap();
    for _ in 0..30 {
        world.step(&walls);
        let body = world.body(id).unwrap().apart().0;
        assert!(speed(&body) < 0.01, "{body:?}");
    }
}

/// Whatever of a ground changes, the hash of a world whose bodies are far from it does too.
#[test]
fn the_hash_sees_every_part_of_a_ground() {
    let heights = |last: f32| Triangles::from_heights(2, 1.0, &[0.0, 0.0, 0.0, last]).unwrap();
    let ground = Ground::from(heights(0.0));
    let slippery = Surface {
        friction: 0.1,
        ..Surface::default()
    };
    let grounds = [
        vec![],
        vec![ground.clone()],
        vec![ground.clone(), ground.clone()],
        vec![Ground {
            position: DVec3::X * 1e-3,
            ..ground.clone()
        }],
        vec![Ground {
            rotation: Quat::from_rotation_y(1e-3),
            ..ground.clone()
        }],
        vec![Ground {
            surface: slippery,
            ..ground
        }],
        vec![heights(1e-6).into()],
    ];
    let hash = |grounds| {
        let mut world = world();
        world.add(at(0.0, 1e3, 0.0)).unwrap();
        world.step(&on(grounds));
        world.hash()
    };
    let mut hashes: Vec<_> = grounds.into_iter().map(hash).collect();
    hashes.sort_unstable();
    hashes.dedup();
    assert_eq!(hashes.len(), 7);
}

/// Everyday things, small and thin, thrown so that they strike by an end and spin: none ends under a ground, though its middle would be before the step is over.
#[test]
fn small_and_thin_things_do_not_go_through() {
    let things = [
        ("coin", boxed(Vec3::new(0.01, 0.001, 0.01))),
        ("knife", boxed(Vec3::new(0.125, 0.002, 0.015))),
        (
            "pencil",
            Shape::Capsule {
                half_length: 0.09,
                radius: 0.0035,
            },
        ),
        (
            "arrow",
            Shape::Capsule {
                half_length: 0.4,
                radius: 0.004,
            },
        ),
        ("sword", boxed(Vec3::new(0.5, 0.0025, 0.01))),
        ("plank", boxed(Vec3::new(1.5, 0.05, 0.2))),
    ];
    let walls = [0.5, 10.0].map(|spacing| on([level(spacing)]));
    let mut random = Random(61);
    for rank in 0..if cfg!(debug_assertions) { 60 } else { 6_000 } {
        let mut any = |most: f64| {
            let (x, y, z) = (
                random.within(most),
                random.within(most),
                random.within(most),
            );
            DVec3::new(x, y, z)
        };
        let (name, shape) = things[rank % 6].clone();
        let (fall, spin) = [(5.0, 3.0), (17.0, 15.0), (150.0, 20.0)][rank / 6 % 3];
        let body = Body {
            shape,
            mass: 0.1,
            rotation: Quat::from_scaled_axis(any(3.0).as_vec3()),
            angular_velocity: any(spin).as_vec3(),
            linear_velocity: any(2.0) - DVec3::Y * fall,
            ..at(0.1, 2.0, 0.2)
        };
        for (step, after) in goes(body.clone(), &walls[rank / 18 % 2], 60)
            .iter()
            .enumerate()
        {
            if after.position.abs().max_element() > 19.0 {
                // It slides out of the ground.
                break;
            }
            assert!(
                after.position.y > 0.0,
                "a {name} is under the ground at step {step}: {body:?}"
            );
        }
    }
}

/// A thin rod that is a little in a level ground is pushed out as deep as it is, however far the sides of the triangle under it are.
#[test]
fn a_rod_through_a_wide_triangle_is_pushed_out() {
    let mut random = Random(91);
    let walls = [on([level(1.0)]), on([level(40.0)])];
    for _ in 0..if cfg!(debug_assertions) { 200 } else { 20_000 } {
        let leans = random.within(0.01) as f32;
        let body = Body {
            shape: Shape::Capsule {
                half_length: 0.4,
                radius: 0.004,
            },
            mass: 0.05,
            rotation: Quat::from_rotation_y(random.within(3.0) as f32)
                * Quat::from_rotation_z(1.570_796_4 + leans),
            ..at(random.within(15.0), 0.001, random.within(15.0))
        };
        for walls in &walls {
            let after = goes(body.clone(), walls, 1)[0].clone();
            let least = |body: &Body| body.position.y - lowest(&body.shape, body.rotation);
            assert!(
                least(&after) > least(&body),
                "it goes on down: {body:?}, then {after:?}"
            );
        }
    }
}

/// A rod that lies along a crest is borne by both its ends: it stays level.
#[test]
fn a_rod_lies_along_a_crest() {
    let corners = [
        Vec3::new(0.0, 0.0, -5.0),
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::new(5.0, -5.0, 0.0),
        Vec3::new(-5.0, -5.0, 0.0),
    ];
    let roof = Triangles::new(&corners, &[[0, 1, 2], [1, 0, 3]]).unwrap();
    let rod = Body {
        shape: Shape::Capsule {
            half_length: 0.5,
            radius: 0.1,
        },
        rotation: Quat::from_rotation_x(TAU / 4.0),
        angular_velocity: Vec3::X * 0.5,
        ..at(0.0, 0.1, 0.7)
    };
    for (step, body) in goes(rod, &on([roof.into()]), 30).iter().enumerate() {
        let leans = (body.rotation * Vec3::Y).y;
        assert!(leans.abs() < 5e-3, "it leans by {leans} at step {step}");
        assert!(body.position.y > 0.09, "it is not borne at step {step}");
    }
}

/// A rod of 1.7 m and 5 cm thick that leans by 45 degrees, down towards a sheet that ends under it at x = 0, its middle there: what a step does to it, beside its fall.
fn beside_a_rim(x: f64, y: f64, turned: f32) -> (DVec3, Vec3) {
    let corners = [[-5.0, 5.0], [0.0, 5.0], [0.0, -5.0], [-5.0, -5.0]];
    let corners = corners.map(|[x, z]| Vec3::new(x, 0.0, z));
    let sheet = Triangles::new(&corners, &[[0, 1, 2], [0, 2, 3]]).unwrap();
    let rod = Body {
        shape: Shape::Capsule {
            half_length: 0.85,
            radius: 0.05,
        },
        rotation: Quat::from_rotation_z(turned),
        ..at(x, y, 0.3)
    };
    let after = goes(rod, &on([sheet.into()]), 1)[0].clone();
    (
        after.linear_velocity + DVec3::Y * G / 60.0,
        after.angular_velocity,
    )
}

/// Leaning on the rim, a rod is held by it, though its middle is lower. With one end under the sheet and the middle over it, 7 cm beside the rim, it is on another side.
#[test]
fn a_rod_leans_on_a_rim_and_goes_under_it() {
    let (pushed, turned) = beside_a_rim(0.35, -0.29, TAU / 8.0);
    assert!(
        pushed.y > 0.01 && turned.length() > 0.01,
        "{pushed} {turned}"
    );
    let (pushed, turned) = beside_a_rim(0.15, 0.05, -TAU / 8.0);
    assert!(
        pushed.length() < 1e-6 && turned == Vec3::ZERO,
        "{pushed} {turned}"
    );
}

/// The strongest pull that a world takes brings a body down by more than a metre in a step, from rest: it stops on a ground as on a slab.
#[test]
fn the_strongest_pull_stops_at_a_ground() {
    let settings = Settings {
        pull: Vec3::Y * -1e4,
        ..Settings::default()
    };
    for (name, shape, rotation) in shapes() {
        let [on_ground, on_slab] = [on([level(1.0)]), ground()].map(|walls| {
            let mut world = World::new(settings).unwrap();
            let body = Body {
                shape: shape.clone(),
                rotation,
                ..at(0.3, lowest(&shape, rotation) + 0.6, 0.2)
            };
            let id = world.add(body).unwrap();
            world.step(&walls);
            world.body(id).unwrap().position.y
        });
        let off = (on_ground - on_slab).abs();
        assert!(
            off < 0.01,
            "a {name} is at {on_ground} m, {on_slab} on a slab"
        );
    }
}

/// Of a body of several blades, thrown between two grounds that lean, near the origin or as far as Saturn: none ends behind either, whichever strikes first.
#[test]
fn no_part_of_a_body_goes_through() {
    let blade = |x: f32, turned: f32| Part {
        position: Vec3::X * x,
        rotation: Quat::from_rotation_y(turned),
        shape: boxed(Vec3::new(0.2, 0.1, 0.002)),
        mass: 0.1,
        ..Part::default()
    };
    let parts = [blade(-0.5, 0.0), blade(0.0, 1.2), blade(0.6, 0.4)];
    let leans = Quat::from_rotation_z(0.6) * Quat::from_rotation_x(-0.3);
    let axes = leans.as_dquat();
    // The slopes of the two sides of a wide one, and of a narrow one.
    let valleys = [[0.7, -0.8], [1.3, -1.25]];
    let mut random = Random(77);
    for rank in 0..if cfg!(debug_assertions) { 40 } else { 2_000 } {
        let origin = [DVec3::ZERO, DVec3::new(1e9, -3e8, 7e8)][rank % 2];
        let sides = valleys[rank / 2 % 2].map(|turned| leans * Quat::from_rotation_z(turned));
        let walls = on(sides.map(|rotation| {
            let flat = level(2.0);
            Ground {
                position: origin + rotation.as_dquat() * flat.position,
                rotation,
                ..flat
            }
        }));
        let mut any = |most: f64| {
            let (x, y) = (random.within(most), random.within(most));
            DVec3::new(x, y, random.within(most))
        };
        let settings = Settings {
            pull: leans * Vec3::NEG_Y * 10.0,
            ..Settings::default()
        };
        let mut world = slime_physics::World::new(settings).unwrap();
        let body = slime_physics::Body {
            position: origin + axes * DVec3::Y * 4.0,
            rotation: Quat::from_scaled_axis(any(3.0).as_vec3()),
            linear_velocity: axes * (any(2.0) - DVec3::Y * 60.0),
            angular_velocity: any(25.0).as_vec3(),
        };
        let id = world.add(body, &parts).unwrap();
        for step in 0..40 {
            world.step(&walls);
            let after = world.body(id).unwrap();
            for part in &parts {
                let centre = after.position - origin + (after.rotation * part.position).as_dvec3();
                for side in sides {
                    let height = (side.as_dquat().inverse() * centre).y;
                    assert!(height > -1e-5, "{height} m at step {step}: {body:?}");
                }
            }
        }
    }
}

/// A plate that nothing touches and that no ground is near, struck from right above by what is heavy and fast: what a blow moves farther than was looked at ends on the
/// ground, neither under it nor still where it was.
#[test]
fn what_a_blow_throws_at_a_ground_does_not_go_through() {
    let walls = on([level(1.0)]);
    for speed in (20..=300).step_by(10).map(f64::from) {
        let mut world = common::weightless();
        let plate = Body {
            shape: boxed(Vec3::new(0.2, 0.01, 0.2)),
            mass: 1.0,
            ..at(0.3, 0.5, 0.2)
        };
        let id = world.add(plate).unwrap();
        let ball = Body {
            shape: Shape::Ball { radius: 0.2 },
            mass: 1_000.0,
            linear_velocity: DVec3::Y * -speed,
            ..at(0.3, 0.8, 0.2)
        };
        world.add(ball).unwrap();
        for step in 0..60 {
            world.step(&walls);
            let height = world.body(id).unwrap().position.y;
            assert!(height > 0.0, "{height} m at step {step}, at {speed} m/s");
            assert!(
                step < 2 || height < 0.3,
                "{height} m, left there by {speed} m/s"
            );
        }
    }
}

/// A knife, a book, a bottle under a crate set down on them or dropped: none is pressed through the ground.
#[test]
fn nothing_is_pressed_through_a_ground() {
    let things = [
        boxed(Vec3::new(0.125, 0.002, 0.015)),
        boxed(Vec3::new(0.125, 0.01, 0.045)),
        boxed(Vec3::new(0.15, 0.02, 0.1)),
        Shape::Capsule {
            half_length: 0.1,
            radius: 0.035,
        },
    ];
    let walls = on([level(1.0)]);
    let mut random = Random(5);
    for rank in 0..if cfg!(debug_assertions) { 24 } else { 1_200 } {
        let shape = things[rank % 4].clone();
        let lies = match shape {
            Shape::Capsule { .. } => Quat::from_rotation_z(TAU / 4.0),
            _ => Quat::IDENTITY,
        };
        let high = 2.0 * lowest(&shape, lies);
        let (mass, from) = [(10.0, 0.0), (50.0, 0.0), (300.0, 3.0), (2_000.0, 0.0)][rank / 4 % 4];
        let mut world = world();
        let thing = Body {
            shape: shape.clone(),
            rotation: lies,
            mass: 0.5,
            ..at(0.0, 0.5 * high, 0.0)
        };
        let id = world.add(thing).unwrap();
        let crate_over = Body {
            shape: boxed(Vec3::splat(0.25)),
            mass,
            rotation: Quat::from_rotation_y(random.within(3.0) as f32),
            ..at(random.within(0.2), high + 0.25 + from, random.within(0.2))
        };
        world.add(crate_over.clone()).unwrap();
        for step in 0..120 {
            world.step(&walls);
            let height = world.body(id).unwrap().position.y;
            assert!(
                height > 0.0,
                "{height} m at step {step}: {shape:?} under {crate_over:?}"
            );
        }
    }
}

/// A thin rod that strikes the ground by an end and spins goes on along it: it is never nailed where its middle came down.
#[test]
fn what_strikes_a_ground_goes_on_along_it() {
    let arrow = Shape::Capsule {
        half_length: 0.4,
        radius: 0.004,
    };
    let walls = on([level(1.0)]);
    let mut random = Random(6);
    for rank in 0..if cfg!(debug_assertions) { 30 } else { 2_000 } {
        let mut any = |most: f64| {
            let (x, y) = (random.within(most), random.within(most));
            DVec3::new(x, y, random.within(most))
        };
        let body = Body {
            shape: arrow.clone(),
            mass: 0.05,
            rotation: Quat::from_scaled_axis(any(3.0).as_vec3()),
            angular_velocity: any(10.0).as_vec3(),
            linear_velocity: any(3.0) - DVec3::Y * [5.0, 17.0, 50.0][rank % 3],
            ..at(0.0, 1.5, 0.0)
        };
        let (mut still, mut before) = (0, body.position);
        for after in goes(body.clone(), &walls, 120) {
            let is_nailed =
                after.position.distance(before) < 1e-6 && after.angular_velocity.length() > 1.0;
            still = if is_nailed { still + 1 } else { 0 };
            assert!(still < 4, "nailed: {body:?}, then {after:?}");
            before = after.position;
        }
    }
}

/// A gate that falls astride a post: the middle of the whole is over the post, those of its legs beside it, and nothing touches.
#[test]
fn a_body_astride_a_post_falls_freely() {
    let post = Ground {
        position: DVec3::Y * -0.25,
        ..closed(0.25, 2, false).into()
    };
    let part = |x: f32, y: f32, half: Vec3, mass: f32| Part {
        position: Vec3::new(x, y, 0.0),
        shape: boxed(half),
        mass,
        ..Part::default()
    };
    let leg = Vec3::new(0.03, 0.3, 0.03);
    let parts = [
        part(0.0, 0.2, Vec3::new(0.7, 0.05, 0.05), 10.0),
        part(-0.6, -0.5, leg, 0.1),
        part(0.6, -0.5, leg, 0.1),
    ];
    let mut world = slime_physics::World::new(Settings::default()).unwrap();
    let body = slime_physics::Body {
        position: DVec3::Y * 0.1,
        ..slime_physics::Body::default()
    };
    let id = world.add(body, &parts).unwrap();
    let walls = on([post]);
    for _ in 0..10 {
        world.step(&walls);
    }
    let after = world.body(id).unwrap();
    let falls = after.linear_velocity + DVec3::Y * G * 10.0 / 60.0;
    assert!(falls.length() < 1e-5 && after.angular_velocity == Vec3::ZERO);
}

/// How far a body goes from where the other of these floors takes it, within two seconds.
fn off(body: Body, floor: &Walls, other: &Walls) -> f64 {
    apart(&goes(body.clone(), floor, 120), &goes(body, other, 120)).0
}

/// A floor of boards, 20 m long, a side of each on the next: of these widths, over and over.
fn boards(widths: &[f32]) -> Ground {
    let (mut corners, mut triangles, mut across) = (Vec::new(), Vec::new(), -12.0);
    for &width in widths.iter().cycle() {
        if across > 12.0 {
            break;
        }
        let first = corners.len() as u32;
        for (x, z) in [
            (across, -10.0),
            (across, 10.0),
            (across + width, 10.0),
            (across + width, -10.0),
        ] {
            corners.push(Vec3::new(x, 0.0, z));
        }
        triangles.extend([[0, 1, 2], [0, 2, 3]].map(|ranks| ranks.map(|rank| first + rank)));
        across += width;
    }
    Triangles::new(&corners, &triangles).unwrap().into()
}

/// Triangles hundreds of times longer than wide are as level as others.
#[test]
fn nothing_stops_at_a_narrow_triangle() {
    let floors = [
        ("strips", on([boards(&[0.05, 1.0])])),
        ("joints", on([boards(&[0.005, 0.5])])),
        ("lath", on([boards(&[0.2])])),
    ];
    // As a wheel cut in slices.
    let slices = 200;
    let rim = (0..slices).map(|rank| {
        let (sine, cosine) = (rank as f32 / slices as f32 * TAU).sin_cos();
        Vec3::new(cosine, 0.0, -sine) * 12.0
    });
    let corners: Vec<_> = std::iter::once(Vec3::ZERO).chain(rim).collect();
    let list: Vec<_> = (0..slices)
        .map(|rank| [0, 1 + rank, 1 + (rank + 1) % slices])
        .collect();
    let wheel = on([Triangles::new(&corners, &list).unwrap().into()]);
    let floors = floors.into_iter().chain([("wheel", wheel)]);
    for (floor, walls) in floors {
        for (name, shape, rotation) in shapes() {
            for friction in [0.0, 0.3] {
                for way in [
                    DVec3::X,
                    DVec3::new(0.7, 0.0, 0.7),
                    DVec3::new(0.1, 0.0, 1.0),
                ] {
                    let body = Body {
                        shape: shape.clone(),
                        rotation,
                        linear_velocity: way * 4.0,
                        surface: Surface {
                            friction,
                            ..Surface::default()
                        },
                        ..at(-4.0 * way.x, lowest(&shape, rotation), -4.0 * way.z)
                    };
                    let far = off(body, &walls, &common::ground());
                    assert!(far < 0.01, "{name} on {floor}, {friction}, {way}: {far} m");
                }
            }
        }
        // Let go over it, a crate lands by an edge, and turns over what it meets then.
        for rank in 0..if cfg!(debug_assertions) { 2 } else { 60 } {
            let turn = Quat::from_rotation_y(0.1 * rank as f32);
            let body = Body {
                rotation: turn,
                linear_velocity: DVec3::new(5.0, 0.0, 0.0),
                ..at(-5.0, 0.55, 0.013 * f64::from(rank))
            };
            let far = off(body, &walls, &on([level(1.0)]));
            assert!(
                far < 0.03,
                "a crate let go on {floor}, turn {rank}: {far} m"
            );
        }
    }
}

/// What is under a sheet, or comes from there, is not brought over it, however slow: a ground holds what has its middle before it.
#[test]
fn what_is_behind_a_ground_is_left_there() {
    for (name, shape, rotation) in shapes() {
        let high = lowest(&shape, rotation);
        let body = Body {
            shape,
            rotation,
            linear_velocity: DVec3::X * 2.0,
            ..at(0.0, high, 0.0)
        };
        // A floor, and a sheet over it: nine tenths of the crate's height, or over the middle by a hair.
        for over in [0.9, high + 4e-4, high + 1e-5] {
            let flat = level(1.0);
            let sheet = Ground {
                position: flat.position + DVec3::Y * over,
                ..flat
            };
            let walls = common::ground().with_grounds([sheet]).unwrap();
            let far = off(body.clone(), &walls, &common::ground());
            assert!(far < 1e-6, "{name} under {over} m: {far} m");
        }
    }
}
