//! What rays meet on grounds, beside what is worked out without the crate's triangles: where a line goes under heights that a function gives.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use common::Random;
use common::hills::Hills;
use slime_math::{DMat3, DQuat, DVec3, Quat, Vec3};
use slime_physics::{
    Filter, Ground, Hit, Layers, Ray, Refused, Shape, Sight, Struck, Surface, Triangles, Wall,
    Walls,
};

/// The axes of a ground, whose rotation is brought to a length of one in an `f32` first.
fn turned(ground: &Ground) -> DMat3 {
    DMat3::from_quat(ground.rotation.normalize().as_dquat().normalize())
}

fn direction(random: &mut Random) -> DVec3 {
    loop {
        let way = DVec3::new(random.within(1.0), random.within(1.0), random.within(1.0));
        if (0.01..=1.0).contains(&way.length()) {
            return way.normalize();
        }
    }
}

fn nearest(walls: &Walls, from: DVec3, way: DVec3) -> Option<Hit> {
    let ray = Ray { from, way };
    let filter = Filter::default();
    let hit = Sight::default().nearest(walls, &ray, &filter).unwrap();
    let any = Sight::default().any(walls, &ray, &filter).unwrap();
    assert_eq!(any, hit.is_some());
    hit
}

fn walls(grounds: impl IntoIterator<Item = Ground>) -> Walls {
    Walls::new([]).unwrap().with_grounds(grounds).unwrap()
}

/// A place on a triangle, on one of its sides, or one of its corners.
fn place_on(random: &mut Random, hills: &Hills) -> DVec3 {
    let column = 1 + (random.next() % (hills.columns as u64 - 3)) as usize;
    let row = 1 + (random.next() % (hills.rows as u64 - 3)) as usize;
    let (first, last) = (hills.corner(column, row), hills.corner(column + 1, row + 1));
    let other = if random.next().is_multiple_of(2) {
        hills.corner(column, row + 1)
    } else {
        hills.corner(column + 1, row)
    };
    let mut share = || match random.next() % 6 {
        0 => 0.0,
        1 => 1.0,
        // Near a side, where one threshold gives way to another.
        2 => 10.0_f64.powf(random.within(3.0) - 7.0),
        3 => 1.0 - 10.0_f64.powf(random.within(3.0) - 7.0),
        _ => random.within(0.5) + 0.5,
    };
    let (one, two) = (share(), share());
    first.lerp(last, one).lerp(other, two)
}

/// How many rays of each kind.
const RAYS: usize = if cfg!(debug_assertions) {
    20_000
} else {
    700_000
};

#[test]
fn no_ray_passes_between_two_triangles() {
    let mut random = Random(21);
    for round in 0..8 {
        let spacing = [0.25, 0.375, 1.0, 7.75][round % 4];
        let hills = Hills::new(&mut random, 14, 11, spacing, 0.6);
        let away = [0.0, 1e3, 1e7, 1e10][round / 2];
        let ground = Ground {
            position: (direction(&mut random) * away).round(),
            rotation: if round % 2 == 0 {
                Quat::IDENTITY
            } else {
                Quat::from_scaled_axis((direction(&mut random) * 3.0).as_vec3())
            },
            ..Ground::from(if round % 4 < 2 {
                hills.triangles()
            } else {
                hills.listed(&mut random)
            })
        };
        let (own, position) = (turned(&ground), ground.position);
        let walls = walls([ground]);
        for _ in 0..RAYS / 8 {
            let aim = place_on(&mut random, &hills);
            // From above, steeper than any slope: what it aims at looks towards it.
            let mut way = direction(&mut random);
            way.y = -(way.y.abs() + 1.0);
            let way = way.normalize();
            let over = 2.0 * hills.spacing;
            let far = 10.0_f64.powf(random.within(5.0) + 5.0);
            let back = if random.next().is_multiple_of(2) {
                over / -way.y
            } else {
                far.max(over / -way.y)
            };
            let from = aim - way * back;
            let hit = nearest(&walls, position + own * from, own * way * (back * 2.0));
            // The surface is within this of where it should be, once the places are rounded.
            let off = 1e-9 + 1e-15 * (away + back) * 16.0;
            let Some(hit) = hit else {
                panic!("passed at {aim}, by {way}, from {back} m, in round {round}");
            };
            let expected = hills.enters(from, way, back * 2.0, 0.0).unwrap_or(back);
            let reached = from + way * hit.distance;
            let over = (reached.y - hills.plane(reached, reached)).abs();
            assert!(over < 40.0 * off, "{over} m over the ground, for {off}");
            assert!(
                (hit.distance - expected).abs() < 100.0 * off,
                "at {}, for {expected}",
                hit.distance
            );
            let place = own.transpose() * (hit.position - position);
            assert!(place.distance(reached) < 100.0 * off);
        }
    }
}

