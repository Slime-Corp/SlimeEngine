//! Where two boxes touch, or are about to.
//!
//! Two boxes are apart when a plane passes between them, whose normal is that of a face of one of them, or the cross product of an
//! edge of each: fifteen directions, along which one looks at the gap between them (the separating axis theorem). The direction of the
//! widest gap, or of the shallowest overlap, is the one along which they push each other. Then, where a face is against the other
//! box, the other's nearest face is cut by the sides of the first (the clipping of Sutherland and Hodgman), and the corners of what is
//! left are where they touch; where two edges cross, they touch at one point.
//!
//! All is in `f32`, around the centre of the first box: no figure here depends on where in the world the two are.

use slime_math::{Mat3, Real, Vec3, Vector3};

use crate::hull::Solid;
use crate::shape::Shape;

/// How much better, in metres, a direction must be than those tried before it. Between two that are level, as when two crates are
/// piled face against face, a rounding would otherwise choose, one step this one and the next step that one.
pub(crate) const PREFERENCE: f32 = 0.001;

/// How high a step, in metres, is not yet one that stops what comes to it: more than a pile sinks in its floor.
pub(crate) const STEP: f32 = 0.002;

/// How far a point may go in a step, in metres, and be the same one.
pub(crate) const SAME: f32 = 0.005;

/// Below this sine of the angle between two edges, they are parallel: the faces' directions say all that theirs would.
pub(crate) const PARALLEL: f32 = 0.01;

/// A shape, turned. Its place is told apart.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Turned {
    pub axes: Mat3,
    /// Of its core, the whole of a box.
    pub half_size: Vec3,
    /// How far it goes around its core, 0 for a box.
    pub radius: f32,
}

/// A shape, turned, and what it is made of if it is a hull.
#[derive(Clone, Copy)]
pub(crate) struct Whole<'a> {
    pub turned: &'a Turned,
    pub solid: Option<&'a Solid>,
}

/// A point where two shapes touch or are about to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Point {
    /// From the centre of the first, in the world's axes, halfway between the two surfaces.
    pub at: Vec3,
    /// The gap between the two surfaces along the normal, below zero where they overlap.
    pub gap: f32,
}

/// Where two flat shapes touch, all along one direction: every corner of what they share.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Flat {
    /// From the first to the second.
    pub normal: Vec3,
    points: Vec<Point>,
}

impl Flat {
    /// Forgets its points: those to come are along this direction.
    pub fn begin(&mut self, normal: Vec3) {
        self.normal = normal;
        self.points.clear();
    }

    pub fn add(&mut self, at: Vec3, gap: f32, reach: f32) {
        if gap <= reach {
            self.points.push(Point { at, gap });
        }
    }

    /// Adds a point, however far.
    pub fn push(&mut self, at: Vec3, gap: f32) {
        self.points.push(Point { at, gap });
    }

    /// Turns all of it, told along these axes, to the world's.
    pub fn turn(&mut self, axes: &Mat3) {
        self.normal = *axes * self.normal;
        for point in &mut self.points {
            point.at = *axes * point.at;
        }
    }

    pub fn points(&self) -> &[Point] {
        &self.points
    }
}

/// What the two boxes push each other by: the direction found to be the best so far.
struct Best {
    gap: f32,
    /// From the first box to the second.
    normal: Vec3,
    feature: Feature,
}

enum Feature {
    /// The face of the first box across this axis, and what of the second is before it.
    First(usize),
    /// The face of the second box across this axis.
    Second(usize),
    /// An edge of the first along this axis, and one of the second along that one.
    Edges(usize, usize),
}

/// Whether `first` touches `second`, whose centre is `offset` from its own, or is about to: writes in `touching` where, the points whose gap is at most
/// `reach`. What it held is lost.
pub(crate) fn boxes(
    first: &Turned,
    second: &Turned,
    offset: Vec3,
    reach: f32,
    touching: &mut Flat,
) -> bool {
    let Some(best) = widest_gap(first, second, offset, reach) else {
        return false;
    };
    touching.begin(best.normal);
    match best.feature {
        Feature::First(axis) => {
            face_against(first, second, offset, best.normal, axis, |point, gap| {
                touching.add(point - best.normal * (gap * 0.5), gap, reach);
            });
        }
        Feature::Second(axis) => {
            face_against(second, first, -offset, -best.normal, axis, |point, gap| {
                touching.add(offset + point + best.normal * (gap * 0.5), gap, reach);
            });
        }
        Feature::Edges(i, j) => {
            let at = between_edges(first, second, offset, best.normal, i, j);
            touching.add(at, best.gap, reach);
        }
    }
    !touching.points.is_empty()
}

