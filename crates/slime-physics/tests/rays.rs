//! What rays meet among bodies and walls. That the trees leave nothing out is tested beside them, in `src/sight.rs`.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

mod common;

use std::collections::HashMap;

use common::{Random, Weighed, boxed, furniture, ground, mixed, nothing};
use slime_math::{DQuat, DVec3, Quat, Vec3};
use slime_physics::{
    Body, BodyId, Filter, Hit, Hull, Layers, Part, Ray, Refused, Settings, Shape, Sight, Struck,
    Surface, Wall, Walls, World,
};

fn ray(from: DVec3, way: DVec3) -> Ray {
    Ray { from, way }
}

/// The nearest thing that a ray meets among these walls alone.
fn nearest(walls: &Walls, ray: &Ray) -> Option<Hit> {
    let found = Sight::default().nearest(walls, ray, &Filter::default());
    found.unwrap()
}

fn direction(random: &mut Random) -> DVec3 {
    loop {
        let way = DVec3::new(random.within(1.0), random.within(1.0), random.within(1.0));
        if (0.01..=1.0).contains(&way.length()) {
            return way.normalize();
        }
    }
}

/// How far a place is from the surface of a wall, below zero inside, worked out from what the wall was given as.
fn gap(wall: &Wall, place: DVec3) -> f64 {
    let turn: DQuat = wall.rotation.as_dquat().normalize();
    let seen = turn.inverse() * (place - wall.position);
    let (core, radius) = match wall.shape {
        Shape::Box { half_size } => (half_size.as_dvec3(), 0.0),
        Shape::Ball { radius } => (DVec3::ZERO, radius),
        Shape::Capsule {
            half_length,
            radius,
        } => (DVec3::Y * f64::from(half_length), radius),
        Shape::Hull(_) => unimplemented!("the gap to a hull"),
    };
    let past = seen.abs() - core;
    past.max(DVec3::ZERO).length() + past.max_element().min(0.0) - f64::from(radius)
}

/// The least that `gap` is along a ray, and where: it goes down, then up, for a shape without a hollow.
fn least_gap(wall: &Wall, ray: &Ray) -> f64 {
    let at = |share: f64| gap(wall, ray.from + ray.way * share);
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..200 {
        let third = (high - low) / 3.0;
        if at(low + third) < at(high - third) {
            high -= third;
        } else {
            low += third;
        }
    }
    at(low).min(at(0.0)).min(at(1.0))
}

/// A shape whose sizes go from a millimetre to a kilometre, and the largest of them.
fn any_shape(random: &mut Random) -> (Shape, f64) {
    let mut size = || 10.0_f64.powf(random.within(3.0)).clamp(0.001, 1000.0) as f32;
    let [x, y, z] = [size(), size(), size()];
    let (shape, sizes) = match random.next() % 3 {
        0 => (boxed(Vec3::new(x, y, z)), [x, y, z]),
        1 => (Shape::Ball { radius: x }, [x; 3]),
        _ => {
            let shape = Shape::Capsule {
                half_length: x,
                radius: y,
            };
            (shape, [x, y, y])
        }
    };
    (shape, f64::from(sizes.into_iter().fold(0.0, f32::max)))
}

#[test]
fn a_ray_meets_a_shape_where_its_surface_is() {
    let mut random = Random(1);
    let (mut met, mut missed, mut inside) = (0, 0, 0);
    let rounds = if cfg!(debug_assertions) {
        20_000
    } else {
        200_000
    };
    for round in 0..rounds {
        let (shape, size) = any_shape(&mut random);
        let away = direction(&mut random) * 10.0_f64.powf(random.within(3.0));
        let wall = Wall {
            position: (away * 1024.0).round() / 1024.0,
            rotation: Quat::from_scaled_axis(direction(&mut random).as_vec3() * 3.0),
            shape,
            ..Wall::default()
        };
        // From some sizes away towards a place in the box around it, or from within this box.
        let aim = wall.position + direction(&mut random) * size * random.within(1.2);
        let back = match round % 4 {
            0 => 0.0,
            _ => size * 10.0_f64.powf(1.0 + random.within(1.0)),
        };
        let mut way = direction(&mut random);
        if round % 8 == 1 {
            // Nearly along one of its own axes, y for a rod.
            let own = wall.rotation.as_dquat().normalize() * DVec3::Y;
            way = (own + way * 10.0_f64.powf(-7.0 + random.within(6.0))).normalize();
        }
        let asked = ray(aim - way * back, way * (back + size * 3.0));
        let walls = Walls::new([wall.clone()]).unwrap();
        let found = nearest(&walls, &asked);
        // The rotation of a wall is an `f32`: what is a kilometre long ends some tenths of a millimetre aside.
        let off = 1e-6 * size + 1e-9;
        let least = least_gap(&wall, &asked);
        let Some(hit) = found else {
            // One that begins in the first 10 µm under a surface, and leaves, meets nothing: it never goes deeper than that.
            let begins = gap(&wall, asked.from);
            let under = if begins > -1e-5 - off && begins < off {
                1e-5
            } else {
                0.0
            };
            assert!(
                least > -off - under,
                "missed by {least}: {wall:?} {asked:?}"
            );
            missed += 1;
            continue;
        };
        assert!(least < off, "met {least} away: {wall:?} {asked:?}");
        assert_eq!(hit.what, Struck::Wall(0));
        let along = asked.from + way * hit.distance;
        assert!(along.distance(hit.position) < off, "{wall:?} {asked:?}");
        let Some(normal) = hit.normal else {
            assert_eq!((hit.distance, hit.position), (0.0, asked.from));
            assert!(gap(&wall, asked.from) < off - 1e-5);
            inside += 1;
            continue;
        };
        let normal = normal.as_dvec3();
        assert!((normal.length() - 1.0).abs() < 1e-6);
        assert!(normal.dot(way) < 1e-6, "{wall:?} {asked:?}");
        let surface = gap(&wall, hit.position);
        let off = if hit.distance > 0.0 { off } else { off + 1e-5 };
        assert!(
            surface.abs() < off,
            "{surface} m from it: {wall:?} {asked:?}"
        );
        // A step along the normal goes away from the surface by as much. By the edge of a box too, whose face is flat up to there.
        let step = 0.01 * size;
        let left = gap(&wall, hit.position + normal * step);
        assert!((left - step).abs() < off, "{wall:?} {asked:?} {hit:?}");
        met += 1;
    }
    let all = [met, missed, inside];
    assert!(all.iter().all(|&count| count > rounds / 20), "{all:?}");
}