/// A level ground whose own height is far from 0, brought back there by its place: what is rounded away in its axes is more than in the world's.
#[test]
fn a_level_ground_far_from_its_own_origin_loses_no_ray() {
    let mut random = Random(77);
    for (spacing, height) in [(20.0_f32, 1500.0_f32), (5.0, 2000.0), (8.0, 100.0)] {
        let half = f64::from(spacing) * 100.0;
        let level = Triangles::from_heights(201, spacing, &[height; 201 * 201]).unwrap();
        let walls = walls([Ground {
            position: DVec3::new(-half, -f64::from(height), -half),
            ..level.into()
        }]);
        for _ in 0..RAYS {
            let aim = DVec3::new(0.0, 0.0, random.within(1.0));
            let mut way = direction(&mut random);
            way.y = -way.y.abs() - 0.3;
            let way = way.normalize() * 3.6;
            let from = aim - way * (0.45 + random.within(0.35));
            let hit = nearest(&walls, from, way);
            assert!(hit.is_some(), "cells of {spacing} m: {from:?}, {way:?}");
        }
    }
}

/// The rays of a car's four wheels at 1,020 sub-steps a second, as many as in the trial, which lost 1 to 3 of them in Jolt: it goes right along the sides of the
/// triangles, over their corners, then aside.
#[test]
fn a_car_never_loses_a_wheel() {
    let mut random = Random(8);
    let hills = Hills::new(&mut random, 401, 41, 0.5, 0.2);
    let walls = walls([hills.triangles().into()]);
    let steps = if cfg!(debug_assertions) {
        5_000
    } else {
        162_500
    };
    for step in 0..steps {
        // A tenth of a millimetre aside at each length of the ground, at 40 m/s.
        let (length, along) = (
            f64::from(step / 4_096),
            f64::from(step % 4_096) / 1024.0 * 40.0,
        );
        for (x, z) in [(0.0, 0.0), (2.5, 0.0), (0.0, 1.5), (2.5, 1.5)] {
            let from = DVec3::new(10.0 + along + x, 0.6, 5.0 + z + 1e-4 * length);
            let hit = nearest(&walls, from, DVec3::NEG_Y * 1.2).expect("a wheel's ray was lost");
            let expected = 0.6 - hills.plane(from, from);
            assert!(
                (hit.distance - expected).abs() < 1e-6,
                "{} for {expected}",
                hit.distance
            );
        }
    }
}