/// The direction along which the two boxes are the farthest apart, or overlap the least; nothing if they are farther than `reach`.
fn widest_gap(first: &Turned, second: &Turned, offset: Vec3, reach: f32) -> Option<Best> {
    // The cosines of the angles between the axes of one and those of the other.
    let cosines = first.axes.transpose() * second.axes;
    let sizes = cosines.abs();
    let sizes_across = sizes.transpose();
    let (in_first, in_second) = (
        first.axes.transpose() * offset,
        second.axes.transpose() * offset,
    );
    let gaps_first = in_first.abs() - first.half_size - sizes * second.half_size;
    let gaps_second = in_second.abs() - second.half_size - sizes_across * first.half_size;
    let (face, other_face) = (gaps_first.max_position(), gaps_second.max_position());
    if gaps_first[face] > reach || gaps_second[other_face] > reach {
        return None;
    }
    // Two boxes that overlap by less than a step, or not yet, along two directions of one's faces, only pass each other at an edge: a crate
    // that slides goes over the next slab of its floor, and does not stop against its side. The faces of either say it: those of a crate
    // that leans by a hair tell nothing of a slab of a hundred metres.
    let least = first
        .half_size
        .min_element()
        .min(second.half_size.min_element());
    let step = STEP.min(0.1 * least);
    let passes = |gaps: Vec3, widest: usize| {
        gaps[widest] > -step && (0..3).any(|axis| axis != widest && gaps[axis].abs() < step)
    };
    if passes(gaps_first, face) || passes(gaps_second, other_face) {
        return None;
    }
    let towards = |axis: Vec3, along: f32| if along < 0.0 { -axis } else { axis };
    let mut best = if gaps_second[other_face] > gaps_first[face] + PREFERENCE {
        Best {
            gap: gaps_second[other_face],
            normal: towards(second.axes_array()[other_face], in_second[other_face]),
            feature: Feature::Second(other_face),
        }
    } else {
        Best {
            gap: gaps_first[face],
            normal: towards(first.axes_array()[face], in_first[face]),
            feature: Feature::First(face),
        }
    };
    let faces_gap = best.gap;
    for i in 0..3 {
        for j in 0..3 {
            let cosine = cosines_at(&cosines, i, j);
            let sine = (1.0 - cosine * cosine).max(0.0).sqrt();
            if sine < PARALLEL {
                continue;
            }
            let across = first.axes_array()[i].cross(second.axes_array()[j]);
            let along = offset.dot(across);
            let reached = |size: Vec3, of: &Turned| {
                let [x, y, z] = of.axes_array().map(|axis| axis.dot(across).abs());
                size.dot(Vec3::new(x, y, z))
            };
            let gap =
                (along.abs() - reached(first.half_size, first) - reached(second.half_size, second))
                    / sine;
            if gap > reach {
                return None;
            }
            if gap > faces_gap + PREFERENCE && gap > best.gap {
                best = Best {
                    gap,
                    normal: towards(across, along).normalize_or(best.normal),
                    feature: Feature::Edges(i, j),
                };
            }
        }
    }
    Some(best)
}

/// The number of a matrix's row and column.
fn cosines_at(cosines: &Mat3, row: usize, column: usize) -> f32 {
    [cosines.x_axis, cosines.y_axis, cosines.z_axis][column][row]
}

impl Turned {
    pub fn new(shape: &Shape, axes: Mat3) -> Self {
        Self {
            axes,
            half_size: shape.core(),
            radius: shape.radius(),
        }
    }

    /// How far its surface is from its centre, where it is the nearest.
    pub fn thinnest(&self) -> f32 {
        self.half_size.min_element() + self.radius
    }

    /// How far from its centre it goes at most.
    pub fn farthest(&self) -> f64 {
        self.half_size.as_dvec3().length() + f64::from(self.radius)
    }

    pub fn is_ball(&self) -> bool {
        self.half_size == Vec3::ZERO
    }

    /// Its axis of this rank.
    pub fn axis(&self, rank: usize) -> Vec3 {
        self.axes_array()[rank]
    }

    pub fn axes_array(&self) -> [Vec3; 3] {
        [self.axes.x_axis, self.axes.y_axis, self.axes.z_axis]
    }
}

