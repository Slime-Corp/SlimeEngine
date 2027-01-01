//! Where two flat shapes touch, one of which is a hull.
//!
//! By the same method as [two boxes](crate::collide): of the planes that may part them, those of the faces of each and those along an edge of each, the one that parts them the
//! most, or that they overlap the least along. Of the edges, two by two, only some can look at each other: the directions in which an edge is the farthest of its shape go from that of one
//! of its faces to that of the other, and those of two edges that touch cross (D. Gregorius, "The Separating Axis Test between Convex Polyhedra", 2013). Eight are told at once.

use std::ops::Range;

use slime_math::{Mat3, Real, Vec3, Vector3};

use crate::apart::are_apart;
use crate::bearing::may_bear;
use crate::collide::{Flat, PARALLEL, PREFERENCE, STEP, Whole};
use crate::hull::{CUBE, Edge, Face, Solid};
use crate::wide::{LANES, Wide, WideVec3};

/// The corners, the faces and the edges of a hull or of a box, as something sees them: turned along its axes, and from its centre.
#[derive(Clone, Debug, Default)]
pub(crate) struct Faceted {
    count: usize,
    /// By eights, the last one again in the places left.
    corners: Vec<WideVec3>,
    pub planes: Vec<Plane>,
    /// By eights too. In the places left, edges of no length.
    edges: Vec<Edges>,
    edge_count: usize,
}

/// The plane of a face.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Plane {
    /// Out of the shape.
    pub normal: Vec3,
    pub height: f32,
    /// How far that way the other end of the shape is: below the height.
    pub lowest: f32,
}

/// Eight edges.
#[derive(Clone, Copy, Debug, Default)]
struct Edges {
    from: WideVec3,
    /// Of length one.
    along: WideVec3,
    length: Wide,
    /// Out of the faces that have it, the first of which has it this way as its corners turn.
    beside: [WideVec3; 2],
}

impl Edges {
    /// Puts in this place the edge that is there in others.
    fn take(&mut self, place: usize, others: &Self, lane: usize) {
        self.from.set(place, others.from.get(lane));
        self.along.set(place, others.along.get(lane));
        self.length.0[place] = others.length.0[lane];
        for (beside, other) in self.beside.iter_mut().zip(&others.beside) {
            beside.set(place, other.get(lane));
        }
    }
}

/// An edge.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ridge {
    pub from: Vec3,
    /// Of length one.
    pub along: Vec3,
    pub length: f32,
    pub beside: [Vec3; 2],
}

impl Ridge {
    /// The nearest places of this edge and of a line which is not along it: each from where its own begins, that of the line, `apart` from that of the edge, kept between two.
    pub fn nearest(&self, apart: Vec3, line: Vec3, (least, most): (f32, f32)) -> (f32, f32) {
        let cosine = self.along.dot(line);
        let square_sine = (1.0 - cosine * cosine).max(PARALLEL * PARALLEL);
        let (a, b) = (apart.dot(self.along), apart.dot(line));
        let on_edge = ((a - b * cosine) / square_sine).clamp(0.0, self.length);
        (on_edge, (on_edge * cosine - b).clamp(least, most))
    }

    pub fn at(&self, along: f32) -> Vec3 {
        self.from + self.along * along
    }

    /// The direction across this edge and another that is not along it, out of the shape of this one, whose centre is at 0.
    fn across(&self, other: &Self) -> Vec3 {
        let across = self.along.cross(other.along);
        let out = if across.dot(self.from) < 0.0 {
            -across
        } else {
            across
        };
        out.normalize()
    }

    /// Whether the edge is the farthest of its shape along this direction, which is across it: one between those of its two faces.
    pub fn has(&self, way: Vec3) -> bool {
        let [one, other] = self.beside;
        one.cross(way).dot(self.along) >= 0.0 && way.cross(other).dot(self.along) >= 0.0
    }
}

impl Faceted {
    pub fn new(corners: &[Vec3], faces: &[Face], edges: &[Edge]) -> Self {
        let mut wide = vec![WideVec3::default(); corners.len().div_ceil(LANES)];
        for lane in 0..wide.len() * LANES {
            let corner = corners[lane.min(corners.len() - 1)];
            wide[lane / LANES].set(lane % LANES, corner);
        }
        let mut all = vec![Edges::default(); edges.len().div_ceil(LANES)];
        for (rank, edge) in edges.iter().enumerate() {
            let (edges, lane) = (&mut all[rank / LANES], rank % LANES);
            let [from, to] = edge.corners.map(|corner| corners[corner as usize]);
            let (along, length) = (to.as_dvec3() - from.as_dvec3()).direction_and_length();
            edges.from.set(lane, from);
            edges.along.set(lane, along.as_vec3());
            edges.length.0[lane] = length as f32;
            for (beside, face) in edges.beside.iter_mut().zip(edge.faces) {
                beside.set(lane, faces[face as usize].normal);
            }
        }
        let planes = faces.iter().map(|&Face { normal, height, .. }| {
            let ends = corners.iter().map(|corner| normal.dot(*corner));
            Plane {
                normal,
                height,
                lowest: ends.fold(f32::INFINITY, f32::min),
            }
        });
        Self {
            count: corners.len(),
            corners: wide,
            planes: planes.collect(),
            edges: all,
            edge_count: edges.len(),
        }
    }

