//! What hulls are, and what they do in a world: those of the corners of a box go as the box, and rocks fall, rest and turn as what they are.
//!
//! The long ones run in a release build alone, whose bits are those of a debug one, as `golden.rs` checks.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use std::f64::consts::TAU;

use common::hills::Hills;
use common::{
    Body, G, Random, Weighed, at, box_of_corners, boxed, floor, ground, heap, in_stone, mixed,
    nothing, rock, run, stone, weightless, world,
};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Ground, Hull, Part, Refused, Shape, Surface, Wall, Walls, World};

/// How many of `count` cases a debug build looks at, which is some thirty times slower.
fn cases(count: u64) -> std::ops::Range<u64> {
    0..if cfg!(debug_assertions) {
        count / 30 + 1
    } else {
        count
    }
}

fn vector(random: &mut Random, most: f64) -> DVec3 {
    DVec3::new(
        random.within(most),
        random.within(most),
        random.within(most),
    )
}

fn any_turn(random: &mut Random) -> Quat {
    Quat::from_scaled_axis(vector(random, 3.0).as_vec3())
}

/// Half a size from 5 to 55 cm along each axis.
fn any_half_size(random: &mut Random) -> Vec3 {
    vector(random, 0.25).as_vec3() + Vec3::splat(0.3)
}

fn hull_of(shape: &Shape) -> &Hull {
    match shape {
        Shape::Hull(hull) => hull,
        shape => panic!("not a hull: {shape:?}"),
    }
}

#[test]
fn points_that_make_no_hull_are_refused() {
    let turned = Quat::from_scaled_axis(Vec3::new(0.3, 1.0, -0.4));
    let mut random = Random(3);
    let mut in_a_plane = |thick: f64| -> Vec<Vec3> {
        let mut at = |most| random.within(most);
        let places = (0..40).map(|_| DVec3::new(at(1.0), at(thick), at(1.0)).as_vec3());
        places
            .map(|place| turned * place + Vec3::new(3.0, -2.0, 7.0))
            .collect()
    };
    let corners: Vec<Vec3> = hull_of(&box_of_corners(Vec3::splat(0.5)))
        .corners()
        .collect();
    let with = |point: Vec3| corners.iter().copied().chain([point]).collect::<Vec<_>>();
    // On a ball, as evenly as a sunflower's seeds: all are corners.
    let on_a_ball = |count: u32| -> Vec<Vec3> {
        let place = |rank: u32| {
            let height = 1.0 - (2 * rank + 1) as f32 / count as f32;
            let turn =
                Quat::from_rotation_y((2.399_963_229_728_653 * f64::from(rank) % TAU) as f32);
            turn * Vec3::new((1.0 - height * height).sqrt(), height, 0.0)
        };
        (0..count).map(place).collect()
    };
    let line = (0..9).map(|rank| Vec3::new(1.0, 2.0, 3.0) * rank as f32);
    for (name, points, refused) in [
        ("none", vec![], Refused::Empty),
        ("one", vec![Vec3::ONE], Refused::Flat),
        ("one place", vec![Vec3::ONE; 50], Refused::Flat),
        ("two", vec![Vec3::ZERO, Vec3::ONE], Refused::Flat),
        ("a line", line.collect(), Refused::Flat),
        ("three", vec![Vec3::X, Vec3::Y, Vec3::Z], Refused::Flat),
        ("a plane", in_a_plane(0.0), Refused::Flat),
        ("half a millimetre", in_a_plane(2.5e-4), Refused::Flat),
        (
            "specks",
            corners.iter().map(|at| *at * 5e-4).collect(),
            Refused::Flat,
        ),
        (
            "no number",
            with(Vec3::new(0.0, f32::NAN, 0.0)),
            Refused::Position,
        ),
        (
            "no end",
            with(Vec3::new(f32::INFINITY, 0.0, 0.0)),
            Refused::Position,
        ),
        (
            "too far",
            with(Vec3::new(0.0, 0.0, -1000.1)),
            Refused::Position,
        ),
        (
            "the farthest",
            with(Vec3::splat(f32::MAX)),
            Refused::Position,
        ),
        ("one corner too many", on_a_ball(65), Refused::Count),
        ("too many corners", on_a_ball(200), Refused::Count),
        // Told at once, though to wrap them all would take hours.
        ("far too many", on_a_ball(1 << 16), Refused::Count),
        (
            "too many points",
            vec![Vec3::ONE; (1 << 16) + 1],
            Refused::Count,
        ),
    ] {
        assert_eq!(Hull::new(&points).err(), Some(refused), "{name}");
    }
    // And what is just within.
    assert!(Hull::new(&in_a_plane(0.002)).is_ok());
    assert!(Hull::new(&with(Vec3::new(0.0, 0.0, -1000.0))).is_ok());
    assert!(Hull::new(&corners.iter().map(|at| *at * 0.0011).collect::<Vec<_>>()).is_ok());
    assert_eq!(Hull::new(&on_a_ball(64)).unwrap().corners().len(), 64);
    let inside = corners.iter().copied().cycle().take(1 << 16);
    assert_eq!(
        Hull::new(&inside.collect::<Vec<_>>())
            .unwrap()
            .corners()
            .len(),
        8
    );
}

