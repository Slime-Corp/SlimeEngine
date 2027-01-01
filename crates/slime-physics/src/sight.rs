//! What a line meets among the bodies of a world and its walls.
//!
//! The trees of `bounds.rs` say which shapes may be on the way, and nothing else: each is then looked at by itself, and what several give is
//! put in an order that is told by where things are. An answer is what looking at every shape gives, to the last bit.

use std::cmp::Ordering;

use slime_math::{DVec3, Mat3, Vec3};

use crate::body::{BodyId, PartId, Refused, Surface};
use crate::bounds::{Bounds, Through, Tree};
use crate::collide::{Turned, Whole};
use crate::ground::Laid;
use crate::hull::Hull;
use crate::layers::Layers;
use crate::near::put;
use crate::ray::{Entry, Line, Ray, TURNED};
use crate::shape::Shape;
use crate::state::State;
use crate::triangles::Corners;
use crate::walls::Walls;

/// How far is still to be looked at once an answer is enough.
const NO_FARTHER: f64 = -1.0;

/// The bodies of a [`World`](crate::World) as they were when [it was looked at](crate::World::look), to be asked what is there.
///
/// It holds nothing of the world, which may go on meanwhile, and several threads may ask it at once. Walls are given with each question, as they are to a
/// step; a sight of nothing, its default, sees them alone.
///
/// # What is answered
///
/// A shape is met once, where the ray enters it. To touch its surface is to meet it. A ray that begins inside a shape, more than 10 µm deep, meets it at once:
/// the distance is 0 and there is no [`normal`](Hit::normal). One that begins on the surface, or less deep, meets it at once if it goes in, and does not if it
/// goes out or along it, nor if it leaves a box without having been that deep in it, through an edge: a ray may go on from where another met something. Of
/// several faces of a box by which it goes in so deep, it is told the one that it heads into the most.
///
/// A [`Ground`](crate::Ground) is met triangle by triangle, by the side that holds, and has no inside: a ray that begins on it, or up to a millimetre under its nearest place, meets
/// it at once if it goes in, with a normal, and does not if it goes out; deeper, it is behind the ground, and does not see it. On a sheet listed from both sides, it begins
/// on the side that it goes to.
///
/// The answers and their order depend on where the bodies and the walls are, and not on the order in which they were added nor on what the world did before.
/// The nearest comes first. Of several as near, as where two blocks meet, the first is told by their places, their rotations, their sizes, their surfaces
/// and their layers; then a body's part is before a wall, and a wall before a ground. Two alike in all this, one in the other, are told apart by their names alone, which do follow the order in which
/// they were added.
///
/// # Errors
///
/// Every question refuses the same rays: [`Refused::Position`] for one that begins too far or at what is not a number, [`Refused::Way`]
/// for one whose way is of zeros, too long or not a number, by the bounds that [`Ray`] gives.
#[derive(Clone, Debug, Default)]
pub struct Sight {
    parts: Vec<Seen>,
    tree: Tree,
    /// Those of the parts, kept only so that their memory is.
    bounds: Vec<Bounds>,
    /// How far from its centre the largest part goes.
    largest: f64,
}

/// A part of a body, as it was looked at.
#[derive(Clone, Debug)]
struct Seen {
    body: BodyId,
    part: PartId,
    /// Of the body's centre of mass, on the grid.
    position: DVec3,
    /// From there to its own centre.
    arm: Vec3,
    shape: Turned,
    /// If it is one.
    hull: Option<Hull>,
    surface: Surface,
    layers: Layers,
}

/// What a question looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Filter {
    /// It sees what is in one of these layers.
    pub layers: Layers,
    /// A body that it does not see, whatever its layers: the one that asks.
    pub except: Option<BodyId>,
}

impl Default for Filter {
    /// Everything, but for what is in no layer.
    fn default() -> Self {
        Self {
            layers: Layers::ALL,
            except: None,
        }
    }
}

/// What a ray met, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The body and its part, the wall, or the ground and its triangle.
    pub what: Struck,
    /// From where the ray begins, in metres.
    pub distance: f64,
    /// Where it met it.
    pub position: DVec3,
    /// Out of the shape and across its surface, of length one; nothing if the ray begins inside.
    pub normal: Option<Vec3>,
    /// How what was met holds and bounces.
    pub surface: Surface,
}

