//! Where a line enters a shape.
//!
//! All is in `f64`, and worked out near the shape: the line is first brought to where it passes the nearest to the shape's centre, so that a ray
//! that comes from ten million kilometres away loses no more than the grid of the positions does (E. Haines and others, "Precision Improvements for
//! Ray/Sphere Intersection", Ray Tracing Gems, 2019).

use slime_math::{DMat3, DVec3, Vec3};

use crate::body::{Refused, checked_place, checked_way};
use crate::collide::Whole;
use crate::hull::Solid;

/// A line that has a beginning and an end, along which a [`Sight`](crate::Sight) is asked what it meets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// Where it begins, in metres, at most 10¹² along each axis.
    pub from: DVec3,
    /// How far it goes, and which way: it ends at `from + way`. In metres, at most 10¹² along each axis, and not of zeros, which go nowhere.
    pub way: DVec3,
}

/// How deep under a surface, in metres, a ray that begins there still begins on it; a box that it then goes no deeper into is not met. More than what the
/// grid of the positions and an `f64` round away at ten million kilometres from the origin. Without it, a ray that goes on from where another ended would meet
/// the same surface or not, by chance.
pub(crate) const ON_SURFACE: f64 = 1e-5;

/// By how much of its size a shape may go past what its rotation, in `f32`, says of it.
pub(crate) const TURNED: f64 = 4e-6;

/// A [`Ray`] that is well made.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    pub from: DVec3,
    /// Of length one.
    pub direction: DVec3,
    pub length: f64,
}

impl Line {
    /// How far, in metres, the roundings of an `f64` may put it aside from where it is: some thirty of them, of the farthest place at stake.
    pub fn rounded(&self) -> f64 {
        const ROUNDED: f64 = 1.0 / (1_u64 << 48) as f64;
        (self.from.abs().max_element() + self.length) * ROUNDED
    }
}

/// Where a line enters a shape, or a triangle.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Entry {
    /// From where the line begins.
    pub distance: f64,
    /// From the centre of the shape, along the world's axes; from the origin of the triangle, along its ground's.
    pub at: DVec3,
    /// Out of the shape and along its own axes, of any length; nothing if the line begins inside. [`outward`](Self::outward) gives it along the world's.
    pub normal: Option<DVec3>,
}

impl Entry {
    /// The direction of the surface that the line entered, of what has these axes: out of it, along the world's axes, of length one; nothing if the line begins inside.
    /// Apart, since most of the shapes that a line enters are behind another that is then answered.
    pub fn outward(&self, axes: &DMat3) -> Option<Vec3> {
        self.normal
            .map(|normal| (*axes * normal).as_vec3().normalize())
    }
}

impl Ray {
    /// This ray as a line, or why it is refused.
    pub(crate) fn checked(&self) -> Result<Line, Refused> {
        checked_place(self.from)?;
        let (direction, length) = checked_way(self.way)?;
        Ok(Line {
            from: self.from,
            direction,
            length,
        })
    }
}

/// How a line begins, seen from a shape that it is near to.
enum Start {
    /// It goes away from the shape, and never meets it.
    Leaves,
    /// It begins on its surface and goes in, where the surface looks this way.
    On(DVec3),
    Inside,
    Outside,
}

impl Line {
    /// Where it enters this shape, for whose centre it begins at `from`; nothing if it does not, or only past its end.
    ///
    /// The surface is the shape's own: to touch it is to meet it, but for what begins there and does not go in.
    pub fn enter(&self, whole: Whole, from: DVec3) -> Option<Entry> {
        let Whole {
            turned: shape,
            solid,
        } = whole;
        let farthest = shape.farthest() * (1.0 + TURNED);
        let nearest = -from.dot(self.direction);
        let near = from + self.direction * nearest;
        if near.length_squared() > farthest * farthest
            || nearest < -farthest
            || nearest > self.length + farthest
        {
            return None;
        }
        // Along the shape's own axes.
        let own = shape.axes.as_dmat3().transpose();
        let direction = own * self.direction;
        let beside = farthest + 2.0 * ON_SURFACE;
        if from.length_squared() <= beside * beside {
            let (half, radius) = (shape.half_size.as_dvec3(), f64::from(shape.radius));
            let start = own * from;
            let start = if let Some(solid) = solid {
                start_at_hull(solid, start, direction)
            } else if radius == 0.0 {
                start_at_box(half, start, direction)
            } else {
                start_at_round(half.y, radius, start, direction)
            };
            let normal = match start {
                Start::Leaves => return None,
                Start::On(normal) => Some(normal),
                Start::Inside => None,
                Start::Outside => {
                    return self.come_in(whole, near, nearest, own * near, direction);
                }
            };
            return Some(Entry {
                distance: 0.0,
                at: from,
                normal,
            });
        }
        self.come_in(whole, near, nearest, own * near, direction)
    }

