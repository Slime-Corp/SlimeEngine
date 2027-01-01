//! The smallest convex shape around some points: what it is made of, and what it weighs.
//!
//! `wrapping.rs` gives its corners and its triangles. Here those that are all but in one plane are made one face, since what rests on a face split in two would rock from one to the
//! other, and what each question needs is worked out once: its centre, its faces, its edges, how hard it is to turn.

use std::cmp::Ordering;
use std::fmt;
use std::ops::Range;
use std::sync::{Arc, LazyLock};

use slime_math::{DMat3, DQuat, DVec3, Quat, Vec3};

use crate::body::Refused;
use crate::faceted::Faceted;
use crate::hash::Hash;
use crate::matter::own_axes;
use crate::sight::first_unlike;
use crate::wrapping::{FARTHEST, Place, Triangle, Unwrapped, Wrapped, wrap};

/// How many points may be given at most.
const MOST_POINTS: usize = 1 << 16;

/// How many corners a hull may have: two are compared edge by edge.
pub(crate) const MOST_CORNERS: usize = 64;

/// The farthest a point may be from the origin that it is told from, along an axis, in metres.
const FARTHEST_POINT: f32 = 1000.0;

/// The least that a hull may measure from one of its faces to the corner that is the farthest from it, in metres.
const THINNEST: f32 = 0.001;

/// How far a corner may be from the plane of a face and be on it, in metres, and as a share of how thick the hull is. Less than what a contact
/// [takes as level](crate::collide::PREFERENCE).
const LEVEL: f64 = 5e-4;
const LEVEL_SHARE: f64 = 5e-3;

/// The share of the size of a hull below which a corner is out of a plane by but what an `f32` rounds.
const ROUNDED: f64 = 1.0 / (1 << 22) as f64;

/// The smallest convex shape around some points: what a rock, a wedge or a piece of debris is to physics, for a [`Shape::Hull`](crate::Shape::Hull).
///
/// It is built once and held once: a clone is the same one, whatever the count of parts and walls that have it.
///
/// # What it keeps of the points
///
/// Each point is where it is told, from the origin and along the axes of the part or of the wall that has the hull; they need not be around this origin. The order in which they
/// are given, and those given twice or within the shape, change nothing.
///
/// A point that sticks out of what the others make by less than half a millimetre, or than half a hundredth of how thick the whole is, is left out, and the corners all but in
/// one plane make one face: none of the points is out of the hull by more than twice that. For a hull of hundreds of metres, the least is what an `f32` tells apart there, a quarter of a
/// millimetre at a kilometre.
#[derive(Clone)]
pub struct Hull(Arc<Solid>);

/// As [`Hull`], which share it. All is from its centre of mass, along the axes that its points are told along.
pub(crate) struct Solid {
    /// Its centre of mass, from where its points are told.
    pub centre: Vec3,
    /// Its corners as they were given, to the last bit: a hull made again of them is the same.
    given: Vec<Vec3>,
    pub faces: Vec<Face>,
    /// The corners around the faces, one face after the other, as they turn against the hands of a clock for who sees it from outside.
    rims: Vec<u8>,
    /// For each of these, the side from it to the next.
    sides: Vec<Side>,
    pub edges: Vec<Edge>,
    /// Its corners, faces and edges, as a contact reads them.
    pub still: Faceted,
    /// The planes that a ray meets: those of its faces, or of each triangle of those that are not flat to the last digits. What is under them all is exactly the hull of its
    /// corners.
    pub planes: Vec<(DVec3, f64)>,
    /// Half the size of a box around its centre that holds it.
    pub half_size: Vec3,
    /// How far its nearest face is from its centre.
    pub thinnest: f32,
    /// For a kilogram, how hard it is to turn around each of its own axes, and these, from those that it is told along; nothing if they are the same.
    inertia: DVec3,
    pub own: Option<Quat>,
    pub hash: u64,
}

/// A face, flat but for what counts as level.
#[derive(Clone, Debug)]
pub(crate) struct Face {
    /// Out of it, of length one.
    pub normal: Vec3,
    /// How far that way its plane is, which no corner is past.
    pub height: f32,
    rim: Range<usize>,
    /// A bit for each corner that it has.
    pub corners: u64,
}