/// What was met.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Struck {
    /// This part of this body.
    Part {
        /// The body.
        body: BodyId,
        /// Its part.
        part: PartId,
    },
    /// The wall of this rank, among those that [`Walls::new`] was given.
    Wall(usize),
    /// A triangle of a ground.
    Ground {
        /// The rank of the ground, among those that [`Walls::with_grounds`] was given.
        ground: usize,
        /// The rank of the triangle, among those that [`Triangles::new`](crate::Triangles::new) was given, or as
        /// [`Triangles::from_heights`](crate::Triangles::from_heights) numbers them.
        triangle: usize,
    },
}

/// What is on the way of a line, whatever it is of.
struct Shown<'a> {
    what: Struck,
    position: DVec3,
    /// From there to its centre.
    arm: DVec3,
    form: Form<'a>,
    surface: &'a Surface,
    layers: Layers,
}

enum Form<'a> {
    Shape(Whole<'a>),
    /// Of this ground.
    Triangle(&'a Laid, Corners),
}

impl Seen {
    fn whole(&self) -> Whole<'_> {
        Whole {
            turned: &self.shape,
            solid: self.hull.as_ref().map(Hull::solid),
        }
    }

    fn shown(&self) -> Shown<'_> {
        Shown {
            what: Struck::Part {
                body: self.body,
                part: self.part,
            },
            position: self.position,
            arm: self.arm.as_dvec3(),
            form: Form::Shape(self.whole()),
            surface: &self.surface,
            layers: self.layers,
        }
    }
}

fn shown_wall(walls: &Walls, rank: u32) -> Shown<'_> {
    let wall = walls.get(rank);
    Shown {
        what: Struck::Wall(rank as usize),
        position: wall.position,
        arm: DVec3::ZERO,
        form: Form::Shape(wall.whole()),
        surface: &wall.surface,
        layers: wall.layers,
    }
}

/// The triangle of this index, of the ground of this rank.
fn shown_triangle(ground: &Laid, rank: u32, index: u32) -> Shown<'_> {
    let built = ground.built();
    let corners = built.corners(index);
    let [a, b, c] = corners.map(Vec3::as_dvec3);
    Shown {
        what: Struck::Ground {
            ground: rank as usize,
            triangle: built.name(index) as usize,
        },
        position: ground.position,
        arm: ground.axes * ((a + b + c) / 3.0),
        form: Form::Triangle(ground, corners),
        surface: &ground.surface,
        layers: ground.layers,
    }
}

impl Shown<'_> {
    fn hit(&self, line: &Line, entry: &Entry) -> Hit {
        let (at, axes) = match self.form {
            Form::Shape(shape) => (self.arm + entry.at, &shape.turned.axes.as_dmat3()),
            Form::Triangle(ground, _) => (ground.axes * entry.at, &ground.axes),
        };
        Hit {
            what: self.what,
            distance: entry.distance,
            position: if entry.distance == 0.0 {
                line.from
            } else {
                self.position + at
            },
            normal: entry.outward(axes),
            surface: *self.surface,
        }
    }

    /// All that tells it from another at the same distance, its name last.
    fn order(&self, other: &Self) -> Ordering {
        // Far from the origin, places a hair apart are the same once rounded: what they are made of then tells.
        let places = |shown: &Self| {
            let (position, arm) = (shown.position, shown.arm);
            [position + arm, position, arm].map(DVec3::to_array)
        };
        let (one, two) = (places(self), places(other));
        first_unlike(one.as_flattened(), two.as_flattened())
            .then_with(|| self.form.order(&other.form))
            .then_with(|| {
                let surface = |shown: &Self| {
                    let Surface {
                        friction,
                        restitution,
                        rolling,
                    } = *shown.surface;
                    [friction, restitution, rolling].map(f64::from)
                };
                first_unlike(&surface(self), &surface(other))
            })
            .then_with(|| self.layers.0.cmp(&other.layers.0))
            .then_with(|| self.name().cmp(&other.name()))
    }

    fn name(&self) -> [usize; 3] {
        match self.what {
            Struck::Part { part, .. } => [0, part.slot as usize, part.generation as usize],
            Struck::Wall(rank) => [1, rank, 0],
            Struck::Ground { ground, triangle } => [2, ground, triangle],
        }
    }
}

