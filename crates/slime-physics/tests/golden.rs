//! The golden hashes: those of worlds that ran, the same on every system and in every build.
//!
//! One that changes says that worlds no longer do what they did, to the last bit: games that replay or compare what they kept see it. When
//! the change is meant, the test prints the hashes to keep.
//!
//! Each world has two: that of its whole state, then that of where its bodies are and how they move, worked out here. The first alone changes
//! when a state holds something more, and the second then says that the bodies still do the same. What rays meet has a hash of its own.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use common::hills::Hills;
use common::{
    Body, Random, World, at, boxed, change_parts, furniture, heap, in_stone, loaded_table, mixed,
    run, stone, world,
};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{Filter, Ground, Ray, Settings, Shape, Struck, Surface, Wall, Walls};

/// A floor, and a slope that throws what falls on it aside.
fn slope() -> Walls {
    let level = Wall {
        position: DVec3::new(0.0, -0.5, 0.0),
        rotation: Quat::IDENTITY,
        shape: boxed(Vec3::new(50.0, 0.5, 50.0)),
        surface: Surface::default(),
        ..Wall::default()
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
        ..Wall::default()
    };
    Walls::new([level, slope]).unwrap()
}

/// Hills of heights on a grid, and turned beside them a slope of triangles listed one by one.
fn hills() -> Walls {
    let mut random = Random(4);
    let hills = Hills::new(&mut random, 41, 41, 0.5, 0.7);
    let slope = Hills::new(&mut random, 9, 9, 1.0, 0.2);
    let grid = Ground {
        position: DVec3::new(-10.0, 0.0, -10.0),
        ..hills.triangles().into()
    };
    let listed = Ground {
        position: DVec3::new(0.5, -0.5, -4.0),
        rotation: Quat::from_scaled_axis(Vec3::new(0.1, 0.2, 0.5)),
        surface: Surface {
            friction: 0.2,
            restitution: 0.3,
            ..Surface::default()
        },
        ..slope.listed(&mut random).into()
    };
    common::nothing().with_grounds([grid, listed]).unwrap()
}

