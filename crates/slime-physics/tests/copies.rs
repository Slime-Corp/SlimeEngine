//! A world put back as it was runs on to the same bits: what a game that rewinds, or that plays over a network, stands on.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use std::time::Duration;

use common::{Body, Random, World, at, boxed, floor, ground, heap, mixed, run, world};
use slime_math::{DVec3, Quat, Vec3};
use slime_physics::{BodyId, Hull, Part, Settings, Shape, Snapshot, Surface, Walls};

/// The hash of the world after each of these steps.
fn hashes(world: &mut World, walls: &Walls, steps: usize) -> Vec<u64> {
    let step = |_| {
        world.step(walls);
        world.hash()
    };
    (0..steps).map(step).collect()
}

/// A heap of every shape in the middle of its fall, and its bodies' names.
fn falling() -> (World, Vec<BodyId>) {
    let mut world = world();
    let ids = mixed(30)
        .into_iter()
        .map(|body| world.add(body).unwrap())
        .collect();
    run(&mut world, &ground(), 90);
    (world, ids)
}

/// Runs the world on from the copy, once in itself and once in a world that knew another past, and compares every step.
fn runs_on_alike(world: &mut World, copy: &Snapshot, walls: &Walls, expected: &[u64]) {
    let mut other = World::new(Settings {
        pull: Vec3::X,
        step: Duration::from_millis(10),
    })
    .unwrap();
    for body in heap(7) {
        other.add(body).unwrap();
    }
    run(&mut other, walls, 30);
    for world in [world, &mut other] {
        world.restore(copy);
        assert_eq!(hashes(world, walls, expected.len()), expected);
    }
}

#[test]
fn a_copy_put_back_in_the_middle_of_a_fall_runs_on_to_the_same_bits() {
    let (mut world, _) = falling();
    let walls = ground();
    let before = world.hash();
    let copy = world.snapshot();
    let expected = hashes(&mut world, &walls, 120);
    assert_ne!(
        expected[118], expected[119],
        "a hash that never changes says nothing"
    );
    world.restore(&copy);
    assert_eq!(world.hash(), before);
    runs_on_alike(&mut world, &copy, &walls, &expected);
}

#[test]
fn bodies_added_removed_and_changed_since_leave_no_trace() {
    let (mut world, ids) = falling();
    let walls = ground();
    let copy = world.snapshot();
    let expected = hashes(&mut world, &walls, 90);
    world.restore(&copy);
    // Another future: a body thrown in, two taken away, one thrown up, and other walls.
    let thrown = Body {
        linear_velocity: DVec3::new(-15.0, 0.0, 0.0),
        mass: 500.0,
        ..at(4.0, 1.5, 0.0)
    };
    let added = world.add(thrown).unwrap();
    world.remove(ids[3]).unwrap();
    world.remove(ids[29]).unwrap();
    let mut pushed = world.body(ids[10]).unwrap();
    pushed.linear_velocity.y += 10.0;
    assert_eq!(world.set(ids[10], pushed), Ok(true));
    let others = hashes(
        &mut world,
        &floor(Quat::from_rotation_x(0.1), Surface::default()),
        60,
    );
    assert!(others.iter().zip(&expected).all(|(a, b)| a != b));
    runs_on_alike(&mut world, &copy, &walls, &expected);
    assert_eq!(world.body(added), None, "it was added after the copy");
    assert!(
        world.body(ids[3]).is_some(),
        "it was removed after the copy"
    );
}

#[test]
fn the_same_future_given_again_is_the_same() {
    // A body added after the copy, then again once it is put back: a network game's input that came late.
    let (mut world, ids) = falling();
    let walls = ground();
    let copy = world.snapshot();
    let future = |world: &mut World| {
        world.restore(&copy);
        world.remove(ids[5]).unwrap();
        let id = world.add(at(0.0, 9.0, 0.0)).unwrap();
        (id, hashes(world, &walls, 90))
    };
    let first = future(&mut world);
    assert_eq!(future(&mut world), first);
    assert_eq!(future(&mut common::world()), first);
}

#[test]
fn a_copy_taken_again_holds_the_last_moment() {
    let (mut world, _) = falling();
    let walls = ground();
    let mut copy = world.snapshot();
    for body in heap(3) {
        world.add(body).unwrap();
    }
    run(&mut world, &walls, 20);
    world.snapshot_into(&mut copy);
    let expected = hashes(&mut world, &walls, 60);
    runs_on_alike(&mut world, &copy, &walls, &expected);
}