/// A ray meets a hull where it goes in through the planes of its faces, worked out from its corners alone.
#[test]
fn a_ray_meets_a_hull_where_its_faces_are() {
    let mut random = Random(12);
    let (mut met, mut missed, mut inside) = (0, 0, 0);
    let rounds = if cfg!(debug_assertions) { 60 } else { 2_000 };
    for _ in 0..rounds {
        let size = 10.0_f64.powf(random.within(2.0));
        let half_size = (direction(&mut random).abs() + DVec3::splat(0.1)) * size;
        let shape = common::stone(&mut random, half_size.as_vec3());
        let Shape::Hull(hull) = &shape else {
            unreachable!()
        };
        let weighed = Weighed::of(hull);
        let wall = Wall {
            position: (direction(&mut random) * 100.0).round(),
            rotation: Quat::from_scaled_axis(direction(&mut random).as_vec3() * 3.0),
            shape,
            ..Wall::default()
        };
        let turn = wall.rotation.as_dquat().normalize();
        let walls = Walls::new([wall.clone()]).unwrap();
        for _ in 0..50 {
            let aim = weighed.centre + direction(&mut random) * size * random.within(1.3);
            let way = direction(&mut random);
            let back = size * 3.0 * (1.0 + random.within(1.0));
            let from = aim - way * back;
            let asked = ray(
                wall.position + turn * from,
                turn * way * (back + size * 4.0),
            );
            // Where it goes into the last of the planes, and out of the first.
            let (mut enters, mut leaves, mut by) = (f64::NEG_INFINITY, f64::INFINITY, DVec3::ZERO);
            for (normal, height, _) in &weighed.faces {
                let (slant, over) = (normal.dot(way), normal.dot(from) - height);
                if slant < 0.0 && over / -slant > enters {
                    (enters, by) = (over / -slant, *normal);
                } else if slant > 0.0 {
                    leaves = leaves.min(over / -slant);
                }
            }
            // Corners that are all but in a plane are of one face: a hair of what the whole measures.
            let off = 2e-3 * size;
            let found = nearest(&walls, &asked);
            if (leaves - enters).abs() < 20.0 * off || enters.abs() < off || leaves.abs() < off {
                continue;
            }
            if leaves < enters || leaves < 0.0 {
                assert_eq!(found, None, "{wall:?} {asked:?}");
                missed += 1;
                continue;
            }
            let hit = found.unwrap_or_else(|| panic!("missed: {wall:?} {asked:?}"));
            let Some(normal) = hit.normal else {
                assert!(enters < 0.0 && hit.distance == 0.0, "{wall:?} {asked:?}");
                inside += 1;
                continue;
            };
            let slant = -by.dot(way);
            assert!(
                (hit.distance - enters).abs() * slant < off,
                "{} for {enters}: {wall:?} {asked:?}",
                hit.distance
            );
            let over = weighed.over(turn.inverse() * (hit.position - wall.position));
            assert!(over.abs() < off, "{over} m from it: {wall:?} {asked:?}");
            let its = turn.inverse() * normal.as_dvec3();
            let face = weighed.faces.iter().filter(|(other, height, _)| {
                let place = turn.inverse() * (hit.position - wall.position);
                other.dot(its) > 0.999 && (other.dot(place) - height).abs() < off
            });
            assert!(face.count() > 0, "no face is that way: {wall:?} {asked:?}");
            met += 1;
        }
    }
    let all = [met, missed, inside];
    assert!(all.iter().all(|&count| count > rounds), "{all:?}");
}

/// Blocks whose faces are level, and some alike in one place but for one thing: many are as near.
fn blocks() -> Vec<Wall> {
    let mut walls = Vec::new();
    for x in -3..=3 {
        for z in -3..=3 {
            walls.push(Wall {
                position: DVec3::new(f64::from(x), -0.5, f64::from(z)),
                ..Wall::default()
            });
        }
    }
    for friction in [0.1, 0.9, 0.5] {
        let surface = Surface {
            friction,
            ..Surface::default()
        };
        walls.push(Wall {
            surface,
            position: DVec3::new(0.0, 0.5, 0.0),
            ..Wall::default()
        });
    }
    // Then alike but for a half turn, which leaves its faces where they are, and alike but for its layers.
    let there = Wall {
        position: DVec3::new(1.0, 0.5, 0.0),
        ..Wall::default()
    };
    walls.push(there.clone());
    walls.push(Wall {
        rotation: Quat::from_array([0.0, 1.0, 0.0, 0.0]),
        ..there.clone()
    });
    walls.push(Wall {
        layers: Layers(6),
        ..there.clone()
    });
    walls
}

/// The bodies of a world with their parts, each with its rank here.
type Given = Vec<(Body, Vec<Part>)>;

/// Bodies of every shape and of several, half of them of stones, and crates side by side.
fn given() -> Given {
    let mut random = Random(30);
    let furniture = furniture(20).into_iter().enumerate();
    let mut bodies: Given = furniture
        .map(|(rank, (body, parts))| match rank % 2 {
            0 => (body, parts),
            _ => (body, common::in_stone(&mut random, parts)),
        })
        .collect();
    bodies.extend(mixed(20).into_iter().map(|body| {
        let (mut body, part) = body.apart();
        // Beside those before, some of which are the same.
        body.position.x += 0.3;
        (body, vec![part])
    }));
    for x in -2..=2 {
        let body = Body {
            position: DVec3::new(f64::from(x), 1.5, 0.0),
            ..Body::default()
        };
        bodies.push((body, vec![Part::default()]));
    }
    bodies
}

/// The ranks of `count` things, in any order.
fn shuffled(random: &mut Random, count: usize) -> Vec<usize> {
    let mut ranks: Vec<_> = (0..count).collect();
    for last in (1..count).rev() {
        ranks.swap(last, (random.next() % (last as u64 + 1)) as usize);
    }
    ranks
}

