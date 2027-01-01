//! What the tests of the crate build their worlds with.
#![allow(dead_code, reason = "each test file uses its own part")]

pub mod hills;

use std::ops::{Deref, DerefMut};

use slime_math::{DMat3, DVec3, Quat, Vec3};
use slime_physics::{BodyId, Hull, Part, PartId, Refused, Settings, Shape, Surface, Wall, Walls};

/// A body of one shape, at its origin, all in one: what most tests throw, set and read. `slime_physics` has a body and its parts apart.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub position: DVec3,
    pub rotation: Quat,
    pub shape: Shape,
    pub mass: f32,
    pub linear_velocity: DVec3,
    pub angular_velocity: Vec3,
    pub surface: Surface,
}

impl Default for Body {
    /// A crate of a metre and 100 kg, still, at the origin.
    fn default() -> Self {
        Self::of(slime_physics::Body::default(), Part::default())
    }
}

impl Body {
    fn of(body: slime_physics::Body, part: Part) -> Self {
        Self {
            position: body.position,
            rotation: body.rotation,
            shape: part.shape,
            mass: part.mass,
            linear_velocity: body.linear_velocity,
            angular_velocity: body.angular_velocity,
            surface: part.surface,
        }
    }

    /// Where it is and how it goes, then what it is.
    pub fn apart(self) -> (slime_physics::Body, Part) {
        let body = slime_physics::Body {
            position: self.position,
            rotation: self.rotation,
            linear_velocity: self.linear_velocity,
            angular_velocity: self.angular_velocity,
        };
        let part = Part {
            shape: self.shape,
            mass: self.mass,
            surface: self.surface,
            ..Part::default()
        };
        (body, part)
    }
}

/// A world whose bodies are all of one shape, read and written whole.
#[derive(Debug)]
pub struct World(slime_physics::World);