impl Form<'_> {
    /// By how it is turned, then by its sizes, or by its corners. A shape is before a triangle, and one that is not a hull before the hull that has its sizes.
    fn order(&self, other: &Self) -> Ordering {
        let sizes = |shape: &Turned| {
            let [x, y, z] = shape.half_size.to_array();
            [x, y, z, shape.radius].map(f64::from)
        };
        match (self, other) {
            (Self::Shape(whole), Self::Shape(other)) => {
                let (one, two) = (whole.turned, other.turned);
                let turns = |shape: &Turned| shape.axes.to_cols_array().map(f64::from);
                first_unlike(&turns(one), &turns(two))
                    .then_with(|| first_unlike(&sizes(one), &sizes(two)))
                    .then_with(|| match (whole.solid, other.solid) {
                        (Some(one), Some(two)) => one.order(two),
                        (one, two) => one.is_some().cmp(&two.is_some()),
                    })
            }
            (Self::Triangle(one, corners), Self::Triangle(two, others)) => {
                let numbers =
                    |corners: &Corners| corners.map(|corner| corner.as_dvec3().to_array());
                let turns = first_unlike(&one.axes.to_cols_array(), &two.axes.to_cols_array());
                turns.then_with(|| {
                    first_unlike(
                        numbers(corners).as_flattened(),
                        numbers(others).as_flattened(),
                    )
                })
            }
            (Self::Shape(_), Self::Triangle(..)) => Ordering::Less,
            (Self::Triangle(..), Self::Shape(_)) => Ordering::Greater,
        }
    }
}

/// The order of the first two numbers that are not the same, of as many on each side.
pub(crate) fn first_unlike(one: &[f64], two: &[f64]) -> Ordering {
    let mut orders = one.iter().zip(two).map(|(a, b)| a.total_cmp(b));
    orders
        .find(|order| order.is_ne())
        .unwrap_or(Ordering::Equal)
}

/// The order of two answers: the nearest, then as [`Shown::order`] tells.
fn before(one: &(Entry, Shown<'_>), two: &(Entry, Shown<'_>)) -> Ordering {
    let distances = one.0.distance.total_cmp(&two.0.distance);
    distances.then_with(|| one.1.order(&two.1))
}

impl Sight {
    /// Holds the bodies of this state in the place of what it held.
    pub(crate) fn look(&mut self, state: &State) {
        self.parts.clear();
        self.bounds.clear();
        self.largest = 0.0;
        for (rank, piece) in state.pieces.iter().enumerate() {
            let body = state.bodies.rank(piece.body);
            let pose = &state.poses[body];
            let axes = Mat3::from_quat(pose.rotation);
            let (_, arm, shape) = put(&piece.part, state.matters[body].centre, &axes);
            self.largest = self.largest.max(shape.farthest());
            let whole = Whole {
                turned: &shape,
                solid: piece.part.shape.solid(),
            };
            self.bounds
                .push(Bounds::around(pose.position + arm.as_dvec3(), whole));
            let hull = match &piece.part.shape {
                Shape::Hull(hull) => Some(hull.clone()),
                _ => None,
            };
            self.parts.push(Seen {
                body: state.id(body),
                part: state.part_id(rank),
                position: pose.position,
                arm,
                shape,
                hull,
                surface: piece.part.surface,
                layers: piece.part.layers,
            });
        }
        self.tree.build(&self.bounds);
    }

