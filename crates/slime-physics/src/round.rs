//! Where a ball or a capsule touches another shape, or is about to.
//!
//! Its *core*, the centre of the one, the segment along the middle of the other, never touches anything until it is overlapped by a whole
//! radius: the direction along which two shapes push each other is that of the shortest way between their cores, which is known even as they
//! overlap. Only once the cores cross is it looked for as [between two boxes](crate::collide).
//!
//! All is in `f32`, around the centre of the first shape: no figure here depends on where in the world the two are.

use slime_math::Vec3;

use crate::collide::{PARALLEL, PREFERENCE, Point, STEP, Turned, Whole};

/// The sine of an angle, about a degree, below which a capsule lies along a face, an edge or another capsule: it then touches at two points,
/// or it would rock on one.
pub(crate) const ALONG: f32 = 0.02;

/// The share of the radius below which the way between two cores is too short to give a direction.
pub(crate) const CROSSED: f32 = 1e-3;

/// How many times at most the place where two shapes first touch is looked for nearer.
const TOUCHES: usize = 8;

/// How many times the part of the way where two shapes pass each other is halved.
const HALVINGS: usize = 16;

/// Where a round shape touches another, all along one direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Round {
    /// From the first shape to the second.
    pub normal: Vec3,
    /// From the centre of the first to that of the second as they touch, later in the step where they are still apart: a ball struck aside is struck where
    /// the other then is, not where it comes from.
    pub offset: Vec3,
    /// How far across the normal the points then are from the surface of `second`, if both are round and pass each other: the direction is that of where they are the
    /// nearest, and `offset` is not. It turns nothing by itself, but would count as a lever for a ball at the end of an arm.
    pub aside: Vec3,
    /// A ball touches at the first place. A capsule has one for each half of it, whatever the way that it rolls: what pressed a point at the last
    /// step is what is in the same place.
    pub points: [Option<Point>; 2],
}

/// Where `first` touches `second`, one of which is round at least: the points whose gap is at most `reach`. The centre of `second` is `offset`
/// from that of `first`, and `way` farther once the step is done, if nothing holds them.
pub(crate) fn round(
    first: Whole,
    second: Whole,
    offset: Vec3,
    way: Vec3,
    reach: f32,
) -> Option<Round> {
    let found = if second.turned.radius == 0.0 {
        on_flat(first.turned, second, offset, way, reach)
    } else if first.turned.radius == 0.0 {
        on_flat(second.turned, first, -offset, -way, reach).map(|round| Round {
            normal: -round.normal,
            offset: -round.offset,
            aside: Vec3::ZERO,
            points: round.points.map(|point| {
                point.map(|Point { at, gap }| Point {
                    at: at - round.offset,
                    gap,
                })
            }),
        })
    } else {
        on_round(first.turned, second.turned, offset, way, reach)
    }?;
    found.points.iter().any(Option::is_some).then_some(found)
}

/// The direction in which two shapes push each other during a step that takes them from one place to another: `facing` gives it at a share of
/// the way, and `gap` how far apart it says that they are at another share.
///
/// A contact holds each shape on its side of the plane across its direction. As seen from where it is, a ball that rolls to the next slab of its
/// floor has the slab's edge before it, and would jump over it; from where it goes, the slab is under it. So, for two shapes apart: the
/// direction from where they go, if the whole way is clear of its plane; or else that in which they first touch, as two balls of billiards do; or else, when
/// they pass each other, that of where they are the nearest, whose plane is clear of the whole way too. Each parts the two where the step begins.
///
/// Nothing if they are farther apart than `reach`, which the length of the way never passes.
pub(crate) fn foreseen<F: Copy>(
    facing: impl Fn(f32) -> F,
    gap: impl Fn(&F, f32) -> f32,
    is_face: impl Fn(&F) -> bool,
    radius: f32,
    way: f32,
    reach: f32,
) -> Option<F> {
    let here = facing(0.0);
    let apart = gap(&here, 0.0);
    if apart > reach {
        return None;
    }
    // What a face slides over without stopping, as between two boxes.
    let step = STEP.min(0.1 * radius);
    // What is still, or nearly, sees the same thing from both ends of its way.
    if apart <= -step || way <= 0.1 * step {
        return Some(here);
    }
    let there = facing(1.0);
    // Those that touch keep the direction that they have, or a ball that rolls over another would be pushed on.
    if (apart > 0.0 || is_face(&there)) && gap(&there, 0.0) > -step && gap(&there, 1.0) > -step {
        return Some(there);
    }
    if apart <= 0.0 {
        return Some(here);
    }
    // The gap along a straight way goes down, then up: Newton's method comes to its zero from before, and never passes it.
    let (mut share, mut now) = (0.0, here);
    for _ in 0..TOUCHES {
        let left = gap(&now, share);
        if left <= 0.1 * step {
            return Some(now);
        }
        let closing = left - gap(&now, share + 1.0);
        share += left / closing;
        // Not a number, or below zero, where they go away from each other.
        if !(0.0..=1.0).contains(&share) || closing <= 0.0 {
            return Some(beside(&facing, &gap));
        }
        now = facing(share);
    }
    Some(now)
}

