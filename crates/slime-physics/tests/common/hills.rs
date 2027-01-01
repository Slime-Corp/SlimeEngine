//! A surface of triangles that is also a function: what the crate finds on it is held against that.

use slime_math::DVec3;
use slime_physics::{Hull, Shape, Triangles};

use super::{Body, Random, Weighed};

/// Heights whose surface is known by a function.
pub struct Hills {
    pub columns: usize,
    pub rows: usize,
    pub spacing: f64,
    pub heights: Vec<f32>,
}

impl Hills {
    /// Slopes of up to `steepest`, one cell of three being flat.
    pub fn new(
        random: &mut Random,
        columns: usize,
        rows: usize,
        spacing: f32,
        steepest: f64,
    ) -> Self {
        let mut heights = vec![0.0; columns * rows];
        for height in &mut heights {
            if !random.next().is_multiple_of(3) {
                *height = (random.within(0.5) * steepest * f64::from(spacing)) as f32;
            }
        }
        Self {
            columns,
            rows,
            spacing: f64::from(spacing),
            heights,
        }
    }

    pub fn triangles(&self) -> Triangles {
        Triangles::from_heights(self.columns, self.spacing as f32, &self.heights).unwrap()
    }

    /// The same surface, its triangles listed in any order, each from any of its corners and with corners of its own.
    pub fn listed(&self, random: &mut Random) -> Triangles {
        let mut triangles = Vec::new();
        for row in 0..self.rows - 1 {
            for column in 0..self.columns - 1 {
                let corner = |x: usize, z: usize| self.corner(column + x, row + z).as_vec3();
                triangles.push([corner(0, 0), corner(0, 1), corner(1, 1)]);
                triangles.push([corner(0, 0), corner(1, 1), corner(1, 0)]);
            }
        }
        for last in (1..triangles.len()).rev() {
            triangles.swap(last, (random.next() % (last as u64 + 1)) as usize);
            triangles[last].rotate_left((random.next() % 3) as usize);
        }
        let ranks: Vec<_> = (0..triangles.len() as u32)
            .map(|rank| [3 * rank, 3 * rank + 1, 3 * rank + 2])
            .collect();
        Triangles::new(triangles.as_flattened(), &ranks).unwrap()
    }

    pub fn corner(&self, column: usize, row: usize) -> DVec3 {
        let height = self.heights[row * self.columns + column];
        let along = |place: usize| f64::from(place as f32 * self.spacing as f32);
        DVec3::new(along(column), f64::from(height), along(row))
    }

    /// The height of the plane of the triangle that is over or under `cell`, at `place`.
    pub fn plane(&self, cell: DVec3, place: DVec3) -> f64 {
        let within = |along: f64, count: usize| {
            ((along / self.spacing).floor().max(0.0) as usize).min(count - 2)
        };
        let (column, row) = (within(cell.x, self.columns), within(cell.z, self.rows));
        let at = |x: usize, z: usize| self.corner(column + x, row + z).y;
        let share = |place: DVec3| {
            (place - DVec3::new(column as f64, 0.0, row as f64) * self.spacing) / self.spacing
        };
        let (side, share) = (share(cell), share(place));
        if side.z >= side.x {
            at(0, 0) + share.z * (at(0, 1) - at(0, 0)) + share.x * (at(1, 1) - at(0, 1))
        } else {
            at(0, 0) + share.x * (at(1, 0) - at(0, 0)) + share.z * (at(1, 1) - at(1, 0))
        }
    }

    pub fn is_within(&self, place: DVec3) -> bool {
        let most = |count: usize| (count - 1) as f64 * self.spacing;
        (0.0..=most(self.columns)).contains(&place.x) && (0.0..=most(self.rows)).contains(&place.z)
    }

    /// How far a line goes before it is under the surface, by the places where it goes from one triangle to the next, between which the way down to
    /// the surface changes evenly. One that begins under it by less than `under` begins on it.
    pub fn enters(&self, from: DVec3, direction: DVec3, length: f64, under: f64) -> Option<f64> {
        let mut turns = vec![0.0, length];
        let mut add = |at: f64, along: f64, last: usize| {
            for line in 0..=last {
                let turn = (line as f64 * self.spacing - at) / along;
                if turn > 0.0 && turn < length {
                    turns.push(turn);
                }
            }
        };
        add(from.x, direction.x, self.columns - 1);
        add(from.z, direction.z, self.rows - 1);
        let last = self.columns.max(self.rows);
        add(from.x - from.z, direction.x - direction.z, last);
        add(from.z - from.x, direction.z - direction.x, last);
        turns.sort_by(f64::total_cmp);
        for pair in turns.windows(2) {
            let middle = from + direction * (0.5 * (pair[0] + pair[1]));
            if pair[1] - pair[0] < 1e-12 || !self.is_within(middle) {
                continue;
            }
            let over = |turn: f64| {
                let place = from + direction * turn;
                place.y - self.plane(middle, place)
            };
            let (before, after) = (over(pair[0]), over(pair[1]));
            if after >= 0.0 {
                continue;
            }
            if before >= 0.0 {
                return Some(pair[0] + (pair[1] - pair[0]) * (before / (before - after)));
            }
            if pair[0] == 0.0 && before > -under && after < before {
                return Some(0.0);
            }
        }
        None
    }
}