/// Rays that go through the middle of a scene, one of three along an axis and level with faces.
fn rays(random: &mut Random, count: usize) -> Vec<Ray> {
    let mut place = |most: f64| {
        DVec3::new(
            random.within(most),
            random.within(most),
            random.within(most),
        )
    };
    (0..count)
        .map(|rank| {
            let (from, to) = (place(12.0), place(3.0) + DVec3::Y * 2.0);
            match rank % 3 {
                0 => {
                    let from = (to * 2.0).round() * 0.5;
                    ray(from + DVec3::Y * 20.0, DVec3::Y * -40.0)
                }
                _ => ray(from, (to - from) * 2.0),
            }
        })
        .collect()
}

/// What each thing is, whatever its name: the rank of its body and that of its part in it, or that of its wall.
fn known(
    what: Struck,
    bodies: &HashMap<BodyId, usize>,
    world: &World,
    walls: &[usize],
) -> [usize; 3] {
    match what {
        Struck::Part { body, part } => {
            let place = world.parts(body).position(|(id, _)| id == part);
            [0, bodies[&body], place.unwrap()]
        }
        Struck::Wall(rank) => [1, walls[rank], 0],
        Struck::Ground { ground, triangle } => [2, ground, triangle],
    }
}

#[test]
fn the_answers_do_not_follow_the_order_in_which_things_were_added() {
    let (bodies, walls) = (given(), blocks());
    let mut random = Random(2);
    let asked = rays(&mut random, 3000);
    let mut first = None;
    for round in 0..6 {
        // The first in the order given, then in any, some bodies being there for a while and removed.
        let (order, wall_order) = if round == 0 {
            ((0..bodies.len()).collect(), (0..walls.len()).collect())
        } else {
            let order: Vec<_> = shuffled(&mut random, bodies.len());
            (order, shuffled(&mut random, walls.len()))
        };
        let mut world = World::new(Settings::default()).unwrap();
        let mut names = HashMap::new();
        for &rank in &order {
            let (body, parts) = &bodies[rank];
            let gone = world.add(*body, parts).unwrap();
            let kept = world.add(*body, parts).unwrap();
            if round > 1 {
                world.remove(gone);
                names.insert(kept, rank);
            } else {
                world.remove(kept);
                names.insert(gone, rank);
            }
        }
        let its_walls = Walls::new(wall_order.iter().map(|&rank| walls[rank].clone())).unwrap();
        let sight = world.look();
        let answers = asked.iter().map(|ray| {
            let all = sight.all(&its_walls, ray, &Filter::default()).unwrap();
            let nearest = sight.nearest(&its_walls, ray, &Filter::default());
            assert_eq!(nearest.unwrap().as_ref(), all.first());
            let named = all.into_iter().map(|hit| {
                let what = known(hit.what, &names, &world, &wall_order);
                (what, hit.distance, hit.position, hit.normal, hit.surface)
            });
            named.collect::<Vec<_>>()
        });
        let answers: Vec<_> = answers.collect();
        let expected = first.get_or_insert_with(|| answers.clone());
        assert_eq!(*expected, answers, "round {round}");
    }
    // Among them, many are as near as another.
    let first = first.unwrap();
    let level = first.iter().flat_map(|all| all.windows(2));
    let level = level.filter(|pair| pair[0].1 == pair[1].1).count();
    assert!(level > 500, "{level}");
}

#[test]
fn things_alike_in_one_place_come_in_the_order_of_their_names() {
    let mut world = World::new(Settings::default()).unwrap();
    let mut add = || world.add(Body::default(), &[Part::default()]).unwrap();
    let mut bodies: Vec<_> = (0..9).map(|_| add()).collect();
    // Another takes the place of each that goes, in the arrays and in the tree.
    for rank in [6, 3, 0] {
        world.remove(bodies.remove(rank));
    }
    let walls = Walls::new([(); 7].map(|()| Wall::default())).unwrap();
    let down = ray(DVec3::Y * 2.0, DVec3::Y * -2.0);
    let sight = world.look();
    let all = sight.all(&walls, &down, &Filter::default()).unwrap();
    let bodies = bodies.into_iter().map(|body| Struck::Part {
        body,
        part: world.parts(body).next().unwrap().0,
    });
    let expected: Vec<_> = bodies.chain((0..7).map(Struck::Wall)).collect();
    let found: Vec<_> = all.iter().map(|hit| hit.what).collect();
    assert_eq!(found, expected);
    let nearest = sight.nearest(&walls, &down, &Filter::default());
    assert_eq!(nearest.unwrap(), Some(all[0]));
}

#[test]
fn a_copy_put_back_answers_as_the_world_did() {
    let walls = ground();
    let mut world = World::new(Settings::default()).unwrap();
    for (body, parts) in given() {
        world.add(body, &parts).unwrap();
    }
    let step = |world: &mut World, count: usize| (0..count).for_each(|_| world.step(&walls));
    step(&mut world, 60);
    let copy = world.snapshot();
    let asked = rays(&mut Random(3), 2000);
    let answers = |sight: &Sight| -> Vec<_> {
        let filter = Filter::default();
        let answers = asked.iter().map(|ray| sight.all(&walls, ray, &filter));
        answers.map(Result::unwrap).collect()
    };
    let mut sight = world.look();
    let before = answers(&sight);
    assert!(before.iter().map(Vec::len).sum::<usize>() > 2000);
    // A sight stays what it was, whatever the world does.
    step(&mut world, 60);
    let first = world.bodies().next().unwrap().0;
    world.remove(first);
    assert_eq!(answers(&sight), before);
    world.look_into(&mut sight);
    assert_ne!(answers(&sight), before);
    assert_eq!(answers(&sight), answers(&world.look()));
    // In this world put back, and in another that never saw what this one did.
    world.restore(&copy);
    world.look_into(&mut sight);
    assert_eq!(answers(&sight), before);
    let mut other = World::new(Settings::default()).unwrap();
    other.restore(&copy);
    assert_eq!(answers(&other.look()), before);
}