#[test]
fn a_ray_goes_on_from_where_another_ended() {
    let mut random = Random(22);
    let (mut met, mut at_once, mut free) = (0, 0, 0);
    for round in 0..8 {
        let steepest = [0.5, 3.0][round % 2];
        let hills = Hills::new(&mut random, 14, 11, 0.5, steepest);
        let away = [0.0, 1e4, 1e8, 1e10][round / 2];
        let ground = Ground {
            position: (direction(&mut random) * away).round(),
            rotation: if round % 4 < 2 {
                Quat::IDENTITY
            } else {
                Quat::from_scaled_axis((direction(&mut random) * 3.0).as_vec3())
            },
            ..Ground::from(hills.triangles())
        };
        let (own, position) = (turned(&ground), ground.position);
        let walls = walls([ground]);
        for rank in 0..RAYS / 16 {
            // On the surface to the last bit that a place has there, or a little under it, down to what rests on it.
            let mut from = place_on(&mut random, &hills);
            let under = if rank % 2 == 0 {
                0.0
            } else {
                10.0_f64.powf(random.within(2.0) - 5.5)
            };
            from.y -= under;
            let begins = position + own * from;
            let from = own.transpose() * (begins - position);
            let mut way = direction(&mut random);
            if rank % 3 == 0 {
                // Nearly along a level cell.
                way.y *= 1e-3;
                way = way.normalize();
            }
            let length = 9.0;
            let hit = nearest(&walls, begins, own * way * length);
            // What it is to meet from the nearest place of the surface, which is within as much as it is under: a ray under a crest goes on from one side of it or the other.
            // Near a corner, a hair decides between now and further.
            let away = under + 2e-6;
            let aside = (0..25).map(|place| {
                let along = |place: i32| f64::from(place - 2) * 0.5 * away;
                DVec3::new(along(place % 5), 0.0, along(place / 5))
            });
            let mut tries = aside
                .flat_map(|aside| [0.0, 1e-6, 3e-6].map(|over| aside + DVec3::Y * over))
                .map(|by| {
                    let mut begins = from + by;
                    begins.y = hills.plane(begins, begins) + by.y;
                    hills.enters(begins, way, length, 1e-9)
                });
            let found = hit.map(|hit| hit.distance);
            // The slower it comes to the surface, the more a hair of height moves the place.
            let slack = 2e-2;
            let agrees = tries.any(|expected| match (found, expected) {
                (Some(found), Some(expected)) => (found - expected).abs() < slack,
                (None, None) => true,
                _ => false,
            });
            assert!(
                agrees,
                "{found:?}, round {round}, from {from}, under by {under}, by {way}, {hit:?}"
            );
            match found {
                Some(0.0) => at_once += 1,
                Some(_) => met += 1,
                None => free += 1,
            }
            if let Some(hit) = hit {
                let normal = own.transpose() * hit.normal.unwrap().as_dvec3();
                assert!(normal.dot(way) <= 1e-6 && normal.y > 0.0);
                if hit.distance == 0.0 {
                    assert_eq!(hit.position, begins);
                }
            }
        }
    }
    let all = [met, at_once, free];
    assert!(all.iter().all(|&count| count > RAYS / 40), "{all:?}");
}

/// Under a corner by less than a millimetre, or over it, however steep what meets there is: a ray down begins on the ground, or meets it.
#[test]
fn a_ray_knows_on_which_side_of_a_corner_it_begins() {
    let mut random = Random(4);
    let mut asked = [0; 2];
    for scene in 0..if cfg!(debug_assertions) { 500 } else { 20_000 } {
        let steep = [1.0, 3.0, 10.0][scene % 3];
        let count = 3 + random.next() % 6;
        let lean = random.within(steep);
        let mut corners = vec![Vec3::ZERO];
        for rank in 0..count {
            let turn = (rank as f64 + 0.45 + random.within(0.45)) / count as f64;
            let (sine, cosine) = (turn * std::f64::consts::TAU).sin_cos();
            corners.push(DVec3::new(cosine, lean + random.within(steep), sine).as_vec3());
        }
        let next = |rank: u32| rank % count as u32 + 1;
        let list: Vec<_> = (1..=count as u32)
            .map(|rank| [0, next(rank), rank])
            .collect();
        let sides: Vec<_> = list
            .iter()
            .map(|ranks| {
                let [_, one, other] = ranks.map(|rank| corners[rank as usize].as_dvec3());
                [one, other]
            })
            .collect();
        // Seen from above, it goes once around the corner.
        let around = |one: DVec3, other: DVec3| one.z * other.x - one.x * other.z;
        if sides.iter().any(|&[one, other]| around(one, other) < 1e-3) {
            continue;
        }
        let walls = walls([Triangles::new(&corners, &list).unwrap().into()]);
        for _ in 0..30 {
            let from = direction(&mut random) * 10.0_f64.powf(random.within(1.25) - 4.25);
            let over = sides.iter().find_map(|&[one, other]| {
                let all = around(one, other);
                let shares = [around(from, other) / all, around(one, from) / all];
                let height = from.y - shares[0] * one.y - shares[1] * other.y;
                (shares[0] >= 0.0 && shares[1] >= 0.0).then_some(height)
            });
            // Too near of the plane of a wall, either answer is right.
            let away = |&[one, other]: &[DVec3; 2]| other.cross(one).normalize().dot(from).abs();
            let Some(over) = over.filter(|_| sides.iter().all(|side| away(side) > 2e-6)) else {
                continue;
            };
            asked[usize::from(over < 0.0)] += 1;
            let hit = nearest(&walls, from, DVec3::NEG_Y * 200.0);
            let distance = hit.map(|hit| hit.distance);
            // One that begins under a wall of a pit may still have some way to go to the other.
            let off = if over > 0.0 { 1e-9 } else { 1e-3 };
            assert!(
                distance.is_some_and(|distance| (distance - over.max(0.0)).abs() < off),
                "{over} m over, met at {distance:?}: from {from:?}, {corners:?}"
            );
        }
    }
    assert!(asked.iter().all(|&asked| asked > 1_000), "{asked:?}");
}