/// The place of a triangle that is the nearest to another: on its plane if that is within, or else on the nearest of its sides.
fn nearest_on([a, b, c]: [DVec3; 3], place: DVec3) -> DVec3 {
    let normal = (b - a).cross(c - a).normalize();
    let on_plane = place - normal * normal.dot(place - a);
    let sides = [(a, b), (b, c), (c, a)];
    if sides
        .iter()
        .all(|&(from, to)| (to - from).cross(on_plane - from).dot(normal) >= 0.0)
    {
        return on_plane;
    }
    let on_side = sides.map(|(from, to)| {
        let along = to - from;
        let share = ((place - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);
        from + along * share
    });
    let mut best = on_side[0];
    for on in on_side {
        if on.distance(place) < best.distance(place) {
            best = on;
        }
    }
    best
}

impl Hills {
    /// The triangles of the cells within so much of a place, seen from above.
    pub fn around(&self, place: DVec3, within: f64) -> Vec<[DVec3; 3]> {
        let cells = |along: f64, count: usize| {
            let least = ((along - within) / self.spacing).floor().max(0.0) as usize;
            let most = ((along + within) / self.spacing).ceil().max(0.0) as usize;
            least..most.min(count - 1)
        };
        let mut triangles = Vec::new();
        for row in cells(place.z, self.rows) {
            for column in cells(place.x, self.columns) {
                let corner = |x: usize, z: usize| self.corner(column + x, row + z);
                triangles.push([corner(0, 0), corner(0, 1), corner(1, 1)]);
                triangles.push([corner(0, 0), corner(1, 1), corner(1, 0)]);
            }
        }
        triangles
    }

    /// How far a place is over the surface; below zero, under it, or out of it past its rim.
    pub fn over(&self, place: DVec3, within: f64) -> f64 {
        let triangles = self.around(place, within);
        let distances = triangles
            .into_iter()
            .map(|triangle| nearest_on(triangle, place).distance(place));
        let distance = distances.fold(within, f64::min);
        if self.is_within(place) && place.y < self.plane(place, place) {
            -distance
        } else {
            distance
        }
    }

    /// How deep a body is in the surface, at the deepest of many of its places and of those of the ground.
    pub fn depth(&self, body: &Body) -> f64 {
        let rotation = body.rotation.as_dquat().normalize();
        let mut deepest = f64::NEG_INFINITY;
        let half = match &body.shape {
            Shape::Box { half_size } => half_size.as_dvec3(),
            Shape::Hull(hull) => return self.depth_of_hull(hull, body),
            Shape::Ball { radius } | Shape::Capsule { radius, .. } => {
                let half = if let Shape::Capsule { half_length, .. } = &body.shape {
                    f64::from(*half_length)
                } else {
                    0.0
                };
                let radius = f64::from(*radius);
                for step in -16..=16 {
                    let at =
                        body.position + rotation * (DVec3::Y * (half * f64::from(step) / 16.0));
                    deepest = deepest.max(radius - self.over(at, radius + 0.1));
                }
                return deepest;
            }
        };
        // Its edges, each cut in parts.
        for axis in 0..3 {
            for (one, two) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                for step in -16..=16 {
                    let mut at = DVec3::ZERO;
                    at[axis] = f64::from(step) / 16.0;
                    at[(axis + 1) % 3] = one;
                    at[(axis + 2) % 3] = two;
                    let at = body.position + rotation * (at * half);
                    if self.is_within(at) {
                        let under = self.plane(at, at) - at.y;
                        if under > 0.0 {
                            deepest = deepest.max(-self.over(at, under));
                        }
                    }
                }
            }
        }
        // The sides of the triangles, too.
        for corners in self.around(body.position, half.length()) {
            for side in 0..3 {
                for step in 0..16 {
                    let at = corners[side].lerp(corners[(side + 1) % 3], f64::from(step) / 16.0);
                    let seen = rotation.inverse() * (at - body.position);
                    let depth = half - seen.abs();
                    deepest = deepest.max(depth.x.min(depth.y).min(depth.z));
                }
            }
        }
        deepest
    }

    /// As [`depth`](Self::depth): by all that is between two of its corners, for its edges are among these.
    fn depth_of_hull(&self, hull: &Hull, body: &Body) -> f64 {
        let rotation = body.rotation.as_dquat().normalize();
        let corners: Vec<DVec3> = hull
            .corners()
            .map(|corner| body.position + rotation * corner.as_dvec3())
            .collect();
        let mut deepest = f64::NEG_INFINITY;
        for (rank, &from) in corners.iter().enumerate() {
            for &to in &corners[rank + 1..] {
                for step in 0..=8 {
                    let at = from.lerp(to, f64::from(step) / 8.0);
                    if self.is_within(at) {
                        let under = self.plane(at, at) - at.y;
                        if under > 0.0 && under > deepest {
                            deepest = deepest.max(-self.over(at, under));
                        }
                    }
                }
            }
        }
        let weighed = Weighed::of(hull);
        let size = hull.corners().map(|corner| f64::from(corner.length()));
        for corners in self.around(body.position, size.fold(0.0, f64::max)) {
            for side in 0..3 {
                for step in 0..16 {
                    let at = corners[side].lerp(corners[(side + 1) % 3], f64::from(step) / 16.0);
                    let seen = rotation.inverse() * (at - body.position);
                    deepest = deepest.max(-weighed.over(seen));
                }
            }
        }
        deepest
    }
}