/// The world of `given` and `blocks`, all moved by so much.
fn moved(by: DVec3) -> (World, Walls) {
    let mut world = World::new(Settings::default()).unwrap();
    // On the grid of the positions first: what is moved is then moved exactly. The bodies turn around their centres of mass, whose places are rounded.
    let grid = |place: DVec3| (place * 1024.0).round() / 1024.0;
    for (body, parts) in given() {
        // Two alike, on either side of the body's origin: its centre of mass is there, to the last bit.
        let position = grid(body.position) + by;
        let aside = Vec3::new(0.4, 0.3, -0.7);
        let shape = match &parts[0].shape {
            Shape::Hull(hull) => common::both_ways(hull),
            shape => shape.clone(),
        };
        let parts = [aside, -aside].map(|position| Part {
            position,
            shape: shape.clone(),
            ..parts[0]
        });
        world.add(Body { position, ..body }, &parts).unwrap();
    }
    let walls = blocks().into_iter().map(|wall| Wall {
        position: wall.position + by,
        ..wall
    });
    (world, Walls::new(walls).unwrap())
}

#[test]
fn a_ray_gives_the_same_bits_ten_million_kilometres_away() {
    let (near, near_walls) = moved(DVec3::ZERO);
    let sight = near.look();
    let filter = Filter::default();
    for by in [
        DVec3::new(1e4, -3e3, 7e3),
        DVec3::new(1e10, 0.0, 0.0),
        DVec3::new(-6e9, 5e9, 6e9),
    ] {
        let (far, far_walls) = moved(by);
        let far_sight = far.look();
        let mut met = 0;
        for asked in rays(&mut Random(4), 20_000) {
            let from = (asked.from * 1024.0).round() / 1024.0;
            let here = sight.all(&near_walls, &ray(from, asked.way), &filter);
            let there = far_sight.all(&far_walls, &ray(from + by, asked.way), &filter);
            let (here, there) = (here.unwrap(), there.unwrap());
            met += here.len();
            assert_eq!(here.len(), there.len(), "{asked:?}");
            for (here, there) in here.iter().zip(&there) {
                // Where it is alone is rounded: an `f64` holds 2 µm there.
                assert!(there.position.distance(here.position + by) < 4e-6);
                let position = here.position;
                assert_eq!(*here, Hit { position, ..*there });
            }
        }
        assert!(met > 20_000, "{met}");
    }
}

#[test]
fn a_ray_that_comes_from_ten_million_kilometres_away_meets_what_a_near_one_does() {
    let walls = Walls::new(blocks()).unwrap();
    let mut random = Random(6);
    for _ in 0..20_000 {
        let to = DVec3::new(random.within(3.0), random.within(1.0), random.within(3.0));
        let way = direction(&mut random);
        // Whole metres along a way that an `f64` rounds: some micrometres aside at the end.
        let near = nearest(&walls, &ray(to - way * 20.0, way * 40.0));
        let far = nearest(&walls, &ray(to - way * 1e10, way * 2e10));
        let (Some(near), Some(far)) = (near, far) else {
            assert_eq!(near.is_some(), far.is_some());
            continue;
        };
        let level = near.normal.unwrap().as_dvec3().dot(way).abs();
        let off = near.position.distance(far.position);
        assert!(off < 1e-5 / level, "{off} m, met at a sine of {level}");
    }
}

#[test]
fn what_a_ray_begins_on_and_in() {
    let shapes = [
        boxed(Vec3::splat(0.5)),
        Shape::Ball { radius: 0.5 },
        Shape::Capsule {
            half_length: 0.25,
            radius: 0.25,
        },
    ];
    for shape in shapes {
        let walls = Walls::new([Wall {
            shape: shape.clone(),
            ..Wall::default()
        }])
        .unwrap();
        let meets = |height: f64, way: DVec3| {
            let hit = nearest(&walls, &ray(DVec3::Y * height, way));
            hit.map(|hit| (hit.distance, hit.normal))
        };
        let (down, up, level) = (DVec3::NEG_Y, DVec3::Y, DVec3::X);
        // From above: as far as it is, up to the very end of the ray, and not beyond.
        assert_eq!(meets(1.0, down), Some((0.5, Some(Vec3::Y))));
        assert_eq!(meets(1.5, down), Some((1.0, Some(Vec3::Y))));
        assert_eq!(meets(1.5001, down), None);
        assert_eq!(meets(1.0, up), None);
        // On its top, or a hair under: it goes in, goes along, or leaves.
        for height in [0.5, 0.499_995] {
            assert_eq!(meets(height, down), Some((0.0, Some(Vec3::Y))), "{shape:?}");
            assert_eq!(meets(height, up), None, "{shape:?}");
            assert_eq!(meets(height, level), None, "{shape:?}");
        }
        // Within it.
        for (height, way) in [(0.0, up), (0.0, down), (0.49, up), (0.49, level)] {
            assert_eq!(meets(height, way), Some((0.0, None)), "{shape:?}");
        }
        // One that begins before it and goes level with its top touches it.
        // A hair over it, it is not there yet.
        let (distance, normal) = meets(0.500_005, down).unwrap();
        assert!((distance - 5e-6).abs() < 1e-12 && normal == Some(Vec3::Y));
        assert_eq!(meets(0.500_005, up), None);
        assert_eq!(meets(0.500_005, level), None);
        let along = ray(DVec3::new(-5.0, 0.5, 0.0), DVec3::X * 10.0);
        assert!(nearest(&walls, &along).unwrap().normal.is_some());
        let above = ray(DVec3::new(-5.0, 0.500_1, 0.0), DVec3::X * 10.0);
        assert_eq!(nearest(&walls, &above), None);
    }
    // A speck and a corner that it only brushed, some micrometres before its beginning, are behind it.
    let radius = 0.001;
    let speck = Walls::new([Wall {
        shape: Shape::Ball { radius },
        ..Wall::default()
    }])
    .unwrap();
    let height = f64::from(radius);
    for (past, meets) in [(-5e-6, true), (5e-6, false)] {
        let brushes = ray(DVec3::new(past, height, 0.0), DVec3::X);
        assert_eq!(nearest(&speck, &brushes).is_some(), meets);
        let walls = Walls::new([Wall::default()]).unwrap();
        let (corner, way) = (DVec3::new(0.5, 0.5, 0.0), DVec3::new(1.0, -1.0, 0.0));
        let within = corner - DVec3::new(1e-6, 1e-6, 0.0);
        // So near that the tree, whose boxes are a little larger, still has it looked at.
        let brushes = ray(within + way * past * 0.6, way);
        assert_eq!(nearest(&walls, &brushes).is_some(), meets);
    }
    // On an edge of a box, by one face in and by the other out: it leaves.
    let walls = Walls::new([Wall::default()]).unwrap();
    let edge = DVec3::new(0.5, 0.5, 0.0);
    assert_eq!(
        nearest(&walls, &ray(edge, DVec3::new(1.0, -1.0, 0.0))),
        None
    );
    assert_eq!(
        nearest(&walls, &ray(edge, DVec3::new(0.1, -1.0, 0.0))),
        None
    );
    // By a face so little under it that what it goes through tells: 10 µm deep are the surface, whatever it began under and whichever face it leaves by.
    let top = Some((0.0, Some(Vec3::Y)));
    for (from, way, deep) in [
        (
            DVec3::new(0.499_993, 0.499_995, 0.0),
            DVec3::new(1.0, -1.0, 0.0),
            12e-6,
        ),
        (
            DVec3::new(0.499_997, 0.499_995, 0.0),
            DVec3::new(1.0, -1.0, 0.0),
            8e-6,
        ),
        (
            DVec3::new(-0.4, 0.5, 0.0),
            DVec3::new(1.0, -1.5e-5, 0.0),
            13.5e-6,
        ),
        (
            DVec3::new(-0.4, 0.5, 0.0),
            DVec3::new(1.0, -1e-5, 0.0),
            9e-6,
        ),
        // Along both, it leaves by the top long before the far end.
        (
            DVec3::new(0.499_999, 0.499_995, 0.0),
            DVec3::new(-1e-4, 5e-4, 1.0),
            2e-6,
        ),
    ] {
        let hit = nearest(&walls, &ray(from, way));
        let told = hit.map(|hit| (hit.distance, hit.normal));
        assert_eq!(told, if deep > 1e-5 { top } else { None }, "{deep}");
    }
    // One that only touches an edge meets it, and one that comes straight at it meets the face across x.
    let touches = nearest(&walls, &ray(DVec3::Y, DVec3::new(1.0, -1.0, 0.0))).unwrap();
    assert!(touches.position.distance(edge) < 1e-15);
    let straight = ray(edge * 3.0, edge * -4.0);
    assert_eq!(nearest(&walls, &straight).unwrap().normal, Some(Vec3::X));
    let into = nearest(&walls, &ray(edge, DVec3::new(-1.0, -1.0, 0.0))).unwrap();
    assert_eq!((into.distance, into.normal), (0.0, Some(Vec3::X)));
}