    /// The first thing that a ray meets, if any.
    ///
    /// # Errors
    ///
    /// A ray that is [refused](Self#errors).
    pub fn nearest(
        &self,
        walls: &Walls,
        ray: &Ray,
        filter: &Filter,
    ) -> Result<Option<Hit>, Refused> {
        let mut first: Option<(Entry, Shown<'_>)> = None;
        let line = ray.checked()?;
        self.go_through(walls, &line, filter, |entry, shown| {
            let found = (entry, shown);
            let nearest = match first.take() {
                Some(first) if before(&first, &found).is_le() => first,
                _ => found,
            };
            // What is as far may still come before it.
            first.insert(nearest).0.distance
        });
        Ok(first.map(|(entry, shown)| shown.hit(&line, &entry)))
    }

    /// Whether a ray meets anything: for less than to know what.
    ///
    /// # Errors
    ///
    /// A ray that is [refused](Self#errors).
    pub fn any(&self, walls: &Walls, ray: &Ray, filter: &Filter) -> Result<bool, Refused> {
        let mut any = false;
        self.go_through(walls, &ray.checked()?, filter, |_, _| {
            any = true;
            NO_FARTHER
        });
        Ok(any)
    }

    /// All that a ray meets, in order: each shape once, where the ray enters it.
    ///
    /// # Errors
    ///
    /// A ray that is [refused](Self#errors).
    pub fn all(&self, walls: &Walls, ray: &Ray, filter: &Filter) -> Result<Vec<Hit>, Refused> {
        let mut met = Vec::new();
        let line = ray.checked()?;
        self.go_through(walls, &line, filter, |entry, shown| {
            met.push((entry, shown));
            line.length
        });
        met.sort_unstable_by(before);
        Ok(met
            .into_iter()
            .map(|(entry, shown)| shown.hit(&line, &entry))
            .collect())
    }

    /// Calls `met` with each shape that the filter lets see and that the ray enters, in the order of the trees. It gives how far is still to be looked at.
    fn go_through<'a>(
        &'a self,
        walls: &'a Walls,
        line: &Line,
        filter: &Filter,
        mut met: impl FnMut(Entry, Shown<'a>) -> f64,
    ) {
        // By how much larger the boxes are taken, so that no rounding leaves out a shape that the line enters.
        let margin = |largest: f64| largest * TURNED + line.rounded();
        let mut reach = line.length;
        let is_excepted =
            |what: Struck| matches!(what, Struck::Part { body, .. } if filter.except == Some(body));
        // The way from a body to the line's beginning is exact on the grid: the same ray gives the same distance wherever the two are.
        let mut look = |shape: Whole, shown: Shown<'a>| {
            if shown.layers.meet(filter.layers)
                && !is_excepted(shown.what)
                && let Some(entry) = line.enter(shape, (line.from - shown.position) - shown.arm)
            {
                reach = met(entry, shown);
            }
            reach
        };
        let through = Through::new(line.from, line.direction, margin(walls.largest));
        let mut left = walls.tree().along(&through, line.length, |rank| {
            look(walls.get(rank).whole(), shown_wall(walls, rank))
        });
        let through = Through::new(line.from, line.direction, margin(self.largest));
        left = self.tree.along(&through, left, |rank| {
            let seen = &self.parts[rank as usize];
            look(seen.whole(), seen.shown())
        });
        let is_seen = |ground: &Laid| ground.layers.meet(filter.layers);
        walls.along_grounds(line, left, true, is_seen, |ground, rank, entry, index| {
            met(entry, shown_triangle(ground, rank, index))
        });
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

    use slime_math::Quat;

    use super::*;
    use crate::hull::CUBE;
    use crate::{Body, Ground, Hull, Part, Settings, Shape, Triangles, Wall, World};

    /// SplitMix64.
    struct Random(u64);

    impl Random {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        /// Between −1 and 1.
        fn number(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1_u64 << 52) as f64 - 1.0
        }

        fn vector(&mut self) -> DVec3 {
            DVec3::new(self.number(), self.number(), self.number())
        }

        /// One of three is not turned: its faces are then level with those of others, and with some rays.
        fn rotation(&mut self) -> Quat {
            if self.next().is_multiple_of(3) {
                Quat::IDENTITY
            } else {
                Quat::from_scaled_axis(self.vector().as_vec3() * 3.0)
            }
        }

        /// From some centimetres to `most`, by halves, so that some are as large.
        fn shape(&mut self, most: f32) -> Shape {
            let mut size = || most * 0.5_f32.powi((self.next() % 6) as i32);
            match [size(), size(), size(), size()] {
                [x, y, z, kind] if kind > most * 0.1 => {
                    let half_size = Vec3::new(x, y, z);
                    match self.next() % 3 {
                        0 => Shape::Box { half_size },
                        // As the box but for its being a hull, told from elsewhere, then a hull of fewer corners.
                        kind => {
                            let away = (self.vector() * 4.0).round().as_vec3() * 0.25;
                            let corners = CUBE.corners().skip(3 * (kind as usize - 1));
                            let corners = corners.map(|corner| corner * half_size + away);
                            Shape::Hull(Hull::new(&corners.collect::<Vec<_>>()).unwrap())
                        }
                    }
                }
                [radius, half_length, z, _] if z > most * 0.2 => Shape::Capsule {
                    half_length,
                    radius,
                },
                [radius, ..] => Shape::Ball { radius },
            }
        }
    }