#[test]
fn a_hull_does_not_follow_the_order_of_its_points_nor_what_is_in_it() {
    let mut random = Random(8);
    for round in cases(20_000) {
        let half_size = any_half_size(&mut random);
        let shape = if round % 4 == 0 {
            stone(&mut random, half_size)
        } else {
            worn_prism(&mut random, half_size * 3.0)
        };
        let hull = hull_of(&shape);
        let mut points: Vec<Vec3> = hull.corners().collect();
        assert_eq!(Hull::new(&points).unwrap(), *hull, "round {round}");
        for _ in 0..20 {
            let mut pick = || points[(random.next() % points.len() as u64) as usize];
            let (one, two, three) = (pick(), pick(), pick());
            points.push(one);
            if one != two {
                points.push((one + two + three) / 3.0);
            }
        }
        for last in (1..points.len()).rev() {
            points.swap(last, (random.next() % (last as u64 + 1)) as usize);
        }
        let again = Hull::new(&points).unwrap();
        assert_eq!(again, *hull, "round {round}");
        assert!(again.corners().eq(hull.corners()), "round {round}");
    }
}

/// The corners of a prism of 3 to 12 sides, a box for 4, each moved by about a millimetre: some are left out.
fn worn_prism(random: &mut Random, half_size: Vec3) -> Shape {
    let sides = 3 + random.next() % 10;
    let mut points = Vec::new();
    for side in 0..sides {
        let turn = Quat::from_rotation_y((TAU * side as f64 / sides as f64) as f32);
        for height in [-1.0, 1.0, 1.0] {
            let corner = (turn * Vec3::X + Vec3::Y * height) * half_size;
            points.push(corner + vector(random, 1e-3).as_vec3());
        }
    }
    Shape::Hull(Hull::new(&points).unwrap())
}

/// Points that differ by less than the grid on which a hull is made tells apart are one, and the same one in any order.
#[test]
fn points_all_but_in_one_place_make_the_same_corner() {
    let hair = |rank: u32| f32::from_bits(1e-12_f32.to_bits() + rank);
    let ends = [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z];
    let points = (0..30).map(|rank| {
        let end = ends[rank as usize % 6];
        end + (Vec3::ONE - end.abs()) * hair(rank)
    });
    let mut points: Vec<Vec3> = points.collect();
    let hull = Hull::new(&points).unwrap();
    assert_eq!(hull.corners().len(), 6);
    for _ in 0..30 {
        points.rotate_left(1);
        assert!(Hull::new(&points).unwrap().corners().eq(hull.corners()));
    }
    points.reverse();
    assert!(Hull::new(&points).unwrap().corners().eq(hull.corners()));
}

/// Worlds alike but for what a hull in them is made of have unlike hashes, though its centre of mass is at the same place.
#[test]
fn a_hash_tells_two_hulls_apart() {
    let hash = |half_size: Vec3| {
        let mut world = world();
        let shape = box_of_corners(half_size);
        world
            .add(Body {
                shape,
                ..at(0.0, 1.0, 0.0)
            })
            .unwrap();
        world.hash()
    };
    let half_size = Vec3::new(0.5, 0.3, 0.4);
    assert_eq!(hash(half_size), hash(half_size));
    assert_ne!(hash(half_size), hash(half_size + Vec3::X * 1e-6));
}

