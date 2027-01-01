//! The smallest convex shape around some points, as triangles.
//!
//! It begins as four points far from each other, and takes the one that sticks out the farthest, again and again: the triangles that this one sees go, and others join
//! it to the rim of the hole that they leave (C. B. Barber, D. P. Dobkin and H. Huhdanpaa, "The Quickhull Algorithm for Convex Hulls", 1996). Each triangle looks for the
//! farthest point out of it among them all, not among those left to it: what is within the whole is then never taken, and changes nothing.
//!
//! What breaks such a method is a rounding, by which a point sees a triangle and not the one beside it that is in the same plane. Here points are put on a grid first,
//! some two thousand million steps wide, and on which side of a plane each is comes from whole numbers, never rounded: the shape is closed and convex whatever is given.

/// A point, in steps of the grid.
pub(crate) type Place = [i64; 3];

/// The farthest a [`Place`] may be from 0 along an axis: what follows then fits in an `i128`, with room to spare.
pub(crate) const FARTHEST: i64 = 1 << 30;

/// How many corners a shape may have while it is simplified; more are too many, and would take long to look at.
const MOST_LOOKED_AT: usize = 128;

/// A triangle of the shape, whose corners turn against the hands of a clock for who sees it from outside.
#[derive(Clone, Debug)]
pub(crate) struct Triangle {
    /// By their ranks among the points.
    pub corners: [u32; 3],
    /// The rank of the triangle across the side from each corner to the next.
    pub beside: [u32; 3],
    plane: Plane,
    /// How far out of its plane the farthest of all the points is, and which one that is; 0 if none is out of it.
    farthest: (f64, u32),
}

/// The plane of a triangle.
#[derive(Clone, Copy, Debug)]
struct Plane {
    /// Across it, out of the shape.
    normal: [i128; 3],
    along: i128,
    length: f64,
    /// The same, rounded, and by how much at most that puts a side aside: many times sooner asked, it says of nearly every point that it need not be looked at.
    rounded: [f64; 4],
    aside: f64,
}

fn way(from: &Place, to: &Place) -> [i128; 3] {
    [0, 1, 2].map(|axis| i128::from(to[axis] - from[axis]))
}

fn cross(a: &[i128; 3], b: &[i128; 3]) -> [i128; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: &[i128; 3], b: &[i128; 3]) -> i128 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(vector: &[i128; 3]) -> f64 {
    let [x, y, z] = vector.map(|along| along as f64);
    (x * x + y * y + z * z).sqrt()
}

impl Plane {
    fn of([a, b, c]: [&Place; 3]) -> Self {
        let normal = cross(&way(a, b), &way(a, c));
        let along = dot(&normal, &a.map(i128::from));
        let [x, y, z] = normal.map(|along| along as f64);
        // Four products and three sums, each rounded by 2⁻⁵³ of it at most.
        let largest = (x.abs() + y.abs() + z.abs()) * FARTHEST as f64;
        Self {
            normal,
            along,
            length: length(&normal),
            rounded: [x, y, z, along as f64],
            aside: largest / (1_i64 << 49) as f64,
        }
    }

    /// As [`side`](Self::side), no farther from it than `aside`.
    fn rounded_side(&self, point: &Place) -> f64 {
        let [x, y, z, along] = self.rounded;
        x * point[0] as f64 + y * point[1] as f64 + z * point[2] as f64 - along
    }

    fn is_out(&self, point: &Place) -> bool {
        self.rounded_side(point) > -self.aside && self.side(point) > 0
    }

    /// Above 0 for a point out of the plane, 0 for one in it: exactly.
    fn side(&self, point: &Place) -> i128 {
        dot(&self.normal, &point.map(i128::from)) - self.along
    }

    /// How far out of the plane a point is.
    fn over(&self, point: &Place) -> f64 {
        self.side(point) as f64 / self.length
    }