/// Calls `found` with each corner of what is left of the face of `other` that looks at `face`'s own, once cut by the sides of the
/// latter: from the centre of `face`, with its gap to the plane of the face. `normal` goes out of the face across `axis`, and `offset`
/// from the centre of `face` to that of `other`.
fn face_against(
    face: &Turned,
    other: &Turned,
    offset: Vec3,
    normal: Vec3,
    axis: usize,
    mut found: impl FnMut(Vec3, f32),
) {
    // The face of the other box that looks the most against the normal.
    let facing = other.axes.transpose() * normal;
    let across = facing.abs().max_position();
    let (side, up) = ((across + 1) % 3, (across + 2) % 3);
    let axes = other.axes_array();
    let outwards = if facing[across] > 0.0 { -1.0 } else { 1.0 };
    let middle = offset + axes[across] * (outwards * other.half_size[across]);
    let (to_side, to_up) = (
        axes[side] * other.half_size[side],
        axes[up] * other.half_size[up],
    );
    // Its corners, as the first box sees them: along the two sides of its face, and out of it.
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    let own = face.axes_array();
    let seen = |corner: Vec3| {
        Vec3::new(
            corner.dot(own[u]),
            corner.dot(own[v]),
            corner.dot(normal) - face.half_size[axis],
        )
    };
    let mut polygon = Polygon::of([
        seen(middle - to_side - to_up),
        seen(middle + to_side - to_up),
        seen(middle + to_side + to_up),
        seen(middle - to_side + to_up),
    ]);
    for (coordinate, half) in [(0, face.half_size[u]), (1, face.half_size[v])] {
        polygon = polygon.cut(|corner| half - corner[coordinate]);
        polygon = polygon.cut(|corner| half + corner[coordinate]);
    }
    for corner in polygon.corners() {
        let on_face = own[u] * corner.x + own[v] * corner.y;
        found(
            on_face + normal * (face.half_size[axis] + corner.z),
            corner.z,
        );
    }
}

/// The corners of a face as it is cut: four, and one more at most for each of the four cuts.
#[derive(Default)]
pub(crate) struct Polygon<T> {
    corners: [Vector3<T>; 8],
    count: usize,
}

impl<T: Real> Polygon<T> {
    pub fn of<const N: usize>(corners: [Vector3<T>; N]) -> Self {
        let mut polygon = Self::default();
        for corner in corners {
            polygon.push(corner);
        }
        polygon
    }

    pub fn corners(&self) -> &[Vector3<T>] {
        &self.corners[..self.count]
    }

    fn push(&mut self, corner: Vector3<T>) {
        // A rounding could make a cut find more crossings than two, never a convex shape: what is past the eighth is as near another.
        if let Some(free) = self.corners.get_mut(self.count) {
            *free = corner;
            self.count += 1;
        }
    }

    /// What is left where `inside`, which changes evenly along a line, is not below zero.
    pub fn cut(&self, inside: impl Fn(Vector3<T>) -> T) -> Self {
        let mut left = Self::default();
        let corners = self.corners();
        for (rank, &corner) in corners.iter().enumerate() {
            let next = corners[(rank + 1) % corners.len()];
            let (here, there) = (inside(corner), inside(next));
            if here >= T::ZERO {
                left.push(corner);
            }
            if (here >= T::ZERO) != (there >= T::ZERO) {
                left.push(corner + (next - corner) * (here / (here - there)));
            }
        }
        left
    }
}

/// Halfway between the edge of `first` along its axis `i` and that of `second` along its axis `j` which look at each other along `normal`.
fn between_edges(
    first: &Turned,
    second: &Turned,
    offset: Vec3,
    normal: Vec3,
    i: usize,
    j: usize,
) -> Vec3 {
    let middle = |of: &Turned, along: usize, towards: Vec3| {
        let mut middle = Vec3::ZERO;
        for (axis, direction) in of.axes_array().into_iter().enumerate() {
            if axis != along {
                let side = if direction.dot(towards) < 0.0 {
                    -1.0
                } else {
                    1.0
                };
                middle += direction * (side * of.half_size[axis]);
            }
        }
        middle
    };
    let (on_first, along_first) = (middle(first, i, normal), first.axes_array()[i]);
    let (on_second, along_second) = (offset + middle(second, j, -normal), second.axes_array()[j]);
    // The nearest points of the two lines. They are not parallel, or the edges' direction would not have been tried.
    let apart = on_second - on_first;
    let cosine = along_first.dot(along_second);
    let square_sine = (1.0 - cosine * cosine).max(PARALLEL * PARALLEL);
    let (a, b) = (apart.dot(along_first), apart.dot(along_second));
    // Kept on the edges: where the boxes are still apart, or nearly parallel, the lines may be the nearest past their ends.
    let (half_a, half_b) = (first.half_size[i], second.half_size[j]);
    let along_a = ((a - b * cosine) / square_sine).clamp(-half_a, half_a);
    let along_b = (along_a * cosine - b).clamp(-half_b, half_b);
    (on_first + along_first * along_a + on_second + along_second * along_b) * 0.5
}