/// As [`foreseen`], for two shapes that pass each other without touching: the direction where they are the nearest. They go along its plane there; before,
/// they come closer, and after, they part.
fn beside<F>(facing: impl Fn(f32) -> F, gap: impl Fn(&F, f32) -> f32) -> F {
    let (mut before, mut after) = (0.0, 1.0);
    for _ in 0..HALVINGS {
        let share = 0.5 * (before + after);
        let now = facing(share);
        if gap(&now, 1.0) < gap(&now, 0.0) {
            before = share;
        } else {
            after = share;
        }
    }
    facing(0.5 * (before + after))
}

/// At which share of the way two shapes touch, whose gap is `before` at its start and `after` at its end; 0 if they do already, or never will.
pub(crate) fn touching(before: f32, after: f32) -> f32 {
    if before > 0.0 && after < before {
        (before / (before - after)).min(1.0)
    } else {
        0.0
    }
}

/// Which end of a core along `half`, from −1 to 1, is the farthest along `towards`; `level` if both are as far.
pub(crate) fn end(half: Vec3, towards: Vec3, level: f32) -> f32 {
    let along = half.dot(towards);
    if along.abs() <= ALONG * half.length() {
        level
    } else {
        along.signum()
    }
}

/// The place, in [`Round::points`], of a point that is alone there.
pub(crate) fn half_of(along: f32) -> usize {
    usize::from(along > 0.0)
}

/// A core seen from the centre of a flat shape, along the axes of this one: a segment, or a point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Core {
    pub centre: Vec3,
    /// From the centre to an end.
    pub half: Vec3,
}

/// The direction in which a flat shape pushes a core.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Facing {
    /// Along the axes of the shape, out of it.
    pub normal: Vec3,
    /// Where on the core, from −1 to 1, it is pushed.
    pub along: f32,
}

/// What is flat and pushes a core: a box, or a hull. All is along its axes, and from its centre.
pub(crate) trait Pushes {
    /// How far it goes along a direction of length one.
    fn extent(&self, way: Vec3) -> f32;

    /// Whether a direction is right across one of its faces.
    fn is_face(&self, normal: Vec3) -> bool;

    /// How it pushes the core out, `radius` around it.
    fn facing(&self, core: &Core, radius: f32) -> Facing;

    /// The part of the core, from −1 to 1, that is over the face or along the edge that pushes it along `normal`, if it lies along it.
    fn lying(&self, core: &Core, normal: Vec3) -> Option<(f32, f32)>;
}

/// A box of this half-size.
struct Block(Vec3);

impl Pushes for Block {
    fn extent(&self, way: Vec3) -> f32 {
        way.abs().dot(self.0)
    }

    fn is_face(&self, normal: Vec3) -> bool {
        is_face(normal)
    }

    fn facing(&self, core: &Core, radius: f32) -> Facing {
        core.facing(self.0, radius)
    }

    fn lying(&self, core: &Core, normal: Vec3) -> Option<(f32, f32)> {
        core.lying(self.0, normal)
    }
}

/// Whether a direction along the axes of a box is right across one of its faces.
fn is_face(normal: Vec3) -> bool {
    normal.abs().max_element() == 1.0
}