/// Spun where nothing pulls it, a stone keeps its momentum and its energy, as its corners alone tell them, and its centre of mass goes straight.
#[test]
fn a_stone_turns_as_its_corners_say() {
    let mut random = Random(21);
    for round in cases(300) {
        let half_size = any_half_size(&mut random);
        let shape = stone(&mut random, half_size);
        let weighed = Weighed::of(hull_of(&shape));
        let body = Body {
            shape,
            rotation: any_turn(&mut random),
            linear_velocity: vector(&mut random, 2.0),
            angular_velocity: vector(&mut random, 6.0).as_vec3(),
            ..at(4.0, -2.0, 1.0)
        };
        let kept = |body: &Body| {
            let rotation = body.rotation.as_dquat().normalize();
            let spin = rotation.inverse() * body.angular_velocity.as_dvec3();
            let momentum = weighed.inertia * spin;
            let centre = body.position + rotation * weighed.centre;
            (centre, rotation * momentum, spin.dot(momentum))
        };
        let (centre, momentum, energy) = kept(&body);
        let mut world = weightless();
        let id = world.add(body.clone()).unwrap();
        for step in 1..=180 {
            world.step(&nothing());
            let now = kept(&world.body(id).unwrap());
            let straight = centre + body.linear_velocity * (f64::from(step) * common::STEP);
            assert!(
                now.0.distance(straight) < 1e-4,
                "round {round}, step {step}: {} for {straight}",
                now.0
            );
            assert!(
                now.1.distance(momentum) < 1e-3 * momentum.length(),
                "round {round}, step {step}: {} for {momentum}",
                now.1
            );
            assert!(
                (now.2 / energy - 1.0).abs() < 2e-3,
                "round {round}, step {step}: {} for {energy}",
                now.2
            );
        }
    }
}

/// Where a body is, and how it is turned, after each step.
fn goes(body: &Body, walls: &Walls, steps: usize) -> Vec<(DVec3, Quat)> {
    let mut world = world();
    let id = world.add(body.clone()).unwrap();
    let step = |_| {
        world.step(walls);
        let body = world.body(id).unwrap();
        (body.position, body.rotation)
    };
    (0..steps).map(step).collect()
}

/// What slides, stops, tips over an edge or turns on the ground goes as the box does, whether the box, what it is on, or both are told by their corners.
#[test]
fn the_corners_of_a_box_go_as_the_box() {
    let half_size = Vec3::new(0.5, 0.3, 0.4);
    let slope = Quat::from_rotation_y(0.7) * Quat::from_rotation_z(-0.4);
    let flat = Vec3::new(20.0, 0.5, 20.0);
    for (name, turned, friction, speed, spin) in [
        ("held", slope, 0.6, 0.0, 0.0),
        ("slides down", slope, 0.2, 0.0, 0.0),
        ("slides aside", slope, 0.3, 3.0, 0.0),
        ("stops", Quat::IDENTITY, 0.4, 5.0, 0.0),
        ("turns", Quat::IDENTITY, 0.4, 0.0, 6.0),
        ("slides and turns", Quat::IDENTITY, 0.3, 4.0, 3.0),
    ] {
        let up = turned.as_dquat() * DVec3::Y;
        let surface = Surface {
            friction,
            ..Surface::default()
        };
        let mut first = None;
        let mut most = (0.0_f64, 0.0_f32);
        for (mover, under) in [
            (boxed(half_size), boxed(flat)),
            (box_of_corners(half_size), boxed(flat)),
            (boxed(half_size), box_of_corners(flat)),
            (box_of_corners(half_size), box_of_corners(flat)),
        ] {
            let walls = Walls::new([Wall {
                position: up * -0.5,
                rotation: turned,
                shape: under,
                surface,
                ..Wall::default()
            }]);
            let body = Body {
                shape: mover,
                position: up * 0.3,
                rotation: turned,
                linear_velocity: turned.as_dquat() * (DVec3::Z * speed),
                angular_velocity: up.as_vec3() * spin,
                surface,
                ..Body::default()
            };
            let found = goes(&body, &walls.unwrap(), 150);
            let expected = first.get_or_insert_with(|| found.clone());
            for (one, other) in found.iter().zip(expected.iter()) {
                most.0 = most.0.max(one.0.distance(other.0));
                most.1 = most.1.max(one.1.angle_between(other.1));
            }
        }
        assert!(
            most.0 < 2e-3 && most.1 < 2e-3,
            "{name}: {} m and {} rad apart",
            most.0,
            most.1
        );
    }
}

