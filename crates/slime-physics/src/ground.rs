//! Grounds: triangles laid in a world, and where a line enters them.
//!
//! A line is brought once into the axes of the ground, where the corners are to the bit those that were given, and is asked about each triangle there. No line passes between
//! two that share a side: the corners are first seen from the line, each alone and the same way for every triangle that has it, on a plane that the line crosses at 0; which side
//! of 0 a side passes is then told without a rounding (S. Woop, C. Benthin and I. Wald, "Watertight Ray/Triangle Intersection", 2013, whose doubtful cases are worked out
//! again in more digits; here, exactly).

use slime_math::{DMat3, DVec3, Quat, Vec3, acos};

use crate::body::{Refused, Surface, checked_pose};
use crate::bounds::{Bounds, Through};
use crate::layers::Layers;
use crate::ray::{Entry, Line};
use crate::sight::first_unlike;
use crate::triangles::{Built, Corners, Triangles, across};

/// What never moves and is made of [`Triangles`]: a hill, a road, a cave. Beside [`Wall`](crate::Wall)s, in [`Walls`](crate::Walls). What a ray meets of it is told by
/// [`Sight`](crate::Sight).
#[derive(Clone, Debug)]
pub struct Ground {
    /// The place of the origin of its triangles, as a [`Body`](crate::Body)'s.
    pub position: DVec3,
    /// Its rotation, as a [`Body`](crate::Body)'s. The y of a grid of heights is up as long as it is not turned.
    pub rotation: Quat,
    /// What it is made of.
    pub triangles: Triangles,
    /// How it holds and bounces.
    pub surface: Surface,
    /// Which questions see it. No step reads them.
    pub layers: Layers,
}

impl From<Triangles> for Ground {
    /// These triangles where they are, of the usual surface.
    fn from(triangles: Triangles) -> Self {
        Self {
            position: DVec3::ZERO,
            rotation: Quat::IDENTITY,
            triangles,
            surface: Surface::default(),
            layers: Layers::USUAL,
        }
    }
}

/// How deep under a ground, in metres, a ray that begins there still begins on it: what rests on one sinks in it by a fraction of that, and is not under it.
pub(crate) const UNDER: f64 = 1e-3;

/// How far over the ground, in metres, a ray that begins on it is taken to begin: far more than an `f64` rounds away, or it would pass under what rises a step further.
const LIFTED: f64 = 1e-6;

/// The sine of the angle under a triangle's plane below which what is beside its rim is not under it.
const BESIDE: f64 = 0.01;

/// A [`Ground`] that is well made.
#[derive(Clone, Debug)]
pub(crate) struct Laid {
    pub position: DVec3,
    /// Its own axes, along the world's. In `f64`: an `f32` would put the end of a long one aside.
    pub axes: DMat3,
    pub rotation: Quat,
    triangles: Triangles,
    pub surface: Surface,
    pub layers: Layers,
}

impl Laid {
    pub fn new(ground: Ground) -> Result<Self, Refused> {
        let (position, rotation) = checked_pose(ground.position, ground.rotation)?;
        ground.surface.check()?;
        Ok(Self {
            position,
            axes: DMat3::from_quat(rotation.as_dquat().normalize()),
            rotation,
            triangles: ground.triangles,
            surface: ground.surface,
            layers: ground.layers,
        })
    }

    pub fn built(&self) -> &Built {
        self.triangles.built()
    }

    /// Around it, in the world.
    pub fn bounds(&self) -> Bounds {
        let Bounds { min, max } = self.built().bounds;
        let half = self.axes.abs() * ((max - min) * 0.5);
        let middle = self.position + self.axes * ((min + max) * 0.5);
        Bounds {
            min: middle - half,
            max: middle + half,
        }
    }

    /// The line, seen from this ground. If it `may_begin_on` it, one that begins under it by less than [`UNDER`] does.
    pub fn see(&self, line: &Line, may_begin_on: bool) -> Seen {
        let to_own = self.axes.transpose();
        let begins = to_own * (line.from - self.position);
        let direction = to_own * line.direction;
        let on = may_begin_on
            .then(|| begins_on(self.built(), begins, direction))
            .flatten();
        let from = on.as_ref().map_or(begins, |on| on.lifted);
        let own = Line {
            from,
            direction,
            length: line.length,
        };
        Seen {
            // The corners may be far from the origin of the world's axes, or from that of the ground's.
            rounded: line.rounded() + own.rounded(),
            nearer: (from - begins).dot(direction),
            sight: Sheared::new(from, direction),
            line: own,
            on,
        }
    }