/// Each world once it ran: a heap that falls on a slope, crates that lean on each other, bodies that spin alone, a heap of every shape, one of bodies of
/// several shapes, some of whose parts are changed as it falls, tables on many legs loaded on one side, bodies of every kind on hills, then a
/// heap of hulls and of bodies of several on a slope, and on hills.
fn worlds() -> [(&'static str, World); 9] {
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

    let mut hilly = world();
    let grounds = hills();
    for (rank, (mut body, parts)) in furniture(40).into_iter().enumerate() {
        body.position = DVec3::new(
            (rank % 8) as f64,
            1.5 + (rank / 16) as f64,
            (rank / 8 % 2) as f64,
        ) * 1.2;
        slime_physics::World::add(&mut hilly, body, &parts).unwrap();
    }
    for body in mixed(30) {
        let position = body.position - DVec3::X * 4.0;
        hilly.add(Body { position, ..body }).unwrap();
    }
    for _ in 0..4 {
        run(&mut hilly, &grounds, 60);
        change_parts(&mut hilly);
    }
    let [stones, quarry] = [&walls, &grounds].map(|walls| {
        let mut random = Random(13);
        let mut world = world();
        for (body, parts) in furniture(40) {
            let parts = in_stone(&mut random, parts);
            slime_physics::World::add(&mut world, body, &parts).unwrap();
        }
        for mut body in mixed(30) {
            body.position.x -= 3.0;
            if let Shape::Box { half_size } = body.shape {
                body.shape = stone(&mut random, half_size);
            }
            world.add(body).unwrap();
        }
        for _ in 0..4 {
            run(&mut world, walls, 60);
            change_parts(&mut world);
        }
        world
    });
    [
        ("falling", falling),
        ("piled", piled),
        ("alone", alone),
        ("mixed", every_shape),
        ("furnished", furnished),
        ("loaded", loaded),
        ("hilly", hilly),
        ("stones", stones),
        ("quarry", quarry),
    ]
}

/// A hash with one more number in it (FNV-1a, by whole numbers of 64 bits).
fn with(hash: u64, bits: u64) -> u64 {
    let hash = (hash ^ bits).wrapping_mul(0x0000_0100_0000_01b3);
    hash ^ hash >> 32
}

/// The hash of nothing.
const START: u64 = 0xcbf2_9ce4_8422_2325;

/// The hash of where the bodies of a world are and of how they move.
fn motion(world: &World) -> u64 {
    let mut hash = START;
    for (_, body) in world.bodies() {
        let places = [body.position, body.linear_velocity].map(|place| place.to_array());
        let turns = [
            body.rotation.to_array().to_vec(),
            body.angular_velocity.to_array().to_vec(),
        ];
        let places = places.into_iter().flatten().map(f64::to_bits);
        let turns = turns.into_iter().flatten();
        for bits in places.chain(turns.map(|number| u64::from(number.to_bits()))) {
            hash = with(hash, bits);
        }
    }
    hash
}

const GOLDEN: [(&str, u64, u64); 9] = [
    ("falling", 0x0053_55c8_4632_c804, 0x73a6_3bdd_7e16_1a74),
    ("piled", 0xced0_b9c2_49fd_5107, 0x3cd6_c36d_8bf0_6037),
    ("alone", 0x8c09_d634_bb00_4f1d, 0xc97e_a248_4887_3ee9),
    ("mixed", 0xbf44_bc70_9721_b2bc, 0xa622_a56e_88b9_daad),
    ("furnished", 0xbdae_52c7_96f9_4d2f, 0x5e7f_26e2_afb4_4983),
    ("loaded", 0x2595_c721_0ee7_fa20, 0x9a15_70e4_bee6_51cc),
    ("hilly", 0x2fee_911c_e5e5_c78a, 0x574e_a23d_4a3b_06be),
    ("stones", 0x1d8f_d460_af0f_593f, 0x2295_a8bf_8da4_2b08),
    ("quarry", 0x77a0_a69f_8361_0db6, 0x50f9_c5ee_406e_ef54),
];

#[test]
fn worlds_run_to_the_bits_kept_here() {
    let found = worlds().map(|(name, world)| (name, world.hash(), motion(&world)));
    let lines =
        found.map(|(name, hash, motion)| format!("    (\"{name}\", {hash:#x}, {motion:#x}),\n"));
    assert_eq!(found, GOLDEN, "the hashes are now:\n{}", lines.concat());
}

/// The hash of all that some rays meet in a heap of every shape that fell, and how many things that is: on a slope, on hills, then there with hulls for
/// boxes.
const RAYS: [(u64, usize); 3] = [
    (0x225f_756f_a92c_aaaa, 6224),
    (0x4026_6a2b_1144_c2ae, 6996),
    (0x3b18_4cf0_f676_6b3f, 5986),
];

#[test]
fn rays_give_the_bits_kept_here() {
    let found = [(slope(), false), (hills(), false), (hills(), true)]
        .map(|(walls, are_stones)| rays(&walls, are_stones));
    assert_eq!(found, RAYS, "the hashes are now {found:#x?}");
}

fn rays(walls: &Walls, are_stones: bool) -> (u64, usize) {
    let (mut world, mut stones) = (world(), Random(17));
    for mut body in mixed(60) {
        if let (Shape::Box { half_size }, true) = (&body.shape, are_stones) {
            body.shape = stone(&mut stones, *half_size);
        }
        world.add(body).unwrap();
    }
    run(&mut world, walls, 120);
    let sight = world.look();
    let mut random = Random(11);
    let mut place = |most: f64| {
        DVec3::new(
            random.within(most),
            random.within(most),
            random.within(most),
        )
    };
    let (mut hash, mut count) = (START, 0);
    for _ in 0..4000 {
        let (from, to) = (place(8.0) + DVec3::Y * 6.0, place(2.0) + DVec3::Y);
        let ray = Ray {
            from,
            way: (to - from) * 1.5,
        };
        for hit in sight.all(walls, &ray, &Filter::default()).unwrap() {
            let bodies = world.bodies();
            let rank = match hit.what {
                Struck::Part { body, .. } => bodies.take_while(|(id, _)| *id != body).count(),
                Struck::Wall(rank) => 1000 + rank,
                Struck::Ground { ground, triangle } => 2000 + ground + 10 * triangle,
            };
            hash = with(with(hash, rank as u64), hit.distance.to_bits());
            for number in hit.position.to_array() {
                hash = with(hash, number.to_bits());
            }
            for number in hit.normal.unwrap_or(Vec3::ZERO).to_array() {
                hash = with(hash, u64::from(number.to_bits()));
            }
            count += 1;
        }
    }
    (hash, count)
}