    /// Becomes that of a shape, turned along these axes and whose centre is there.
    pub fn see(&mut self, shape: Shown, axes: &Mat3, offset: Vec3) {
        let Shown { solid, stretch } = shape;
        let still = &solid.still;
        let wide = |vector: Vec3| WideVec3::splat(vector);
        let columns = [axes.x_axis, axes.y_axis, axes.z_axis].map(wide);
        let turn = |vector: WideVec3, from: WideVec3| {
            from.plus(columns[0], vector.x)
                .plus(columns[1], vector.y)
                .plus(columns[2], vector.z)
        };
        let (still_there, none) = (wide(offset), WideVec3::default());
        let stretched = |vector: WideVec3| {
            stretch.map_or(vector, |by| WideVec3 {
                x: vector.x * Wide::splat(by.x),
                y: vector.y * Wide::splat(by.y),
                z: vector.z * Wide::splat(by.z),
            })
        };
        (self.count, self.edge_count) = (still.count, still.edge_count);
        self.corners.clear();
        let corners = still.corners.iter();
        self.corners
            .extend(corners.map(|&corners| turn(stretched(corners), still_there)));
        self.planes.clear();
        self.planes.extend(still.planes.iter().map(|plane| {
            let normal = *axes * plane.normal;
            let (height, lowest) = stretch.map_or((plane.height, plane.lowest), |by| {
                let half = by.dot(plane.normal.abs());
                (half, -half)
            });
            let middle = normal.dot(offset);
            Plane {
                normal,
                height: height + middle,
                lowest: lowest + middle,
            }
        }));
        self.edges.clear();
        self.edges.extend(still.edges.iter().map(|edges| Edges {
            from: turn(stretched(edges.from), still_there),
            along: turn(edges.along, none),
            // Those of a box are along its axes.
            length: stretch.map_or(edges.length, |by| {
                let by = edges.along.dot(wide(by));
                edges.length * by.max(-by)
            }),
            beside: edges.beside.map(|beside| turn(beside, none)),
        }));
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn corner(&self, rank: usize) -> Vec3 {
        self.corners[rank / LANES].get(rank % LANES)
    }

    pub fn edge(&self, rank: usize) -> Ridge {
        let (edges, lane) = (&self.edges[rank / LANES], rank % LANES);
        Ridge {
            from: edges.from.get(lane),
            along: edges.along.get(lane),
            length: edges.length.0[lane],
            beside: edges.beside.map(|beside| beside.get(lane)),
        }
    }

    /// How far along `way` the corner that is the least far is.
    #[inline]
    pub fn lowest(&self, way: Vec3) -> f32 {
        let way = WideVec3::splat(way);
        let mut least = Wide::splat(f32::INFINITY);
        for corners in &self.corners {
            least = least.min(way.dot(*corners));
        }
        let least = least.0;
        least.into_iter().fold(
            f32::INFINITY,
            |least, its| if its < least { its } else { least },
        )
    }

    /// How far it goes along each axis of the world once turned along `axes`, from its centre: the least, then the most.
    pub fn ends(&self, axes: &Mat3) -> (Vec3, Vec3) {
        let ways = axes.transpose();
        let least = [ways.x_axis, ways.y_axis, ways.z_axis].map(|way| self.lowest(way));
        let most = [ways.x_axis, ways.y_axis, ways.z_axis].map(|way| -self.lowest(-way));
        (Vec3::from_array(least), Vec3::from_array(most))
    }

    /// The place of a corner that is the least far along `way`.
    fn lowest_place(&self, way: Vec3) -> Vec3 {
        self.corner(self.lowest_corner(way))
    }

    /// The first of the corners that are the least far along `way`.
    fn lowest_corner(&self, way: Vec3) -> usize {
        let least = self.lowest(way);
        let way = WideVec3::splat(way);
        for (block, corners) in self.corners.iter().enumerate() {
            let is_least = |its: &f32| *its == least;
            if let Some(lane) = way.dot(*corners).0.iter().position(is_least) {
                return block * LANES + lane;
            }
        }
        0
    }

    /// The face that is laid on something whose own face looks along `normal`: of those that have its lowest corner, the one that looks the most against it.
    pub fn face_against(&self, solid: &Solid, normal: Vec3) -> usize {
        let corner = self.lowest_corner(normal);
        let (mut best, mut least) = (0, f32::INFINITY);
        for (rank, (face, plane)) in solid.faces.iter().zip(&self.planes).enumerate() {
            if face.corners >> corner & 1 == 0 {
                continue;
            }
            let cosine = plane.normal.dot(normal);
            if cosine < least {
                (best, least) = (rank, cosine);
            }
        }
        best
    }

    /// The corners that are not on a face.
    pub fn corners_out_of(&self, solid: &Solid, face: usize) -> impl Iterator<Item = Vec3> + '_ {
        let has = solid.faces[face].corners;
        let out = (0..self.count).filter(move |rank| has >> rank & 1 == 0);
        out.map(|rank| self.corner(rank))
    }