impl Deref for World {
    type Target = slime_physics::World;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for World {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl World {
    pub fn new(settings: Settings) -> Result<Self, Refused> {
        slime_physics::World::new(settings).map(Self)
    }

    pub fn add(&mut self, body: Body) -> Result<BodyId, Refused> {
        let (body, part) = body.apart();
        self.0.add(body, &[part])
    }

    fn part_of(&self, id: BodyId) -> Option<(PartId, Part)> {
        self.0.parts(id).next()
    }

    pub fn body(&self, id: BodyId) -> Option<Body> {
        Some(Body::of(self.0.body(id)?, self.part_of(id)?.1))
    }

    pub fn set(&mut self, id: BodyId, body: Body) -> Result<bool, Refused> {
        let (body, part) = body.apart();
        // Nothing is changed by a part that is refused, nor by the body once it is not.
        if let Some((its, _)) = self.part_of(id) {
            let before = self.0.body(id).unwrap();
            self.0.set(id, body)?;
            if let Err(refused) = self.0.set_part(its, part) {
                self.0.set(id, before)?;
                return Err(refused);
            }
            return Ok(true);
        }
        self.0.set(id, body)
    }

    pub fn remove(&mut self, id: BodyId) -> Option<Body> {
        let body = self.body(id)?;
        self.0.remove(id)?;
        Some(body)
    }

    pub fn bodies(&self) -> impl ExactSizeIterator<Item = (BodyId, Body)> {
        let bodies = self.0.bodies();
        bodies.map(|(id, body)| (id, Body::of(body, self.part_of(id).unwrap().1)))
    }
}

/// The Earth's pull, in m/s².
pub const G: f64 = 9.81;

/// A step, in seconds.
pub const STEP: f64 = 1.0 / 60.0;

/// A box of this half-size.
pub fn boxed(half_size: Vec3) -> Shape {
    Shape::Box { half_size }
}

/// The half-size of a body that is a box.
pub fn half_size(body: &Body) -> Vec3 {
    half_size_of(&body.shape)
}

fn half_size_of(shape: &Shape) -> Vec3 {
    match shape {
        Shape::Box { half_size } => *half_size,
        shape => panic!("not a box: {shape:?}"),
    }
}

/// A world under the Earth's pull, 60 steps a second.
pub fn world() -> World {
    World::new(Settings::default()).unwrap()
}

/// A world that nothing pulls.
pub fn weightless() -> World {
    let settings = Settings {
        pull: Vec3::ZERO,
        ..Settings::default()
    };
    World::new(settings).unwrap()
}

/// A floor of 100 m, whose top is at the height 0, turned around the origin.
pub fn floor(rotation: Quat, surface: Surface) -> Walls {
    let wall = Wall {
        position: rotation.as_dquat() * DVec3::new(0.0, -0.5, 0.0),
        rotation,
        shape: boxed(Vec3::new(50.0, 0.5, 50.0)),
        surface,
        ..Wall::default()
    };
    Walls::new([wall]).unwrap()
}

/// A level floor of the usual surface.
pub fn ground() -> Walls {
    floor(Quat::IDENTITY, Surface::default())
}

/// No wall at all.
pub fn nothing() -> Walls {
    Walls::new([]).unwrap()
}

/// A crate of a metre, its centre there.
pub fn at(x: f64, y: f64, z: f64) -> Body {
    Body {
        position: DVec3::new(x, y, z),
        ..Body::default()
    }
}

/// Steps a world this many times.
pub fn run(world: &mut World, walls: &Walls, steps: usize) {
    for _ in 0..steps {
        world.step(walls);
    }
}

/// A heap that falls: crates of many sizes, turned any way, above each other.
pub fn heap(count: usize) -> Vec<Body> {
    let mut random = Random(count as u64);
    (0..count)
        .map(|rank| {
            let mut vector = |most: f64| {
                DVec3::new(
                    random.within(most),
                    random.within(most),
                    random.within(most),
                )
            };
            let (place, turn, size) = (vector(1.0), vector(3.0), vector(0.2));
            Body {
                position: place + DVec3::new(0.0, 1.5 + 0.35 * rank as f64, 0.0),
                rotation: Quat::from_scaled_axis(turn.as_vec3()),
                shape: boxed(Vec3::splat(0.3) + size.as_vec3()),
                mass: 20.0 + 10.0 * (rank % 7) as f32,
                linear_velocity: vector(1.0),
                angular_velocity: vector(2.0).as_vec3(),
                surface: Surface {
                    friction: 0.5,
                    restitution: 0.1 * (rank % 4) as f32,
                    ..Surface::default()
                },
            }
        })
        .collect()
}

/// The same heap, a third of whose bodies are balls and a third capsules.
pub fn mixed(count: usize) -> Vec<Body> {
    let mut bodies = heap(count);
    for (rank, body) in bodies.iter_mut().enumerate() {
        let Vec3 { x, y, .. } = half_size(body);
        body.shape = match rank % 3 {
            0 => continue,
            1 => Shape::Ball { radius: x },
            _ => Shape::Capsule {
                half_length: y,
                radius: 0.5 * x,
            },
        };
    }
    bodies
}

/// A box of so much a side of its body's origin.
pub fn piece(position: Vec3, half_size: Vec3, mass: f32) -> Part {
    Part {
        position,
        shape: boxed(half_size),
        mass,
        ..Part::default()
    }
}

/// A box in one piece, then cut in eight alike.
pub fn whole_and_cut(half_size: Vec3, mass: f32, surface: Surface) -> [Vec<Part>; 2] {
    let of = |position, half_size, mass| Part {
        surface,
        ..piece(position, half_size, mass)
    };
    let sides = [-0.5_f32, 0.5];
    let mut cut = Vec::new();
    for x in sides {
        for y in sides {
            for z in sides {
                let position = Vec3::new(x, y, z) * half_size;
                cut.push(of(position, half_size * 0.5, mass / 8.0));
            }
        }
    }
    [vec![of(Vec3::ZERO, half_size, mass)], cut]
}

/// A table of 1.6 m by a metre, 0.8 m high, whose origin is on the ground between its four legs.
pub fn table() -> Vec<Part> {
    let mut parts = vec![piece(Vec3::Y * 0.77, Vec3::new(0.8, 0.03, 0.5), 20.0)];
    for (x, z) in [(-0.75, -0.45), (0.75, -0.45), (-0.75, 0.45), (0.75, 0.45)] {
        parts.push(piece(
            Vec3::new(x, 0.37, z),
            Vec3::new(0.05, 0.37, 0.05),
            2.0,
        ));
    }
    parts
}

/// A box without a lid nor two of its sides, a U, 1.2 m wide in it and 0.8 m deep, whose origin is on the ground.
pub fn cradle() -> Vec<Part> {
    vec![
        piece(Vec3::Y * 0.05, Vec3::new(0.7, 0.05, 0.6), 30.0),
        piece(Vec3::new(-0.65, 0.5, 0.0), Vec3::new(0.05, 0.4, 0.6), 10.0),
        piece(Vec3::new(0.65, 0.5, 0.0), Vec3::new(0.05, 0.4, 0.6), 10.0),
    ]
}

/// A table on a ring of so many legs, with a load near the side between two of them: more than four points may have to bear it.
pub fn loaded_table(legs: usize, ring: f32, turn: f32) -> Vec<Part> {
    use std::f32::consts::{PI, TAU};
    // By turns, whose sines are the same on every system.
    let foot = |leg: usize| {
        let rotation = Quat::from_rotation_y(-(leg as f32) / legs as f32 * TAU);
        let place = rotation * (Vec3::X * ring) + Vec3::Y * 0.25;
        Part {
            rotation,
            ..piece(place, Vec3::new(0.05, 0.25, 0.05), 1.0)
        }
    };
    let top = piece(Vec3::Y * 0.55, Vec3::new(0.6, 0.05, 0.6) * ring, 10.0);
    let side = (Quat::from_rotation_y(PI / legs as f32) * Vec3::X).x * ring;
    let load = Quat::from_rotation_y(-turn) * (Vec3::X * 0.86 * side) + Vec3::Y * 0.7;
    let load = piece(load, Vec3::splat(0.1), 80.0);
    (0..legs).map(foot).chain([top, load]).collect()
}

/// Moves a part of one body of three, adds one to it and removes another.
pub fn change_parts(world: &mut slime_physics::World) {
    let bodies: Vec<_> = world.bodies().map(|(id, _)| id).collect();
    for id in bodies.into_iter().step_by(3) {
        let (part, first) = world.parts(id).next().unwrap();
        let raised = Part {
            position: first.position + Vec3::Y * 0.1,
            ..first.clone()
        };
        world.set_part(part, raised).unwrap();
        world.add_part(id, first).unwrap();
        let second = world.parts(id).nth(1).unwrap().0;
        world.remove_part(second).unwrap();
    }
}

/// The same heap as [`heap`]'s, most of whose bodies are of several shapes: crates cut in eight, cradles, tables, and a crate, a ball and a rod held together
/// any way.
pub fn furniture(count: usize) -> Vec<(slime_physics::Body, Vec<Part>)> {
    let bodies = heap(count).into_iter().enumerate();
    let furnished = bodies.map(|(rank, whole)| {
        let (body, part) = whole.clone().apart();
        let half = half_size(&whole);
        let sized = |parts: Vec<Part>| -> Vec<Part> {
            let smaller = parts.into_iter().map(|part| Part {
                position: part.position * 0.6,
                shape: boxed(half_size_of(&part.shape) * 0.6),
                surface: whole.surface,
                ..part
            });
            smaller.collect()
        };
        let parts = match rank % 5 {
            0 => vec![part],
            1 => whole_and_cut(half, whole.mass, whole.surface)[1].clone(),
            2 => sized(cradle()),
            3 => sized(table()),
            _ => vec![
                Part {
                    position: half * 0.5,
                    rotation: Quat::from_scaled_axis(half * 3.0),
                    ..part
                },
                Part {
                    position: half * -1.5,
                    shape: Shape::Ball { radius: half.x },
                    ..part
                },
                Part {
                    position: Vec3::X * half.y,
                    rotation: Quat::from_rotation_x(1.0),
                    shape: Shape::Capsule {
                        half_length: half.z,
                        radius: 0.1,
                    },
                    mass: 5.0,
                    ..part
                },
            ],
        };
        (body, parts)
    });
    furnished.collect()
}

/// SplitMix64, whose numbers are those of its seed on every system.
pub struct Random(pub u64);

impl Random {
    /// The next number, any of them.
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number between −`most` and `most`.
    pub fn within(&mut self, most: f64) -> f64 {
        ((self.next() >> 11) as f64 / (1_u64 << 52) as f64 - 1.0) * most
    }
}

/// A hull of the corners of a box of this half-size.
pub fn box_of_corners(half_size: Vec3) -> Shape {
    let sides = [-1.0, 1.0];
    let corners = sides.map(|x| sides.map(|y| sides.map(|z| Vec3::new(x, y, z) * half_size)));
    Shape::Hull(Hull::new(corners.as_flattened().as_flattened()).unwrap())
}

/// A stone within a box of this half-size, of 5 to 24 corners or so.
pub fn stone(random: &mut Random, half_size: Vec3) -> Shape {
    loop {
        // A few points may all but be in a plane.
        if let Ok(hull) = Hull::new(&on_an_egg(random, half_size)) {
            return Shape::Hull(hull);
        }
    }
}

/// The hull of some corners of this one and of those opposite: its centre of mass is at its origin to the last bit.
pub fn both_ways(hull: &Hull) -> Shape {
    let points: Vec<Vec3> = hull
        .corners()
        .take(20)
        .flat_map(|corner| [corner, -corner])
        .collect();
    Shape::Hull(Hull::new(&points).unwrap())
}

/// The same, told from its centre of mass: where its body is, then, is where that centre is.
pub fn rock(random: &mut Random, half_size: Vec3) -> Shape {
    around_its_centre(&on_an_egg(random, half_size))
}

/// From 5 to 34 points on the egg that fills a box of this half-size.
fn on_an_egg(random: &mut Random, half_size: Vec3) -> Vec<Vec3> {
    let count = 5 + random.next() as usize % 30;
    let mut number = || random.within(1.0);
    let mut way = || DVec3::new(number(), number(), number()).normalize_or(DVec3::X);
    (0..count).map(|_| way().as_vec3() * half_size).collect()
}

/// The hull of these points, moved so that its centre of mass is at its origin.
pub fn around_its_centre(points: &[Vec3]) -> Shape {
    let centre = Weighed::of(&Hull::new(points).unwrap()).centre.as_vec3();
    let points: Vec<Vec3> = points.iter().map(|point| *point - centre).collect();
    Shape::Hull(Hull::new(&points).unwrap())
}

/// Makes a stone as large of every box among these parts.
pub fn in_stone(random: &mut Random, mut parts: Vec<Part>) -> Vec<Part> {
    for part in &mut parts {
        if let Shape::Box { half_size } = part.shape {
            part.shape = stone(random, half_size);
        }
    }
    parts
}

/// What a hull is, worked out from its corners alone, by looking at every plane that has three of them.
pub struct Weighed {
    /// Each face: the direction out of it, how far that way it is, and its corners as they turn.
    pub faces: Vec<(DVec3, f64, Vec<DVec3>)>,
    pub volume: f64,
    pub centre: DVec3,
    /// How hard a kilogram of it is to turn around its centre.
    pub inertia: DMat3,
}

impl Weighed {
    pub fn of(hull: &Hull) -> Self {
        let corners: Vec<DVec3> = hull.corners().map(Vec3::as_dvec3).collect();
        let size = corners.iter().map(|at| at.length()).fold(0.0, f64::max);
        // What an `f32` rounds: what is out of a plane by more makes another.
        let level = 1e-6 * size;
        let mut faces: Vec<(DVec3, f64, Vec<DVec3>)> = Vec::new();
        let mut planes = Vec::new();
        for (i, &a) in corners.iter().enumerate() {
            for (j, &b) in corners.iter().enumerate().skip(i + 1) {
                for &c in &corners[j + 1..] {
                    let across = (b - a).cross(c - a);
                    for normal in [across, -across] {
                        let Some(normal) = normal.try_normalize() else {
                            continue;
                        };
                        let height = normal.dot(a);
                        if corners
                            .iter()
                            .all(|at| normal.dot(*at) < height + 0.5 * level)
                        {
                            planes.push((across.length(), normal, height, [a, b, c]));
                        }
                    }
                }
            }
        }
        // The widest first: each plane takes those that are all but it.
        planes.sort_by(|one, other| other.0.total_cmp(&one.0));
        for (_, normal, height, its) in planes {
            let is_of = |rim: &Vec<DVec3>| its.iter().all(|at| rim.contains(at));
            if faces
                .iter()
                .any(|(other, _, rim)| other.dot(normal) > 0.0 && is_of(rim))
            {
                continue;
            }
            let mut rim: Vec<DVec3> = corners
                .iter()
                .copied()
                .filter(|at| normal.dot(*at) > height - level)
                .collect();
            let middle = rim.iter().copied().sum::<DVec3>() / rim.len() as f64;
            let right = normal.any_orthonormal_vector();
            let up = normal.cross(right);
            rim.sort_by(|one, other| {
                let turn = |at: &DVec3| up.dot(*at - middle).atan2(right.dot(*at - middle));
                turn(one).total_cmp(&turn(other))
            });
            faces.push((normal, height, rim));
        }
        // Pyramids from the middle of the corners to each triangle of each face.
        let middle = corners.iter().copied().sum::<DVec3>() / corners.len() as f64;
        let (mut volume, mut moment) = (0.0, DVec3::ZERO);
        let mut pyramids = Vec::new();
        for (_, _, rim) in &faces {
            for next in 1..rim.len() - 1 {
                let [a, b, c] = [rim[0], rim[next], rim[next + 1]].map(|at| at - middle);
                let its = a.dot(b.cross(c)) / 6.0;
                volume += its;
                moment += (a + b + c) * (its / 4.0);
                pyramids.push((its, [a, b, c]));
            }
        }
        let centre = moment / volume;
        // Each as four points that weigh a twentieth of it, at its corners, and one that weighs the rest in its middle: what is the same to turn.
        let mut inertia = DMat3::ZERO;
        let mut add = |mass: f64, at: DVec3| {
            let away = at - centre;
            let product = DMat3::from_cols(away * away.x, away * away.y, away * away.z);
            inertia =
                inertia + (DMat3::IDENTITY * away.length_squared() - product) * (mass / volume);
        };
        for (its, [a, b, c]) in pyramids {
            for at in [DVec3::ZERO, a, b, c] {
                add(its / 20.0, at);
            }
            add(its * 0.8, (a + b + c) / 4.0);
        }
        Self {
            faces,
            volume,
            centre: centre + middle,
            inertia,
        }
    }

    /// How far a place is out of the planes of the faces: below zero within.
    pub fn over(&self, place: DVec3) -> f64 {
        let over = self
            .faces
            .iter()
            .map(|(normal, height, _)| normal.dot(place) - height);
        over.fold(f64::NEG_INFINITY, f64::max)
    }
}