/// The distance is from where the ray begins, and not from the ground that it begins under, whatever its length.
#[test]
fn a_ray_that_begins_on_a_ground_is_told_from_where_it_begins() {
    let corners = [
        Vec3::ZERO,
        Vec3::Z,
        Vec3::X,
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::new(0.0, 2.0, 1.0),
        Vec3::new(1.0, 2.0, 0.0),
    ];
    let room = Triangles::new(&corners, &[[0, 1, 2], [3, 5, 4]]).unwrap();
    let room = walls([room.into()]);
    for under in [0.0, 1e-6, 3e-4, 9e-4] {
        let up = nearest(&room, DVec3::new(0.2, -under, 0.2), DVec3::Y * 5.0).unwrap();
        assert!((up.distance - 2.0 - under).abs() < 1e-9, "{up:?}");
        assert!((up.position.y - 2.0).abs() < 1e-9, "{up:?}");
    }
    for (over, way) in [(0.0, 1e-7), (2e-7, 9e-7), (5e-6, 6e-6)] {
        let from = DVec3::new(0.2, over, 0.2);
        let down = nearest(&room, from, DVec3::NEG_Y * way);
        assert!(down.is_some(), "{over} m over the floor, {way} m down");
    }
    assert_eq!(
        nearest(&room, DVec3::new(0.2, 5e-6, 0.2), DVec3::NEG_Y * 4e-6),
        None
    );
    // As long and narrow as triangles may be.
    let long = [
        Vec3::ZERO,
        Vec3::new(9e5, 2e5, 4e5),
        Vec3::new(-1.0, 0.0, 1.0),
    ];
    let walls = walls([Triangles::new(&long, &[[0, 2, 1]]).unwrap().into()]);
    let mut random = Random(5);
    for _ in 0..RAYS / 100 {
        let mut share = || 0.5 + random.within(0.499);
        let [a, b, c] = long.map(Vec3::as_dvec3);
        let on = a.lerp(b, share()).lerp(c, share());
        for under in [0.0, 1e-4] {
            let from = on - DVec3::Y * under;
            assert!(nearest(&walls, from, DVec3::NEG_Y).is_some(), "{from:?}");
        }
    }
}

/// A sheet held from both sides is met on that from which a ray comes, and has no inside.
#[test]
fn a_sheet_of_two_sides_is_met_from_each() {
    let corners = [Vec3::ZERO, Vec3::Z, Vec3::X, Vec3::new(1.0, 0.3, 1.0)];
    let sides = [[0, 1, 2], [0, 2, 1], [2, 1, 3], [2, 3, 1]];
    for turn in 0..4 {
        let mut list = sides;
        list.rotate_left(turn);
        let walls = walls([Triangles::new(&corners, &list).unwrap().into()]);
        // In the middle of a triangle, on the side of the two, and on a rim.
        for on in [
            DVec3::new(0.2, 0.0, 0.2),
            DVec3::new(0.5, 0.0, 0.5),
            DVec3::new(0.4, 0.0, 0.0),
        ] {
            for away in [1e-5, 5e-4, 9e-4, 2e-3] {
                for up in [DVec3::Y, DVec3::NEG_Y] {
                    let from = on + up * away;
                    let hit = nearest(&walls, from, -up).unwrap();
                    assert!((hit.distance - away).abs() < 1e-9, "{hit:?}");
                    assert!(hit.normal.unwrap().as_dvec3().dot(up) > 0.5, "{hit:?}");
                    assert_eq!(nearest(&walls, from, up), None, "{from:?}");
                }
            }
            // It begins on the side that it goes to: it goes on from where another ended.
            assert_eq!(nearest(&walls, on, DVec3::Y), None);
            assert_eq!(nearest(&walls, on, DVec3::NEG_Y), None);
        }
    }
}