/// The side of a face, from one of its corners to the next.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Side {
    /// Out of the face, in its plane, of length one.
    pub out: Vec3,
    /// How far that way it is.
    pub beyond: f32,
}

/// Where two faces meet.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Edge {
    pub corners: [u8; 2],
    /// The first has it from the first corner to the second, as its corners turn.
    pub faces: [u8; 2],
}

/// The triangles that make one face: by triangle, the rank of its face, and by face, the corners around it.
struct Grouped {
    faces: Vec<Vec<u32>>,
    of: Vec<usize>,
}

/// A box two metres wide: what a [`Box`](crate::Shape::Box) is made of where it meets a hull, once stretched.
pub(crate) static CUBE: LazyLock<Hull> = LazyLock::new(|| {
    let side = |bit: u32, corner: u32| if corner >> bit & 1 == 0 { -1.0 } else { 1.0 };
    let corners = [0, 1, 2, 3, 4, 5, 6, 7];
    let corners =
        corners.map(|corner| Vec3::new(side(0, corner), side(1, corner), side(2, corner)));
    Hull::new(&corners).expect("the corners of a cube make a hull")
});

impl Hull {
    /// The smallest convex shape around these points.
    ///
    /// # Errors
    ///
    /// [`Refused::Empty`] without a point, [`Refused::Count`] for more than 65,536 of them or for a hull that would have more than 64 corners, [`Refused::Position`] for a point
    /// that is not a number or farther than 1 km from the origin along an axis, and [`Refused::Flat`] for points that are in one place, on one line or in one plane, or whose hull would
    /// measure less than a millimetre from one of its faces to the other side.
    pub fn new(points: &[Vec3]) -> Result<Self, Refused> {
        if points.is_empty() {
            return Err(Refused::Empty);
        }
        if points.len() > MOST_POINTS {
            return Err(Refused::Count);
        }
        let is_near = |point: &Vec3| point.abs().cmple(Vec3::splat(FARTHEST_POINT)).all();
        if !points.iter().all(is_near) {
            return Err(Refused::Position);
        }
        // The grid and what counts as level follow the points: made of the corners kept, and again until all are, the hull follows from its corners alone.
        let mut solid = Solid::around(points)?;
        let mut count = points.len();
        while solid.given.len() < count {
            count = solid.given.len();
            solid = Solid::around(&solid.given)?;
        }
        Ok(Self(Arc::new(solid)))
    }

    /// Its corners, 64 at most: those of the points that were given which it needs, in an order that follows from where they are.
    pub fn corners(&self) -> impl ExactSizeIterator<Item = Vec3> {
        self.solid().given.iter().copied()
    }

    pub(crate) fn solid(&self) -> &Solid {
        &self.0
    }
}

impl PartialEq for Hull {
    /// Whether the two are the same shape, whether or not they were built at once.
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
            || (self.0.hash == other.0.hash && self.corners().eq(other.corners()))
    }
}

impl fmt::Debug for Hull {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Hull ")?;
        formatter.debug_list().entries(self.corners()).finish()
    }
}

/// Where points are on a grid whose step is a power of two, as wide as they are.
struct Grid {
    middle: DVec3,
    /// How many steps a metre has.
    scale: f64,
}

impl Grid {
    /// For points that are not all in one place.
    fn around(points: &[Vec3]) -> Option<Self> {
        let (mut least, mut most) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for point in points {
            (least, most) = (least.min(point.as_dvec3()), most.max(point.as_dvec3()));
        }
        let half = ((most - least) * 0.5).max_element();
        if half <= 0.0 {
            return None;
        }
        // The largest power of two that is not above: its exponent alone.
        let scale =
            f64::from_bits(((FARTHEST - 1) as f64 / half).to_bits() & 0x7ff0_0000_0000_0000);
        let middle = (least + most) * 0.5;
        Some(Self { middle, scale })
    }

    fn place(&self, point: Vec3) -> Place {
        let along = (point.as_dvec3() - self.middle) * self.scale;
        along.to_array().map(|along| along.round() as i64)
    }

    /// Where a place is from the middle, in metres.
    fn at(&self, place: &Place) -> DVec3 {
        DVec3::from_array(place.map(|along| along as f64)) / self.scale
    }
}