/// A hull may be told from an origin that is away from it, and a part is where its shape is: the same stone goes the same way.
#[test]
fn a_stone_told_from_elsewhere_goes_as_it_did() {
    let mut random = Random(5);
    for round in cases(200) {
        let half_size = any_half_size(&mut random);
        let shape = stone(&mut random, half_size);
        let away = vector(&mut random, 3.0).as_vec3();
        let moved: Vec<Vec3> = hull_of(&shape).corners().map(|at| at + away).collect();
        let body = slime_physics::Body {
            position: DVec3::Y * 2.0,
            rotation: any_turn(&mut random),
            ..slime_physics::Body::default()
        };
        let parts = [
            (Vec3::ZERO, shape),
            (-away, Shape::Hull(Hull::new(&moved).unwrap())),
        ];
        let ends = parts.map(|(position, shape)| {
            let mut world = World::new(Default::default()).unwrap();
            let part = Part {
                position,
                shape,
                ..Part::default()
            };
            let id = world.add(body, &[part]).unwrap();
            // It falls, and has just struck.
            for _ in 0..40 {
                world.step(&ground());
            }
            world.body(id).unwrap()
        });
        let far = ends[0].position.distance(ends[1].position);
        assert!(far < 2e-3, "round {round}: {far} m apart");
    }
}

/// How much a body may give, in J for each kilogram, by its height and its speeds.
fn energy(body: &Body, weighed: &Weighed) -> f64 {
    let spin = body.rotation.as_dquat().normalize().inverse() * body.angular_velocity.as_dvec3();
    let turning = spin.dot(weighed.inertia * spin);
    body.position.y * G + 0.5 * body.linear_velocity.length_squared() + 0.5 * turning
}

/// How far under the height 0 the lowest corner of a body is.
fn depth(body: &Body) -> f64 {
    let rotation = body.rotation.as_dquat().normalize();
    let under = hull_of(&body.shape)
        .corners()
        .map(|corner| -(body.position + rotation * corner.as_dvec3()).y);
    under.fold(f64::NEG_INFINITY, f64::max)
}

/// Rocks thrown at a slab, turned any way, do not go through it nor are thrown back by it: each fast one alone may go in by more than a hand.
#[test]
fn rocks_that_strike_a_slab_stay_on_it() {
    for (speed, usual, deepest, given) in DROPS {
        let mut depths = Vec::new();
        for seed in cases(1_500) {
            let mut random = Random(seed);
            let half_size = any_half_size(&mut random);
            let shape = rock(&mut random, half_size);
            let weighed = Weighed::of(hull_of(&shape));
            let body = Body {
                shape,
                rotation: any_turn(&mut random),
                linear_velocity: DVec3::new(random.within(speed), -speed, random.within(speed)),
                ..at(0.0, 1.0 + speed * random.within(0.01).abs(), 0.0)
            };
            let mut world = world();
            let id = world.add(body.clone()).unwrap();
            let (mut before, mut most) = (energy(&body, &weighed), 0.0_f64);
            for step in 0..90 {
                world.step(&ground());
                let body = world.body(id).unwrap();
                most = most.max(depth(&body));
                let now = energy(&body, &weighed);
                assert!(
                    now - before < given,
                    "{speed} m/s, seed {seed}: {} J/kg given at step {step}",
                    now - before
                );
                before = now;
            }
            assert!(most < deepest, "{speed} m/s, seed {seed}: {most} m deep");
            depths.push(most);
        }
        depths.sort_by(f64::total_cmp);
        let one_of_a_hundred = depths[depths.len() * 99 / 100];
        assert!(
            one_of_a_hundred < usual || depths.len() < 1_000,
            "{speed} m/s: {one_of_a_hundred} m deep"
        );
    }
}

/// How fast, in m/s, then what 99 of 100 go in by at most, and any, in metres, and the energy that a step may give, in J/kg.
const DROPS: [(f64, f64, f64, f64); 3] = [
    (0.0, 0.01, 0.03, 0.5),
    (5.0, 0.02, 0.05, 2.0),
    (15.0, 0.06, 0.15, 8.0),
];