impl Core {
    pub fn at(&self, along: f32) -> Vec3 {
        self.centre + self.half * along
    }

    /// Where on the core, from −1 to 1, it is the nearest to a box of this half-size; at one of the places, if there are several.
    ///
    /// The square of the distance goes down, then up: its slope is a line between the six places where the core crosses the planes of the box's
    /// faces. Those on each side of the place where the slope is zero are found, then the place itself.
    fn nearest(&self, size: Vec3) -> f32 {
        let slope = |along: f32| {
            let at = self.at(along);
            (at - at.clamp(-size, size)).dot(self.half)
        };
        let (mut low, mut high) = ((-1.0, slope(-1.0)), (1.0, slope(1.0)));
        if low.1 >= 0.0 {
            return low.0;
        }
        if high.1 <= 0.0 {
            return high.0;
        }
        for axis in 0..3 {
            for face in [-size[axis], size[axis]] {
                let along = (face - self.centre[axis]) / self.half[axis];
                // Not one for a core that goes along the face.
                if along > low.0 && along < high.0 {
                    let slope = slope(along);
                    if slope < 0.0 {
                        low = (along, slope);
                    } else {
                        high = (along, slope);
                    }
                }
            }
        }
        low.0 + (high.0 - low.0) * (low.1 / (low.1 - high.1))
    }

    /// How a box of this half-size pushes the core out, `radius` around it.
    fn facing(&self, size: Vec3, radius: f32) -> Facing {
        let along = self.nearest(size);
        let at = self.at(along);
        let apart = at - at.clamp(-size, size);
        let distance = apart.length();
        if distance <= CROSSED * radius {
            return self.crossing(size);
        }
        let normal = apart / distance;
        let axis = normal.abs().max_position();
        let mut face = [0.0; 3];
        face[axis] = normal[axis].signum();
        let face = Vec3::from_array(face);
        // A capsule that lies on a face, one end out of it, leans on the edge by a hair at one step and not at the next.
        let lies = self.half != Vec3::ZERO
            && normal.cross(face).length_squared() < ALONG * ALONG
            && self.half.dot(face).abs() < ALONG * self.half.length();
        Facing {
            normal: if lies { face } else { normal },
            along,
        }
    }

    /// As [`facing`](Self::facing), for a core that enters the box: the direction in which it is the least deep, across a face, or across an
    /// edge and the core.
    fn crossing(&self, size: Vec3) -> Facing {
        let gaps = self.centre.abs() - size - self.half.abs();
        let axis = gaps.max_position();
        let mut normal = [0.0; 3];
        normal[axis] = if self.centre[axis] < 0.0 { -1.0 } else { 1.0 };
        let normal = Vec3::from_array(normal);
        let mut best = Facing {
            normal,
            along: end(self.half, -normal, 0.0),
        };
        let mut widest = gaps[axis] + PREFERENCE;
        for edge in [Vec3::X, Vec3::Y, Vec3::Z] {
            let across = edge.cross(self.half);
            let length = across.length();
            if length <= PARALLEL * self.half.length() {
                continue;
            }
            let normal = across / length;
            let normal = if normal.dot(self.centre) < 0.0 {
                -normal
            } else {
                normal
            };
            let gap = normal.dot(self.centre) - normal.abs().dot(size);
            if gap > widest {
                widest = gap;
                // Where the core passes the nearest to the edge that looks that way, both seen along the edge.
                let seen = self.half - edge * self.half.dot(edge);
                let corner = normal.map(f32::signum) * size;
                let along = (corner - self.centre).dot(seen) / seen.length_squared();
                best = Facing {
                    normal,
                    along: along.clamp(-1.0, 1.0),
                };
            }
        }
        best
    }