    /// The corners of a face, as they turn.
    pub fn rim<'a>(
        &'a self,
        solid: &'a Solid,
        face: usize,
    ) -> impl ExactSizeIterator<Item = Vec3> + Clone + 'a {
        let rim = solid.rim(face).iter();
        rim.map(|&corner| self.corner(usize::from(corner)))
    }

    /// The edges by which the shape may touch a side of a triangle that goes `along`, whose triangle is not on the side of `out`: the rank of each, and the direction across both, into the
    /// triangle.
    ///
    /// The shape goes around the side by an edge of whose faces one looks more that way, and the other less, and that edge is the farthest of its shape along the direction across them
    /// that is between those of these faces.
    pub fn edges_across(&self, along: Vec3, out: Vec3) -> impl Iterator<Item = (usize, Vec3)> + '_ {
        let (along, out) = (WideVec3::splat(along), WideVec3::splat(out));
        let blocks = self.edges.iter().enumerate();
        blocks.flat_map(move |(block, edges)| {
            let [one, other] = edges.beside.map(|beside| beside.dot(along));
            let across = edges.along.cross(along);
            let middle = edges.beside[0].plus(edges.beside[1], Wide::splat(1.0));
            let inwards = Wide::splat(1.0);
            let inwards = middle.dot(across).above_zero(-inwards, inwards);
            let square_sine = across.dot(across);
            let is_crossed = square_sine - Wide::splat(PARALLEL * PARALLEL);
            let is_there = (-(one * other))
                .min(is_crossed)
                .min(across.dot(out) * inwards);
            let size = inwards / square_sine.sqrt();
            let lanes = (0..LANES).filter(move |&lane| is_there.0[lane] > 0.0);
            lanes.map(move |lane| (block * LANES + lane, across.get(lane) * size.0[lane]))
        })
    }

    /// The edge that is the nearest to a segment, or to a point, whose centre is there and which goes to `half` from it on each side: that edge, where on the segment, from −1 to 1,
    /// and how far. As [`nearest`](crate::round::nearest), eight at a time.
    pub fn nearest_edge(&self, centre: Vec3, half: Vec3) -> (Ridge, f32, f32) {
        let (wide_centre, wide_half) = (WideVec3::splat(centre), WideVec3::splat(half));
        let square = Wide::splat(half.length_squared());
        let (one, none) = (Wide::splat(1.0), Wide::ZERO);
        // Any for a point, whose place on itself is 0.
        let over_square = square.above_zero(one / square, none);
        let within = |along: Wide| along.max(-one).min(one);
        let (mut best, mut least) = ((0, 0.0), f32::INFINITY);
        for (block, edges) in self.edges.iter().enumerate() {
            let apart = wide_centre - edges.from;
            let cosine = wide_half.dot(edges.along);
            let (on_half, on_edge) = (wide_half.dot(apart), edges.along.dot(apart));
            let square_sine = square - cosine * cosine;
            let lines = within((cosine * on_edge - on_half) / square_sine);
            let is_crossed = square_sine - square * Wide::splat(PARALLEL * PARALLEL);
            let first = is_crossed.above_zero(lines, none);
            let on = first.mul_add(cosine, on_edge).max(none).min(edges.length);
            let along = within((cosine * on - on_half) * over_square);
            let way = apart.plus(wide_half, along).plus(edges.along, -on);
            for (lane, &distance) in way.dot(way).0.iter().enumerate() {
                if distance < least {
                    (best, least) = ((block * LANES + lane, along.0[lane]), distance);
                }
            }
        }
        // The places left in the last eight are at the centre of the shape: an edge is always nearer to what is out of it.
        (self.edge(best.0), best.1, least.sqrt())
    }

    /// Keeps those of the edges along which something that has a corner there may be parted from this shape by more than `level`.
    ///
    /// The directions in which an edge is the farthest of its shape go from that of one of its faces to that of the other. Along any of these, the other shape is at most as
    /// far from the edge as its corner is, and that corner at most as far as along the one of the two faces where it is the most: as a share of how long a direction between these two is, which is
    /// shorter than them, if it is above 0.
    fn sift(&self, corner: Vec3, level: f32, sifted: &mut Sifted) {
        let Sifted { ranks, edges: kept } = sifted;
        ranks.clear();
        kept.clear();
        let corner = WideVec3::splat(corner);
        let (wide_level, half) = (Wide::splat(level), Wide::splat(0.5));
        for (block, edges) in self.edges.iter().enumerate() {
            let away = corner - edges.from;
            let [one, other] = edges.beside.map(|beside| beside.dot(away));
            let least = if level > 0.0 {
                let middle = edges.beside[0].plus(edges.beside[1], Wide::splat(1.0));
                wide_level * middle.dot(middle).sqrt() * half
            } else {
                wide_level
            };
            let may_part = one.max(other) - least;
            if may_part
                .0
                .iter()
                .fold(0.0, |most, its| if *its > most { *its } else { most })
                <= 0.0
            {
                continue;
            }
            for (lane, &may_part) in may_part.0.iter().enumerate() {
                let rank = block * LANES + lane;
                if may_part <= 0.0 || rank >= self.edge_count {
                    continue;
                }
                if ranks.len() % LANES == 0 {
                    kept.push(Edges::default());
                }
                let (last, place) = (kept.len() - 1, ranks.len() % LANES);
                kept[last].take(place, edges, lane);
                ranks.push(rank);
            }
        }
    }

    /// The gap between an edge of this shape, whose centre is at 0, and each of `others`, along the direction across both and out of this one. Without end below 0 for those that
    /// do not look at each other, or that are all but along each other.
    #[inline]
    fn gaps(edge: &WideRidge, others: &Edges) -> Wide {
        let [one, two] = others.beside.map(|beside| beside.dot(edge.along));
        let [three, four] = edge.beside.map(|beside| beside.dot(others.along));
        // Each pair of faces is on both sides of the other edge, and the two arcs cross on this side of their sphere, not on the other.
        let looks = (-(one * two)).min(-(three * four)).min(-(one * four));
        let across = edge.along.cross(others.along);
        let sine = across.dot(across).sqrt();
        let gap = across.dot(others.from - edge.from) / sine;
        let outwards = across.dot(edge.from).above_zero(gap, -gap);
        let none = Wide::splat(f32::NEG_INFINITY);
        let gap = (sine - Wide::splat(PARALLEL)).above_zero(outwards, none);
        looks.above_zero(gap, none)
    }
}

/// An edge, eight times.
struct WideRidge {
    from: WideVec3,
    along: WideVec3,
    beside: [WideVec3; 2],
}