/// Some of the points where two bodies touch along one direction, `MOST` at the most, by their ranks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Chosen<const MOST: usize> {
    ranks: [usize; MOST],
    count: usize,
}

impl<const MOST: usize> Default for Chosen<MOST> {
    fn default() -> Self {
        Self {
            ranks: [0; MOST],
            count: 0,
        }
    }
}

impl<const MOST: usize> Chosen<MOST> {
    pub fn ranks(&self) -> &[usize] {
        &self.ranks[..self.count]
    }

    pub fn ranks_mut(&mut self) -> &mut [usize] {
        &mut self.ranks[..self.count]
    }

    /// Adds a point, if it is not there yet and there is room for it.
    pub fn add(&mut self, rank: usize) {
        if self.count < self.ranks.len() && !self.ranks().contains(&rank) {
            self.ranks[self.count] = rank;
            self.count += 1;
        }
    }
}

/// The four points that hold the most, if there are more: those where the two touched `before`, if they are still there; or else the widest.
pub(crate) fn four_of(
    points: &[Point],
    before: impl FnOnce() -> [Option<Vec3>; 4],
    normal: Vec3,
) -> Chosen<4> {
    if points.len() <= 4 {
        return Chosen {
            ranks: [0, 1, 2, 3],
            count: points.len(),
        };
    }
    let mut kept = [0; 4];
    let still_there = match before() {
        [Some(one), Some(two), Some(three), Some(four)] => {
            same(points, &[one, two, three, four], &mut kept)
        }
        _ => false,
    };
    if !still_there {
        kept = widest(points, normal);
    }
    if let Some(deepest) = left_out(points, &kept) {
        replace_nearest(points, &mut kept, deepest);
    }
    let mut chosen = Chosen::default();
    for point in kept {
        chosen.add(point);
    }
    chosen
}

/// How many points hold several boxes at most.
pub(crate) const HOLD_SEVERAL: usize = 8;

/// The points that hold several boxes, the first of which has these axes: as [`four_of`], and those that turn out to bear and are not among the four,
/// [`HOLD_SEVERAL`] at most. They go around, from one that turns with the boxes.
///
/// One box is held by four of its corners wherever its load is. A table on five legs is not, and were the leg that bears to take the place of its
/// neighbour, this one would bear in its turn: the table would rock from one to the other, and walk.
pub(crate) fn holding_several(
    points: &[Point],
    before: &[Vec3],
    normal: Vec3,
    axes: &Mat3,
    kept: &mut Vec<usize>,
) {
    kept.clear();
    let way = way_of(axes);
    if points.len() <= 4 {
        kept.extend(0..points.len());
    } else {
        // More than may hold them are those of contacts that were not joined yet.
        let may_be = (4..=HOLD_SEVERAL).contains(&before.len());
        kept.resize(before.len(), 0);
        if !may_be || !same(points, before, kept) {
            kept.clear();
            for rank in widest_from(points, normal, farthest(points, |at| at.dot(way))) {
                if !kept.contains(&rank) {
                    kept.push(rank);
                }
            }
        }
        if let Some(deepest) = left_out(points, kept) {
            add_or_replace(points, kept, deepest);
        }
    }
    go_around(points, normal, way, kept);
}

/// A way that none of several boxes that have these axes is along: some of their points are in the middle of a side, and one of these could otherwise be the farthest.
pub(crate) fn way_of(axes: &Mat3) -> Vec3 {
    *axes * Vec3::new(-1.0, -0.38, -0.62)
}

/// Adds this point to those that hold several boxes, or puts it in the place of the nearest if they are as many as may be.
fn add_or_replace(points: &[Point], kept: &mut Vec<usize>, added: usize) {
    if kept.len() < HOLD_SEVERAL {
        kept.push(added);
    } else {
        replace_nearest(points, kept, added);
    }
}