    /// The part of the core, from −1 to 1, that is over the face or along the edge that pushes it, if it lies along it.
    fn lying(&self, size: Vec3, normal: Vec3) -> Option<(f32, f32)> {
        if self.half == Vec3::ZERO {
            return None;
        }
        let (across, along) = (normal.abs().max_position(), self.half.abs().max_position());
        let mut edge = Vec3::ZERO;
        edge[along] = 1.0;
        let is_along_edge = normal[along].abs() < ALONG
            && self.half.cross(edge).length_squared() < ALONG * ALONG * self.half.length_squared();
        // Over a face, it is cut by the four sides; along an edge, by the two ends of the edge.
        let is_cut_by = |axis: usize| {
            if is_face(normal) {
                axis != across
            } else {
                is_along_edge && axis == along
            }
        };
        if !(0..3).any(is_cut_by) {
            return None;
        }
        let (mut low, mut high) = (-1.0_f32, 1.0_f32);
        for axis in (0..3).filter(|&axis| is_cut_by(axis)) {
            let (centre, half, size) = (self.centre[axis], self.half[axis], size[axis]);
            if half == 0.0 {
                if centre.abs() > size {
                    return None;
                }
                continue;
            }
            let (one, other) = ((-size - centre) / half, (size - centre) / half);
            let (first, last) = if one < other {
                (one, other)
            } else {
                (other, one)
            };
            low = if first > low { first } else { low };
            high = if last < high { last } else { high };
        }
        (low <= high).then_some((low, high))
    }
}

/// Where a round shape touches a flat one, whose centre is `offset` from its own.
fn on_flat(shape: &Turned, other: Whole, offset: Vec3, way: Vec3, reach: f32) -> Option<Round> {
    match other.solid {
        Some(solid) => on(shape, other.turned, solid, offset, way, reach),
        None => {
            let block = Block(other.turned.half_size);
            on(shape, other.turned, &block, offset, way, reach)
        }
    }
}

/// As [`on_flat`], for one that is turned as `other` and pushes so.
fn on<P: Pushes>(
    shape: &Turned,
    other: &Turned,
    pushes: &P,
    offset: Vec3,
    way: Vec3,
    reach: f32,
) -> Option<Round> {
    let radius = shape.radius;
    let half = shape.axes.y_axis * shape.half_size.y;
    let to_box = other.axes.transpose();
    let core = Core {
        centre: -(to_box * offset),
        half: to_box * half,
    };
    let way_seen = -(to_box * way);
    let moved = |share: f32| Core {
        centre: core.centre + way_seen * share,
        ..core
    };
    let gap_of = |facing: &Facing, share: f32| {
        let (normal, core) = (facing.normal, moved(share));
        let nearest = normal.dot(core.centre) - normal.dot(core.half).abs();
        nearest - pushes.extent(normal) - radius
    };
    let facing = foreseen(
        |share| pushes.facing(&moved(share), radius),
        gap_of,
        |facing| pushes.is_face(facing.normal),
        radius,
        way.length(),
        reach,
    )?;
    let normal = other.axes * facing.normal;
    let share = touching(gap_of(&facing, 0.0), gap_of(&facing, 1.0));
    let touch = moved(share);
    let mut points = [None; 2];
    let extent = pushes.extent(facing.normal);
    let mut add = |place: usize, along: f32| {
        let gap_from = |core: &Core| facing.normal.dot(core.at(along)) - extent - radius;
        let gap = gap_from(&core);
        points[place] = (gap <= reach).then(|| Point {
            at: half * along - normal * (radius + 0.5 * gap_from(&touch)),
            gap,
        });
    };
    if let Some((low, high)) = pushes.lying(&touch, facing.normal) {
        add(0, low);
        add(1, high);
    } else {
        let along = end(core.half, -facing.normal, facing.along);
        add(if shape.is_ball() { 0 } else { half_of(along) }, along);
    }
    Some(Round {
        normal: -normal,
        offset: offset + way * share,
        aside: Vec3::ZERO,
        points,
    })
}