    /// How far out of the plane the farthest of these points is, and which one it is; 0 if none is out of it. Of several, the first in the order of their places, which none of
    /// the others can be around.
    fn farthest(&self, points: &[Place]) -> (f64, u32) {
        let sides = points.iter().map(|point| self.rounded_side(point));
        let least = sides.fold(0.0, f64::max) - 2.0 * self.aside;
        let (mut best, mut most) = (0, 0);
        for (rank, point) in (0..).zip(points) {
            if self.rounded_side(point) >= least {
                let its = self.side(point);
                if its > most {
                    (best, most) = (rank, its);
                }
            }
        }
        (most as f64 / self.length, best)
    }
}

impl Triangle {
    fn new(corners: [u32; 3], beside: [u32; 3], points: &[Place]) -> Self {
        let plane = Plane::of(corners.map(|corner| &points[corner as usize]));
        Self {
            corners,
            beside,
            plane,
            farthest: plane.farthest(points),
        }
    }

    /// How far under its plane a point of the shape is.
    pub fn under(&self, point: &Place) -> f64 {
        -self.plane.over(point)
    }

    /// Out of it, of any length.
    pub fn normal(&self) -> [f64; 3] {
        self.plane.normal.map(|along| along as f64)
    }

    /// As its area, in no unit.
    pub fn area(&self) -> f64 {
        self.plane.length
    }

    /// The distance of a point that sees it to the nearest place of it.
    fn distance(&self, point: &Place, points: &[Place]) -> f64 {
        let corners = self.corners.map(|corner| &points[corner as usize]);
        let numbers = |vector: [i128; 3]| vector.map(|along| along as f64);
        let along = |a: &[f64; 3], b: &[f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let mut nearest = f64::INFINITY;
        let mut is_over = true;
        for side in 0..3 {
            let (from, to) = (corners[side], corners[(side + 1) % 3]);
            let (its, to_point) = (way(from, to), way(from, point));
            if dot(&cross(&its, &to_point), &self.plane.normal) >= 0 {
                continue;
            }
            is_over = false;
            let (its, to_point) = (numbers(its), numbers(to_point));
            let share = (along(&its, &to_point) / along(&its, &its)).clamp(0.0, 1.0);
            let apart = [0, 1, 2].map(|axis| to_point[axis] - its[axis] * share);
            nearest = nearest.min(along(&apart, &apart).sqrt());
        }
        if is_over {
            self.plane.over(point)
        } else {
            nearest
        }
    }
}

/// A shape being wrapped around points.
struct Wrapping<'a> {
    points: &'a [Place],
    /// How far a point may stick out and be left there.
    tolerance: f64,
    triangles: Vec<Triangle>,
    /// The points that may stick out farther than that beyond a sharp edge, though they are out of no plane by as much: told once no other is left.
    near: Option<Vec<u32>>,
    /// By point, the place in the rim of the side that begins there.
    rim_from: Vec<u32>,
}

/// A side of the hole that a new point leaves: from a point to the next, then the triangle beyond and which of its sides that is.
#[derive(Clone, Copy, Debug)]
struct Rim {
    from: u32,
    to: u32,
    beyond: u32,
    side: usize,
}

impl<'a> Wrapping<'a> {
    /// Four of these points, the others still out of them. `tolerance` is told from how far the fourth is from the plane of the three others.
    /// Nothing if all the points are in one plane.
    fn new(points: &'a [Place], tolerance: impl FnOnce(f64) -> f64) -> Option<Self> {
        let farthest = |measure: &dyn Fn(&Place) -> f64| {
            let (mut best, mut most) = (0, 0.0);
            for (rank, point) in (0..).zip(points) {
                let its = measure(point);
                if its > most {
                    (best, most) = (rank, its);
                }
            }
            (most > 0.0).then_some((best, most))
        };
        let at = |rank: u32| &points[rank as usize];
        let a = 0;
        let (b, _) = farthest(&|point| length(&way(points.first().unwrap_or(point), point)))?;
        let along = way(at(a), at(b));
        let (c, _) = farthest(&|point| length(&cross(&along, &way(at(a), point))))?;
        let plane = Plane::of([at(a), at(b), at(c)]);
        let back = Plane::of([at(a), at(c), at(b)]);
        let ends = [plane.farthest(points), back.farthest(points)];
        let (thick, d) = ends[usize::from(ends[1].0 > ends[0].0)];
        if thick <= 0.0 {
            return None;
        }
        let [b, c] = if plane.side(at(d)) < 0 {
            [b, c]
        } else {
            [c, b]
        };
        let triangles = [
            ([a, b, c], [1, 2, 3]),
            ([b, a, d], [0, 3, 2]),
            ([c, b, d], [0, 1, 3]),
            ([a, c, d], [0, 2, 1]),
        ];
        let triangles = triangles.map(|(corners, beside)| Triangle::new(corners, beside, points));
        Some(Self {
            points,
            tolerance: tolerance(thick),
            triangles: triangles.into(),
            near: None,
            rim_from: vec![0; points.len()],
        })
    }