/// Puts the points kept in their order around their middle, from the farthest along `way`.
pub(crate) fn go_around(points: &[Point], normal: Vec3, way: Vec3, kept: &mut [usize]) {
    let Some(&start) = kept.iter().reduce(|best, rank| {
        if points[*rank].at.dot(way) > points[*best].at.dot(way) {
            rank
        } else {
            best
        }
    }) else {
        return;
    };
    let middle = kept.iter().map(|&rank| points[rank].at).sum::<Vec3>() / kept.len() as f32;
    let ahead = points[start].at - middle;
    let aside = normal.cross(ahead);
    // From 0 to 4 around the middle, as an angle would, without a sine.
    let around = |rank: usize| {
        let from_middle = points[rank].at - middle;
        let (x, y) = (from_middle.dot(ahead), from_middle.dot(aside));
        let length = x.abs() + y.abs();
        if rank == start || length == 0.0 {
            0.0
        } else if y >= 0.0 {
            1.0 - x / length
        } else {
            3.0 + x / length
        }
    };
    kept.sort_by(|&a, &b| around(a).total_cmp(&around(b)).then(a.cmp(&b)));
}

/// The points that hold boxes on a ground, as [`holding_several`]: any count of triangles gives any count of points, which come as the boxes turn down on them.
/// So those of `before` are kept only as long as they are all but as wide as the widest of what there now is.
pub(crate) fn holding_on_ground(
    points: &[Point],
    before: &[Vec3],
    normal: Vec3,
    axes: &Mat3,
    kept: &mut Vec<usize>,
) {
    kept.clear();
    let way = way_of(axes);
    if points.len() <= 4 {
        kept.extend(0..points.len());
    } else {
        let (four, area) = widest_four(|rank| points[rank].at, points.len(), normal, way);
        if (4..=HOLD_SEVERAL).contains(&before.len()) {
            let (_, was) = widest_four(|rank| before[rank], before.len(), normal, way);
            kept.resize(before.len(), 0);
            if was < AS_WIDE * area || !same(points, before, kept) {
                kept.clear();
            }
        }
        if kept.is_empty() {
            for rank in four {
                if !kept.contains(&rank) {
                    kept.push(rank);
                }
            }
        }
        if let Some(deepest) = left_out(points, kept) {
            add_or_replace(points, kept, deepest);
        }
    }
    go_around(points, normal, way, kept);
}

/// The share of the widest four points' area that others have and are as good.
const AS_WIDE: f32 = 0.9;

/// Four places of those that `at` gives, around as much as four may be, and twice the area that they are around: the farthest one way, the farthest from it, the farthest from
/// their line, then the farthest out of these three. Seen across `normal`.
pub(crate) fn widest_four(
    at: impl Fn(usize) -> Vec3,
    count: usize,
    normal: Vec3,
    way: Vec3,
) -> ([usize; 4], f32) {
    let farthest = |measure: &dyn Fn(Vec3) -> f32| {
        let (mut best, mut most) = (0, f32::NEG_INFINITY);
        for rank in 0..count {
            let its = measure(at(rank));
            if its > most {
                (best, most) = (rank, its);
            }
        }
        (best, most)
    };
    let (one, _) = farthest(&|at| at.dot(way));
    let first = at(one);
    let (two, _) = farthest(&|at| at.distance_squared(first));
    let second = at(two);
    let line = (second - first).cross(normal);
    let (three, triangle) = farthest(&|at| (at - first).dot(line).abs());
    let third = at(three);
    // The three as they turn around the normal, so that what is out of a side is above zero.
    let corners = if (third - first).dot(line) < 0.0 {
        [first, second, third]
    } else {
        [second, first, third]
    };
    let (four, more) = farthest(&|at| {
        let out = |rank: usize| {
            let (from, to) = (corners[rank], corners[(rank + 1) % 3]);
            (at - from).dot((to - from).cross(normal))
        };
        out(0).max(out(1)).max(out(2))
    });
    ([one, two, three, four], triangle + more.max(0.0))
}

/// The deepest of the points, if none as deep is kept: it is never left out.
fn left_out(points: &[Point], kept: &[usize]) -> Option<usize> {
    let mut deepest = 0;
    for (rank, point) in points.iter().enumerate() {
        if point.gap < points[deepest].gap - PREFERENCE {
            deepest = rank;
        }
    }
    let holds_it = |rank: &usize| points[*rank].gap <= points[deepest].gap + PREFERENCE;
    (!kept.iter().any(holds_it)).then_some(deepest)
}