impl WideRidge {
    fn new(edge: &Ridge) -> Self {
        Self {
            from: WideVec3::splat(edge.from),
            along: WideVec3::splat(edge.along),
            beside: edge.beside.map(WideVec3::splat),
        }
    }
}

/// A flat shape, whose place and turn are told apart: a hull, or a cube stretched into a box.
#[derive(Clone, Copy)]
pub(crate) struct Shown<'a> {
    pub solid: &'a Solid,
    stretch: Option<Vec3>,
}

impl<'a> Shown<'a> {
    /// This flat shape.
    pub fn new(shape: Whole<'a>) -> Self {
        match shape.solid {
            Some(solid) => Self {
                solid,
                stretch: None,
            },
            None => Self {
                solid: CUBE.solid(),
                stretch: Some(shape.turned.half_size),
            },
        }
    }

    /// Its corner that is the least far along `way`, which is along its own axes: one of them if several are.
    pub fn lowest(&self, way: Vec3) -> Vec3 {
        match self.stretch {
            Some(Vec3 { x, y, z }) => {
                -Vec3::new(x.copysign(way.x), y.copysign(way.y), z.copysign(way.z))
            }
            None => self.solid.still.lowest_place(way),
        }
    }

    /// How far its nearest face is from its centre.
    fn thinnest(&self) -> f32 {
        match self.stretch {
            Some(half_size) => half_size.min_element(),
            None => self.solid.thinnest,
        }
    }
}

/// What looks for where flat shapes touch, kept only so that its memory is.
#[derive(Debug, Default)]
pub(crate) struct Comparing {
    first: Faceted,
    second: Faceted,
    /// How far apart the two are along each face of the first, then of the second.
    gaps: Vec<f32>,
    sifted: [Sifted; 2],
    rim: Rim<f32>,
}

/// Those of the edges of a shape along which it may be parted the most.
#[derive(Debug, Default)]
struct Sifted {
    ranks: Vec<usize>,
    /// By eights. In the places left, edges of no length.
    edges: Vec<Edges>,
}

/// The corners of a face as it is cut.
#[derive(Debug, Default)]
pub(crate) struct Rim<T> {
    pub corners: Vec<Vector3<T>>,
    cut: Vec<Vector3<T>>,
}

impl<T: Real> Rim<T> {
    /// Becomes the corners of a face, as they turn.
    pub fn begin(&mut self, corners: impl Iterator<Item = Vector3<T>>) {
        self.corners.clear();
        self.corners.extend(corners);
    }

    /// Keeps what of it is not farther than that along `out`.
    pub fn cut(&mut self, out: Vector3<T>, beyond: T) {
        self.cut.clear();
        let Some(&last) = self.corners.last() else {
            return;
        };
        let inside = |corner: Vector3<T>| beyond - out.dot(corner);
        let (mut before, mut was) = (last, inside(last));
        for &corner in &self.corners {
            let is = inside(corner);
            if (was >= T::ZERO) != (is >= T::ZERO) {
                self.cut
                    .push(before + (corner - before) * (was / (was - is)));
            }
            if is >= T::ZERO {
                self.cut.push(corner);
            }
            (before, was) = (corner, is);
        }
        std::mem::swap(&mut self.corners, &mut self.cut);
    }

    /// Keeps what of it is over or under another face, seen across this one, whose corners are these as they turn.
    fn cut_by(
        &mut self,
        corners: impl ExactSizeIterator<Item = Vector3<T>> + Clone,
        normal: Vector3<T>,
    ) {
        let nexts = corners.clone().cycle().skip(1);
        for (from, to) in corners.zip(nexts) {
            let out = (to - from).cross(normal);
            self.cut(out, out.dot(from));
        }
    }
}

impl Rim<f32> {
    /// Calls `found` with each place of a shape where it is against a face of another, and with its gap to the plane of this face: the corners of its own face that is the most
    /// against it, cut by what is over the other.
    ///
    /// A rock that strikes by one end turns, and its other end is on another face: of either shape, what [may bear](may_bear) within the step is told too, to be chosen among.
    /// None is told deeper than `least`, by which the two would come apart.
    fn lay(
        &mut self,
        (on, solid, face): (&Faceted, &Solid, usize),
        (other, other_solid): (&Faceted, &Solid),
        (least, reach): (f32, f32),
        mut found: impl FnMut(Vec3, f32),
    ) {
        let Plane { normal, height, .. } = on.planes[face];
        let against = other.face_against(other_solid, normal);
        self.begin(other.rim(other_solid, against));
        self.cut_by(on.rim(solid, face), normal);
        for &corner in &self.corners {
            let gap = normal.dot(corner) - height;
            if gap <= reach {
                found(corner, gap);
            }
        }
        let soon = may_bear(reach);
        for corner in other.corners_out_of(other_solid, against) {
            let gap = normal.dot(corner) - height;
            if gap <= soon && is_within(on.rim(solid, face), normal, corner) {
                found(corner, gap);
            }
        }
        let its = other.planes[against];
        let slant = -its.normal.dot(normal);
        if slant < ASIDE {
            return;
        }
        for corner in on.corners_out_of(solid, face) {
            let gap = (its.normal.dot(corner) - its.height) / slant;
            if gap <= soon && is_within(other.rim(other_solid, against), its.normal, corner) {
                let gap = if gap < least { least } else { gap };
                found(corner + normal * gap, gap);
            }
        }
    }
}

/// Whether a place is over a face that has these corners, as they turn, seen across it.
fn is_within(
    corners: impl ExactSizeIterator<Item = Vec3> + Clone,
    normal: Vec3,
    place: Vec3,
) -> bool {
    let nexts = corners.clone().cycle().skip(1);
    corners
        .zip(nexts)
        .all(|(from, to)| (to - from).cross(normal).dot(place - from) <= 0.0)
}