#[test]
fn a_ray_all_but_along_a_rod_enters_by_its_end_or_by_its_side() {
    let (half, radius) = (1000.0, 0.001);
    let rod = Shape::Capsule {
        half_length: half as f32,
        radius: radius as f32,
    };
    let walls = Walls::new([Wall {
        shape: rod,
        ..Wall::default()
    }])
    .unwrap();
    let top = half + f64::from(radius as f32);
    // By its end, however little it goes aside.
    for aside in [0.0, 5e-324, 1e-300, 1e-160, 1e-30, 1e-13, 1e-11] {
        let down = ray(DVec3::Y * (top + 5.0), DVec3::new(aside, -1.0, 0.0) * 10.0);
        let hit = nearest(&walls, &down).unwrap();
        assert!((hit.distance - 5.0).abs() < 1e-9, "{aside}: {hit:?}");
        assert!(
            hit.normal.unwrap().distance(Vec3::Y) < 1e-6,
            "{aside}: {hit:?}"
        );
    }
    // By its side, 300 m under its middle.
    for slope in [1e-2, 1e-4, 1e-6] {
        let side = DVec3::new(-f64::from(radius as f32), -300.0, 0.0);
        let way = DVec3::new(slope, -1.0, 0.0).normalize();
        let hit = nearest(&walls, &ray(side - way * 50.0, way * 60.0)).unwrap();
        assert!((hit.distance - 50.0).abs() < 1e-3, "{slope}: {hit:?}");
        assert!(
            hit.normal.unwrap().distance(Vec3::NEG_X) < 1e-3,
            "{slope}: {hit:?}"
        );
    }
}

#[test]
fn a_part_is_met_where_its_body_puts_it() {
    let mut random = Random(9);
    let mut met = 0;
    for _ in 0..3000 {
        let mut turn = || Quat::from_scaled_axis(direction(&mut random).as_vec3() * 2.0);
        let (rotation, own) = (turn(), turn());
        let body = Body {
            position: direction(&mut random) * 5.0,
            rotation,
            ..Body::default()
        };
        let part = |place: DVec3, rotation: Quat| Part {
            position: place.as_vec3(),
            rotation,
            shape: boxed(Vec3::new(0.2, 0.5, 0.9)),
            ..Part::default()
        };
        // The second only moves the centre of mass away.
        let place = direction(&mut random) * 2.0;
        let other = Part {
            layers: Layers::NONE,
            ..part(direction(&mut random) * 3.0, own)
        };
        let mut world = World::new(Settings::default()).unwrap();
        world.add(body, &[part(place, own), other]).unwrap();
        let turned = rotation.as_dquat().normalize();
        let same = Wall {
            position: body.position + turned * place,
            rotation: (turned * own.as_dquat().normalize()).as_quat(),
            shape: boxed(Vec3::new(0.2, 0.5, 0.9)),
            ..Wall::default()
        };
        let same = Walls::new([same]).unwrap();
        let sight = world.look();
        for _ in 0..10 {
            let way = direction(&mut random);
            let from = body.position + turned * place + direction(&mut random) * 0.6 - way * 4.0;
            let asked = ray(from, way * 8.0);
            let found = sight.nearest(&nothing(), &asked, &Filter::default());
            let (Some(hit), Some(wall)) = (found.unwrap(), nearest(&same, &asked)) else {
                continue;
            };
            let normal = hit.normal.unwrap();
            // The grid and an `f32` put it some micrometres aside, and the corner that a ray passes on the other side of it.
            if normal.distance(wall.normal.unwrap()) < 1e-3 {
                let level = -normal.as_dvec3().dot(way);
                let off = (hit.distance - wall.distance).abs();
                assert!(off < 1e-5 / level, "{off} m: {asked:?} {body:?}");
                met += 1;
            }
        }
    }
    assert!(met > 20_000, "{met}");
}