    /// Takes points until none sticks out by more than the tolerance; or says that there are too many corners, as soon as there are: thousands would take minutes.
    fn wrap(&mut self) -> Result<(), Unwrapped> {
        loop {
            // A closed shape of triangles has two fewer than twice its corners, and two more.
            if self.triangles.len() / 2 + 2 > MOST_LOOKED_AT {
                return Err(Unwrapped::Many);
            }
            let mut next = (self.tolerance, None);
            for (rank, triangle) in (0..).zip(&self.triangles) {
                let (over, point) = triangle.farthest;
                if over > next.0 {
                    next = (over, Some((point, rank)));
                }
            }
            if let Some((point, rank)) = next.1 {
                self.add(point, rank);
                continue;
            }
            if self.tolerance <= 0.0 {
                return Ok(());
            }
            // Out of no plane by much, but beyond a sharp edge. The shape only grows: one that does not stick out never will.
            let mut farthest = (self.tolerance, None);
            let all = || (0..self.points.len() as u32).collect();
            let mut near = self.near.take().unwrap_or_else(all);
            near.retain(|&point| {
                let out = out_of(&self.triangles, &self.points[point as usize], self.points);
                if out > farthest.0 {
                    farthest = (out, Some(point));
                }
                out > self.tolerance
            });
            let Some(point) = farthest.1 else {
                return Ok(());
            };
            self.near = Some(near);
            let sees = |triangle: &Triangle| triangle.plane.side(&self.points[point as usize]) > 0;
            let Some(seen) = self.triangles.iter().position(sees) else {
                return Ok(());
            };
            self.add(point, seen as u32);
        }
    }

    /// Takes a point, which sees this triangle.
    fn add(&mut self, point: u32, seen: u32) {
        let place = self.points[point as usize];
        // Those that it sees are beside each other.
        let mut gone = vec![seen];
        let mut is_seen = vec![None; self.triangles.len()];
        is_seen[seen as usize] = Some(true);
        let mut rims = Vec::new();
        let mut looked_at = 0;
        while let Some(&rank) = gone.get(looked_at) {
            looked_at += 1;
            let Triangle {
                corners, beside, ..
            } = self.triangles[rank as usize];
            for side in 0..3 {
                let beyond = beside[side];
                let sees = *is_seen[beyond as usize].get_or_insert_with(|| {
                    let sees = self.triangles[beyond as usize].plane.side(&place) > 0;
                    if sees {
                        gone.push(beyond);
                    }
                    sees
                });
                if !sees {
                    let [from, to] = [corners[side], corners[(side + 1) % 3]];
                    let others = &self.triangles[beyond as usize].corners;
                    let side = others.iter().position(|&corner| corner == to);
                    rims.push(Rim {
                        from,
                        to,
                        beyond,
                        side: side.expect("two triangles beside each other share a side"),
                    });
                }
            }
        }
        // The rim goes around once, by each of its points once.
        for (rank, rim) in (0..).zip(&rims) {
            self.rim_from[rim.from as usize] = rank;
        }
        // The new ones take the places of those gone, the first first, then others: there are two more, but for two fewer by corner that the point puts inside.
        gone.sort_unstable();
        let count = self.triangles.len() as u32;
        let slots: Vec<u32> = gone
            .iter()
            .copied()
            .chain(count..)
            .take(rims.len())
            .collect();
        let mut before = vec![0; rims.len()];
        for (rank, rim) in rims.iter().enumerate() {
            before[self.rim_from[rim.to as usize] as usize] = slots[rank];
        }
        for (rank, rim) in rims.iter().enumerate() {
            let after = slots[self.rim_from[rim.to as usize] as usize];
            let corners = [rim.from, rim.to, point];
            let triangle = Triangle::new(corners, [rim.beyond, after, before[rank]], self.points);
            match self.triangles.get_mut(slots[rank] as usize) {
                Some(slot) => *slot = triangle,
                None => self.triangles.push(triangle),
            }
            self.triangles[rim.beyond as usize].beside[rim.side] = slots[rank];
        }
        for &free in gone.iter().skip(rims.len()).rev() {
            self.remove(free);
        }
    }