    /// As [`enter`](Self::enter), for a line that begins outside. It is at `near`, the nearest to the centre, once it went by `nearest`; `seen` is
    /// this place and `direction` where it goes, along the shape's own axes.
    #[inline]
    fn come_in(
        &self,
        Whole {
            turned: shape,
            solid,
        }: Whole,
        near: DVec3,
        nearest: f64,
        seen: DVec3,
        direction: DVec3,
    ) -> Option<Entry> {
        let (half, radius) = (shape.half_size.as_dvec3(), f64::from(shape.radius));
        let (past, normal) = if let Some(solid) = solid {
            into_hull(solid, seen, direction)?
        } else if radius == 0.0 {
            into_box(half, seen, direction)?
        } else {
            into_round(half.y, radius, seen, direction)?
        };
        let distance = nearest + past;
        // One that begins outside a shape without a hollow, and is not near it, has it behind for as long as the line would enter before its beginning.
        // Near it, `start_at_box` and the others told: what is below zero here is a rounding.
        if distance > self.length || distance < -ON_SURFACE {
            return None;
        }
        Some(Entry {
            distance: distance.max(0.0),
            at: near + self.direction * past,
            normal: Some(normal),
        })
    }
}

/// How a line that goes in this direction begins there, for a box.
fn start_at_box(half: DVec3, start: DVec3, direction: DVec3) -> Start {
    let away = start - start.clamp(-half, half);
    if away != DVec3::ZERO {
        // From the nearest point of the box to the line's beginning: the whole box is on the other side of the plane across it.
        return if away.dot(direction) >= 0.0 {
            Start::Leaves
        } else {
            Start::Outside
        };
    }
    // Inside, or on one face, or on two or three where they meet. It may leave by one and go in by another, for metres: a floor is cut in tiles, and a ray
    // begins near where two meet. It goes in if it is then deeper than what still counts as the surface.
    let side = start.map(|along| 1.0_f64.copysign(along));
    let (depth, inward) = (half - start.abs(), -(direction * side));
    let mut leaves = f64::INFINITY;
    for axis in 0..3 {
        if inward[axis] != 0.0 {
            let left = if inward[axis] < 0.0 {
                depth[axis]
            } else {
                2.0 * half[axis] - depth[axis]
            };
            leaves = leaves.min(left / inward[axis].abs());
        }
    }
    // Of several, the face that it heads into the most: how deep it is under each is no more than rounding.
    let (mut inside, mut most, mut into) = (true, 0.0, None);
    for axis in 0..3 {
        if depth[axis] > ON_SURFACE {
            continue;
        }
        inside = false;
        if inward[axis] > most && depth[axis] + inward[axis] * leaves > ON_SURFACE {
            let mut normal = DVec3::ZERO;
            normal[axis] = side[axis];
            (most, into) = (inward[axis], Some(normal));
        }
    }
    match into {
        _ if inside => Start::Inside,
        Some(normal) => Start::On(normal),
        None => Start::Leaves,
    }
}

/// As [`start_at_box`], for a hull, by the planes of its faces.
fn start_at_hull(solid: &Solid, start: DVec3, direction: DVec3) -> Start {
    let planes = || {
        solid.planes.iter().map(|&(normal, height)| {
            let depth = height - normal.dot(start);
            (normal, depth, -direction.dot(normal))
        })
    };
    let (mut is_out, mut leaves) = (false, f64::INFINITY);
    for (_, depth, inward) in planes() {
        if depth < 0.0 {
            if inward <= 0.0 {
                return Start::Leaves;
            }
            is_out = true;
        }
        if inward < 0.0 {
            leaves = leaves.min(depth / -inward);
        }
    }
    if is_out {
        return Start::Outside;
    }
    // Of several, the face that it heads into the most. It goes in if it is then deeper than what still counts as the surface.
    let (mut inside, mut most, mut into) = (true, 0.0, None);
    for (normal, depth, inward) in planes() {
        if depth > ON_SURFACE {
            continue;
        }
        inside = false;
        if inward > most && depth + inward * leaves > ON_SURFACE {
            (most, into) = (inward, Some(normal));
        }
    }
    match into {
        _ if inside => Start::Inside,
        Some(normal) => Start::On(normal),
        None => Start::Leaves,
    }
}