/// What parts two shapes the most.
#[derive(Clone, Copy, Debug)]
enum Feature {
    /// This face of the first.
    First(usize),
    Second(usize),
    /// An edge of each.
    Edges(usize, usize),
}

/// The rank of the largest of these, the first if several are, and it.
fn widest(gaps: &[f32]) -> (usize, f32) {
    let (mut best, mut most) = (0, f32::NEG_INFINITY);
    for (rank, &gap) in gaps.iter().enumerate() {
        if gap > most {
            (best, most) = (rank, gap);
        }
    }
    (best, most)
}

impl Comparing {
    /// As [`boxes`](crate::collide::boxes), for two flat shapes, one of which is a hull at least: whether the first touches the second, whose centre is `offset` from its own,
    /// or is about to, and where.
    pub fn touch(
        &mut self,
        first: Whole,
        second: Whole,
        offset: Vec3,
        reach: f32,
        flat: &mut Flat,
    ) -> bool {
        let (one, two) = (Shown::new(first), Shown::new(second));
        let (first, second) = (first.turned, second.turned);
        // All is along the axes of the first, and from its centre.
        let to_own = first.axes.transpose();
        let (axes, offset) = (to_own * second.axes, to_own * offset);
        if are_apart(&one, &two, &axes, offset, reach) {
            return false;
        }
        self.second.see(two, &axes, offset);
        if one.stretch.is_some() {
            self.first.see(one, &Mat3::IDENTITY, Vec3::ZERO);
        }
        let Self {
            first: stretched,
            second: others,
            gaps,
            sifted,
            rim,
        } = self;
        let own = if one.stretch.is_some() {
            &*stretched
        } else {
            &one.solid.still
        };
        let step = STEP.min(0.1 * one.thinnest().min(two.thinnest()));
        gaps.clear();
        for (planes, other, centre, thinnest) in [
            (&own.planes, &*others, offset, two.thinnest()),
            (&others.planes, own, Vec3::ZERO, one.thinnest()),
        ] {
            // No farther apart than the ball in the other is. Of those that are not the widest by this alone, nothing more is asked.
            let first = gaps.len();
            let most = |plane: &Plane| plane.normal.dot(centre) - plane.height - thinnest;
            gaps.extend(planes.iter().map(most));
            let (widest, _) = widest(&gaps[first..]);
            let gap = |plane: &Plane| other.lowest(plane.normal) - plane.height;
            let enough = gap(&planes[widest]).min(-step);
            for (plane, its) in planes.iter().zip(&mut gaps[first..]) {
                if *its < enough {
                    continue;
                }
                *its = gap(plane);
                if *its > reach {
                    return false;
                }
            }
        }
        let (of_first, of_second) = (0..own.planes.len(), own.planes.len()..gaps.len());
        if passes(&own.planes, &gaps[of_first.clone()], step)
            || passes(&others.planes, &gaps[of_second.clone()], step)
        {
            return false;
        }
        let (face, wider) = best_of(own, others, gaps, [of_first, of_second], sifted);
        let mut lay = |(feature, gap): (Feature, f32), flat: &mut Flat| {
            flat.begin(Vec3::ZERO);
            if gap <= reach {
                rim.lay_by(
                    feature,
                    gap,
                    [(own, one.solid), (&*others, two.solid)],
                    reach,
                    flat,
                );
            }
        };
        match wider {
            Some(wider) if wider.1 > face.1 + PREFERENCE => lay(wider, flat),
            _ => lay(face, flat),
        }
        // By a face, unless nothing bears on it: what touches by an edge right beside it would fall until the edge is the wider by that much, and so on without end.
        if let Some(wider) = wider {
            let nearest = flat.points().iter().map(|point| point.gap);
            if nearest.fold(f32::INFINITY, f32::min) > wider.1 + PREFERENCE {
                lay(wider, flat);
            }
        }
        flat.turn(&first.axes);
        !flat.points().is_empty()
    }
}

impl Rim<f32> {
    /// Writes in `flat` where two shapes touch by this feature, along which they are so far apart.
    fn lay_by(
        &mut self,
        feature: Feature,
        gap: f32,
        [(own, own_solid), (others, other_solid)]: [(&Faceted, &Solid); 2],
        reach: f32,
        flat: &mut Flat,
    ) {
        match feature {
            Feature::First(face) => {
                let normal = own.planes[face].normal;
                flat.begin(normal);
                let on = (own, own_solid, face);
                self.lay(on, (others, other_solid), (gap, reach), |corner, gap| {
                    flat.push(corner - normal * (gap * 0.5), gap);
                });
            }
            Feature::Second(face) => {
                let normal = others.planes[face].normal;
                flat.begin(-normal);
                let on = (others, other_solid, face);
                self.lay(on, (own, own_solid), (gap, reach), |corner, gap| {
                    flat.push(corner - normal * (gap * 0.5), gap);
                });
            }
            Feature::Edges(one, two) => {
                let (one, two) = (own.edge(one), others.edge(two));
                flat.begin(one.across(&two));
                let (on_one, on_two) =
                    one.nearest(two.from - one.from, two.along, (0.0, two.length));
                flat.push((one.at(on_one) + two.at(on_two)) * 0.5, gap);
            }
        }
    }
}

