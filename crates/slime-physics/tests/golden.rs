//! The golden hashes: those of worlds that ran, the same on every system and in every build.
//!
//! One that changes says that worlds no longer do what they did, to the last bit: games that replay or compare what they kept see it. When
//! the change is meant, the test prints the hashes to keep.
//!
//! Each world has two: that of its whole state, then that of where its bodies are and how they move, worked out here. The first alone changes
//! when a state holds something more, and the second then says that the bodies still do the same.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use common::{
    Body, World, at, boxed, change_parts, furniture, heap, loaded_table, mixed, run, world,
};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Settings, Surface, Wall, Walls};

/// A floor, and a slope that throws what falls on it aside.
fn slope() -> Walls {
    let level = Wall {
        position: DVec3::new(0.0, -0.5, 0.0),
        rotation: Quat::IDENTITY,
        shape: boxed(Vec3::new(50.0, 0.5, 50.0)),
        surface: Surface::default(),
    };
    let slope = Wall {
        position: DVec3::new(0.3, 0.2, -0.2),
        rotation: Quat::from_scaled_axis(Vec3::new(0.3, 0.2, -0.5)),
        shape: boxed(Vec3::new(1.5, 0.2, 1.0)),
        surface: Surface {
            friction: 0.2,
            restitution: 0.5,
            ..Surface::default()
        },
    };
    Walls::new([level, slope]).unwrap()
}

/// Each world once it ran: a heap that falls on a slope, crates that lean on each other, bodies that spin alone, a heap of every shape, one of bodies of
/// several shapes, some of whose parts are changed as it falls, tables on many legs loaded on one side.
fn worlds() -> [(&'static str, World); 6] {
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

    let mut every_shape = world();
    for body in mixed(60) {
        every_shape.add(body).unwrap();
    }
    run(&mut every_shape, &walls, 240);

    let mut furnished = world();
    for (body, parts) in furniture(40) {
        slime_physics::World::add(&mut furnished, body, &parts).unwrap();
    }
    for _ in 0..4 {
        run(&mut furnished, &walls, 60);
        change_parts(&mut furnished);
    }

    // On a slope, by more than four points.
    let mut loaded = World::new(Settings {
        pull: Quat::from_rotation_z(0.26) * Settings::default().pull,
        ..Settings::default()
    })
    .unwrap();
    for legs in 5..=12 {
        let body = slime_physics::Body {
            position: DVec3::X * 4.0 * legs as f64,
            ..slime_physics::Body::default()
        };
        let table = loaded_table(legs, 1.0, legs as f32);
        slime_physics::World::add(&mut loaded, body, &table).unwrap();
    }
    run(&mut loaded, &common::ground(), 240);
    [
        ("falling", falling),
        ("piled", piled),
        ("alone", alone),
        ("mixed", every_shape),
        ("furnished", furnished),
        ("loaded", loaded),
    ]
}

/// The hash of where the bodies of a world are and of how they move (FNV-1a, by whole numbers of 64 bits).
fn motion(world: &World) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for (_, body) in world.bodies() {
        let places = [body.position, body.linear_velocity].map(|place| place.to_array());
        let turns = [
            body.rotation.to_array().to_vec(),
            body.angular_velocity.to_array().to_vec(),
        ];
        let places = places.into_iter().flatten().map(f64::to_bits);
        let turns = turns.into_iter().flatten();
        for bits in places.chain(turns.map(|number| u64::from(number.to_bits()))) {
            hash = (hash ^ bits).wrapping_mul(0x0000_0100_0000_01b3);
            hash ^= hash >> 32;
        }
    }
    hash
}

const GOLDEN: [(&str, u64, u64); 6] = [
    ("falling", 0xdb60_605f_33d3_7c1c, 0x73a6_3bdd_7e16_1a74),
    ("piled", 0xb452_e0a2_96a3_15fb, 0x3cd6_c36d_8bf0_6037),
    ("alone", 0x5ee9_63b1_6c97_727b, 0xc97e_a248_4887_3ee9),
    ("mixed", 0x1ffb_531f_250f_ec51, 0xa622_a56e_88b9_daad),
    ("furnished", 0x495f_9226_4f08_f493, 0x5e7f_26e2_afb4_4983),
    ("loaded", 0x1922_ab03_dfde_2937, 0x9a15_70e4_bee6_51cc),
];

#[test]
fn worlds_run_to_the_bits_kept_here() {
    let found = worlds().map(|(name, world)| (name, world.hash(), motion(&world)));
    let lines =
        found.map(|(name, hash, motion)| format!("    (\"{name}\", {hash:#x}, {motion:#x}),\n"));
    assert_eq!(found, GOLDEN, "the hashes are now:\n{}", lines.concat());
}