/// As [`start_at_box`], for all that is within `radius` of a segment along y, `half` long on each side.
fn start_at_round(half: f64, radius: f64, start: DVec3, direction: DVec3) -> Start {
    let away = start - DVec3::Y * start.y.clamp(-half, half);
    let depth = radius - away.length();
    if depth > ON_SURFACE {
        Start::Inside
    } else if away.dot(direction) >= 0.0 {
        Start::Leaves
    } else if depth >= 0.0 {
        Start::On(away)
    } else {
        Start::Outside
    }
}

/// How far past `near` a line that goes in this direction enters a box, before it or after, and the direction of the face.
///
/// The line is between the planes of two opposite faces from one distance to another: it is in the box while it is between those of the three pairs
/// (T. L. Kay and J. T. Kajiya, "Ray Tracing Complex Scenes", 1986).
fn into_box(half: DVec3, near: DVec3, direction: DVec3) -> Option<(f64, DVec3)> {
    let (mut enters, mut leaves) = (f64::NEG_INFINITY, f64::INFINITY);
    let mut normal = DVec3::ZERO;
    for axis in 0..3 {
        let along = direction[axis];
        if along == 0.0 {
            if near[axis].abs() > half[axis] {
                return None;
            }
            continue;
        }
        let side = -1.0_f64.copysign(along);
        let first = (side * half[axis] - near[axis]) / along;
        if first > enters {
            enters = first;
            normal = DVec3::ZERO;
            normal[axis] = side;
        }
        leaves = leaves.min((-side * half[axis] - near[axis]) / along);
    }
    (enters <= leaves).then_some((enters, normal))
}

/// As [`into_box`], for a hull, which is between no pairs of planes, but under them all (M. Cyrus and J. Beck, "Generalized two- and three-dimensional clipping", 1978).
fn into_hull(solid: &Solid, near: DVec3, direction: DVec3) -> Option<(f64, DVec3)> {
    let (mut enters, mut leaves) = (f64::NEG_INFINITY, f64::INFINITY);
    let mut into = DVec3::ZERO;
    for &(normal, height) in &solid.planes {
        let (left, along) = (height - normal.dot(near), normal.dot(direction));
        if along == 0.0 {
            if left < 0.0 {
                return None;
            }
        } else if along < 0.0 {
            if left / along > enters {
                (enters, into) = (left / along, normal);
            }
        } else {
            leaves = leaves.min(left / along);
        }
    }
    (enters <= leaves).then_some((enters, into))
}

/// As [`into_box`], for all that is within `radius` of a segment along y, `half` long on each side: a cylinder without an end, then the ball at the end that
/// the line passes, if it enters the cylinder beyond it.
fn into_round(half: f64, radius: f64, near: DVec3, direction: DVec3) -> Option<(f64, DVec3)> {
    let mut end = 0.0;
    if half > 0.0 {
        let across = |vector: DVec3| DVec3::new(vector.x, 0.0, vector.z);
        let (at, way) = (across(near), across(direction));
        if way.length_squared() > 0.0 {
            let past = into_ball(radius, at, way)?;
            let height = near.y + direction.y * past;
            if height.abs() <= half {
                return Some((past, at + way * past));
            }
            end = half.copysign(height);
        } else {
            // Along the rod: by the end that it comes to first.
            end = half.copysign(-direction.y);
        }
    }
    let at = near - DVec3::Y * end;
    let past = into_ball(radius, at, direction)?;
    Some((past, at + direction * past))
}

/// How far past `near` a line enters a ball around the origin, `way` being what it goes by in a metre. By where it passes the nearest to this ball, which may
/// be at the end of a long rod.
fn into_ball(radius: f64, near: DVec3, way: DVec3) -> Option<f64> {
    let square = way.length_squared();
    let nearest = -near.dot(way) / square;
    let left = radius * radius - (near + way * nearest).length_squared();
    (left >= 0.0).then(|| nearest - (left / square).sqrt())
}