/// Where several things are met at once, the first is the first of all.
#[test]
fn what_is_met_at_once_is_told_in_order() {
    let block = Wall {
        position: DVec3::new(10.0, -0.5, 0.0),
        shape: Shape::Box {
            half_size: Vec3::new(10.0, 0.5, 10.0),
        },
        ..Wall::default()
    };
    let level = Ground::from(Triangles::from_heights(3, 1.0, &[0.0; 9]).unwrap());
    let other = Ground {
        position: DVec3::X * 0.5,
        ..level.clone()
    };
    let mut random = Random(11);
    let hills = Hills::new(&mut random, 8, 8, 0.5, 0.8);
    let hills = Ground {
        position: DVec3::Y * -0.1,
        ..hills.triangles().into()
    };
    let walls = Walls::new([block])
        .unwrap()
        .with_grounds([level, other, hills])
        .unwrap();
    let mut several = 0;
    for rank in 0..RAYS / 10 {
        let half = |numbers: u64| 0.25 * (numbers % 8) as f64;
        let height = [0.0, -1e-7, -5e-4][rank % 3];
        let from = DVec3::new(half(random.next()), height, half(random.next()));
        let way = direction(&mut random);
        let ray = Ray { from, way };
        let all = Sight::default()
            .all(&walls, &ray, &Filter::default())
            .unwrap();
        assert_eq!(nearest(&walls, from, way), all.first().copied(), "{ray:?}");
        several += usize::from(all.iter().filter(|hit| hit.distance == 0.0).count() > 1);
    }
    assert!(several > RAYS / 100, "{several}");
}