    /// Removes a triangle that none is beside any more: the last one takes its place.
    fn remove(&mut self, rank: u32) {
        self.triangles.swap_remove(rank as usize);
        let last = self.triangles.len() as u32;
        let Some(moved) = self.triangles.get(rank as usize) else {
            return;
        };
        for beside in moved.beside {
            for its in &mut self.triangles[beside as usize].beside {
                if *its == last {
                    *its = rank;
                }
            }
        }
    }
}

/// How far a point sticks out of a shape: 0 within it.
fn out_of(triangles: &[Triangle], point: &Place, points: &[Place]) -> f64 {
    let seen = triangles
        .iter()
        .filter(|triangle| triangle.plane.is_out(point));
    let distances = seen.map(|triangle| triangle.distance(point, points));
    distances.min_by(f64::total_cmp).unwrap_or(0.0)
}

/// The ranks of the points that are corners of these, each once.
fn ranks_of(triangles: &[Triangle]) -> Vec<u32> {
    let mut ranks: Vec<u32> = triangles.iter().flat_map(|one| one.corners).collect();
    ranks.sort_unstable();
    ranks.dedup();
    ranks
}

/// What is wrapped around some points.
#[derive(Debug)]
pub(crate) struct Wrapped {
    /// Those of the points that are its corners, in their order.
    pub corners: Vec<Place>,
    pub triangles: Vec<Triangle>,
    /// How far each of its corners sticks out of what the others make, at least; no point is farther out of the whole than twice that.
    pub tolerance: f64,
}

impl Wrapped {
    /// Around these points, each of them that is not a corner left out.
    fn exactly(mut corners: Vec<Place>, tolerance: f64) -> Option<Self> {
        loop {
            let mut wrapping = Wrapping::new(&corners, |_| 0.0)?;
            wrapping.wrap().ok()?;
            let triangles = wrapping.triangles;
            let used = ranks_of(&triangles);
            if used.len() == corners.len() {
                return Some(Self {
                    corners,
                    triangles,
                    tolerance,
                });
            }
            corners = used.iter().map(|&rank| corners[rank as usize]).collect();
        }
    }

    /// Whether this corner plainly sticks out of the others, seen along the middle of the triangles that have it. To say no tells nothing.
    fn sticks_out(&self, corner: u32) -> bool {
        let mut middle = [0.0; 3];
        for triangle in &self.triangles {
            if triangle.corners.contains(&corner) {
                for (middle, along) in middle.iter_mut().zip(triangle.plane.normal) {
                    *middle += along as f64 / triangle.plane.length;
                }
            }
        }
        let along = |place: &Place| -> f64 {
            let along = middle.iter().zip(place).map(|(one, &two)| one * two as f64);
            along.sum()
        };
        let its = along(&self.corners[corner as usize]);
        let others = (0..).zip(&self.corners).filter(|(rank, _)| *rank != corner);
        let most = others
            .map(|(_, place)| along(place))
            .fold(f64::NEG_INFINITY, f64::max);
        let length = middle.iter().map(|along| along * along).sum::<f64>().sqrt();
        its - most > self.tolerance * length
    }