/// As `what_falls_on_hills_is_held_by_them_and_not_thrown` of `grounds.rs`.
#[test]
fn rocks_that_fall_on_hills_stay_on_them() {
    for seed in cases(900) {
        let mut random = Random(seed);
        let spacing = [0.1, 0.3, 1.0, 3.0][(random.next() % 4) as usize];
        let (steepest, friction) =
            [(0.6, 0.6), (1.0, 0.3), (0.8, 0.0)][(random.next() % 3) as usize];
        let hills = Hills::new(&mut random, 41, 41, spacing, steepest);
        let half_size = any_half_size(&mut random);
        let shape = rock(&mut random, half_size);
        let weighed = Weighed::of(hull_of(&shape));
        let speed = 6.0 * hills.spacing.min(1.0);
        let middle = 20.0 * hills.spacing;
        let body = Body {
            shape,
            rotation: any_turn(&mut random),
            surface: Surface {
                friction,
                ..Surface::default()
            },
            linear_velocity: DVec3::new(random.within(speed), 0.0, random.within(speed)),
            ..at(middle, 1.5 + hills.spacing, middle)
        };
        let walls = nothing().with_grounds([hills.triangles().into()]).unwrap();
        let mut world = world();
        let id = world.add(body.clone()).unwrap();
        let mut before = energy(&body, &weighed);
        for step in 0..200 {
            world.step(&walls);
            let body = world.body(id).unwrap();
            if !hills.is_within(body.position) {
                break;
            }
            // The depth is long to work out: looked at one step of four.
            let depth = if step % 4 == 0 {
                hills.depth(&body)
            } else {
                0.0
            };
            assert!(depth < 0.1, "seed {seed}: {depth} m deep at step {step}");
            let now = energy(&body, &weighed);
            assert!(
                now - before < 2.0,
                "seed {seed}: {} J/kg given at step {step}",
                now - before
            );
            before = now;
        }
    }
}

/// What flies along a ground, whose nearest corners are too far to touch it within the step, is held by none of them.
#[test]
fn a_stone_that_flies_over_a_ground_goes_straight() {
    let level = Hills::new(&mut Random(1), 41, 41, 0.5, 0.0);
    let grounds = nothing().with_grounds([level.triangles().into()]).unwrap();
    for rank in 0..40 {
        let body = Body {
            shape: box_of_corners(Vec3::splat(0.2)),
            linear_velocity: DVec3::X * 3.0,
            ..at(5.0, 0.205 + 0.01 * f64::from(rank), 10.0)
        };
        let mut world = weightless();
        let id = world.add(body.clone()).unwrap();
        run(&mut world, &grounds, 120);
        let now = world.body(id).unwrap();
        assert_eq!(now.linear_velocity, body.linear_velocity, "{rank}");
        assert!((now.position.x - 11.0).abs() < 1e-4, "{rank}: {now:?}");
    }
}

/// A pen of 6 m between four walls, on a slab, or on hills that begin 10 m before the origin.
fn pen(hills: Option<&Hills>) -> Walls {
    let side = |x: f64, z: f64| Wall {
        position: DVec3::new(x, 18.0, z),
        shape: boxed(Vec3::new(4.0, 20.0, 4.0)),
        ..Wall::default()
    };
    let sides = [
        side(7.0, 0.0),
        side(-7.0, 0.0),
        side(0.0, 7.0),
        side(0.0, -7.0),
    ];
    let Some(hills) = hills else {
        let slab = Wall {
            position: DVec3::Y * -5.0,
            shape: boxed(Vec3::new(20.0, 5.0, 20.0)),
            ..Wall::default()
        };
        return Walls::new(sides.into_iter().chain([slab])).unwrap();
    };
    let ground = Ground {
        position: DVec3::new(-10.0, 0.0, -10.0),
        ..hills.triangles().into()
    };
    Walls::new(sides).unwrap().with_grounds([ground]).unwrap()
}

