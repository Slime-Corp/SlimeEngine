//! The golden hashes: those of worlds that ran, the same on every system and in every build.
//!
//! One that changes says that worlds no longer do what they did, to the last bit: games that replay or compare what they kept see it. When
//! the change is meant, the test prints the hashes to keep.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use common::{at, heap, run, world};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Body, Surface, Wall, Walls, World};

/// A floor, and a slope that throws what falls on it aside.
fn slope() -> Walls {
    let level = Wall {
        position: DVec3::new(0.0, -0.5, 0.0),
        rotation: Quat::IDENTITY,
        half_size: Vec3::new(50.0, 0.5, 50.0),
        surface: Surface::default(),
    };
    let slope = Wall {
        position: DVec3::new(0.3, 0.2, -0.2),
        rotation: Quat::from_scaled_axis(Vec3::new(0.3, 0.2, -0.5)),
        half_size: Vec3::new(1.5, 0.2, 1.0),
        surface: Surface {
            friction: 0.2,
            restitution: 0.5,
        },
    };
    Walls::new([level, slope]).unwrap()
}

/// Each world once it ran: a heap that falls on a slope, crates that lean on each other, bodies that spin alone.
fn worlds() -> [(&'static str, World); 3] {
    let walls = slope();
    let mut falling = world();
    for body in heap(60) {
        falling.add(body).unwrap();
    }
    run(&mut falling, &walls, 240);

    let mut piled = world();
    for rank in 0..10 {
        let body = Body {
            rotation: Quat::from_rotation_y(0.3 * rank as f32),
            ..at(
                20.0 + 0.02 * f64::from(rank % 3),
                0.5 + f64::from(rank),
                0.0,
            )
        };
        piled.add(body).unwrap();
    }
    run(&mut piled, &walls, 600);

    let mut alone = common::weightless();
    for body in heap(20) {
        let position = body.position * 100.0;
        alone.add(Body { position, ..body }).unwrap();
    }
    run(&mut alone, &common::nothing(), 600);
    [("falling", falling), ("piled", piled), ("alone", alone)]
}

const GOLDEN: [(&str, u64); 3] = [
    ("falling", 0x7521_fd97_e05f_2ff7),
    ("piled", 0x1ad4_acc8_46db_fe97),
    ("alone", 0x4d01_5493_0b4e_5080),
];

#[test]
fn worlds_run_to_the_bits_kept_here() {
    let found = worlds().map(|(name, world)| (name, world.hash()));
    let lines = found.map(|(name, hash)| format!("    (\"{name}\", {hash:#x}),\n"));
    assert_eq!(found, GOLDEN, "the hashes are now:\n{}", lines.concat());
}