/// What a shape closed by triangles weighs, for a kilogram of it.
struct Weighed {
    centre: DVec3,
    /// How hard it is to turn around the centre.
    inertia: DMat3,
}

impl Weighed {
    /// Each triangle and the origin make a pyramid, whose share is known (B. Mirtich, "Fast and Accurate Computation of Polyhedral Mass Properties", 1996, here by pyramids).
    fn of(triangles: impl Iterator<Item = [DVec3; 3]>) -> Self {
        let (mut whole, mut moment, mut squares) = (0.0, DVec3::ZERO, DMat3::ZERO);
        let product =
            |one: DVec3, two: DVec3| DMat3::from_cols(one * two.x, one * two.y, one * two.z);
        for [a, b, c] in triangles {
            let volume = a.dot(b.cross(c));
            let sum = a + b + c;
            whole += volume;
            moment += sum * volume;
            let own = product(a, a) + product(b, b) + product(c, c) + product(sum, sum);
            squares = squares + own * volume;
        }
        let centre = moment / (4.0 * whole);
        let spread = squares / (20.0 * whole) - product(centre, centre);
        let all = spread.x_axis.x + spread.y_axis.y + spread.z_axis.z;
        let inertia = DMat3::IDENTITY * all - spread;
        Self { centre, inertia }
    }
}

impl Solid {
    /// Around these points, all near enough.
    fn around(points: &[Vec3]) -> Result<Self, Refused> {
        let grid = Grid::around(points).ok_or(Refused::Flat)?;
        // In an order that is that of their places, so that the same points give the same hull to the last bit.
        let mut given: Vec<(Place, Vec3)> = points
            .iter()
            .map(|&point| (grid.place(point), point))
            .collect();
        let numbers = |point: Vec3| point.to_array().map(|along| (along + 0.0).to_bits());
        given.sort_unstable_by_key(|&(place, point)| (place, numbers(point)));
        given.dedup_by_key(|(place, _)| *place);
        let places: Vec<Place> = given.iter().map(|(place, _)| *place).collect();
        let farthest = points
            .iter()
            .fold(0.0, |most: f32, point| most.max(point.abs().max_element()));
        let rounded = f64::from(farthest) * ROUNDED;
        let tolerance =
            |thick: f64| (LEVEL * grid.scale).min(LEVEL_SHARE * thick) + rounded * grid.scale;
        let wrapped = wrap(&places, tolerance).map_err(|why| match why {
            Unwrapped::Flat => Refused::Flat,
            Unwrapped::Many => Refused::Count,
        })?;
        if wrapped.corners.len() > MOST_CORNERS {
            return Err(Refused::Count);
        }
        let weighed = Weighed::of(wrapped.triangles.iter().map(|triangle| {
            triangle
                .corners
                .map(|corner| grid.at(&wrapped.corners[corner as usize]))
        }));
        // On the grid: what is as much on each side has its centre right in the middle, where the sums leave a hair.
        let centre = (weighed.centre * grid.scale).round() / grid.scale + grid.middle;
        let centre = centre.as_vec3() + Vec3::ZERO;
        let corners = wrapped.corners.iter().map(|place| {
            let rank = given.binary_search_by_key(place, |(place, _)| *place);
            given[rank.expect("a corner is one of the points")].1
        });
        let grouped = Grouped::of(&wrapped);
        let solid = Self::new(
            centre,
            corners.collect(),
            &wrapped,
            &grouped,
            &weighed.inertia,
        );
        let is_thick = |rank: &Face| rank.height - solid.still.lowest(rank.normal) >= THINNEST;
        if solid.faces.iter().all(is_thick) {
            Ok(solid)
        } else {
            Err(Refused::Flat)
        }
    }