#[test]
fn a_ray_goes_on_from_where_another_met_something() {
    let mut random = Random(7);
    for far in [0.0, 1e4, 1e10] {
        for _ in 0..20_000 {
            let (shape, size) = any_shape(&mut random);
            let position = (direction(&mut random) * far).round();
            let wall = Wall {
                position,
                rotation: Quat::from_scaled_axis(direction(&mut random).as_vec3()),
                shape,
                ..Wall::default()
            };
            let walls = Walls::new([wall.clone()]).unwrap();
            let way = direction(&mut random);
            let from = position + direction(&mut random) * size * 0.3 - way * size * 10.0;
            let Some(hit) = nearest(&walls, &ray(from, way * size * 20.0)) else {
                continue;
            };
            let normal = hit.normal.unwrap().as_dvec3();
            // Straight on: it is on the surface, or a rounding over it.
            if let Some(on) = nearest(&walls, &ray(hit.position, way * size)) {
                assert!(
                    (0.0..=1e-5).contains(&(on.distance * -way.dot(normal))),
                    "{on:?}"
                );
            }
            // Sent back as light is: it never meets again what it leaves, though its beginning is rounded.
            let back = way - normal * (2.0 * way.dot(normal));
            let again = nearest(&walls, &ray(hit.position, back * size * 20.0));
            // By the edge of a box, less than the grid from the next face, it may leave by one and enter the other.
            assert_eq!(again, None, "{wall:?} {hit:?} {back:?}");
        }
    }
}

#[test]
fn a_question_sees_its_layers_and_not_the_body_that_asks() {
    let (people, glass) = (Layers(2), Layers(4));
    let surface = |friction: f32| Surface {
        friction,
        ..Surface::default()
    };
    let part = |height: f32, layers: Layers| Part {
        position: Vec3::Y * height,
        surface: surface(0.25 + height),
        layers,
        ..Part::default()
    };
    let mut world = World::new(Settings::default()).unwrap();
    let on = |height: f64| Body {
        position: DVec3::Y * height,
        ..Body::default()
    };
    // From the top: a body of two parts, one of glass; another; one that nothing sees; the floor.
    let parts = [part(0.0, people), part(1.0, glass | people)];
    let high = world.add(on(10.0), &parts).unwrap();
    let low = world.add(on(5.0), &[part(0.0, Layers::USUAL)]).unwrap();
    let hidden = world.add(on(3.0), &[part(0.0, Layers::NONE)]).unwrap();
    let walls = ground();
    let sight = world.look();
    let down = ray(DVec3::Y * 20.0, DVec3::Y * -30.0);
    let seen = |layers: Layers, except: Option<BodyId>| {
        let filter = Filter { layers, except };
        let all = sight.all(&walls, &down, &filter).unwrap();
        let first = sight.nearest(&walls, &down, &filter).unwrap();
        assert_eq!(all.first(), first.as_ref());
        assert_eq!(sight.any(&walls, &down, &filter).unwrap(), first.is_some());
        let heights = all.iter().map(|hit| hit.position.y);
        heights.collect::<Vec<_>>()
    };
    assert_eq!(seen(Layers::ALL, None), [11.5, 10.5, 5.5, 0.0]);
    assert_eq!(seen(glass, None), [11.5]);
    assert_eq!(seen(!glass, None), [11.5, 10.5, 5.5, 0.0]);
    assert_eq!(seen(people, None), [11.5, 10.5]);
    assert_eq!(seen(people, Some(high)), []);
    assert_eq!(seen(Layers::USUAL, None), [5.5, 0.0]);
    assert_eq!(seen(Layers::ALL, Some(high)), [5.5, 0.0]);
    assert_eq!(seen(Layers::ALL, Some(low)), [11.5, 10.5, 0.0]);
    assert_eq!(seen(Layers::NONE, None), []);
    assert_eq!(seen(Layers::ALL & !people, Some(low)), [11.5, 0.0]);
    assert_eq!(seen(!(people | glass), Some(low)), [0.0]);
    // The names are those of the parts, and the surfaces theirs.
    let first = sight.nearest(&walls, &down, &Filter::default());
    let glazed = world.parts(high).nth(1).unwrap().0;
    let what = Struck::Part {
        body: high,
        part: glazed,
    };
    let first = first.unwrap().unwrap();
    assert_eq!((first.what, first.surface), (what, surface(1.25)));
    // One changed is seen at the next look.
    let its = world.parts(hidden).next().unwrap();
    let shown = Part {
        layers: glass,
        ..its.1
    };
    let before = world.hash();
    world.set_part(its.0, shown).unwrap();
    assert_ne!(world.hash(), before);
    assert_eq!(seen(glass, None), [11.5]);
    let filter = Filter {
        layers: glass,
        except: Some(high),
    };
    assert!(world.look().any(&walls, &down, &filter).unwrap());
}

#[test]
fn layers_move_nothing() {
    let run = |layers: &dyn Fn(usize) -> Layers| {
        let mut world = World::new(Settings::default()).unwrap();
        for (rank, (body, mut parts)) in furniture(20).into_iter().enumerate() {
            for part in &mut parts {
                part.layers = layers(rank);
            }
            world.add(body, &parts).unwrap();
        }
        for step in 0..120 {
            let floor = Wall {
                position: DVec3::Y * -0.5,
                shape: boxed(Vec3::new(50.0, 0.5, 50.0)),
                layers: layers(step),
                ..Wall::default()
            };
            world.step(&Walls::new([floor]).unwrap());
        }
        world.bodies().map(|(_, body)| body).collect::<Vec<_>>()
    };
    let usual = run(&|_| Layers::USUAL);
    assert_eq!(usual, run(&|rank| Layers(rank as u32)));
}