/// A ball of triangles, seen from outside, of about this radius: an octahedron, each side of which is cut in two some times.
fn rock(radius: f32, cuts: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut triangles = Vec::new();
    for x in [1.0, -1.0] {
        for y in [1.0, -1.0] {
            for z in [1.0, -1.0] {
                let mut corners = [Vec3::X * x, Vec3::Y * y, Vec3::Z * z];
                if x * y * z < 0.0 {
                    corners.swap(0, 1);
                }
                triangles.push(corners);
            }
        }
    }
    for _ in 0..cuts {
        triangles = triangles
            .into_iter()
            .flat_map(|[a, b, c]| {
                let middle = |one: Vec3, two: Vec3| (one + two).normalize();
                let (ab, bc, ca) = (middle(a, b), middle(b, c), middle(c, a));
                [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
            })
            .collect();
    }
    let corners: Vec<_> = triangles
        .as_flattened()
        .iter()
        .map(|&corner| corner * radius)
        .collect();
    let ranks = (0..triangles.len() as u32).map(|rank| [3 * rank, 3 * rank + 1, 3 * rank + 2]);
    (corners, ranks.collect())
}

#[test]
fn a_closed_ground_is_met_from_outside_alone() {
    let mut random = Random(23);
    let (corners, ranks) = rock(2.0, 3);
    let middle = DVec3::new(5e8, -3e7, 1e9);
    let rotation = Quat::from_scaled_axis(Vec3::new(0.3, 1.0, -0.4));
    let ground = Ground {
        position: middle,
        rotation,
        ..Ground::from(Triangles::new(&corners, &ranks).unwrap())
    };
    let own = turned(&ground);
    let walls = walls([ground]);
    for rank in 0..RAYS / 4 {
        // Towards the middle of a side, a corner, or anywhere inside: it is met on the near side, and what is behind it is seen from behind.
        let one = corners[(random.next() % corners.len() as u64) as usize];
        let two = corners[(random.next() % corners.len() as u64) as usize];
        let aim = match rank % 3 {
            0 => own * one.as_dvec3() * 0.999,
            1 => own * (one + two).as_dvec3() * 0.4,
            _ => direction(&mut random) * 1.5,
        };
        let way = direction(&mut random);
        let ray = Ray {
            from: middle + aim - way * 20.0,
            way: way * 40.0,
        };
        let all = Sight::default()
            .all(&walls, &ray, &Filter::default())
            .unwrap();
        let first = all.first().unwrap_or_else(|| panic!("{aim} by {way}"));
        assert!((first.position.distance(middle) - 2.0).abs() < 0.04);
        assert!(first.normal.unwrap().as_dvec3().dot(way) < 0.0);
        // Once, or once for each of those that share the side or the corner.
        assert!(all.iter().all(|hit| hit.distance - first.distance < 1e-5));
        // From inside, it goes out.
        let inside = middle + direction(&mut random) * 1.8;
        assert_eq!(nearest(&walls, inside, way * 40.0), None);
    }
}

#[test]
fn a_ray_beside_a_rim_or_in_the_plane_of_a_triangle_meets_nothing() {
    let square = Triangles::from_heights(2, 1.0, &[0.0; 4]).unwrap();
    let walls = walls([Ground::from(square)]);
    let down = |x: f64, y: f64| nearest(&walls, DVec3::new(x, y, 0.3), DVec3::NEG_Y * 2.0);
    for x in [0.0, 1.0, 0.3, 0.5] {
        assert_eq!(down(x, 1.0).unwrap().distance, 1.0);
        // On it, and under it by less than what rests on it sinks.
        for under in [0.0, 1e-7, 1e-5, 9e-4] {
            assert_eq!(
                down(x, -under).unwrap().distance,
                0.0,
                "{x}, under by {under}"
            );
        }
        assert_eq!(down(x, -1.1e-3), None);
    }
    for x in [-1e-9, 1.0 + 1e-9, -1e-4, 1.0001] {
        assert_eq!(down(x, 1.0), None, "{x}");
    }
    for x in [-1e-4, 1.0001] {
        assert_eq!(down(x, 0.0), None, "{x}");
    }
    let along = |y: f64| nearest(&walls, DVec3::new(-1.0, y, 0.3), DVec3::X * 4.0);
    assert_eq!([0.0, 1e-9, -1e-9].map(along), [None; 3]);
    let up = nearest(&walls, DVec3::new(0.5, -1.0, 0.3), DVec3::Y * 4.0);
    assert_eq!(up, None);
}

/// The same place, a side and a corner being as likely as the middle of a triangle, from afar and from right on the ground.
#[test]
fn the_answers_do_not_follow_the_order_of_the_triangles() {
    let mut random = Random(24);
    let hills = Hills::new(&mut random, 9, 9, 0.5, 1.0);
    let ground = |triangles: Triangles| walls([Ground::from(triangles)]);
    let (one, two) = (
        ground(hills.listed(&mut random)),
        ground(hills.listed(&mut random)),
    );
    let mut shared = 0;
    for _ in 0..RAYS / 20 {
        let aim = place_on(&mut random, &hills);
        let way = direction(&mut random);
        let before = [3.0, 0.0, 5e-4][(random.next() % 3) as usize];
        let ray = Ray {
            from: aim - way * before,
            way: way * 6.0,
        };
        let answers = [&one, &two].map(|walls| {
            let all = Sight::default()
                .all(walls, &ray, &Filter::default())
                .unwrap();
            let all = all
                .iter()
                .map(|hit| (hit.distance, hit.position, hit.normal));
            all.collect::<Vec<_>>()
        });
        assert_eq!(answers[0], answers[1], "{ray:?}");
        let pairs = answers[0].windows(2);
        shared += pairs.filter(|pair| pair[0].0 == pair[1].0).count();
    }
    assert!(shared > RAYS / 1000, "{shared} as near as another");
}

#[test]
fn a_ground_gives_the_same_bits_ten_million_kilometres_away() {
    let mut random = Random(25);
    let hills = Hills::new(&mut random, 9, 9, 0.5, 1.0);
    let rotation = Quat::from_scaled_axis(Vec3::new(0.1, 2.0, -0.4));
    let ground = |position: DVec3| Ground {
        position,
        rotation,
        ..Ground::from(hills.triangles())
    };
    let far = DVec3::new(1e10, -3e9, 7e9);
    let (near_walls, far_walls) = (walls([ground(DVec3::ZERO)]), walls([ground(far)]));
    let turn: DQuat = rotation.as_dquat().normalize();
    let mut met = 0;
    for _ in 0..RAYS / 20 {
        let way = direction(&mut random);
        let from = turn * place_on(&mut random, &hills) - way * random.within(1.0) * 3.0;
        let from = (from * 1024.0).round() / 1024.0;
        let near = nearest(&near_walls, from, way * 6.0);
        let there = nearest(&far_walls, far + from, way * 6.0);
        let bits = |hit: Option<Hit>| hit.map(|hit| (hit.what, hit.distance, hit.normal));
        assert_eq!(bits(near), bits(there));
        met += usize::from(near.is_some());
    }
    assert!(met > RAYS / 100, "{met}");
}

#[test]
fn no_ray_passes_between_two_grounds_laid_side_by_side() {
    let mut random = Random(26);
    let mut hills = Hills::new(&mut random, 9, 9, 0.25, 0.6);
    // The last column is the first, one ground further.
    for row in 0..9 {
        hills.heights[row * 9 + 8] = hills.heights[row * 9];
    }
    let origin = DVec3::new(3e9, 0.0, -1e6);
    let tiles = [0.0, 2.0, 4.0].map(|x| Ground {
        position: origin + DVec3::X * x,
        ..Ground::from(hills.triangles())
    });
    let walls = walls(tiles);
    for _ in 0..RAYS / 10 {
        let z = 0.5 + random.within(0.3);
        let row = (z / 0.25) as usize;
        let seam = hills
            .corner(0, row)
            .lerp(hills.corner(0, row + 1), z / 0.25 - row as f64);
        let mut way = direction(&mut random);
        way.y = -way.y.abs() - 1.0;
        // On the grid of the places, from where the two are seen alike.
        let from = origin + seam + DVec3::X * 2.0 - way * 2.0;
        let from = (from * 524_288.0).round() / 524_288.0;
        assert!(
            nearest(&walls, from, way * 4.0).is_some(),
            "{from} by {way}"
        );
    }
}

#[test]
fn a_ground_is_seen_by_its_layers_and_told_by_its_ranks() {
    let flat = Triangles::from_heights(3, 1.0, &[0.0; 9]).unwrap();
    let at = |height: f64, layers: Layers| Ground {
        position: DVec3::Y * height,
        layers,
        surface: Surface {
            friction: height as f32,
            ..Surface::default()
        },
        ..Ground::from(flat.clone())
    };
    let walls = walls([at(1.0, Layers(2)), at(2.0, Layers(4)), at(3.0, Layers(8))]);
    let ray = Ray {
        from: DVec3::new(1.7, 9.0, 1.2),
        way: DVec3::NEG_Y * 10.0,
    };
    let seen = |layers: Layers| {
        let filter = Filter {
            layers,
            ..Filter::default()
        };
        let all = Sight::default().all(&walls, &ray, &filter).unwrap();
        let told = all.iter().map(|hit| {
            let Struck::Ground { ground, triangle } = hit.what else {
                panic!("{hit:?}");
            };
            assert_eq!(hit.surface.friction, ground as f32 + 1.0);
            assert_eq!(hit.normal, Some(Vec3::Y));
            (ground, triangle)
        });
        told.collect::<Vec<_>>()
    };
    // The last cell, on its side of the greater x.
    assert_eq!(seen(Layers::ALL), [(2, 7), (1, 7), (0, 7)]);
    assert_eq!(seen(Layers(6)), [(1, 7), (0, 7)]);
    assert_eq!(seen(Layers::USUAL), []);
}

#[test]
fn a_ground_that_is_not_well_made_is_refused_by_its_rank() {
    let flat = Triangles::from_heights(2, 1.0, &[0.0; 4]).unwrap();
    let good = Ground::from(flat);
    let refused = |bad: Ground| {
        let made = Walls::new([]).unwrap().with_grounds([good.clone(), bad]);
        made.map(|_| ()).unwrap_err()
    };
    let far = Ground {
        position: DVec3::X * 1e13,
        ..good.clone()
    };
    assert_eq!(refused(far), (1, Refused::Position));
    let turned = Ground {
        rotation: Quat::from_array([0.0; 4]),
        ..good.clone()
    };
    assert_eq!(refused(turned), (1, Refused::Rotation));
    let sticky = Ground {
        surface: Surface {
            friction: -1.0,
            ..Surface::default()
        },
        ..good.clone()
    };
    assert_eq!(refused(sticky), (1, Refused::Surface));
}