    fn new(
        centre: Vec3,
        given: Vec<Vec3>,
        wrapped: &Wrapped,
        grouped: &Grouped,
        inertia: &DMat3,
    ) -> Self {
        let from_centre = |corner: &Vec3| (corner.as_dvec3() - centre.as_dvec3()).as_vec3();
        let corners: Vec<Vec3> = given.iter().map(from_centre).collect();
        let corners = corners.as_slice();
        let at = |corner: u32| corners[corner as usize].as_dvec3();
        let (mut faces, mut rims, mut sides) = (Vec::new(), Vec::new(), Vec::new());
        for rim in &grouped.faces {
            let first = at(rim[0]);
            let turns = rim.windows(2).map(|two| {
                let [one, next] = [at(two[0]) - first, at(two[1]) - first];
                one.cross(next)
            });
            // All its corners count, each by the area beside it. To add 0 turns a −0 into 0.
            let normal = turns.sum::<DVec3>().normalize() + DVec3::ZERO;
            let begin = rims.len();
            let outline = outline(rim, at, normal);
            for (place, &corner) in outline.iter().enumerate() {
                let next = outline[(place + 1) % outline.len()];
                let out = (at(next) - at(corner)).cross(normal).normalize();
                rims.push(corner as u8);
                sides.push(Side {
                    out: out.as_vec3(),
                    beyond: out.dot(at(corner)) as f32,
                });
            }
            let normal = normal.as_vec3();
            let heights = corners.iter().map(|corner| normal.dot(*corner));
            faces.push(Face {
                normal,
                height: heights.fold(f32::NEG_INFINITY, f32::max),
                rim: begin..rims.len(),
                corners: rim.iter().fold(0, |all, corner| all | 1 << corner),
            });
        }
        let edges = edges(&grouped.faces);
        let largest = |all: Vec3, corner: &Vec3| all.max(corner.abs());
        let mut hash = Hash::new();
        hash.vector(centre);
        for &corner in corners {
            hash.vector(corner + Vec3::ZERO);
        }
        let (along, own) = own_axes(inertia);
        Self {
            centre,
            given,
            still: Faceted::new(corners, &faces, &edges),
            rims,
            sides,
            edges,
            planes: planes(corners, wrapped, grouped),
            half_size: corners.iter().fold(Vec3::ZERO, largest),
            thinnest: faces
                .iter()
                .fold(f32::INFINITY, |least, face| least.min(face.height)),
            faces,
            inertia: along,
            own: own.map(DQuat::as_quat),
            hash: hash.finish(),
        }
    }

    /// The order of two hulls, by where their corners are from their centres: the same only for two that are the same there.
    pub fn order(&self, other: &Self) -> Ordering {
        let numbers = |solid: &Self| {
            let corners = (0..solid.still.count()).map(|rank| solid.still.corner(rank));
            let numbers = corners.flat_map(Vec3::to_array).map(f64::from);
            numbers.collect::<Vec<_>>()
        };
        let (one, two) = (numbers(self), numbers(other));
        first_unlike(&one, &two).then(one.len().cmp(&two.len()))
    }

    /// The face that looks the most this way.
    pub fn facing(&self, way: Vec3) -> usize {
        let (mut best, mut most) = (0, f32::NEG_INFINITY);
        for (rank, face) in self.faces.iter().enumerate() {
            let cosine = face.normal.dot(way);
            if cosine > most {
                (best, most) = (rank, cosine);
            }
        }
        best
    }

    /// The corners that go around a face, as they turn.
    pub fn rim(&self, face: usize) -> &[u8] {
        &self.rims[self.faces[face].rim.clone()]
    }

    /// The sides of a face, each from the corner of the same rank in [`rim`](Self::rim).
    pub fn sides(&self, face: usize) -> &[Side] {
        &self.sides[self.faces[face].rim.clone()]
    }

    /// How hard it is to turn around each of its [`own`](Self::own) axes, in kg·m².
    pub fn inertia(&self, mass: f32) -> Vec3 {
        (self.inertia * f64::from(mass)).as_vec3()
    }
}

/// Of the corners of a face, those that go around it, as they turn. One that what counts as level leaves a hair within the others, seen across the face, is not among them:
/// were it a millimetre from the next, the side between the two would go anywhere, and cut the face in its middle.
fn outline(rim: &[u32], at: impl Fn(u32) -> DVec3, normal: DVec3) -> Vec<u32> {
    let right = normal.any_orthonormal_vector();
    let up = normal.cross(right);
    let seen = |corner: u32| (right.dot(at(corner)), up.dot(at(corner)));
    let mut order = rim.to_vec();
    order.sort_by(|&one, &two| {
        let ((x, y), (other_x, other_y)) = (seen(one), seen(two));
        x.total_cmp(&other_x).then(y.total_cmp(&other_y))
    });
    // Those below from left to right, then those above back (A. M. Andrew, "Another efficient algorithm for convex hulls in two dimensions", 1979).
    let half = |corners: &mut dyn Iterator<Item = u32>| {
        let mut half: Vec<u32> = Vec::new();
        for corner in corners {
            while let [.., one, two] = half[..] {
                let ((x, y), (to_x, to_y)) = (seen(one), seen(two));
                let (at_x, at_y) = seen(corner);
                if (to_x - x) * (at_y - y) > (to_y - y) * (at_x - x) {
                    break;
                }
                half.pop();
            }
            half.push(corner);
        }
        half.pop();
        half
    };
    let mut outline = half(&mut order.iter().copied());
    outline.extend(half(&mut order.iter().rev().copied()));
    outline
}