    /// Calls `found` with where the line enters each triangle within `reach`. It gives how far is still to be looked at, as for
    /// [`Tree::along`](crate::bounds::Tree::along), whose answer it gives.
    pub fn along(
        &self,
        line: &Line,
        reach: f64,
        may_begin_on: bool,
        mut found: impl FnMut(Entry, u32) -> f64,
    ) -> f64 {
        let seen = self.see(line, may_begin_on);
        // What it begins on is to be found where it begins, not where it is under it: far, for one that goes nearly along it. It begins `LIFTED` over a place from which what it
        // is on is within twice that.
        let (margin, slack) = if seen.on.is_some() {
            (4.0 * LIFTED, 2.0 * UNDER)
        } else {
            (0.0, 0.0)
        };
        let Line {
            from, direction, ..
        } = seen.line;
        let through = Through::new(from, direction, seen.rounded + margin);
        let mut reach = reach;
        let built = self.built();
        built.tree().along(&through, reach + slack, |held| {
            built.each_in(held, |index, corners| {
                if let Some(entry) = seen.enter(&corners).filter(|entry| entry.distance <= reach) {
                    reach = found(entry, index);
                }
            });
            reach + slack
        });
        reach
    }
}

/// A line along the axes of a ground, as its triangles are asked about it.
pub(crate) struct Seen {
    /// From a hair over the ground, if it begins on it.
    line: Line,
    /// How much nearer to what it meets it begins, along itself, than from there.
    nearer: f64,
    on: Option<On>,
    sight: Sheared,
    /// By how much larger the boxes are taken, so that no rounding leaves out a triangle that it enters.
    rounded: f64,
}

impl Seen {
    /// Where it enters this triangle, however far.
    #[inline]
    pub fn enter(&self, corners: &Corners) -> Option<Entry> {
        let (distance, at) = self.sight.enter(corners)?;
        let distance = if self.on.as_ref().is_some_and(|on| on.is_on(corners)) {
            0.0
        } else if distance < 0.0 {
            return None;
        } else {
            (distance + self.nearer).max(0.0)
        };
        Some(Entry {
            distance,
            at,
            normal: Some(across(corners)),
        })
    }
}

/// Where a line begins that begins on a ground.
struct On {
    /// The nearest place of the ground.
    nearest: DVec3,
    /// That place, a hair over the ground.
    lifted: DVec3,
}

impl On {
    /// Whether it is on this triangle, and over it.
    fn is_on(&self, corners: &Corners) -> bool {
        across(corners).dot(self.lifted - self.nearest) > 0.0
            && nearest_on(corners, self.nearest).distance(self.nearest) <= 2.0 * LIFTED
    }
}

/// A triangle near where a line begins.
#[derive(Clone, Copy)]
struct Near {
    /// Its nearest place.
    place: DVec3,
    /// How far that is.
    away: f64,
    normal: DVec3,
    /// How much of what is around that place is the triangle's: the angle between its sides at a corner of it, half a turn elsewhere.
    angle: f64,
}