/// Where the cores along `a` and `b`, from the first to the second of which is `offset`, are the nearest: on each, from −1 to 1.
pub(crate) fn nearest(a: Vec3, b: Vec3, offset: Vec3) -> (f32, f32) {
    let (aa, bb, ab) = (a.dot(a), b.dot(b), a.dot(b));
    let (on_a, on_b) = (a.dot(offset), b.dot(offset));
    let of_a = |t: f32| {
        if aa > 0.0 {
            ((on_a + t * ab) / aa).clamp(-1.0, 1.0)
        } else {
            0.0
        }
    };
    if bb == 0.0 {
        return (of_a(0.0), 0.0);
    }
    // The nearest points of the two lines; then the ends, where they are past them (Christer Ericson, "Real-Time Collision Detection", 2005).
    let square_sine = aa * bb - ab * ab;
    let s = if square_sine > PARALLEL * PARALLEL * aa * bb {
        ((on_a * bb - on_b * ab) / square_sine).clamp(-1.0, 1.0)
    } else {
        of_a(0.0)
    };
    let t = ((s * ab - on_b) / bb).clamp(-1.0, 1.0);
    (of_a(t), t)
}

/// Where two round shapes touch.
fn on_round(first: &Turned, second: &Turned, offset: Vec3, way: Vec3, reach: f32) -> Option<Round> {
    let (a, b) = (
        first.axes.y_axis * first.half_size.y,
        second.axes.y_axis * second.half_size.y,
    );
    let radii = first.radius + second.radius;
    // The direction from the first to the second, and where on each it goes from.
    let facing = |offset: Vec3| {
        let (s, t) = nearest(a, b, offset);
        let apart = offset + b * t - a * s;
        let distance = apart.length();
        if distance > CROSSED * radii {
            return (apart / distance, s, t);
        }
        // The cores cross: across both, or across one if they go the same way, whose product is but what rounding left, or if it is alone.
        let long = if a == Vec3::ZERO { b } else { a };
        let across = a.cross(b);
        let least = PARALLEL * PARALLEL * a.length_squared() * b.length_squared();
        let across = if across.length_squared() > least {
            across.normalize()
        } else {
            let along = long.try_normalize();
            along.map_or(Vec3::Y, |along| along.any_orthonormal_vector())
        };
        let normal = if across.dot(offset) < 0.0 {
            -across
        } else {
            across
        };
        (normal, s, t)
    };
    let gap_of = |&(normal, ..): &(Vec3, f32, f32), share: f32| {
        normal.dot(offset + way * share) - normal.dot(a).abs() - normal.dot(b).abs() - radii
    };
    let least = if first.radius < second.radius {
        first.radius
    } else {
        second.radius
    };
    let (normal, s, t) = foreseen(
        |share| facing(offset + way * share),
        gap_of,
        |_| false,
        least,
        way.length(),
        reach,
    )?;
    let towards = &(normal, s, t);
    let share = touching(gap_of(towards, 0.0), gap_of(towards, 1.0));
    let touch = offset + way * share;
    let mut points = [None; 2];
    let mut add = |place: usize, s: f32, t: f32| {
        let gap_from = |offset: Vec3| normal.dot(offset + b * t - a * s) - radii;
        let gap = gap_from(offset);
        points[place] = (gap <= reach).then(|| Point {
            at: a * s + normal * (first.radius + 0.5 * gap_from(touch)),
            gap,
        });
    };
    if let Some((low, high)) = alongside(a, b, touch) {
        let across = |s: f32| ((s * a - touch).dot(b) / b.length_squared()).clamp(-1.0, 1.0);
        add(0, low, across(low));
        add(1, high, across(high));
    } else {
        let (s, t) = (end(a, normal, s), end(b, -normal, t));
        let ball = first.is_ball() || second.is_ball();
        add(if ball { 0 } else { half_of(s) }, s, t);
    }
    let apart = touch + b * t - a * s;
    Some(Round {
        normal,
        offset: touch,
        aside: normal * normal.dot(apart) - apart,
        points,
    })
}

/// The part of the core along `a`, from −1 to 1, beside which that along `b` lies, if they lie along each other.
fn alongside(a: Vec3, b: Vec3, offset: Vec3) -> Option<(f32, f32)> {
    let (aa, bb) = (a.dot(a), b.dot(b));
    if aa == 0.0 || bb == 0.0 || a.cross(b).length_squared() > ALONG * ALONG * aa * bb {
        return None;
    }
    let (middle, half) = (a.dot(offset) / aa, (a.dot(b) / aa).abs());
    let low = (middle - half).clamp(-1.0, 1.0);
    let high = (middle + half).clamp(-1.0, 1.0);
    (low < high).then_some((low, high))
}