/// Where these faces meet, each told by its corners as they turn.
fn edges(faces: &[Vec<u32>]) -> Vec<Edge> {
    let mut sides: Vec<([u32; 2], u8)> = Vec::new();
    for (rank, rim) in (0..).zip(faces) {
        let nexts = rim.iter().cycle().skip(1);
        sides.extend(rim.iter().zip(nexts).map(|(&from, &to)| ([from, to], rank)));
    }
    sides.sort_unstable();
    let of = |from: u32, to: u32| {
        let rank = sides.binary_search_by_key(&[from, to], |(side, _)| *side);
        sides[rank.expect("a closed shape has each side both ways")].1
    };
    let ways = sides.iter().filter(|([from, to], _)| from < to);
    ways.map(|&([from, to], face)| Edge {
        corners: [from as u8, to as u8],
        faces: [face, of(to, from)],
    })
    .collect()
}

/// As [`Solid::planes`].
fn planes(corners: &[Vec3], wrapped: &Wrapped, grouped: &Grouped) -> Vec<(DVec3, f64)> {
    let size = FARTHEST as f64;
    let mut planes = Vec::new();
    for (face, rim) in grouped.faces.iter().enumerate() {
        let of = grouped.of.iter().zip(&wrapped.triangles);
        let of: Vec<&Triangle> = of
            .filter(|(its, _)| **its == face)
            .map(|(_, triangle)| triangle)
            .collect();
        // One plane, if all its corners are in that of a triangle of it.
        let whole = of.iter().find(|triangle| {
            let mut places = rim.iter().map(|&corner| &wrapped.corners[corner as usize]);
            places.all(|place| triangle.under(place).abs() <= size * 1e-7)
        });
        let taken = match whole {
            Some(whole) => std::slice::from_ref(whole),
            None => &of,
        };
        planes.extend(taken.iter().map(|triangle| {
            // As the grid tells it: the corners as they are kept would turn a small one.
            let normal = DVec3::from_array(triangle.normal()).normalize() + DVec3::ZERO;
            let heights = corners.iter().map(|corner| normal.dot(corner.as_dvec3()));
            (normal, heights.fold(f64::NEG_INFINITY, f64::max))
        }));
    }
    planes
}

impl Grouped {
    /// Each face begins as the largest triangle that is in none, and takes those beside it whose corners are all in its plane, or under it by no more than the tolerance. Since
    /// each corner sticks out of what the others make by more than that, those of a face go around it, none in its middle nor in a hollow.
    fn of(wrapped: &Wrapped) -> Self {
        let triangles = &wrapped.triangles;
        let mut order: Vec<usize> = (0..triangles.len()).collect();
        order.sort_by(|&one, &two| triangles[two].area().total_cmp(&triangles[one].area()));
        let mut of = vec![usize::MAX; triangles.len()];
        let mut faces = Vec::new();
        for first in order {
            if of[first] != usize::MAX {
                continue;
            }
            let rank = faces.len();
            of[first] = rank;
            let mut taken = vec![first];
            let mut looked_at = 0;
            while let Some(&one) = taken.get(looked_at) {
                looked_at += 1;
                for beside in triangles[one].beside {
                    let beside = beside as usize;
                    let mut corners = triangles[beside].corners.iter();
                    let is_level = corners.all(|&corner| {
                        let place = &wrapped.corners[corner as usize];
                        triangles[first].under(place) <= wrapped.tolerance
                    });
                    if of[beside] == usize::MAX && is_level {
                        of[beside] = rank;
                        taken.push(beside);
                    }
                }
            }
            match rim_of(triangles, &of, rank, &taken) {
                Some(rim) => faces.push(rim),
                None => return Self::apart(triangles),
            }
        }
        let mut has: u64 = 0;
        for corner in faces.iter().flatten() {
            has |= 1 << corner;
        }
        if faces.len() < 4 || has.count_ones() as usize != wrapped.corners.len() {
            return Self::apart(triangles);
        }
        Self { faces, of }
    }