    /// This shape without the corners that stick out of what the others make by no more than the tolerance: one in the middle of a face or of an edge, which a rounding put out
    /// of it, would cut that face in several.
    fn simplified(mut self) -> Self {
        let mut left: Vec<Place> = Vec::new();
        loop {
            let count = self.corners.len();
            let mut rank = 0;
            while rank < self.corners.len() {
                if self.corners.len() == 4 || self.sticks_out(rank as u32) {
                    rank += 1;
                    continue;
                }
                let mut others = self.corners.clone();
                let corner = others.remove(rank);
                // Those left before too, or what is left one after the other would wear the shape down.
                let is_near = |without: &Self| {
                    let mut all = left.iter().chain([&corner]);
                    all.all(|place| {
                        out_of(&without.triangles, place, &without.corners) <= self.tolerance
                    })
                };
                match Self::exactly(others, self.tolerance).filter(is_near) {
                    Some(without) => {
                        left.push(corner);
                        self = without;
                    }
                    None => rank += 1,
                }
            }
            if self.corners.len() == count {
                return self;
            }
        }
    }
}

/// Why nothing was wrapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unwrapped {
    /// The points are all in one plane, on one line or in one place.
    Flat,
    /// There are far more corners than a shape may have.
    Many,
}

/// The smallest convex shape around these points, which are in order, each once, and no farther than [`FARTHEST`]. `tolerance` tells how far a point may stick out and be left
/// out, from about how thick the whole is.
pub(crate) fn wrap(
    points: &[Place],
    tolerance: impl FnOnce(f64) -> f64,
) -> Result<Wrapped, Unwrapped> {
    let mut wrapping = Wrapping::new(points, tolerance).ok_or(Unwrapped::Flat)?;
    wrapping.wrap()?;
    let corners = ranks_of(&wrapping.triangles);
    let corners = corners.iter().map(|&corner| points[corner as usize]);
    let wrapped = Wrapped::exactly(corners.collect(), wrapping.tolerance).ok_or(Unwrapped::Flat)?;
    Ok(wrapped.simplified())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawn::{Drawn, cases};

    /// Worn round things, of whose corners each hardly sticks out of its neighbours: to leave one out, then the next, and so on, would wear them down.
    #[test]
    fn what_is_left_out_is_near_what_is_kept() {
        let mut drawn = Drawn(3);
        let (mut left, mut farthest) = (0, 0.0_f64);
        for round in 0..cases(1_000) {
            let sides = 12 + drawn.among(52);
            let size = f64::from(FARTHEST as f32) * 0.9;
            // By how much each corner sticks out of the side between the two beside it, and the tolerance from a little under it to some times more.
            let bulge = size * (1.0 - (std::f64::consts::TAU / sides as f64).cos());
            let tolerance = bulge * (0.5 + 4.0 * f64::from(drawn.next()));
            let mut points: Vec<Place> = (0..2 * sides)
                .map(|rank| {
                    let turn = std::f64::consts::TAU * (rank / 2) as f64 / sides as f64;
                    let worn = size + bulge * 0.2 * f64::from(drawn.next());
                    let high = if rank % 2 == 0 { 1 << 28 } else { -(1 << 28) };
                    [(turn.cos() * worn) as i64, high, (turn.sin() * worn) as i64]
                })
                .collect();
            points.sort_unstable();
            points.dedup();
            let Ok(wrapped) = wrap(&points, |_| tolerance) else {
                continue;
            };
            left += usize::from(wrapped.corners.len() < points.len());
            for point in &points {
                let out = out_of(&wrapped.triangles, point, &wrapped.corners);
                farthest = farthest.max(out / tolerance);
                assert!(
                    out <= 2.0 * tolerance,
                    "round {round}: {} of it",
                    out / tolerance
                );
            }
        }
        println!("{left} with some left out, by {farthest} of the tolerance at most");
        assert!(left > cases(1_000) / 2);
    }
}