#[cfg(test)]
mod tests {
    use slime_math::{DVec3, Mat3, Quat};

    use super::*;
    use crate::shape::Shape;

    fn whole(turned: &Turned) -> Whole<'_> {
        Whole {
            turned,
            solid: None,
        }
    }

    /// Numbers in no order, always the same.
    struct Numbers(u32);

    impl Numbers {
        fn within(&mut self, most: f32) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((self.0 >> 8) as f32 / (1 << 23) as f32 - 1.0) * most
        }

        fn vector(&mut self, most: f32) -> Vec3 {
            Vec3::new(self.within(most), self.within(most), self.within(most))
        }

        fn turned(&mut self, kind: u32) -> Turned {
            let size = Vec3::splat(0.5) + self.vector(0.45);
            let shape = match kind {
                0 => Shape::Box { half_size: size },
                1 => Shape::Ball { radius: size.x },
                _ => Shape::Capsule {
                    half_length: size.x,
                    radius: 0.5 * size.y,
                },
            };
            // One of three is level with the axes, where faces and edges lie along each other.
            let turn = if self.within(1.0) < -0.3 {
                Vec3::ZERO
            } else {
                self.vector(3.0)
            };
            Turned::new(&shape, Mat3::from_quat(Quat::from_scaled_axis(turn)))
        }

        /// Two shapes, one of which is round at least.
        fn pair(&mut self, rank: u32) -> (Turned, Turned) {
            let (one, two) = [
                (0, 1),
                (1, 0),
                (1, 1),
                (0, 2),
                (2, 0),
                (2, 2),
                (1, 2),
                (2, 1),
            ][rank as usize % 8];
            (self.turned(one), self.turned(two))
        }
    }

    /// The least of what goes down, then up, from −1 to 1.
    fn least(of: impl Fn(f64) -> f64) -> f64 {
        let (mut low, mut high) = (-1.0, 1.0);
        for _ in 0..60 {
            let third = (high - low) / 3.0;
            if of(low + third) < of(high - third) {
                high -= third;
            } else {
                low += third;
            }
        }
        of(0.5 * (low + high))
    }

    /// How far a point is from the surface of a shape, below zero within its radius: without a direction, and by halving alone.
    fn outside(shape: &Turned, point: DVec3) -> f64 {
        let half = shape.half_size.as_dvec3();
        let seen = DVec3::new(
            point.dot(shape.axes.x_axis.as_dvec3()),
            point.dot(shape.axes.y_axis.as_dvec3()),
            point.dot(shape.axes.z_axis.as_dvec3()),
        );
        seen.distance(seen.clamp(-half, half)) - f64::from(shape.radius)
    }

    /// The gap between two shapes; as much below zero as both radii when their cores cross.
    fn gap(first: &Turned, second: &Turned, offset: DVec3) -> f64 {
        if second.radius == 0.0 {
            return gap(second, first, -offset);
        }
        let half = second.axes.y_axis.as_dvec3() * f64::from(second.half_size.y);
        least(|along| outside(first, offset + half * along)) - f64::from(second.radius)
    }

    fn still(first: &Turned, second: &Turned, offset: Vec3, reach: f32) -> Option<Round> {
        round(whole(first), whole(second), offset, Vec3::ZERO, reach)
    }

    fn nearest_point(round: &Round) -> f32 {
        let gaps = round.points.iter().flatten().map(|point| point.gap);
        gaps.fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn round_shapes_touch_where_both_are() {
        let mut numbers = Numbers(1);
        let (mut met, mut crossed, mut twice) = (0, 0, 0);
        for rank in 0..40_000 {
            let (first, second) = numbers.pair(rank);
            let offset = numbers.vector(1.5);
            let expected = gap(&first, &second, offset.as_dvec3()) as f32;
            let radii = first.radius + second.radius;
            let Some(found) = still(&first, &second, offset, 0.05) else {
                assert!(
                    expected > 0.05 - 1e-4,
                    "{expected} m apart: {first:?} {second:?}"
                );
                continue;
            };
            met += 1;
            twice += u32::from(found.points.iter().all(Option::is_some));
            assert!((found.normal.length() - 1.0).abs() < 1e-5);
            let nearest = nearest_point(&found);
            if expected > -0.99 * radii {
                // A capsule that nearly lies on a face, or nearly along an edge, is taken as if it did.
                assert!(
                    (nearest - expected).abs() < 1e-3,
                    "{nearest} for {expected}: {found:?} {first:?} {second:?} {offset}"
                );
            } else {
                crossed += 1;
                assert!(nearest < -0.98 * radii, "{nearest} for {radii}");
            }
            // Moved apart by their overlap, they no longer touch: the direction is right.
            let apart = offset + found.normal * (2e-3 - nearest);
            assert!(gap(&first, &second, apart.as_dvec3()) > 0.0, "{found:?}");
            for point in found.points.iter().flatten() {
                let half = found.normal * (0.5 * point.gap);
                let on_first = outside(&first, (point.at - half).as_dvec3());
                let on_second = outside(&second, (point.at + half - offset).as_dvec3());
                for off in [on_first, on_second] {
                    assert!(off < 0.02, "{off} m out: {found:?} {first:?} {second:?}");
                }
            }
            let back = still(&second, &first, -offset, 0.05).expect("both ways");
            assert!((nearest_point(&back) - nearest).abs() < 1e-3);
        }
        assert!(
            met > 8_000 && crossed > 1_000 && twice > 500,
            "{met} met, {crossed} crossed, {twice} at two points"
        );
    }

    #[test]
    fn what_crosses_is_pushed_out_the_shortest_way() {
        let (mut numbers, mut crossed) = (Numbers(2), 0);
        for rank in 0..2_000 {
            let (first, second) = numbers.pair(rank);
            let offset = numbers.vector(0.3);
            let Some(found) = still(&first, &second, offset, 0.0) else {
                continue;
            };
            crossed += 1;
            let depth = -nearest_point(&found);
            let mut shortest = f32::INFINITY;
            for _ in 0..200 {
                let way = numbers.vector(1.0).normalize_or(Vec3::Y);
                // As far as each goes that way.
                let reached =
                    |of: &Turned| of.radius + (of.axes.transpose() * way).abs().dot(of.half_size);
                shortest = shortest.min(reached(&first) + reached(&second) - way.dot(offset));
            }
            assert!(
                depth < shortest + 2e-3,
                "{depth} for {shortest}: {first:?} {second:?}"
            );
        }
        assert!(crossed > 1_000, "{crossed} crossed");
    }

    #[test]
    fn capsules_in_one_line_are_pushed_out_across_it() {
        let mut numbers = Numbers(4);
        for _ in 0..2_000 {
            let axes = Mat3::from_quat(Quat::from_scaled_axis(numbers.vector(3.0)));
            let [first, second] = [0, 1].map(|_| {
                let capsule = Shape::Capsule {
                    half_length: 1.0 + numbers.within(0.5),
                    radius: 0.1,
                };
                Turned::new(&capsule, axes)
            });
            let offset = axes.y_axis * numbers.within(1.0);
            let found = still(&first, &second, offset, 0.0).expect("they cross");
            let along = found.normal.dot(axes.y_axis).abs();
            assert!(along < 0.01, "pushed along their line: {found:?}");
        }
    }

    #[test]
    fn what_goes_fast_is_met_where_it_touches() {
        let mut numbers = Numbers(3);
        let (mut hits, mut clear) = (0, 0);
        for rank in 0..8_000 {
            let (first, second) = numbers.pair(rank);
            let offset = numbers.vector(4.0);
            // Two of three towards the other, or nearly.
            let way = if rank % 3 == 0 {
                numbers.vector(4.0)
            } else {
                offset * -1.5 + numbers.vector(2.0)
            };
            let gap_at =
                |share: f64| gap(&first, &second, offset.as_dvec3() + way.as_dvec3() * share);
            if gap_at(0.0) < 0.01 {
                continue;
            }
            // Where they first touch, by small steps, each no longer than the gap allows.
            let mut share = 0.0;
            while share < 1.0 && gap_at(share) > 1e-4 {
                share += gap_at(share) / f64::from(way.length());
            }
            let found =
                round(whole(&first), whole(&second), offset, way, 100.0).expect("within reach");
            let before = nearest_point(&found);
            let closing = -found.normal.dot(way);
            assert!(before > -STEP, "they are apart: {before}");
            if share < 1.0 {
                // It is stopped there, or a hair later where it only brushes past.
                let deepest = gap_at((f64::from(before / closing)).clamp(0.0, 1.0));
                assert!(
                    closing > 0.0 && before <= closing,
                    "it goes through: {found:?}"
                );
                assert!(deepest > -0.01, "{deepest} m deep: {found:?}");
                hits += 1;
                let off = found
                    .offset
                    .as_dvec3()
                    .distance(offset.as_dvec3() + way.as_dvec3() * share);
                assert!(off < 0.2, "{off} m from where they touch");
            } else if least(|along| gap_at(0.5 + 0.5 * along)) > 1e-3 {
                clear += 1;
                // A face may be slid over by `STEP`; nothing else holds what passes beside.
                let faces = [&first, &second].map(|shape| {
                    let seen = (shape.axes.transpose() * found.normal).abs();
                    shape.radius == 0.0 && seen.max_element() > 0.9999
                });
                let slid = if faces.contains(&true) { STEP } else { 1e-4 };
                assert!(
                    before - closing > -slid,
                    "held, though it passes beside: {found:?} {first:?} {second:?} {offset} {way}"
                );
            }
        }
        assert!(hits > 2_000 && clear > 1_000, "{hits} hits, {clear} clear");
    }

    #[test]
    fn a_capsule_that_lies_touches_at_both_ends() {
        let rod = Shape::Capsule {
            half_length: 0.5,
            radius: 0.1,
        };
        let lying = |turn: f32| {
            let turn = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2 + turn);
            Turned::new(&rod, Mat3::from_quat(turn))
        };
        let table = Turned::new(
            &Shape::Box {
                half_size: Vec3::new(1.0, 0.5, 1.0),
            },
            Mat3::IDENTITY,
        );
        let ends = |found: &Round| {
            let mut ends: Vec<_> = found
                .points
                .iter()
                .flatten()
                .map(|point| point.at.x)
                .collect();
            ends.sort_by(f32::total_cmp);
            ends
        };
        let near = |found: &[f32], expected: &[f32]| {
            found.len() == expected.len()
                && found
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| (a - b).abs() < 1e-3)
        };
        // Whether it leans by a hair or not: on the whole table, over its edge, along its edge.
        for lean in [-1e-5, 0.0, 1e-5] {
            let rod = lying(lean);
            let above = Vec3::new(0.0, -0.5999, 0.0);
            for (aside, expected) in [(0.0, [-0.5, 0.5]), (0.8, [-0.5, 0.2]), (-0.7, [-0.3, 0.5])] {
                let found = still(&rod, &table, above - Vec3::X * aside, 0.02).expect("it lies");
                assert!(near(&ends(&found), &expected), "{lean}, {aside}: {found:?}");
                assert_eq!(found.normal, -Vec3::Y);
            }
            let edge = Vec3::new(0.0, -0.57, -1.07);
            let found = still(&rod, &table, edge, 0.02).expect("it leans on the edge");
            assert!(near(&ends(&found), &[-0.5, 0.5]), "{lean}: {found:?}");
            // Beside another, a little farther on.
            let other = lying(2.0 * lean);
            let found = still(&rod, &other, Vec3::new(0.3, 0.2, 0.0), 0.02).expect("side by side");
            assert!(near(&ends(&found), &[-0.2, 0.5]), "{lean}: {found:?}");
        }
        // Upright, by its lower end alone; across another, at one point.
        let upright = Turned::new(&rod, Mat3::IDENTITY);
        let found = still(&upright, &table, Vec3::new(0.3, -1.1, 0.2), 0.02).expect("it stands");
        assert!(near(&ends(&found), &[0.0]), "{found:?}");
        let found = still(&upright, &lying(0.0), Vec3::new(0.2, 0.1, 0.2), 0.02);
        assert_eq!(
            found.expect("they cross").points.iter().flatten().count(),
            1
        );
    }
}