/// Whether two shapes only pass each other at an edge, as [two boxes may](crate::collide::STEP): they overlap by less than a step, or not yet, along the directions of two faces of
/// one, which are not nearly the same.
fn passes(planes: &[Plane], gaps: &[f32], step: f32) -> bool {
    let (face, gap) = widest(gaps);
    gap > -step
        && planes.iter().zip(gaps).any(|(other, gap)| {
            gap.abs() < step && other.normal.dot(planes[face].normal).abs() < ASIDE
        })
}

/// The cosine of the angle between two faces below which something may pass along both at once.
const ASIDE: f32 = 0.5;

/// The face that parts the two the most, and by how much, that of the first if they are level; then what parts them more, if anything does: the other's face or two edges. `gaps` are those
/// along the faces of each.
fn best_of(
    own: &Faceted,
    others: &Faceted,
    gaps: &[f32],
    [of_first, of_second]: [Range<usize>; 2],
    sifted: &mut [Sifted; 2],
) -> ((Feature, f32), Option<(Feature, f32)>) {
    let (rank, gap) = widest(&gaps[of_first]);
    let (other_rank, other_gap) = widest(&gaps[of_second]);
    let other_face = (Feature::Second(other_rank), other_gap);
    let (best, way) = if other_gap > gap + PREFERENCE {
        (other_face, -others.planes[other_rank].normal)
    } else {
        ((Feature::First(rank), gap), own.planes[rank].normal)
    };
    let mut wider = (other_gap > best.1).then_some(other_face);
    let mut most = best.1.max(other_gap);
    let [its, other_its] = sifted;
    own.sift(others.lowest_place(way), most, its);
    others.sift(own.lowest_place(-way), most, other_its);
    for &rank in &its.ranks {
        let edge = own.edge(rank);
        let wide = WideRidge::new(&edge);
        for (block, eight) in other_its.edges.iter().enumerate() {
            let gaps = Faceted::gaps(&wide, eight);
            for (lane, &gap) in gaps.0.iter().enumerate() {
                if gap > most {
                    let other = other_its.ranks[block * LANES + lane];
                    // An edge of a millimetre may lean to the faces beside it, which are level but for a hair: the farthest corners tell.
                    let normal = edge.across(&others.edge(other));
                    let gap = others.lowest(normal) + own.lowest(-normal);
                    if gap > most {
                        most = gap;
                        wider = Some((Feature::Edges(rank, other), gap));
                    }
                }
            }
        }
    }
    (best, wider)
}

#[cfg(test)]
mod tests {
    use slime_math::{DVec3, Quat};

    use super::*;
    use crate::collide::{Point, Turned, boxes};
    use crate::drawn::{Drawn, cases};
    use crate::hull::Hull;
    use crate::shape::Shape;

    fn whole<'a>(turned: &'a Turned, shape: &'a Shape) -> Whole<'a> {
        Whole {
            turned,
            solid: shape.solid(),
        }
    }

    fn corners_of(shape: &Shape, axes: &Mat3, at: Vec3) -> Vec<DVec3> {
        let corners: Vec<Vec3> = match shape {
            Shape::Hull(hull) => hull
                .corners()
                .map(|corner| corner - shape.centre())
                .collect(),
            Shape::Box { half_size } => CUBE.corners().map(|corner| corner * *half_size).collect(),
            _ => unreachable!("flat shapes alone"),
        };
        let turned = corners.iter().map(|corner| *axes * *corner + at);
        turned.map(Vec3::as_dvec3).collect()
    }

    /// The widest gap between two shapes along the directions of their faces and across any edge of one and any of the other, found without leaving any out.
    fn widest_gap(one: [&Shape; 2], axes: [&Mat3; 2], offset: Vec3) -> f64 {
        let solid = |shape: &Shape| match shape {
            Shape::Hull(hull) => hull.clone(),
            _ => CUBE.clone(),
        };
        let solids = one.map(solid);
        let corners = [
            corners_of(one[0], axes[0], Vec3::ZERO),
            corners_of(one[1], axes[1], offset),
        ];
        let gap = |way: DVec3| {
            let along = |corners: &[DVec3]| {
                let along = corners.iter().map(|corner| way.dot(*corner));
                along.fold((f64::INFINITY, f64::NEG_INFINITY), |(least, most), its| {
                    (least.min(its), most.max(its))
                })
            };
            let [(_, high), (low, _)] = [along(&corners[0]), along(&corners[1])];
            low - high
        };
        let mut widest = f64::NEG_INFINITY;
        for (sign, (solid, axes)) in [1.0, -1.0].into_iter().zip(solids.iter().zip(axes)) {
            for face in &solid.solid().faces {
                widest = widest.max(gap((*axes * face.normal).as_dvec3() * sign));
            }
        }
        let ways = |rank: usize| {
            let solid: &Hull = &solids[rank];
            let edges = solid.solid().edges.iter().map(|edge| {
                let [from, to] = edge
                    .corners
                    .map(|corner| corners[rank][usize::from(corner)]);
                (to - from).normalize()
            });
            edges.collect::<Vec<_>>()
        };
        let (ways, others) = (ways(0), ways(1));
        for way in &ways {
            for other in &others {
                let across = way.cross(*other);
                if across.length() > f64::from(PARALLEL) {
                    let across = across.normalize();
                    widest = widest.max(gap(across)).max(gap(-across));
                }
            }
        }
        widest
    }

    /// A box or a rock, and how it is turned.
    fn shape(drawn: &mut Drawn) -> Shape {
        if drawn.among(4) == 0 {
            let half_size = (drawn.place().abs() + Vec3::splat(0.1)) * 0.6;
            return Shape::Box { half_size };
        }
        let away = drawn.place();
        let size = [1.0, 0.05][drawn.among(2)];
        let points = drawn.rock().into_iter().map(|point| point * size + away);
        let points: Vec<Vec3> = points.collect();
        Shape::Hull(Hull::new(&points).expect("a rock"))
    }