/// Puts this point in the place of the nearest to it of those kept.
fn replace_nearest(points: &[Point], kept: &mut [usize], by: usize) {
    let distance = |rank: usize| points[rank].at.distance_squared(points[by].at);
    let mut nearest = 0;
    for place in 1..kept.len() {
        if distance(kept[place]) < distance(kept[nearest]) {
            nearest = place;
        }
    }
    kept[nearest] = by;
}

/// Puts in `kept` the points nearest to those of before, and whether each is still there. Between points that hold as much, as the
/// eight of two crates turned by an eighth, a rounding would otherwise choose others at each step, and the pile would creep.
fn same(points: &[Point], before: &[Vec3], kept: &mut [usize]) -> bool {
    for (place, &was) in before.iter().enumerate() {
        let (mut nearest, mut distance) = (0, f32::INFINITY);
        for (rank, point) in points.iter().enumerate() {
            let its = point.at.distance_squared(was);
            if its < distance {
                (nearest, distance) = (rank, its);
            }
        }
        if distance > SAME * SAME || kept[..place].contains(&nearest) {
            return false;
        }
        kept[place] = nearest;
    }
    true
}

/// The rank of the point of which `measure` gives the most, the first of those.
fn farthest(points: &[Point], measure: impl Fn(Vec3) -> f32) -> usize {
    let mut best = 0;
    for (rank, point) in points.iter().enumerate() {
        if measure(point.at) > measure(points[best].at) {
            best = rank;
        }
    }
    best
}

/// The widest quarter of the corners of what two boxes share: the farthest one way, the farthest from it, then the farthest from their line on
/// each side. Which way is first does not matter.
fn widest(points: &[Point], normal: Vec3) -> [usize; 4] {
    let (way, _) = normal.any_orthonormal_pair();
    widest_from(points, normal, farthest(points, |at| at.dot(way)))
}

fn widest_from(points: &[Point], normal: Vec3, one: usize) -> [usize; 4] {
    let two = farthest(points, |at| at.distance_squared(points[one].at));
    let line = (points[two].at - points[one].at).cross(normal);
    let three = farthest(points, |at| (at - points[one].at).dot(line));
    let four = farthest(points, |at| -(at - points[one].at).dot(line));
    [one, two, three, four]
}

#[cfg(test)]
mod tests {
    use slime_math::Quat;

    use super::*;

    const CUBE: Vec3 = Vec3::splat(0.5);

    fn turned(half_size: Vec3, turn: Vec3) -> Turned {
        Turned {
            axes: Mat3::from_quat(Quat::from_scaled_axis(turn)),
            half_size,
            radius: 0.0,
        }
    }

    /// The points kept of those where two boxes touch.
    #[derive(Debug)]
    struct Manifold {
        normal: Vec3,
        points: Vec<Point>,
    }

    impl Manifold {
        fn points(&self) -> &[Point] {
            &self.points
        }
    }

    fn after(
        first: &Turned,
        second: &Turned,
        offset: Vec3,
        reach: f32,
        before: &[Option<Vec3>; 4],
    ) -> Manifold {
        let mut flat = Flat::default();
        if !boxes(first, second, offset, reach, &mut flat) {
            let best = widest_gap(first, second, offset, reach);
            return Manifold {
                normal: best.map_or(Vec3::Y, |best| best.normal),
                points: Vec::new(),
            };
        }
        let chosen = four_of(flat.points(), || *before, flat.normal);
        let points = chosen.ranks().iter().map(|&rank| flat.points()[rank]);
        Manifold {
            normal: flat.normal,
            points: points.collect(),
        }
    }

    fn touching(first: &Turned, second: &Turned, offset: Vec3, reach: f32) -> Manifold {
        after(first, second, offset, reach, &[None; 4])
    }

    fn is_near(a: Vec3, b: Vec3) -> bool {
        a.distance(b) < 1e-4
    }

    #[test]
    fn a_ninth_point_that_bears_takes_the_place_of_its_neighbour() {
        let ring = |count: u8| {
            (0..count).map(move |place| {
                let turn = std::f32::consts::TAU * f32::from(place) / f32::from(count);
                Point {
                    at: Quat::from_rotation_y(turn) * Vec3::X,
                    gap: 0.0,
                }
            })
        };
        let hold = |points: &[Point], before: &[usize]| {
            let before: Vec<Vec3> = before.iter().map(|&rank| points[rank].at).collect();
            let mut kept = Vec::new();
            holding_several(points, &before, Vec3::Y, &Mat3::IDENTITY, &mut kept);
            kept.sort_unstable();
            kept
        };
        let mut points: Vec<Point> = ring(9).collect();
        // Nothing sinks: those of before are kept, and no other.
        assert_eq!(hold(&points, &[0, 2, 4, 6]), [0, 2, 4, 6]);
        points[7].gap = -0.01;
        assert_eq!(hold(&points, &[0, 2, 4, 6]), [0, 2, 4, 6, 7]);
        assert_eq!(hold(&points, &[0, 1, 2, 4, 6]), [0, 1, 2, 4, 6, 7]);
        // It is a little nearer to the last than to the one before it.
        let towards_last = points[8].at * 0.01;
        points[7].at += towards_last;
        assert_eq!(
            hold(&points, &[0, 1, 2, 3, 4, 5, 6, 8]),
            [0, 1, 2, 3, 4, 5, 6, 7]
        );
    }