#[test]
fn what_is_given_back_as_it_was_read_moves_nothing() {
    let run = |give_back: bool| {
        let mut world = World::new(Settings::default()).unwrap();
        let mut random = Random(14);
        for (rank, (body, mut parts)) in furniture(30).into_iter().enumerate() {
            if rank % 2 == 0 {
                parts = common::in_stone(&mut random, parts);
            }
            for part in &mut parts {
                let axis = direction(&mut random).as_vec3();
                part.rotation = Quat::from_axis_angle(axis, random.within(3.0) as f32);
            }
            world.add(body, &parts).unwrap();
        }
        let walls = ground();
        for step in 0..120 {
            let ids: Vec<_> = world.bodies().map(|(id, _)| id).collect();
            for id in ids.into_iter().filter(|_| give_back) {
                // Its layers change, and nothing else.
                let parts: Vec<_> = world.parts(id).collect();
                for (part, was) in parts {
                    let layers = Layers(step);
                    assert!(world.set_part(part, Part { layers, ..was }).unwrap());
                }
                let body = world.body(id).unwrap();
                assert!(world.set(id, body).unwrap());
                assert_eq!(world.body(id), Some(body));
            }
            world.step(&walls);
        }
        world.bodies().map(|(_, body)| body).collect::<Vec<_>>()
    };
    assert_eq!(run(true), run(false));
}

#[test]
fn what_is_turned_is_met_as_it_now_is() {
    // A plank along x, then stood up: by its part, or by its body.
    let plank = Part {
        shape: boxed(Vec3::new(2.0, 0.5, 0.5)),
        ..Part::default()
    };
    let up = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    for whole in [false, true] {
        let mut world = World::new(Settings::default()).unwrap();
        let id = world
            .add(Body::default(), std::slice::from_ref(&plank))
            .unwrap();
        let height = |world: &World| {
            let down = ray(DVec3::Y * 5.0, DVec3::Y * -10.0);
            let hit = world.look().nearest(&nothing(), &down, &Filter::default());
            5.0 - hit.unwrap().unwrap().distance
        };
        assert_eq!(height(&world), 0.5);
        if whole {
            let body = world.body(id).unwrap();
            let rotation = up;
            assert!(world.set(id, Body { rotation, ..body }).unwrap());
        } else {
            let (part, was) = world.parts(id).next().unwrap();
            let rotation = up;
            assert!(world.set_part(part, Part { rotation, ..was }).unwrap());
        }
        assert!((height(&world) - 2.0).abs() < 1e-6);
    }
}

#[test]
fn of_two_as_near_the_first_is_told_by_its_place() {
    // The one whose body is the farther along x has its parts the less far.
    let wide = |x: f32| Part {
        position: Vec3::X * x,
        shape: boxed(Vec3::new(5.0, 0.5, 5.0)),
        ..Part::default()
    };
    for first in [0, 1] {
        let mut world = World::new(Settings::default()).unwrap();
        let mut ids = [None; 2];
        for rank in [first, 1 - first] {
            let (at, parts) = [
                (1.0, [wide(-3.0), wide(3.0)]),
                (0.0, [wide(-1.0), wide(1.0)]),
            ][rank]
                .clone();
            let body = Body {
                position: DVec3::X * at,
                ..Body::default()
            };
            ids[rank] = Some(world.add(body, &parts).unwrap());
        }
        let down = ray(DVec3::Y * 2.0, DVec3::Y * -5.0);
        let met = world.look().all(&nothing(), &down, &Filter::default());
        let bodies = met.unwrap().into_iter().map(|hit| match hit.what {
            Struck::Part { body, .. } => Some(body),
            Struck::Wall(_) | Struck::Ground { .. } => None,
        });
        // From the left to the right: at -2, -1, 1 and 4.
        let order = [ids[0], ids[1], ids[1], ids[0]];
        assert_eq!(bodies.collect::<Vec<_>>(), order);
    }
}

/// A stone and its image in a mirror, back to back in one place, both of whose tops a ray meets at once.
#[test]
fn of_two_hulls_as_near_the_first_is_told_by_its_corners() {
    let side = |way: f32, height: f32| {
        let corners = [
            (1.0, 0.0),
            (-1.0, 0.5),
            (-1.0, -0.5),
            (0.5, 1.0),
            (0.5, -1.0),
        ];
        corners.map(|(x, z)| Vec3::new(x * way, height, z))
    };
    let stone = |way: f32| {
        let hull = Hull::new(&[side(way, -0.5), side(way, 0.5)].concat()).unwrap();
        // Its centre of mass at the origin of its body.
        let centre = common::Weighed::of(&hull).centre.as_vec3();
        let corners: Vec<Vec3> = hull.corners().map(|corner| corner - centre).collect();
        Shape::Hull(Hull::new(&corners).unwrap())
    };
    let down = ray(DVec3::Y * 2.0, DVec3::Y * -5.0);
    let first = [[1.0, -1.0], [-1.0, 1.0]].map(|ways| {
        let mut world = World::new(Settings::default()).unwrap();
        let ids = ways.map(|way| {
            let part = Part {
                shape: stone(way),
                ..Part::default()
            };
            (world.add(Body::default(), &[part]).unwrap(), way)
        });
        let met = world
            .look()
            .all(&nothing(), &down, &Filter::default())
            .unwrap();
        assert_eq!(met.len(), 2);
        assert_eq!(met[0].distance, met[1].distance);
        let is_first = |id| matches!(met[0].what, Struck::Part { body, .. } if body == id);
        ids.into_iter().find(|&(id, _)| is_first(id)).unwrap().1
    });
    assert_eq!(first[0], first[1]);
}

#[test]
fn parts_a_hair_apart_come_in_the_same_order_far_from_the_origin() {
    let mut random = Random(12);
    for far in [0.0, 1e5, 1e7, 1e10] {
        for _ in 0..500 {
            // Two boxes on either side of the body's origin, then the same by one bit aside: a hair that an `f64` rounds away there.
            let aside = random.within(0.4) as f32;
            let bodies = [aside, f32::from_bits(aside.to_bits() + 1)].map(|x| {
                let part = |side: f32| Part {
                    position: Vec3::new(x, 0.0, 3.0) * side,
                    ..Part::default()
                };
                [part(1.0), part(-1.0)]
            });
            let origin = DVec3::X * far;
            let body = Body {
                position: origin,
                ..Body::default()
            };
            let down = ray(origin + DVec3::new(0.0, 5.0, 3.0), DVec3::Y * -10.0);
            let first = [[0, 1], [1, 0]].map(|order| {
                let mut world = World::new(Settings::default()).unwrap();
                let ids = order.map(|rank| world.add(body, &bodies[rank]).unwrap());
                let hit = world.look().nearest(&nothing(), &down, &Filter::default());
                match hit.unwrap().unwrap().what {
                    Struck::Part { body, .. } => order[usize::from(body == ids[1])],
                    _ => panic!("there is no wall"),
                }
            });
            assert_eq!(first[0], first[1], "{aside} at {far}");
        }
    }
}