/// Whether what is there is on the ground, or under it by less than [`UNDER`]; nothing if it is over it, or away.
///
/// It is told by the nearest place, for all that has it: were each triangle to say by its own plane whether a ray begins on it, one that begins near a side would be too
/// deep for the one that it crosses, and beside the one that it is on.
fn begins_on(built: &Built, from: DVec3, direction: DVec3) -> Option<On> {
    let mut near = Vec::new();
    let mut least = UNDER;
    let around = Bounds {
        min: from,
        max: from,
    };
    built.tree().overlapping(&around.grown(UNDER), |held| {
        built.each_in(held, |_, corners| {
            let place = nearest_on(&corners, from);
            let away = place.distance(from);
            if away <= least + 2.0 * LIFTED {
                least = least.min(away);
                near.push(Near {
                    place,
                    away,
                    normal: across(&corners).normalize(),
                    angle: angle_at(&corners, place),
                });
            }
        });
    });
    near.retain(|one| one.away <= least + 2.0 * LIFTED);
    // By what they are, not in the order of the tree.
    near.sort_unstable_by(|one, other| {
        let numbers = |one: &Near| {
            let (place, normal) = (one.place, one.normal);
            [
                one.away, normal.x, normal.y, normal.z, place.x, place.y, place.z,
            ]
        };
        first_unlike(&numbers(one), &numbers(other))
    });
    let first = near.first()?;
    if least > LIFTED {
        // Of those that have the nearest place, on a side or at a corner, each tells by its angle on which side of them all it is (J. A. Bærentzen and H. Aanæs, "Signed
        // Distance Computation Using the Angle Weighted Pseudonormal", 2005). A sheet of two sides has no under.
        let (mut height, mut normal, mut all) = (0.0, DVec3::ZERO, 0.0);
        for one in near
            .iter()
            .filter(|one| one.place.distance(first.place) <= SAME)
        {
            height += one.angle * one.normal.dot(from - one.place);
            normal += one.angle * one.normal;
            all += one.angle;
        }
        if height > -BESIDE * least * normal.length().max(NO_WAY * all) {
            return None;
        }
    }
    // Nothing goes away from both sides of a sheet: what begins on one is on the side that it goes to.
    let normals = near.iter().map(|one| one.normal);
    let up = out_of(normals.clone())
        .or_else(|| out_of(normals.filter(|normal| normal.dot(direction) >= 0.0)))
        .unwrap_or(first.normal);
    Some(On {
        nearest: first.place,
        lifted: first.place + up * LIFTED,
    })
}

/// The angle of a triangle at this place of it, in radians: half a turn if that is not one of its corners.
fn angle_at(corners: &Corners, place: DVec3) -> f64 {
    let corners = corners.map(Vec3::as_dvec3);
    let at = (0..3).find(|&rank| corners[rank].distance(place) <= SAME);
    at.map_or(std::f64::consts::PI, |at| {
        let [one, other] = [1, 2].map(|next| (corners[(at + next) % 3] - corners[at]).normalize());
        acos(one.dot(other).clamp(-1.0, 1.0))
    })
}

/// A direction that goes away from all of these sides at once, whose own directions are given, if there is one.
///
/// From a corner where many triangles meet a cliff of one, the sum of theirs may go into the cliff. That from 0 to the nearest place of the shape around their ends goes away
/// from the one that it goes the least away from as fast as can be; a few steps towards it are enough (E. G. Gilbert, "An Iterative Procedure for Computing the Minimum of a
/// Quadratic Form on a Convex Set", 1966).
fn out_of(sides: impl Iterator<Item = DVec3> + Clone) -> Option<DVec3> {
    const STEPS: usize = 1024;
    let mut up = sides.clone().next()?;
    for _ in 0..STEPS {
        let least = |one: &DVec3, other: &DVec3| one.dot(up).total_cmp(&other.dot(up));
        let worst = sides.clone().min_by(least)?;
        let towards = worst - up;
        if worst.dot(up) >= 0.5 * up.length_squared() {
            break;
        }
        let share = -up.dot(towards) / towards.length_squared();
        up += towards * share.min(1.0);
    }
    (up.length() > NO_WAY).then(|| up.normalize())
}

/// The length under which what [`out_of`] finds is but what was rounded.
const NO_WAY: f64 = 1e-6;

/// How far from each other, in metres, two places are that are the same but for their roundings: some thousand kilometres from the origin of the triangles.
const SAME: f64 = 1e-9;

/// The place of a triangle that is the nearest to another place (Christer Ericson, "Real-Time Collision Detection", 2005).
fn nearest_on(corners: &Corners, place: DVec3) -> DVec3 {
    let [a, b, c] = corners.map(|corner| corner.as_dvec3() - place);
    let normal = (b - a).cross(c - a);
    // Whether it is in, seen across each side: by the sides as seen from the place, which loses less than by their lengths when the triangle is long and narrow.
    let is_in = |one: DVec3, other: DVec3| one.cross(other).dot(normal) >= 0.0;
    if is_in(a, b) && is_in(b, c) && is_in(c, a) {
        return place + normal * (normal.dot(a) / normal.length_squared());
    }
    let on_side = |one: DVec3, other: DVec3| {
        let along = other - one;
        one + along * (-one.dot(along) / along.length_squared()).clamp(0.0, 1.0)
    };
    let nearer = |one: DVec3, other: DVec3| {
        if other.length_squared() < one.length_squared() {
            other
        } else {
            one
        }
    };
    place + nearer(nearer(on_side(a, b), on_side(b, c)), on_side(c, a))
}