    #[test]
    fn two_faces_touch_at_the_corners_of_what_they_share() {
        let (first, second) = (turned(CUBE, Vec3::ZERO), turned(CUBE, Vec3::ZERO));
        let manifold = touching(&first, &second, Vec3::new(0.25, 1.01, -0.5), 0.02);
        assert!(is_near(manifold.normal, Vec3::Y));
        let mut corners = manifold.points().to_vec();
        corners.sort_by(|a, b| (a.at.x + 10.0 * a.at.z).total_cmp(&(b.at.x + 10.0 * b.at.z)));
        let expected = [(-0.25, -0.5), (0.5, -0.5), (-0.25, 0.0), (0.5, 0.0)];
        assert_eq!(corners.len(), 4);
        for (point, (x, z)) in corners.iter().zip(expected) {
            assert!(is_near(point.at, Vec3::new(x, 0.505, z)), "{point:?}");
            assert!((point.gap - 0.01).abs() < 1e-5, "{point:?}");
        }
        assert!(
            touching(&first, &second, Vec3::Y * 1.03, 0.02)
                .points()
                .is_empty()
        );
    }

    #[test]
    fn two_edges_that_cross_touch_at_one_point() {
        let eighth = std::f32::consts::FRAC_PI_4;
        let first = turned(CUBE, Vec3::X * eighth);
        let second = turned(CUBE, Vec3::Z * eighth);
        let apart = 2.0 * 0.5_f32.sqrt();
        let manifold = touching(&first, &second, Vec3::new(0.1, apart - 0.01, 0.2), 0.02);
        assert!(is_near(manifold.normal, Vec3::Y), "{manifold:?}");
        let [point] = manifold.points() else {
            panic!("{manifold:?}");
        };
        // The edge of the first is along x at z = 0; that of the second along z at x = 0.1.
        assert!(
            is_near(point.at, Vec3::new(0.1, 0.5 * apart - 0.005, 0.0)),
            "{point:?}"
        );
        assert!((point.gap + 0.01).abs() < 1e-4, "{point:?}");
    }

    #[test]
    fn a_corner_touches_a_face_at_one_point() {
        // Turned so that its diagonal is upright.
        let diagonal = Quat::from_rotation_arc(Vec3::ONE.normalize(), Vec3::Y);
        let second = Turned {
            axes: Mat3::from_quat(diagonal),
            half_size: CUBE,
            radius: 0.0,
        };
        let floor = turned(Vec3::new(5.0, 0.5, 5.0), Vec3::ZERO);
        let height = 0.5 + 0.75_f32.sqrt() + 0.01;
        for (first, second, offset) in [
            (&floor, &second, Vec3::new(1.0, height, 2.0)),
            (&second, &floor, Vec3::new(-1.0, -height, -2.0)),
        ] {
            let manifold = touching(first, second, offset, 0.02);
            assert!(is_near(manifold.normal, Vec3::Y * offset.y.signum()));
            assert_eq!(manifold.points().len(), 1);
            assert!((manifold.points()[0].gap - 0.01).abs() < 1e-4);
        }
    }