    #[test]
    fn two_hulls_part_along_the_widest_gap() {
        let mut drawn = Drawn(11);
        let (mut comparing, mut flat) = (Comparing::default(), Flat::default());
        let (mut touched, mut none, mut passed) = (0, 0, 0);
        for round in 0..ROUNDS {
            let shapes = [shape(&mut drawn), shape(&mut drawn)];
            if shapes.iter().all(|shape| shape.solid().is_none()) {
                continue;
            }
            let axes = [drawn.turn(), drawn.turn()].map(Mat3::from_quat);
            let [first, second] = [0, 1].map(|rank| Turned::new(&shapes[rank], axes[rank]));
            // Brought to all but touch, along the way between the two, or overlap by more.
            let way = drawn.place().normalize_or(Vec3::Y);
            let mut offset = way * 6.0;
            let seen = [&shapes[0], &shapes[1]];
            for _ in 0..30 {
                let gap = widest_gap(seen, [&axes[0], &axes[1]], offset) as f32;
                offset -= way * (gap - 0.001).max(0.0);
            }
            let deep = [0.0, -0.015, 0.01, 0.1, 0.5][drawn.among(5)];
            offset -= way * deep;
            let (reach, exact) = (0.02, widest_gap(seen, [&axes[0], &axes[1]], offset) as f32);
            let found = comparing.touch(
                whole(&first, &shapes[0]),
                whole(&second, &shapes[1]),
                offset,
                reach,
                &mut flat,
            );
            if !found {
                // Too far, or passing at an edge.
                none += usize::from(exact > reach - 1e-4);
                passed += usize::from(exact <= reach - 1e-4);
                continue;
            }
            touched += 1;
            assert!(exact <= reach + 1e-4, "round {round}: {exact} apart");
            let [corners, others] = [
                corners_of(&shapes[0], &axes[0], Vec3::ZERO),
                corners_of(&shapes[1], &axes[1], offset),
            ];
            let normal = flat.normal.as_dvec3();
            assert!((normal.length() - 1.0).abs() < 1e-5);
            let most = corners
                .iter()
                .map(|at| normal.dot(*at))
                .fold(f64::NEG_INFINITY, f64::max);
            let least = others
                .iter()
                .map(|at| normal.dot(*at))
                .fold(f64::INFINITY, f64::min);
            let gap = (least - most) as f32;
            assert!(
                (gap - exact).abs() < 2.0 * PREFERENCE + 1e-4,
                "round {round}: {gap} along the direction found, {exact} along the widest: {shapes:?}"
            );
            let deepest = flat
                .points()
                .iter()
                .fold(f32::INFINITY, |least, point| least.min(point.gap));
            assert!(
                deepest > gap - 3e-3,
                "round {round}: {deepest} deep for {gap}"
            );
            for &Point { at, gap } in flat.points() {
                let at = at.as_dvec3();
                // Half-way between the two, each of which has a place there.
                assert!(at.is_finite() && gap <= reach, "round {round}: {at} {gap}");
                let along = normal.dot(at);
                assert!(
                    along < most + 0.02 && along > least - 0.02,
                    "round {round}: {along} of {least} to {most}"
                );
            }
        }
        println!("{touched} touch, {none} too far, {passed} pass");
        // One in a hundred, and one of the few rounds of a debug build.
        assert!(touched > ROUNDS / 3 && passed <= touched.div_ceil(100));
    }

    /// Of two stones some centimetres wide, whose faces part them all but as much as their edges, what touches is told: not a face on which nothing bears.
    #[test]
    fn two_stones_are_held_by_what_is_near() {
        let mut drawn = Drawn(23);
        let (mut comparing, mut flat) = (Comparing::default(), Flat::default());
        let (mut touched, mut aloof) = (0, 0);
        for _ in 0..ROUNDS * 5 {
            let stones = [(); 2].map(|()| {
                let points = drawn.rock().into_iter().map(|point| point * 0.05);
                Shape::Hull(Hull::new(&points.collect::<Vec<_>>()).expect("a stone"))
            });
            let axes = [drawn.turn(), drawn.turn()].map(Mat3::from_quat);
            let turned = [0, 1].map(|rank| Turned::new(&stones[rank], axes[rank]));
            let [first, second] = [0, 1].map(|rank| whole(&turned[rank], &stones[rank]));
            let [corners, others] =
                [0, 1].map(|rank| corners_of(&stones[rank], &axes[rank], Vec3::ZERO));
            let apart = |way: Vec3, offset: Vec3| {
                let along = |corner: &DVec3| way.as_dvec3().dot(*corner) as f32;
                let high = corners.iter().map(along).fold(f32::NEG_INFINITY, f32::max);
                let low = others.iter().map(along).fold(f32::INFINITY, f32::min);
                way.dot(offset) + low - high
            };
            let way = drawn.place().normalize_or(Vec3::Y);
            let mut offset = way;
            for _ in 0..10 {
                if comparing.touch(first, second, offset, 2.0, &mut flat) {
                    offset -= way * apart(flat.normal, offset).max(0.0);
                }
            }
            if comparing.touch(first, second, offset, 0.02, &mut flat) {
                touched += 1;
                let gaps = flat.points().iter().map(|point| point.gap);
                let nearest = gaps.fold(f32::INFINITY, f32::min);
                aloof += usize::from(nearest > apart(flat.normal, offset) + 3.0 * PREFERENCE);
            }
        }
        println!("{aloof} of {touched} by what is not near");
        assert!(touched > ROUNDS && aloof * 500 < touched);
    }

