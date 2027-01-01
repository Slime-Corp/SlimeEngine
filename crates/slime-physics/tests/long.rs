//! Bodies far from a cube: long, thin, small, and floors in several pieces.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use common::{Body, Random, at, boxed, ground, nothing, run, weightless, world};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Surface, Wall, Walls};

/// The energy of a body that turns and moves, a height above the ground included.
fn energy(body: &Body) -> f64 {
    let half = common::half_size(body).as_dvec3();
    let squares = half * half;
    let inertia = DVec3::new(
        squares.y + squares.z,
        squares.z + squares.x,
        squares.x + squares.y,
    ) / 3.0;
    let spin = (body.rotation.inverse() * body.angular_velocity).as_dvec3();
    let turning = (spin * spin).dot(inertia);
    0.5 * (body.linear_velocity.length_squared() + turning) + common::G * body.position.y
}

/// Half-sizes of long and flat things, in metres.
const THIN: [Vec3; 6] = [
    Vec3::new(0.05, 0.05, 1.0),
    Vec3::new(0.02, 0.02, 0.7),
    Vec3::new(0.02, 0.05, 1.0),
    Vec3::new(0.02, 0.02, 0.4),
    Vec3::new(0.1, 0.1, 0.4),
    Vec3::new(0.5, 0.01, 0.5),
];

#[test]
fn long_and_flat_things_land_and_lie_still() {
    let walls = ground();
    let seeds = if cfg!(debug_assertions) { 2 } else { 60 };
    for half_size in THIN {
        for seed in 0..seeds {
            let mut random = Random(seed);
            let mut vector = |most: f64| {
                DVec3::new(
                    random.within(most),
                    random.within(most),
                    random.within(most),
                )
            };
            let mut world = world();
            let body = Body {
                rotation: Quat::from_scaled_axis(vector(3.0).as_vec3()),
                shape: boxed(half_size),
                mass: 10.0,
                angular_velocity: vector(3.0).as_vec3(),
                ..at(0.0, 2.0, 0.0)
            };
            let id = world.add(body.clone()).unwrap();
            let before = energy(&body);
            for step in 0..600 {
                world.step(&walls);
                let now = world.body(id).unwrap();
                let energy = energy(&now);
                assert!(
                    energy < before * 1.02,
                    "{half_size}, {seed}, {step}: {energy} J/kg for {before}"
                );
                assert!(
                    now.position.y > 0.0,
                    "{half_size}, {seed}, {step}: under the ground"
                );
            }
            let now = world.body(id).unwrap();
            assert!(
                now.angular_velocity.length() < 0.05,
                "{half_size}, {seed}: {now:?}"
            );
            assert!(
                now.linear_velocity.length() < 0.05,
                "{half_size}, {seed}: {now:?}"
            );
        }
    }
}

#[test]
fn what_spins_alone_keeps_its_energy_whatever_its_shape() {
    let steps = if cfg!(debug_assertions) { 300 } else { 3_600 };
    for half_size in THIN {
        for seed in 0..20 {
            let mut random = Random(seed);
            let mut vector = |most: f64| {
                DVec3::new(
                    random.within(most),
                    random.within(most),
                    random.within(most),
                )
            };
            let body = Body {
                shape: boxed(half_size),
                rotation: Quat::from_scaled_axis(vector(3.0).as_vec3()),
                angular_velocity: vector(20.0).as_vec3(),
                ..Body::default()
            };
            let mut world = weightless();
            let id = world.add(body.clone()).unwrap();
            for step in 0..steps {
                world.step(&nothing());
                let ratio = energy(&world.body(id).unwrap()) / energy(&body);
                assert!(
                    (ratio - 1.0).abs() < 0.02,
                    "{half_size}, {seed}, {step}: {ratio}"
                );
            }
        }
    }
}

#[test]
fn what_spins_fast_keeps_its_energy_too() {
    let mut random = Random(5);
    for spin in [100.0, 300.0, 1_000.0] {
        for half_size in [Vec3::new(0.02, 0.05, 1.0), Vec3::new(0.3, 0.05, 0.5)] {
            for _ in 0..20 {
                let mut within = || random.within(spin);
                let body = Body {
                    shape: boxed(half_size),
                    angular_velocity: DVec3::new(within(), within(), within()).as_vec3(),
                    ..Body::default()
                };
                let mut world = weightless();
                let id = world.add(body.clone()).unwrap();
                for _ in 0..if cfg!(debug_assertions) { 60 } else { 1_200 } {
                    world.step(&nothing());
                }
                let ratio = energy(&world.body(id).unwrap()) / energy(&body);
                assert!((ratio - 1.0).abs() < 0.05, "{half_size}, {spin}: {ratio}");
            }
        }
    }
}

#[test]
fn a_crate_slides_over_a_floor_in_several_pieces() {
    // It goes as far as on one slab, whatever the size of the slabs, its own, and where it starts from.
    let starts = if cfg!(debug_assertions) { 2 } else { 40 };
    for (wide, friction) in [
        (2.0, 0.0),
        (2.0, 0.6),
        (20.0, 0.6),
        (100.0, 0.0),
        (100.0, 0.6),
    ] {
        let slab = |rank: i32, half: f32| Wall {
            position: DVec3::new(wide * f64::from(rank), -0.5, 0.0),
            rotation: Quat::IDENTITY,
            shape: boxed(Vec3::new(half, 0.5, 50.0)),
            surface: Surface {
                friction,
                restitution: 0.0,
                ..Surface::default()
            },
            ..Wall::default()
        };
        let whole = Walls::new([slab(0, 500.0)]).unwrap();
        let pieces = Walls::new((-2..8).map(|rank| slab(rank, 0.5 * wide as f32))).unwrap();
        for start in 0..starts {
            for (half, speed) in [(0.5, 5.0), (0.25, 0.5), (0.25, 4.0), (0.1, 3.0)] {
                // A little before the first seam.
                let before = f64::from(half) + 0.05 + 0.003 * f64::from(start);
                let body = Body {
                    shape: boxed(Vec3::splat(half)),
                    linear_velocity: DVec3::X * speed,
                    surface: Surface {
                        friction,
                        restitution: 0.0,
                        ..Surface::default()
                    },
                    ..at(0.5 * wide - before, f64::from(half), 0.0)
                };
                let [there, expected] = [&pieces, &whole].map(|walls| {
                    let mut world = world();
                    let id = world.add(body.clone()).unwrap();
                    run(&mut world, walls, 60);
                    world.body(id).unwrap().position
                });
                let off = there.distance(expected);
                assert!(
                    off < 5e-3,
                    "slabs of {wide} m, {friction}, {half}, {start}: {off} m"
                );
            }
        }
    }
}