    #[test]
    fn of_eight_points_the_four_of_before_are_kept() {
        let first = turned(CUBE, Vec3::ZERO);
        let second = turned(CUBE, Vec3::Y * std::f32::consts::FRAC_PI_4);
        let four = |manifold: &Manifold| {
            assert_eq!(manifold.points().len(), 4);
            [0, 1, 2, 3].map(|rank| Some(manifold.points()[rank].at))
        };
        let place = Vec3::Y * 1.001;
        let chosen = four(&touching(&first, &second, place, 0.02));
        // Those that it would not choose, a little aside: the eight are on a circle, an eighth of a turn from each other.
        let others = chosen.map(|at| {
            let eighth = Quat::from_rotation_y(std::f32::consts::FRAC_PI_4);
            at.map(|at| eighth * at + Vec3::X * 0.001)
        });
        for before in [chosen, others] {
            let kept = four(&after(&first, &second, place, 0.02, &before));
            for (kept, before) in kept.iter().flatten().zip(before.iter().flatten()) {
                assert!(kept.distance(*before) < 0.002, "{kept:?} for {before:?}");
            }
        }
        // The deepest is taken all the same.
        let leaning = turned(CUBE, Vec3::new(0.02, 0.0, 0.0));
        let deepest = |manifold: &Manifold| {
            let gaps = manifold.points().iter().map(|point| point.gap);
            gaps.fold(f32::INFINITY, f32::min)
        };
        let alone = deepest(&touching(&first, &leaning, place, 0.05));
        assert!((deepest(&after(&first, &leaning, place, 0.05, &others)) - alone).abs() < 0.002);
    }

    /// How far `point`, from the centre of the box, is out of it.
    fn outside(shape: &Turned, point: Vec3) -> f32 {
        let along = (shape.axes.transpose() * point).abs() - shape.half_size;
        along.max(Vec3::ZERO).length()
    }

    #[test]
    fn boxes_turned_any_way_touch_where_both_are() {
        let mut random = 1_u32;
        let mut number = |most: f32| {
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((random >> 8) as f32 / (1 << 23) as f32 - 1.0) * most
        };
        let (mut met, mut crossed) = (0, 0);
        for _ in 0..20_000 {
            let mut vector = |most: f32| Vec3::new(number(most), number(most), number(most));
            let size = Vec3::splat(0.5);
            let first = turned(size + vector(0.4), vector(3.0));
            let second = turned(size + vector(0.4), vector(3.0));
            let offset = vector(1.2);
            let manifold = touching(&first, &second, offset, 0.05);
            let back = touching(&second, &first, -offset, 0.05);
            let (Some(best), Some(_)) = (
                widest_gap(&first, &second, offset, 0.05),
                widest_gap(&second, &first, -offset, 0.05),
            ) else {
                assert!(manifold.points().is_empty() && back.points().is_empty());
                continue;
            };
            met += 1;
            crossed += u32::from(matches!(best.feature, Feature::Edges(..)));
            assert!((manifold.normal.length() - 1.0).abs() < 1e-4);
            // Moved apart by their overlap, and a little more, they no longer touch: the direction and the depth are right.
            let apart = offset + manifold.normal * (0.002 - best.gap);
            assert!(touching(&first, &second, apart, 0.0).points().is_empty());
            for point in manifold.points() {
                assert!(
                    point.gap >= best.gap - 1e-3,
                    "{point:?} deeper than {}",
                    best.gap
                );
                let half = manifold.normal * (0.5 * point.gap);
                // Two boxes still apart may be the nearest at two corners, which the normal then does not join.
                let missed = if point.gap > 0.0 { 0.05 } else { 2e-3 };
                assert!(outside(&first, point.at - half) < missed, "{point:?}");
                assert!(
                    outside(&second, point.at + half - offset) < missed,
                    "{point:?}"
                );
            }
            // The deepest point is always among those given.
            if best.gap < 0.0 {
                let gaps = manifold.points().iter().map(|point| point.gap);
                let deepest = gaps.fold(f32::INFINITY, f32::min);
                assert!(
                    (deepest - best.gap).abs() < 3e-3,
                    "{deepest} for {}",
                    best.gap
                );
            }
        }
        assert!(
            met > 5_000 && crossed > 500,
            "{met} met, {crossed} by their edges"
        );
    }

    #[test]
    fn what_holds_on_a_ground_goes_on_until_much_wider_points_come() {
        let square = |half: f32| {
            [[-half, -half], [half, -half], [half, half], [-half, half]]
                .map(|[x, z]| Vec3::new(x, 0.0, z))
        };
        let points = [square(1.0), square(0.98), square(0.5)].concat();
        let points: Vec<Point> = points
            .into_iter()
            .map(|at| Point { at, gap: 0.0 })
            .collect();
        for (half, wanted) in [
            (1.0, [0, 1, 2, 3]),
            (0.98, [4, 5, 6, 7]),
            (0.5, [0, 1, 2, 3]),
        ] {
            let mut kept = Vec::new();
            holding_on_ground(&points, &square(half), Vec3::Y, &Mat3::IDENTITY, &mut kept);
            kept.sort_unstable();
            assert_eq!(kept, wanted, "of those at {half} m");
        }
    }
}
