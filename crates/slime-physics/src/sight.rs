//! What a line meets among the bodies of a world and its walls.
//!
//! The trees of `bounds.rs` say which shapes may be on the way, and nothing else: each is then looked at by itself, and what several give is
//! put in an order that is told by where things are. An answer is what looking at every shape gives, to the last bit.

use std::cmp::Ordering;

use slime_math::{DVec3, Mat3, Vec3};

use crate::body::{BodyId, PartId, Refused, Surface};
use crate::bounds::{Bounds, Through, Tree};
use crate::collide::Turned;
use crate::layers::Layers;
use crate::near::put;
use crate::ray::{Entry, Line, Ray, TURNED};
use crate::state::State;
use crate::walls::Walls;

/// The share of the farthest place at stake by which the roundings of an `f64` may put a line aside from where it is: some thirty of them.
const ROUNDED: f64 = 1.0 / (1_u64 << 48) as f64;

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
/// The answers and their order depend on where the bodies and the walls are, and not on the order in which they were added nor on what the world did before.
/// The nearest comes first. Of several as near, as where two blocks meet, the first is told by their places, their rotations, their sizes, their surfaces
/// and their layers; then a body's part is before a wall. Two alike in all this, one in the other, are told apart by their names alone, which do follow the order in which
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
#[derive(Clone, Copy, Debug)]
struct Seen {
    body: BodyId,
    part: PartId,
    /// Of the body's centre of mass, on the grid.
    position: DVec3,
    /// From there to its own centre.
    arm: Vec3,
    shape: Turned,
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
    /// The body and its part, or the wall.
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
}

/// A shape on the way of a line, whatever it is of.
struct Shown<'a> {
    what: Struck,
    position: DVec3,
    arm: Vec3,
    shape: &'a Turned,
    surface: &'a Surface,
    layers: Layers,
}

impl Seen {
    fn shown(&self) -> Shown<'_> {
        Shown {
            what: Struck::Part {
                body: self.body,
                part: self.part,
            },
            position: self.position,
            arm: self.arm,
            shape: &self.shape,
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
        arm: Vec3::ZERO,
        shape: &wall.shape,
        surface: &wall.surface,
        layers: wall.layers,
    }
}