/// Heaps of stones alone, of stones, balls and rods, and of bodies of several stones: none goes through, and they come to rest.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn heaps_of_stones_come_to_rest() {
    let (mut moving, mut all) = (0, 0);
    for seed in 0..12 {
        let mut random = Random(seed);
        let hills = Hills::new(&mut random, 41, 41, 0.5, 0.5);
        let hills = (seed % 2 == 1).then_some(hills);
        let bodies: Vec<_> = match seed / 2 % 3 {
            0 => heap(60).into_iter().map(Body::apart).map(alone).collect(),
            1 => mixed(60).into_iter().map(Body::apart).map(alone).collect(),
            _ => common::furniture(40),
        };
        let mut world = world();
        for (mut body, parts) in bodies {
            body.position.y += 1.5;
            World::add(&mut world, body, &in_stone(&mut random, parts)).unwrap();
        }
        run(&mut world, &pen(hills.as_ref()), 1_200);
        for (id, body) in World::bodies(&world) {
            for (_, part) in world.parts(id) {
                let centre = match &part.shape {
                    Shape::Hull(hull) => Weighed::of(hull).centre,
                    _ => DVec3::ZERO,
                };
                let in_body = part.position.as_dvec3() + part.rotation.as_dquat() * centre;
                let place = body.position + body.rotation.as_dquat() * in_body;
                let floor = hills.as_ref().map_or(0.0, |hills| {
                    let place = place + DVec3::new(10.0, 0.0, 10.0);
                    hills.plane(place, place)
                });
                assert!(place.y > floor, "seed {seed}: one is under, at {place}");
            }
            all += 1;
            let speed = body.linear_velocity.length() + f64::from(body.angular_velocity.length());
            moving += usize::from(speed > 0.05);
        }
    }
    assert!(moving * 100 < all, "{moving} of {all} still move");
}

fn alone((body, part): (slime_physics::Body, Part)) -> (slime_physics::Body, Vec<Part>) {
    (body, vec![part])
}

/// A stone is still for good once it lies: it does not creep down a slope too gentle for it to roll.
#[test]
fn a_stone_that_lies_stays_where_it_is() {
    let slope = floor(
        Quat::from_rotation_z(-0.1),
        Surface {
            friction: 0.9,
            ..Surface::default()
        },
    );
    for seed in cases(300) {
        let mut random = Random(seed);
        let half_size = any_half_size(&mut random);
        let body = Body {
            shape: rock(&mut random, half_size),
            rotation: any_turn(&mut random),
            surface: Surface {
                friction: 0.9,
                ..Surface::default()
            },
            ..at(0.0, 0.8, 0.0)
        };
        let places = goes(&body, &slope, 900);
        let (half, end) = (places[599].0, places[899].0);
        let moved = half.distance(end);
        assert!(moved < 1e-4, "seed {seed}: {moved} m in five seconds");
    }
}

/// The same world goes the same way to the last bit ten million kilometres away.
#[test]
fn stones_go_the_same_far_from_the_origin() {
    let hills = Hills::new(&mut Random(2), 41, 41, 0.5, 0.5);
    let goes = |from: DVec3| {
        let mut random = Random(9);
        let mut world = world();
        for body in mixed(30) {
            // On a grid that an `f64` still tells there.
            let position = (body.position * 1024.0).round() / 1024.0 + from;
            let shape = match body.shape {
                // Its centre of mass is at its origin to the last bit: a place is rounded to where that centre is.
                Shape::Box { half_size } => {
                    let half = (half_size * 64.0).round() / 64.0;
                    common::both_ways(hull_of(&stone(&mut random, half)))
                }
                shape => shape,
            };
            let body = Body {
                position,
                shape,
                ..body
            };
            world.add(body).unwrap();
        }
        let grounds = nothing().with_grounds([Ground {
            position: from - DVec3::new(10.0, 0.0, 10.0),
            ..hills.triangles().into()
        }]);
        run(&mut world, &grounds.unwrap(), 300);
        let places = world
            .bodies()
            .map(|(_, body)| (body.position - from, body.rotation));
        places.collect::<Vec<_>>()
    };
    let near = goes(DVec3::ZERO);
    for from in [DVec3::new(1e10, 0.0, 0.0), DVec3::new(-5e9, 4e9, 6e9)] {
        for (one, other) in goes(from).iter().zip(&near) {
            assert!(one.0.distance(other.0) < 1e-5, "{one:?} for {other:?}");
            assert_eq!(one.1, other.1);
        }
    }
}