#[test]
fn the_hash_sees_the_last_bit_of_every_part_of_a_body() {
    let body = at(1.0, 2.0, 3.0);
    let hash = |body: Body| {
        let mut world = world();
        world.add(body).unwrap();
        world.hash()
    };
    let more = |number: f32| f32::from_bits(number.to_bits() + 1);
    let mut changed = [(); 18].map(|()| body.clone());
    changed[0].position.z += 1.0 / f64::from(1 << 19);
    changed[1].rotation = Quat::from_rotation_y(1e-3);
    changed[2].shape = boxed(Vec3::new(0.5, more(0.5), 0.5));
    changed[3].mass = more(100.0);
    changed[4].linear_velocity.x = f64::MIN_POSITIVE;
    changed[5].angular_velocity = Vec3::new(0.0, 0.0, f32::MIN_POSITIVE);
    changed[6].surface.friction = more(0.6);
    changed[7].surface.restitution = f32::MIN_POSITIVE;
    changed[8].linear_velocity.x = -0.0;
    changed[9].surface.rolling = more(0.01);
    let (half_length, radius) = (0.5, 0.5);
    changed[10].shape = Shape::Ball { radius };
    changed[11].shape = Shape::Ball { radius: more(0.5) };
    changed[12].shape = Shape::Capsule {
        half_length,
        radius,
    };
    changed[13].shape = Shape::Capsule {
        half_length,
        radius: more(0.5),
    };
    // The hull of its corners, then with one of them farther by half a millimetre, all of them aside by one, and one of them less.
    let corners: Vec<Vec3> = match common::box_of_corners(Vec3::splat(0.5)) {
        Shape::Hull(hull) => hull.corners().collect(),
        _ => unreachable!(),
    };
    let hull = |points: &[Vec3]| Shape::Hull(Hull::new(points).unwrap());
    let mut farther = corners.clone();
    farther[7] *= 1.001;
    let aside: Vec<Vec3> = corners.iter().map(|at| *at + Vec3::X * 0.001).collect();
    changed[14].shape = hull(&corners);
    changed[15].shape = hull(&farther);
    changed[16].shape = hull(&aside);
    changed[17].shape = hull(&corners[1..]);
    let mut hashes: Vec<_> = changed.into_iter().map(hash).collect();
    hashes.push(hash(body));
    hashes.sort_unstable();
    hashes.dedup();
    assert_eq!(hashes.len(), 19);
}

#[test]
fn a_body_that_is_gone_leaves_nothing_to_the_step_that_follows() {
    let walls = ground();
    let mut world = world();
    world.add(at(0.0, 0.5, 0.0)).unwrap();
    let fast = Body {
        linear_velocity: DVec3::new(0.0, 40.0, 30.0),
        ..at(9.0, 5.0, 0.0)
    };
    let gone = world.add(fast).unwrap();
    run(&mut world, &walls, 10);
    world.remove(gone);
    let copy = world.snapshot();
    let expected = hashes(&mut world, &walls, 5);
    let mut other = common::world();
    other.restore(&copy);
    assert_eq!(hashes(&mut other, &walls, 5), expected);
}

#[test]
fn parts_added_removed_and_moved_since_leave_no_trace() {
    let (mut world, walls) = (world(), ground());
    let mut random = Random(6);
    let ids: Vec<_> = common::furniture(30)
        .into_iter()
        .enumerate()
        .map(|(rank, (body, mut parts))| {
            if rank % 2 == 1 {
                parts = common::in_stone(&mut random, parts);
            }
            slime_physics::World::add(&mut world, body, &parts).unwrap()
        })
        .collect();
    run(&mut world, &walls, 90);
    let copy = world.snapshot();
    let expected = hashes(&mut world, &walls, 90);
    let changed = |world: &mut World| {
        world.restore(&copy);
        for &id in ids.iter().step_by(2) {
            let parts: Vec<_> = world.parts(id).collect();
            let (last, part) = parts[parts.len() - 1].clone();
            let raised = Part {
                position: part.position + Vec3::Y * 0.2,
                ..part
            };
            world.add_part(id, raised.clone()).unwrap();
            world.set_part(parts[0].0, raised).unwrap();
            world.remove_part(last).unwrap();
        }
        hashes(world, &walls, 60)
    };
    let others = changed(&mut world);
    assert!(others.iter().zip(&expected).all(|(a, b)| a != b));
    // The same changes give the same, in a world that knew nothing of it too; and once the copy is put back, nothing of them is left.
    assert_eq!(changed(&mut world), others);
    assert_eq!(changed(&mut common::world()), others);
    runs_on_alike(&mut world, &copy, &walls, &expected);
}

#[test]
fn the_hash_sees_the_last_bit_of_every_part() {
    let part = Part {
        position: Vec3::X,
        ..Part::default()
    };
    let hash = |parts: &[Part]| {
        let mut world = world();
        let body = slime_physics::Body::default();
        slime_physics::World::add(&mut world, body, parts).unwrap();
        world.hash()
    };
    let more = |number: f32| f32::from_bits(number.to_bits() + 1);
    let mut changed = [(); 5].map(|()| part.clone());
    changed[0].position.x = more(1.0);
    changed[1].rotation = Quat::from_rotation_y(1e-3);
    changed[2].mass = more(100.0);
    changed[3].surface.friction = more(0.6);
    changed[4].shape = boxed(Vec3::new(0.5, 0.5, more(0.5)));
    let other = Part::default();
    let mut hashes: Vec<_> = changed
        .iter()
        .map(|part| hash(&[other.clone(), part.clone()]))
        .collect();
    // Without it, as it was, before the other, and twice.
    for parts in [
        &[other.clone()][..],
        &[other.clone(), part.clone()],
        &[part.clone(), other.clone()],
        &[other, part.clone(), part],
    ] {
        hashes.push(hash(parts));
    }
    hashes.sort_unstable();
    hashes.dedup();
    assert_eq!(hashes.len(), 9);
}
