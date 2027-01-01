//! A step gives the same bits on any count of threads.
//!
//! The scenes are those that Jolt runs too, in `reference/`. A machine with fewer cores than asked runs on those that it has: the engine's pool
//! has as many threads as they are, but one, and the calling thread is one more.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;
#[path = "../reference/src/scenes.rs"]
mod scenes;

use common::{Body, at, boxed};
use scenes::Scene;
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Settings, Surface, World};

const THREADS: [usize; 5] = [1, 2, 4, 8, 16];

/// Runs this scene on each of these counts of threads, some parts changed every ten steps, and compares the worlds after each step.
fn same_on(threads: &[usize], name: &str, scene: &Scene, steps: usize) {
    let walls = scene.walls();
    let mut worlds: Vec<(usize, World)> = threads
        .iter()
        .map(|&threads| {
            let mut world = World::new(Settings::default()).unwrap();
            for (body, parts) in &scene.bodies {
                world.add(*body, parts).unwrap();
            }
            (threads, world)
        })
        .collect();
    for step in 0..steps {
        let hashes = worlds.iter_mut().map(|(threads, world)| {
            if step % 10 == 9 {
                common::change_parts(world);
            }
            world.step_on(*threads, &walls);
            (*threads, world.hash())
        });
        let hashes: Vec<_> = hashes.collect();
        for (threads, hash) in &hashes[1..] {
            assert_eq!(
                *hash, hashes[0].1,
                "{name}: {threads} threads leave the bits of one at step {step}"
            );
        }
    }
}

/// All that a step may have to do at once: what bounces, spins, slides over a floor in pieces, bears far more than 64 others.
fn everything(count: usize) -> Scene {
    let mut scene = scenes::named("small").unwrap();
    // Slabs of 4 m in the place of the floor.
    let slab = scene.walls.pop().unwrap();
    scene.walls.extend((0..64).map(|rank| {
        let (x, z) = (f64::from(rank % 8) - 3.5, f64::from(rank / 8) - 3.5);
        slime_physics::Wall {
            position: DVec3::new(4.0 * x, -0.5, 4.0 * z),
            shape: boxed(Vec3::new(2.0, 0.5, 2.0)),
            ..slab
        }
    }));
    let plate = Body {
        shape: boxed(Vec3::new(5.0, 0.2, 5.0)),
        mass: 2_000.0,
        ..at(0.0, 0.3, 0.0)
    };
    let mut bodies = common::mixed(count);
    for (rank, body) in bodies.iter_mut().enumerate() {
        // Over the plate and beyond its rim, some still in the air at the end.
        let (column, layer) = (rank % 169, rank / 169);
        body.position += DVec3::new(
            f64::from(column as u32 % 13) - 6.0,
            1.0 + 1.2 * layer as f64 - body.position.y,
            f64::from(column as u32 / 13) - 6.0,
        );
        if rank % 5 == 0 {
            body.shape = boxed(Vec3::new(0.6, 0.05, 0.1));
            body.angular_velocity = Vec3::new(3.0, 9.0, -5.0);
            body.surface = Surface {
                friction: 0.1,
                restitution: 0.8,
                ..Surface::default()
            };
        }
        if rank % 7 == 0 {
            body.rotation = Quat::IDENTITY;
        }
    }
    let bodies = std::iter::once(plate).chain(bodies);
    let furniture = common::furniture(count + 1).into_iter();
    let apart = bodies.zip(furniture).enumerate();
    let mut random = common::Random(3);
    let apart = apart.map(|(rank, (body, (_, parts)))| {
        let (body, part) = body.apart();
        // One of three is of several shapes, and one of four of stones.
        let parts = if rank % 3 == 1 { parts } else { vec![part] };
        if rank % 4 == 2 {
            (body, common::in_stone(&mut random, parts))
        } else {
            (body, parts)
        }
    });
    scene.bodies = apart.collect();
    scene
}

#[test]
fn a_little_of_everything_is_the_same_on_one_thread_and_on_several() {
    same_on(&[1, 16], "everything", &everything(200), 12);
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn a_world_of_everything_is_the_same_on_every_count_of_threads() {
    same_on(&THREADS, "everything", &everything(1_100), 240);
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "long unoptimised: `cargo test --release` runs it"
)]
fn each_scene_run_beside_jolt_is_the_same_on_every_count_of_threads() {
    for name in scenes::NAMES {
        same_on(&THREADS, name, &scenes::named(name).unwrap(), 120);
    }
}