/// A line as triangles are seen from it: from where it begins, along the axis on which it goes the most, the two others slanted so that it stays at 0 of each.
struct Sheared {
    from: DVec3,
    /// The two axes across, then the one along: in the order in which what turns against the hands of a clock still does.
    axes: [usize; 3],
    /// How far aside the line goes along the first two for each metre along the third.
    slants: [f64; 2],
    /// How far it goes for each metre along the third.
    per_metre: f64,
}

/// A corner seen from a line: aside from it, along the two axes, and how far along it.
#[derive(Clone, Copy)]
struct Corner {
    aside: [f64; 2],
    along: f64,
}

impl Sheared {
    fn new(from: DVec3, direction: DVec3) -> Self {
        let along = direction.abs().max_position();
        let (mut one, mut two) = ((along + 1) % 3, (along + 2) % 3);
        // A triangle is entered where it is seen turning against the hands of a clock from the line's beginning.
        if direction[along] > 0.0 {
            (one, two) = (two, one);
        }
        let per_metre = 1.0 / direction[along];
        Self {
            from,
            axes: [one, two, along],
            slants: [direction[one] * per_metre, direction[two] * per_metre],
            per_metre,
        }
    }

    #[inline]
    fn see(&self, corner: Vec3) -> Corner {
        let away = corner.as_dvec3() - self.from;
        let [one, two, along] = self.axes.map(|axis| away[axis]);
        Corner {
            aside: [one - self.slants[0] * along, two - self.slants[1] * along],
            along: along * self.per_metre,
        }
    }

    /// How far the line goes before it enters a triangle, and where; below zero, that is before it begins. What passes right through a side or a corner enters all that share it.
    #[inline]
    fn enter(&self, corners: &Corners) -> Option<(f64, DVec3)> {
        let [a, b, c] = corners.map(|corner| self.see(corner));
        let shares = [
            turn(b.aside, c.aside),
            turn(c.aside, a.aside),
            turn(a.aside, b.aside),
        ];
        let [u, v, w] = shares;
        if u < 0.0 || v < 0.0 || w < 0.0 {
            return None;
        }
        let all = u + v + w;
        if all <= 0.0 {
            // Seen edge on: it hides nothing.
            return None;
        }
        let [u, v, w] = shares.map(|share| share / all);
        let least = a.along.min(b.along).min(c.along);
        let most = a.along.max(b.along).max(c.along);
        let distance = (u * a.along + v * b.along + w * c.along).clamp(least, most);
        let [a, b, c] = corners.map(Vec3::as_dvec3);
        Some((distance, a * u + b * v + c * w))
    }
}

/// Above zero if one turns against the hands of a clock from the first place to the second, around 0; below, if with them; 0 if it is in line with both. Its sign has no
/// rounding: a side seen the other way round has the other, always.
#[inline]
fn turn(one: [f64; 2], two: [f64; 2]) -> f64 {
    let (first, second) = (one[0] * two[1], one[1] * two[0]);
    let turn = first - second;
    if turn.abs() > (first.abs() + second.abs()) * f64::EPSILON {
        return turn;
    }
    // The two are so near that their difference is exact; what each rounded away is told exactly too (T. J. Dekker, "A Floating-Point Technique for Extending the
    // Available Precision", 1971).
    let (rest, others) = (
        one[0].mul_add(two[1], -first),
        one[1].mul_add(two[0], -second),
    );
    let (rest, least) = sum(rest, -others);
    let (all, more) = sum(turn, rest);
    all + (more + least)
}

/// The sum of two numbers, and what it rounds away (D. E. Knuth, "The Art of Computer Programming", volume 2).
fn sum(one: f64, two: f64) -> (f64, f64) {
    let sum = one + two;
    let taken = sum - one;
    (sum, (one - (sum - taken)) + (two - taken))
}