    /// Each corner of a rock that lies on a slab, or is about to, is one of the places where they touch, whichever of the two is asked first and by whichever face they do.
    #[test]
    fn every_corner_of_a_rock_near_a_slab_is_told() {
        let mut drawn = Drawn(17);
        let (mut comparing, mut flat) = (Comparing::default(), Flat::default());
        let (mut told, mut by_rock) = (0, 0);
        for round in 0..ROUNDS {
            let rock = Shape::Hull(Hull::new(&drawn.rock()).expect("a rock"));
            let half_size = Vec3::new(9.0, 0.5, 9.0);
            let slab = Shape::Hull(
                Hull::new(&CUBE.corners().map(|at| at * half_size).collect::<Vec<_>>())
                    .expect("a slab"),
            );
            // On one of its faces, but for a hair.
            let face = drawn.among(rock.solid().map_or(0, |solid| solid.faces.len()));
            let down = rock
                .solid()
                .map_or(Vec3::Y, |solid| solid.faces[face].normal);
            let hair = Quat::from_scaled_axis(drawn.place() * 0.002);
            let axes = Mat3::from_quat(hair * Quat::from_rotation_arc(down, Vec3::NEG_Y));
            let corners = corners_of(&rock, &axes, Vec3::ZERO);
            let lowest = corners
                .iter()
                .fold(f64::INFINITY, |least, at| least.min(at.y));
            let up = 0.5 - lowest as f32 + drawn.next() * 0.005;
            let turned = [Turned::new(&rock, axes), Turned::new(&slab, Mat3::IDENTITY)];
            let [rock, slab] = [whole(&turned[0], &rock), whole(&turned[1], &slab)];
            let (first, second, offset) = if round % 2 == 0 {
                (rock, slab, Vec3::NEG_Y * up)
            } else {
                (slab, rock, Vec3::Y * up)
            };
            assert!(comparing.touch(first, second, offset, 0.02, &mut flat));
            by_rock += usize::from(flat.normal.y.abs() < 1.0);
            for corner in &corners {
                let gap = corner.y as f32 + up - 0.5;
                if gap > 0.019 {
                    continue;
                }
                // Half-way between the corner and the slab, from the centre of the first.
                let mut at = corner.as_vec3() - Vec3::Y * (0.5 * gap);
                if round % 2 == 1 {
                    at += offset;
                }
                let found =
                    |point: &Point| point.at.distance(at) < 2e-3 && (point.gap - gap).abs() < 1e-3;
                assert!(
                    flat.points().iter().any(found),
                    "round {round}: {corner}, {gap} over the slab, is not in {flat:?}"
                );
                told += 1;
            }
        }
        assert!(
            told > ROUNDS * 3 && by_rock > ROUNDS / 10,
            "{told} told, {by_rock} by the rock"
        );
    }

    const ROUNDS: usize = cases(2000);

    #[test]
    fn the_corners_of_two_boxes_touch_as_the_boxes() {
        let mut drawn = Drawn(5);
        let (mut comparing, mut flat, mut expected) =
            (Comparing::default(), Flat::default(), Flat::default());
        let (mut alike, mut others) = (0, 0);
        for round in 0..ROUNDS * 4 {
            let sizes = [(); 2].map(|()| (drawn.place().abs() + Vec3::splat(0.1)) * 0.6);
            let shapes = sizes.map(|half_size| Shape::Box { half_size });
            let hulls = sizes.map(|half_size| {
                let corners: Vec<Vec3> = CUBE.corners().map(|corner| corner * half_size).collect();
                Shape::Hull(Hull::new(&corners).expect("a box"))
            });
            let axes = [drawn.turn(), drawn.turn()].map(Mat3::from_quat);
            let turned = [0, 1].map(|rank| Turned::new(&shapes[rank], axes[rank]));
            let offset = drawn.place().normalize_or(Vec3::Y) * (0.3 + drawn.next());
            let touches = boxes(&turned[0], &turned[1], offset, 0.02, &mut expected);
            let which = drawn.among(3);
            let seen = [0, 1].map(|rank| {
                let as_box = which == rank + 1;
                whole(
                    &turned[rank],
                    if as_box { &shapes[rank] } else { &hulls[rank] },
                )
            });
            let found = comparing.touch(seen[0], seen[1], offset, 0.02, &mut flat);
            let same = |one: &Flat, two: &Flat| {
                let has = |flat: &Flat, point: &Point| {
                    flat.points().iter().any(|other| {
                        other.at.distance(point.at) < 1e-4 && (other.gap - point.gap).abs() < 1e-5
                    })
                };
                // Of a hull, what comes down within the step is told too, which of two boxes is beside their faces.
                let is_corner = |point: &Point| {
                    let corners = [
                        corners_of(&shapes[0], &axes[0], Vec3::ZERO),
                        corners_of(&shapes[1], &axes[1], offset),
                    ];
                    corners.iter().flatten().any(|corner| {
                        let away = corner.as_vec3().distance(point.at);
                        (away - 0.5 * point.gap.abs()).abs() < 1e-4
                    })
                };
                one.normal.distance(two.normal) < 1e-4
                    && one
                        .points()
                        .iter()
                        .all(|point| has(two, point) || is_corner(point))
                    && two.points().iter().all(|point| has(one, point))
            };
            if found == touches && (!found || same(&flat, &expected)) {
                alike += 1;
            } else {
                others += 1;
                if others < 12 {
                    println!("round {round}: {touches} {expected:?}\n   {found} {flat:?}");
                }
            }
        }
        println!("{alike} alike, {others} not");
        assert!(others * 200 < alike);
    }
}