#[test]
fn a_ray_that_begins_on_a_floor_of_tiles_does_not_go_through_it() {
    let tiles = (-2..=2).flat_map(|x| {
        (-2..=2).map(move |z| Wall {
            position: DVec3::new(f64::from(x), -0.5, f64::from(z)),
            ..Wall::default()
        })
    });
    let walls = Walls::new(tiles).unwrap();
    let mut random = Random(13);
    for rank in 0..200_000 {
        // Within a millimetre of where two tiles meet, or within 20 µm; from their top, or a little under.
        let most = if rank % 2 == 0 { 1e-3 } else { 2e-5 };
        let mut place = |most: f64| random.within(most);
        let from = DVec3::new(0.5 + place(most), -place(1e-5).max(0.0), place(1.0));
        let slope = 10.0_f64.powf(-4.0 + place(4.0));
        let way = DVec3::new(slope * place(1.0), -1.0, slope * place(1.0));
        let asked = ray(from, way * 2.0);
        let hit = nearest(&walls, &asked).unwrap_or_else(|| panic!("through: {asked:?}"));
        assert!(hit.distance < 2e-5 * way.length(), "{asked:?} {hit:?}");
        if hit.distance == 0.0 {
            assert_eq!(hit.normal, Some(Vec3::Y), "{asked:?} {hit:?}");
        }
    }
    // The two that were found to go through it, or to be told a side.
    for x in [1e-6, 0.1] {
        let asked = ray(
            DVec3::new(0.499_995, 0.0, 0.1),
            DVec3::new(x, -1.0, 0.0) * 2.0,
        );
        let hit = nearest(&walls, &asked).unwrap();
        assert_eq!((hit.distance, hit.normal), (0.0, Some(Vec3::Y)));
    }
}

#[test]
fn a_ray_that_is_not_well_made_is_refused() {
    let walls = ground();
    let sight = Sight::default();
    let filter = Filter::default();
    let good = DVec3::Y;
    let mut wrong = vec![(ray(good, DVec3::ZERO), Refused::Way)];
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.1e12, -1.1e12] {
        for place in [
            DVec3::new(number, 0.0, 1.0),
            DVec3::new(0.0, number, 0.0),
            DVec3::new(1.0, 1.0, number),
        ] {
            wrong.push((ray(place, good), Refused::Position));
            wrong.push((ray(good, place), Refused::Way));
        }
    }
    for (ray, why) in wrong {
        assert_eq!(sight.nearest(&walls, &ray, &filter), Err(why), "{ray:?}");
        assert_eq!(sight.any(&walls, &ray, &filter), Err(why), "{ray:?}");
        assert_eq!(sight.all(&walls, &ray, &filter), Err(why), "{ray:?}");
    }
    // The least and the most that are taken.
    let down = |from: f64, way: f64| nearest(&walls, &ray(good * from, good * way));
    assert_eq!(down(1.0, -1e12).unwrap().distance, 1.0);
    assert_eq!(down(1e12, -1e12).unwrap().distance, 1e12);
    assert_eq!(down(0.0, -5e-324).unwrap().normal, Some(Vec3::Y));
    assert_eq!(down(0.0, 5e-324), None);
    assert_eq!(down(1.0, -5e-324), None);
    // Nothing to meet, and nobody to ask.
    assert_eq!(sight.any(&nothing(), &ray(good, good), &filter), Ok(false));
}

#[test]
fn the_worst_rays_and_shapes_give_numbers() {
    // Lines all but along an axis, from a face or a corner to the bit, on the smallest and the largest shapes.
    let mut random = Random(8);
    let odd = [
        0.0, -0.0, 5e-324, 1e-300, 1e-160, 1e-30, 1e-12, 1e-6, 1.0, 1e12,
    ];
    let sizes = [0.001, 0.5, 1000.0];
    let mut pick = |from: &[f64]| from[(random.next() % from.len() as u64) as usize];
    for _ in 0..200_000 {
        let [x, y, z] = [pick(&sizes), pick(&sizes), pick(&sizes)];
        let shape = match pick(&[0.0, 1.0, 2.0]) {
            0.0 => boxed(DVec3::new(x, y, z).as_vec3()),
            1.0 => Shape::Ball { radius: x as f32 },
            _ => Shape::Capsule {
                half_length: x as f32,
                radius: y as f32,
            },
        };
        let mut signed = |from: &[f64]| pick(from) * pick(&[-1.0, 1.0]);
        let mut places = |from: &[f64]| DVec3::new(signed(from), signed(from), signed(from));
        let from = places(&[0.0, x, y, z, x + y, 1e12]);
        let mut way = places(&odd);
        if way == DVec3::ZERO {
            way = DVec3::Y;
        }
        let rotation = if places(&[1.0]).x > 0.0 {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_y(1.0)
        };
        let wall = Wall {
            rotation,
            shape,
            ..Wall::default()
        };
        let asked = ray(from, way);
        if let Some(hit) = nearest(&Walls::new([wall.clone()]).unwrap(), &asked) {
            assert!(hit.position.is_finite(), "{wall:?} {asked:?}");
            assert!(hit.distance >= 0.0 && hit.distance <= way.length() * (1.0 + 1e-15));
            let normal = hit.normal.map_or(1.0, |normal| normal.length());
            assert!((normal - 1.0).abs() < 1e-6, "{wall:?} {asked:?} {hit:?}");
            let off = 1e-5 + 1e-6 * x.max(y).max(z) + 1e-15 * from.length();
            let gap = gap(&wall, hit.position);
            let least = if hit.normal.is_some() {
                -off
            } else {
                f64::NEG_INFINITY
            };
            assert!(
                (least..off).contains(&gap),
                "{gap} m from {wall:?}: {asked:?} {hit:?}"
            );
        }
    }
}