    /// A ground of heights and a rock of the same triangles listed, within 10 m of `origin` or around it, turned or not.
    fn grounds(random: &mut Random, origin: DVec3, most: f32) -> Vec<Ground> {
        let mut ground = |triangles: Triangles, middle: f32| {
            let rotation = random.rotation();
            let place = (random.vector() * 40.0).round() * 0.25;
            let to_middle = rotation.as_dquat() * DVec3::new(1.0, 0.0, 1.0) * f64::from(middle);
            Ground {
                position: origin + place - to_middle,
                rotation,
                layers: Layers(1 << (random.next() % 4)),
                ..Ground::from(triangles)
            }
        };
        let heights = |rank: u32| (rank * 7919 % 13) as f32 * 0.02 * most;
        let columns = 9;
        let heights: Vec<_> = (0..columns * 7).map(heights).collect();
        let grid = Triangles::from_heights(columns as usize, most, &heights).unwrap();
        let corners: Vec<_> = (0..grid.built().count())
            .flat_map(|index| grid.built().corners(index))
            .collect();
        let ranks: Vec<_> = (0..corners.len() as u32 / 3)
            .map(|rank| [3 * rank, 3 * rank + 2, 3 * rank + 1])
            .collect();
        let upside_down = Triangles::new(&corners, &ranks).unwrap();
        vec![
            ground(grid, most * 3.0),
            ground(upside_down.clone(), most * 3.0),
            ground(upside_down, most * 3.0),
        ]
    }

    /// Walls, grounds and bodies of one to three parts within 10 m of `origin`, none larger than `most`.
    fn scene(
        random: &mut Random,
        origin: DVec3,
        most: f32,
        [walls, bodies]: [usize; 2],
    ) -> (Walls, World) {
        let place = |random: &mut Random, most: f64| {
            // One of two on a grid of a quarter of a metre, where faces are level.
            let place = random.vector() * most;
            if random.next().is_multiple_of(2) {
                (place * 4.0).round() * 0.25
            } else {
                place
            }
        };
        let layers = |random: &mut Random| Layers(1 << (random.next() % 4));
        let walls = (0..walls).map(|rank| Wall {
            position: origin + place(random, 10.0),
            rotation: random.rotation(),
            // One far larger than the others, whose rotation in an `f32` puts its sides off by more.
            shape: random.shape(if rank == 7 { most * 300.0 } else { most }),
            layers: layers(random),
            ..Wall::default()
        });
        let walls = Walls::new(walls.collect::<Vec<_>>()).unwrap();
        let walls = walls.with_grounds(grounds(random, origin, most)).unwrap();
        let mut world = World::new(Settings::default()).unwrap();
        for _ in 0..bodies {
            let body = Body {
                position: origin + place(random, 10.0),
                rotation: random.rotation(),
                ..Body::default()
            };
            let parts: Vec<_> = (0..=random.next() % 3)
                .map(|_| Part {
                    position: place(random, 1.0).as_vec3(),
                    rotation: random.rotation(),
                    shape: random.shape(most),
                    layers: layers(random),
                    ..Part::default()
                })
                .collect();
            world.add(body, &parts).unwrap();
        }
        (walls, world)
    }

