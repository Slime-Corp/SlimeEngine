//! Grounds: triangles laid in a world, and where a line enters them.
//!
//! A line is brought once into the axes of the ground, where the corners are to the bit those that were given, and is asked about each triangle there. No line passes between
//! two that share a side: the corners are first seen from the line, each alone and the same way for every triangle that has it, on a plane that the line crosses at 0; which side
//! of 0 a side passes is then told without a rounding (S. Woop, C. Benthin and I. Wald, "Watertight Ray/Triangle Intersection", 2013, whose doubtful cases are worked out
//! again in more digits; here, exactly).

use slime_math::{DMat3, DVec3, Quat, Vec3};

use crate::body::{Refused, Surface, checked_pose};
use crate::bounds::{Bounds, Through};
use crate::layers::Layers;
use crate::ray::{Entry, Line, ON_SURFACE};
use crate::triangles::{Built, Corners, Triangles, across};

/// What never moves and is made of [`Triangles`]: a hill, a road, a cave. Beside [`Wall`](crate::Wall)s, in [`Walls`](crate::Walls).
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

    /// Calls `found` with where the line enters each triangle within `reach`, whose boxes are taken larger by `margin`. It gives how far is still to be looked at, as
    /// for [`Tree::along`](crate::bounds::Tree::along), whose answer it gives.
    pub fn along(
        &self,
        line: &Line,
        margin: f64,
        reach: f64,
        mut found: impl FnMut(Entry, u32) -> f64,
    ) -> f64 {
        let own = self.axes.transpose();
        let mut from = own * (line.from - self.position);
        let direction = own * line.direction;
        let built = self.built();
        let begins = begins_on(built, from);
        if let Some(on) = &begins {
            from = on.lifted;
        }
        let sight = Sheared::new(from, direction);
        let through = Through::new(from, direction, margin);
        let mut reach = reach;
        built.tree().along(&through, reach, |held| {
            built.each_in(held, |index, corners| {
                let Some((distance, at)) = sight.enter(&corners, reach) else {
                    return;
                };
                let at_once = begins.as_ref().is_some_and(|on| on.is_on(&corners));
                let entry = Entry {
                    distance: if at_once { 0.0 } else { distance },
                    at,
                    normal: Some(across(&corners)),
                };
                reach = found(entry, index);
            });
            reach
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
    /// Whether it is on this triangle.
    fn is_on(&self, corners: &Corners) -> bool {
        nearest_on(corners, self.nearest).distance(self.nearest) <= 2.0 * LIFTED
    }
}

/// Whether what is there is on the ground, or under it by less than [`UNDER`]; nothing if it is over it, or away.
///
/// It is told by the nearest place, for all that has it: were each triangle to say by its own plane whether a ray begins on it, one that begins near a side would be too
/// deep for the one that it crosses, and beside the one that it is on.
fn begins_on(built: &Built, from: DVec3) -> Option<On> {
    // Each near triangle by its nearest place, how far that is, and its direction.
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
                near.push((place, away, across(&corners).normalize()));
            }
        });
    });
    // Of those that have the nearest place, a side or a corner, the one whose plane is the farthest tells on which side of them all it is.
    let nearest = near.iter().filter(|(_, away, _)| *away <= least + ROUNDED);
    let over = |&(place, _, normal): &(DVec3, f64, DVec3)| normal.dot(from - place);
    let told = nearest.reduce(|one, other| {
        if over(other).abs() > over(one).abs() {
            other
        } else {
            one
        }
    })?;
    let height = over(told);
    if height > LIFTED || (least > ON_SURFACE && height > -BESIDE * least) {
        return None;
    }
    let up = near
        .iter()
        .filter(|(_, away, _)| *away <= least + 2.0 * LIFTED);
    let up = out_of(up.map(|(_, _, normal)| *normal), told.2);
    Some(On {
        nearest: told.0,
        lifted: told.0 + up * LIFTED,
    })
}

/// A direction that goes away from all of these sides at once, whose own directions are given, if there is one; else `otherwise`.
///
/// From a corner where many triangles meet a cliff of one, the sum of theirs may go into the cliff. That from 0 to the nearest place of the shape around their ends goes away
/// from the one that it goes the least away from as fast as can be; a few steps towards it are enough (E. G. Gilbert, "An Iterative Procedure for Computing the Minimum of a
/// Quadratic Form on a Convex Set", 1966).
fn out_of(sides: impl Iterator<Item = DVec3> + Clone, otherwise: DVec3) -> DVec3 {
    const STEPS: usize = 64;
    let mut up = otherwise;
    for _ in 0..STEPS {
        let least = |one: &DVec3, other: &DVec3| one.dot(up).total_cmp(&other.dot(up));
        let Some(worst) = sides.clone().min_by(least) else {
            break;
        };
        let (reached, towards) = (up.length_squared(), worst - up);
        if worst.dot(up) >= 0.5 * reached {
            break;
        }
        let share = -up.dot(towards) / towards.length_squared();
        up += towards * share.min(1.0);
    }
    up.normalize_or(otherwise)
}

/// How far from each other, in metres, two places are that are the same but for their roundings: some thousand kilometres from the origin of the triangles.
const ROUNDED: f64 = 1e-9;

/// The place of a triangle that is the nearest to another place (Christer Ericson, "Real-Time Collision Detection", 2005).
fn nearest_on(corners: &Corners, place: DVec3) -> DVec3 {
    let [a, b, c] = corners.map(Vec3::as_dvec3);
    let (ab, ac) = (b - a, c - a);
    let to = place - a;
    let (d1, d2) = (ab.dot(to), ac.dot(to));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let to = place - b;
    let (d3, d4) = (ab.dot(to), ac.dot(to));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let to = place - c;
    let (d5, d6) = (ab.dot(to), ac.dot(to));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    let (e, f) = (d4 - d3, d5 - d6);
    if va <= 0.0 && e >= 0.0 && f >= 0.0 {
        return b + (c - b) * (e / (e + f));
    }
    let all = va + vb + vc;
    a + ab * (vb / all) + ac * (vc / all)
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

    /// How far the line goes before it enters a triangle, and where, if that is within `reach`. What passes right through a side or a corner enters all that share it.
    #[inline]
    fn enter(&self, corners: &Corners, reach: f64) -> Option<(f64, DVec3)> {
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
        if !(0.0..=reach).contains(&distance) {
            return None;
        }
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