impl Shown<'_> {
    /// Where the line enters it. The way from its body to the line's beginning is exact on the grid: the same ray gives the same distance wherever the
    /// two are.
    #[inline]
    fn enter(&self, line: &Line) -> Option<Entry> {
        let from = (line.from - self.position) - self.arm.as_dvec3();
        line.enter(self.shape, from)
    }

    fn hit(&self, line: &Line, entry: &Entry) -> Hit {
        Hit {
            what: self.what,
            distance: entry.distance,
            position: if entry.distance == 0.0 {
                line.from
            } else {
                self.position + (self.arm.as_dvec3() + entry.at)
            },
            normal: entry.outward(self.shape),
            surface: *self.surface,
        }
    }

    /// All that tells it from another at the same distance, its name last.
    fn order(&self, other: &Self) -> Ordering {
        let numbers = |shown: &Self| {
            // Far from the origin, places a hair apart are the same once rounded: what they are made of then tells.
            let (position, arm) = (shown.position, shown.arm.as_dvec3());
            let places = [position + arm, position, arm].map(DVec3::to_array);
            let Turned {
                axes,
                half_size,
                radius,
            } = *shown.shape;
            let Surface {
                friction,
                restitution,
                rolling,
            } = *shown.surface;
            let [x, y, z] = half_size.to_array();
            let rest = [x, y, z, radius, friction, restitution, rolling];
            (places, axes.to_cols_array(), rest)
        };
        let (one, two) = (numbers(self), numbers(other));
        let places = one.0.iter().flatten().zip(two.0.iter().flatten());
        let places = places.map(|(a, b)| a.total_cmp(b));
        let turns = one.1.iter().zip(&two.1).map(|(a, b)| a.total_cmp(b));
        let rest = one.2.iter().zip(&two.2).map(|(a, b)| a.total_cmp(b));
        places
            .chain(turns)
            .chain(rest)
            .find(|order| order.is_ne())
            .unwrap_or(Ordering::Equal)
            .then_with(|| self.layers.0.cmp(&other.layers.0))
            .then_with(|| self.name().cmp(&other.name()))
    }

    fn name(&self) -> (bool, usize, PartId) {
        match self.what {
            Struck::Part { part, .. } => (false, 0, part),
            Struck::Wall(rank) => (
                true,
                rank,
                PartId {
                    slot: 0,
                    generation: 0,
                },
            ),
        }
    }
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
            self.bounds
                .push(Bounds::around(pose.position + arm.as_dvec3(), &shape));
            self.parts.push(Seen {
                body: state.id(body),
                part: state.part_id(rank),
                position: pose.position,
                arm,
                shape,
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
        let at_stake = line.from.abs().max_element() + line.length;
        // By how much larger the boxes are taken, so that no rounding leaves out a shape that the line enters.
        let margin = |largest: f64| largest * TURNED + at_stake * ROUNDED;
        let mut reach = line.length;
        let is_excepted =
            |what: Struck| matches!(what, Struck::Part { body, .. } if filter.except == Some(body));
        let mut look = |shown: Shown<'a>| {
            if shown.layers.meet(filter.layers)
                && !is_excepted(shown.what)
                && let Some(entry) = shown.enter(line)
            {
                reach = met(entry, shown);
            }
            reach
        };
        let through = Through::new(line.from, line.direction, margin(walls.largest));
        let left = walls
            .tree()
            .along(&through, line.length, |rank| look(shown_wall(walls, rank)));
        let through = Through::new(line.from, line.direction, margin(self.largest));
        self.tree.along(&through, left, |rank| {
            look(self.parts[rank as usize].shown())
        });
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

    use slime_math::Quat;

    use super::*;
    use crate::{Body, Part, Settings, Shape, Wall, World};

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
                [x, y, z, kind] if kind > most * 0.1 => Shape::Box {
                    half_size: Vec3::new(x, y, z),
                },
                [radius, half_length, z, _] if z > most * 0.2 => Shape::Capsule {
                    half_length,
                    radius,
                },
                [radius, ..] => Shape::Ball { radius },
            }
        }
    }

    /// Walls and bodies of one to three parts within 10 m of `origin`, none larger than `most`.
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

    /// What looking at every shape gives.
    fn every_one(sight: &Sight, walls: &Walls, ray: &Ray, filter: &Filter) -> Vec<Hit> {
        let line = ray.checked().unwrap();
        let parts = sight.parts.iter().map(Seen::shown);
        let walls = (0..walls.count()).map(|rank| shown_wall(walls, rank));
        let mut met: Vec<_> = parts
            .chain(walls)
            .filter(|shown| shown.layers.meet(filter.layers))
            .filter(|shown| {
                !matches!(shown.what, Struck::Part { body, .. } if Some(body) == filter.except)
            })
            .filter_map(|shown| Some((shown.enter(&line)?, shown)))
            .collect();
        met.sort_by(before);
        met.iter()
            .map(|(entry, shown)| shown.hit(&line, entry))
            .collect()
    }

    /// A ray that goes from a place to another or past it: to one within a scene, to a corner of the core of one of its shapes, along an axis or level with one of its faces.
    fn ray(random: &mut Random, sight: &Sight, walls: &Walls, origin: DVec3) -> Ray {
        let shapes = sight.parts.len() + walls.count() as usize;
        let rank = (random.next() % shapes as u64) as usize;
        let shown = match sight.parts.get(rank) {
            Some(seen) => seen.shown(),
            None => shown_wall(walls, (rank - sight.parts.len()) as u32),
        };
        let mut sides = random.vector().signum();
        if random.next().is_multiple_of(2) {
            sides.x = random.number();
        }
        let corner = shown.shape.axes.as_dmat3() * (shown.shape.half_size.as_dvec3() * sides);
        let corner = shown.position + shown.arm.as_dvec3() + corner;
        let to = match random.next() % 4 {
            0 => origin + random.vector() * 12.0,
            1 => corner,
            // Beside what is round.
            _ => {
                let aside = random.vector().normalize() * f64::from(shown.shape.radius);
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
    fn a_ray_meets_what_looking_at_every_shape_finds() {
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