    /// Every shape: the parts, then the walls.
    fn shapes<'a>(
        sight: &'a Sight,
        walls: &'a Walls,
    ) -> impl Iterator<Item = (Whole<'a>, Shown<'a>)> {
        let parts = sight.parts.iter().map(|seen| (seen.whole(), seen.shown()));
        let walls =
            (0..walls.count()).map(|rank| (walls.get(rank).whole(), shown_wall(walls, rank)));
        parts.chain(walls)
    }

    /// What looking at every shape and at every triangle gives.
    fn every_one(sight: &Sight, walls: &Walls, ray: &Ray, filter: &Filter) -> Vec<Hit> {
        let line = ray.checked().unwrap();
        let mut met: Vec<_> = shapes(sight, walls)
            .filter(|(_, shown)| {
                !matches!(shown.what, Struck::Part { body, .. } if Some(body) == filter.except)
            })
            .filter_map(|(shape, shown)| {
                let from = (line.from - shown.position) - shown.arm;
                Some((line.enter(shape, from)?, shown))
            })
            .collect();
        for (rank, ground) in walls.grounds().iter().enumerate() {
            let seen = ground.see(&line, true);
            for index in 0..ground.built().count() {
                let entry = seen.enter(&ground.built().corners(index));
                if let Some(entry) = entry.filter(|entry| entry.distance <= line.length) {
                    met.push((entry, shown_triangle(ground, rank as u32, index)));
                }
            }
        }
        met.retain(|(_, shown)| shown.layers.meet(filter.layers));
        met.sort_by(before);
        met.iter()
            .map(|(entry, shown)| shown.hit(&line, entry))
            .collect()
    }

    /// A ray that goes from a place to another or past it: to one within a scene, to a corner of the core of one of its shapes, along an axis or level with one of its faces.
    fn ray(random: &mut Random, sight: &Sight, walls: &Walls, origin: DVec3) -> Ray {
        let count = sight.parts.len() + walls.count() as usize;
        let rank = (random.next() % count as u64) as usize;
        let (whole, shown) = shapes(sight, walls).nth(rank).unwrap();
        let shape = whole.turned;
        let mut sides = random.vector().signum();
        if random.next().is_multiple_of(2) {
            sides.x = random.number();
        }
        let corner = shape.axes.as_dmat3() * (shape.half_size.as_dvec3() * sides);
        let corner = shown.position + shown.arm + corner;
        let to = match random.next() % 6 {
            0 => origin + random.vector() * 12.0,
            1 => corner,
            // On a triangle, on a side of one or on a corner, there or as an `f64` says that it is there.
            2 | 3 => {
                let ground = &walls.grounds()[(random.next() % 3) as usize];
                let index = (random.next() % u64::from(ground.built().count())) as u32;
                let [a, b, c] = ground.built().corners(index).map(Vec3::as_dvec3);
                let share = |random: &mut Random| (random.next() % 3) as f64 * 0.5;
                let (one, two) = (share(random), share(random));
                let on = a.lerp(b, one).lerp(c, two);
                ground.position + ground.axes * on
            }
            // Beside what is round.
            _ => {
                let aside = random.vector().normalize() * f64::from(shape.radius);
                corner + aside
            }
        };
        let away = [1.0, 30.0, 3e3, 1e10][(random.next() % 4) as usize];
        let mut back = random.vector() * away;
        match random.next() % 4 {
            0 => back = DVec3::new(back.x, 0.0, 0.0),
            1 => back.y = 0.0,
            _ => {}
        }
        let past = [0.5, 1.0, 1.5, 2.0][(random.next() % 4) as usize];
        // Some from the origin of the world, however far it is.
        if to != DVec3::ZERO && random.next().is_multiple_of(8) {
            back = to;
        }
        Ray {
            from: to - back,
            way: back * past,
        }
    }

    #[test]
    fn a_ray_meets_what_looking_at_everything_finds() {
        let mut random = Random(5);
        let (mut met, mut level) = (0, 0);
        // A debug build is thirty times slower.
        let rays = if cfg!(debug_assertions) { 1000 } else { 8000 };
        for round in 0..24 {
            let far = [0.0, 1e3, 1e7, 1e10][round % 4];
            let origin = (random.vector() * far).round();
            // Specks too, of 2 mm: what an `f64` rounds away far from the origin is then more than what a rotation does.
            let most = if round % 8 < 4 { 3.0 } else { 0.032 };
            let counts = [1 + round * 3, 1 + round * 2];
            let (walls, mut world) = scene(&mut random, origin, most, counts);
            for _ in 0..round {
                world.step(&walls);
            }
            let sight = world.look();
            let bodies: Vec<_> = world.bodies().map(|(id, _)| id).collect();
            for _ in 0..rays {
                let ray = ray(&mut random, &sight, &walls, origin);
                let filter = Filter {
                    layers: Layers(random.next() as u32 & 15 | 1),
                    except: bodies.get((random.next() % 20) as usize).copied(),
                };
                let expected = every_one(&sight, &walls, &ray, &filter);
                let found = sight.all(&walls, &ray, &filter).unwrap();
                assert_eq!(found, expected, "{ray:?} at {origin:?}");
                let nearest = sight.nearest(&walls, &ray, &filter).unwrap();
                assert_eq!(nearest, expected.first().copied(), "{ray:?} at {origin:?}");
                let any = sight.any(&walls, &ray, &filter).unwrap();
                assert_eq!(any, !expected.is_empty(), "{ray:?} at {origin:?}");
                met += expected.len();
                let pairs = expected.windows(2);
                level += pairs
                    .filter(|pair| pair[0].distance == pair[1].distance)
                    .count();
            }
        }
        // The rays tell something: most meet several shapes, and many two at once.
        assert!(
            met > 10 * rays && level > rays / 10,
            "{met} met, {level} level"
        );
    }
}