    /// Each triangle a face: what is always closed.
    fn apart(triangles: &[Triangle]) -> Self {
        Self {
            faces: triangles.iter().map(|one| one.corners.to_vec()).collect(),
            of: (0..triangles.len()).collect(),
        }
    }
}

/// The corners around the face of this rank, made of the triangles `taken`, as they turn; nothing if they do not go around once.
fn rim_of(triangles: &[Triangle], of: &[usize], rank: usize, taken: &[usize]) -> Option<Vec<u32>> {
    let mut next = [None; MOST_CORNERS];
    let mut count = 0;
    for &one in taken {
        let Triangle {
            corners, beside, ..
        } = &triangles[one];
        for side in 0..3 {
            if of[beside[side] as usize] != rank {
                let before = next[corners[side] as usize].replace(corners[(side + 1) % 3]);
                count += 1;
                if before.is_some() {
                    return None;
                }
            }
        }
    }
    let first = next.iter().position(Option::is_some)? as u32;
    let mut rim = vec![first];
    let mut here = next[first as usize]?;
    while here != first {
        rim.push(here);
        here = next[here as usize]?;
    }
    (rim.len() == count).then_some(rim)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawn::{Drawn, cases};

    /// The triples of these whose plane has all the others on one side, or in it: what the hull of them is made of, found without what is tested.
    fn around(corners: &[DVec3], level: f64) -> Vec<[DVec3; 3]> {
        let mut found = Vec::new();
        for (i, &a) in corners.iter().enumerate() {
            for (j, &b) in corners.iter().enumerate() {
                for &c in corners.iter().skip(i.max(j) + 1) {
                    let normal = (b - a).cross(c - a);
                    if i == j || normal.length() == 0.0 {
                        continue;
                    }
                    let normal = normal.normalize();
                    if corners
                        .iter()
                        .all(|corner| normal.dot(*corner - a) <= level)
                    {
                        found.push([a, b, c]);
                    }
                }
            }
        }
        found
    }

    fn distance(point: DVec3, [a, b, c]: [DVec3; 3]) -> f64 {
        let normal = (b - a).cross(c - a).normalize();
        let mut nearest = f64::INFINITY;
        let mut is_over = true;
        for (from, to) in [(a, b), (b, c), (c, a)] {
            let way = to - from;
            is_over &= normal.dot(way.cross(point - from)) >= 0.0;
            let along = (way.dot(point - from) / way.dot(way)).clamp(0.0, 1.0);
            nearest = nearest.min((from + way * along).distance(point));
        }
        if is_over {
            normal.dot(point - a).abs()
        } else {
            nearest
        }
    }

    /// How far a point is out of what these triples go around.
    fn out(point: DVec3, around: &[[DVec3; 3]]) -> f64 {
        let is_out = around
            .iter()
            .any(|&[a, b, c]| (b - a).cross(c - a).dot(point - a) > 0.0);
        let distances = around.iter().map(|&triple| distance(point, triple));
        if is_out {
            distances.fold(f64::INFINITY, f64::min)
        } else {
            0.0
        }
    }

    #[test]
    fn a_hull_is_closed_convex_and_around_its_points() {
        let mut drawn = Drawn(7);
        let (mut built, mut refused, mut apart) = (0, [0; 2], 0);
        for round in 0..ROUNDS {
            let points = drawn.points();
            let hull = match Hull::new(&points) {
                Ok(hull) => hull,
                Err(Refused::Flat) => {
                    refused[0] += 1;
                    continue;
                }
                Err(Refused::Count) => {
                    refused[1] += 1;
                    continue;
                }
                Err(other) => panic!("{other}"),
            };
            built += 1;
            let solid = hull.solid();
            let farthest = points
                .iter()
                .fold(0.0, |most: f32, point| most.max(point.abs().max_element()));
            let rounded = f64::from(farthest) * 5e-7;
            // Around the points, and of none but them.
            let corners: Vec<DVec3> = hull.corners().map(Vec3::as_dvec3).collect();
            for corner in &corners {
                let nearest = points
                    .iter()
                    .map(|point| point.as_dvec3().distance(*corner))
                    .fold(f64::INFINITY, f64::min);
                assert!(
                    nearest <= rounded,
                    "round {round}: a corner {nearest} from any point"
                );
            }
            let its = around(&corners, rounded * 0.01);
            let most = points
                .iter()
                .map(|point| out(point.as_dvec3(), &its))
                .fold(0.0, f64::max);
            assert!(
                most <= 1e-3 + 4.0 * rounded,
                "round {round}: a point {most} out of it"
            );
            // Made again of its corners, it is the same, and not only for who looks at these.
            let corners_alone: Vec<Vec3> = hull.corners().collect();
            let again = Hull::new(&corners_alone).expect("the corners of a hull");
            let told = |hull: &Hull| {
                let solid = hull.solid();
                let (still, own) = (&solid.still, solid.own);
                format!(
                    "{:?} {still:?} {own:?} {:?} {}",
                    solid.rims, solid.planes, solid.hash
                )
            };
            assert_eq!(told(&again), told(&hull), "round {round}");
            // Closed: as many corners and faces as edges, and two.
            let (faces, edges) = (solid.faces.len(), solid.edges.len());
            assert_eq!(corners.len() + faces, edges + 2, "round {round}");
            apart += usize::from((0..faces).all(|face| solid.rim(face).len() == 3) && faces > 4);
            let centred: Vec<DVec3> = (0..corners.len())
                .map(|rank| solid.still.corner(rank).as_dvec3())
                .collect();
            let size = f64::from(solid.half_size.max_element());
            let level = 1.5e-3_f64.min(0.03 * size) + 4.0 * rounded;
            for (rank, face) in solid.faces.iter().enumerate() {
                let rim = solid.rim(rank);
                assert!(rim.len() >= 3);
                let normal = face.normal.as_dvec3();
                assert!((normal.length() - 1.0).abs() < 1e-6);
                for (place, &corner) in rim.iter().enumerate() {
                    let under = f64::from(face.height) - normal.dot(centred[usize::from(corner)]);
                    assert!(
                        (-1e-6 * size..level).contains(&under),
                        "round {round}: a corner {under} under its face"
                    );
                    // It goes around one way, and each side has its all within.
                    let side = &solid.sides(rank)[place];
                    assert!(side.out.dot(face.normal).abs() < 1e-6);
                    for &other in rim {
                        let past = side.out.as_dvec3().dot(centred[usize::from(other)])
                            - f64::from(side.beyond);
                        assert!(
                            past <= 1e-6 * size,
                            "round {round}: a corner {past} past a side of its face"
                        );
                    }
                }
            }
            for edge in &solid.edges {
                let [one, other] = edge.faces.map(|face| solid.faces[usize::from(face)].normal);
                let [from, to] = edge.corners.map(|corner| centred[usize::from(corner)]);
                assert!(from.distance(to) > 0.0);
                // Two faces that are all but one may look a hair at each other, each being in the middle of what is level with it.
                let along = (to - from).normalize();
                let turn = one.as_dvec3().cross(other.as_dvec3()).dot(along);
                assert!(
                    turn > -0.1,
                    "round {round}: an edge that is not one: {turn}"
                );
            }
            // The planes that a ray meets have all in them, and each corner in three, or in two if it is all but on the side between these.
            for corner in &centred {
                let over = solid
                    .planes
                    .iter()
                    .map(|(normal, height)| normal.dot(*corner) - height);
                let on = over
                    .clone()
                    .filter(|over| over.abs() < 2e-6 * size + rounded)
                    .count();
                let over = over.fold(f64::NEG_INFINITY, f64::max);
                assert!(
                    over < 1e-6 * size,
                    "round {round}: a corner {over} over a plane"
                );
                assert!(on >= 2, "round {round}: a corner in {on} planes");
            }
        }
        println!("{built} built, {refused:?} refused, {apart} all in triangles");
        assert!(built > ROUNDS / 2);
    }

    const ROUNDS: usize = cases(3000);
}
