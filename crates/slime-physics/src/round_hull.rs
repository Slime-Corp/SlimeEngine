//! Where the core of a ball or of a capsule is against a hull: what [`round`](crate::round) asks of a box, answered by the faces and the edges of a hull.
//!
//! The nearest place of a hull to a core out of it is under one of the core's ends, on a face, or else on an edge. Once the core enters it, the two are parted as two
//! [hulls](crate::faceted) are: across a face, or across an edge and the core.

use slime_math::Vec3;

use crate::collide::{PARALLEL, PREFERENCE};
use crate::faceted::Ridge;
use crate::hull::{Side, Solid};
use crate::round::{ALONG, CROSSED, Core, Facing, Pushes, end};

impl Pushes for Solid {
    fn extent(&self, way: Vec3) -> f32 {
        -self.still.lowest(-way)
    }

    fn is_face(&self, normal: Vec3) -> bool {
        self.face_across(normal).is_some()
    }

    fn facing(&self, core: &Core, radius: f32) -> Facing {
        if self.is_entered(core) {
            return self.crossing(core);
        }
        let (apart, along) = self.apart(core);
        let distance = apart.length();
        if distance <= CROSSED * radius {
            return self.crossing(core);
        }
        let normal = apart / distance;
        // As for a box: what lies on a face with an end out of it does not lean on the edge.
        let facing = self.faces[self.facing(normal)].normal;
        let lies = core.half != Vec3::ZERO
            && normal.dot(facing) > 0.0
            && normal.cross(facing).length_squared() < ALONG * ALONG
            && core.half.dot(facing).abs() < ALONG * core.half.length();
        Facing {
            normal: if lies { facing } else { normal },
            along,
        }
    }

    fn lying(&self, core: &Core, normal: Vec3) -> Option<(f32, f32)> {
        if core.half == Vec3::ZERO {
            return None;
        }
        if let Some(face) = self.face_across(normal) {
            return core.within(self.sides(face));
        }
        let Ridge {
            from,
            along,
            length,
            ..
        } = self.edge_along(core.half, normal)?;
        let begins = along.dot(from);
        core.within(&[
            Side {
                out: along,
                beyond: begins + length,
            },
            Side {
                out: -along,
                beyond: -begins,
            },
        ])
    }
}

impl Solid {
    /// The face that is right across this direction, to the last bit.
    fn face_across(&self, normal: Vec3) -> Option<usize> {
        self.faces.iter().position(|face| face.normal == normal)
    }

    /// Whether some of the core is under all the faces (M. Cyrus and J. Beck, "Generalized two- and three-dimensional clipping", 1978).
    fn is_entered(&self, core: &Core) -> bool {
        let (mut low, mut high) = (-1.0_f32, 1.0_f32);
        for face in &self.faces {
            let (over, slope) = (
                face.normal.dot(core.centre) - face.height,
                face.normal.dot(core.half),
            );
            if slope > 0.0 {
                high = high.min(-over / slope);
            } else if slope < 0.0 {
                low = low.max(-over / slope);
            } else if over > 0.0 {
                return false;
            }
            if low > high {
                return false;
            }
        }
        true
    }

    /// From the hull to a core out of it, where they are the nearest, and where that is on the core.
    fn apart(&self, core: &Core) -> (Vec3, f32) {
        let (mut least, mut best) = (f32::INFINITY, (Vec3::ZERO, 0.0));
        let ends: &[f32] = if core.half == Vec3::ZERO {
            &[0.0]
        } else {
            &[-1.0, 1.0]
        };
        for &along in ends {
            let at = core.at(along);
            for (rank, face) in self.faces.iter().enumerate() {
                let over = face.normal.dot(at) - face.height;
                let is_over = |side: &Side| side.out.dot(at) <= side.beyond;
                if over > 0.0 && over < least && self.sides(rank).iter().all(is_over) {
                    (least, best) = (over, (face.normal * over, along));
                }
            }
        }
        let (edge, along, distance) = self.still.nearest_edge(core.centre, core.half);
        if distance < least {
            let on = edge.along.dot(core.at(along) - edge.from);
            best = (core.at(along) - edge.at(on.clamp(0.0, edge.length)), along);
        }
        best
    }

    /// The direction in which a core that enters the hull is the least deep.
    fn crossing(&self, core: &Core) -> Facing {
        let (mut widest, mut normal) = (f32::NEG_INFINITY, Vec3::Y);
        for face in &self.faces {
            let gap = face.normal.dot(core.centre) - face.normal.dot(core.half).abs() - face.height;
            if gap > widest {
                (widest, normal) = (gap, face.normal);
            }
        }
        let mut best = Facing {
            normal,
            along: end(core.half, -normal, 0.0),
        };
        if core.half == Vec3::ZERO {
            return best;
        }
        widest += PREFERENCE;
        for rank in 0..self.edges.len() {
            let edge = self.still.edge(rank);
            let across = edge.along.cross(core.half);
            let length = across.length();
            if length <= PARALLEL * core.half.length() {
                continue;
            }
            // Out of the hull there, between its two faces, one way or the other, or not at all.
            let normal = across / length;
            let Some(normal) = [normal, -normal].into_iter().find(|&way| edge.has(way)) else {
                continue;
            };
            let gap = normal.dot(core.centre) - self.extent(normal);
            if gap > widest {
                widest = gap;
                // Where the core passes the nearest to the edge, both seen along the edge.
                let seen = core.half - edge.along * core.half.dot(edge.along);
                let along = (edge.from - core.centre).dot(seen) / seen.length_squared();
                best = Facing {
                    normal,
                    along: along.clamp(-1.0, 1.0),
                };
            }
        }
        best
    }

    /// The edge that goes along a core and is the farthest towards `normal`, where there is one.
    fn edge_along(&self, half: Vec3, normal: Vec3) -> Option<Ridge> {
        let extent = self.extent(normal);
        let edges = (0..self.edges.len()).map(|rank| self.still.edge(rank));
        let is_along = |edge: &Ridge| {
            let middle = edge.at(0.5 * edge.length);
            half.cross(edge.along).length_squared() < ALONG * ALONG * half.length_squared()
                && extent - normal.dot(middle) <= ALONG * edge.length
        };
        edges.filter(is_along).min_by(|one, two| {
            normal
                .dot(one.along)
                .abs()
                .total_cmp(&normal.dot(two.along).abs())
        })
    }
}

impl Core {
    /// The part of the core, from −1 to 1, that is past none of these sides.
    fn within(&self, sides: &[Side]) -> Option<(f32, f32)> {
        let (mut low, mut high) = (-1.0_f32, 1.0_f32);
        for side in sides {
            let slope = side.out.dot(self.half);
            let left = side.beyond - side.out.dot(self.centre);
            if slope > 0.0 {
                high = high.min(left / slope);
            } else if slope < 0.0 {
                low = low.max(left / slope);
            } else if left < 0.0 {
                return None;
            }
        }
        (low <= high).then_some((low, high))
    }
}

#[cfg(test)]
mod tests {
    use slime_math::{DVec3, Mat3};

    use super::*;
    use crate::collide::{Point, Turned, Whole};
    use crate::drawn::{Drawn, cases};
    use crate::hull::Hull;
    use crate::round::{Round, round};
    use crate::shape::Shape;

    /// A ball or a capsule.
    fn rolling(drawn: &mut Drawn) -> Shape {
        let radius = 0.05 + drawn.next() * 0.5;
        if drawn.among(3) == 0 {
            return Shape::Ball { radius };
        }
        let half_length = 0.05 + drawn.next() * 0.8;
        Shape::Capsule {
            half_length,
            radius,
        }
    }

    /// How far a place is from a hull, along its axes and from its centre; below zero, it is in it, and that is how deep it is under the nearest face.
    fn away(hull: &Hull, place: DVec3) -> f64 {
        let solid = hull.solid();
        let corner = |rank: u8| solid.still.corner(usize::from(rank)).as_dvec3();
        let over = solid
            .planes
            .iter()
            .map(|(normal, height)| normal.dot(place) - height);
        let over = over.fold(f64::NEG_INFINITY, f64::max);
        if over <= 0.0 {
            return over;
        }
        // To each face cut in triangles around its first corner.
        let faces = (0..solid.faces.len()).flat_map(|face| {
            let rim = solid.rim(face);
            (1..rim.len() - 1).map(move |next| [rim[0], rim[next], rim[next + 1]])
        });
        let distances = faces.map(|triangle| {
            let [a, b, c] = triangle.map(corner);
            let normal = (b - a).cross(c - a).normalize();
            let (mut nearest, mut is_over) = (f64::INFINITY, true);
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let way = to - from;
                is_over &= normal.dot(way.cross(place - from)) >= 0.0;
                let along = (way.dot(place - from) / way.dot(way)).clamp(0.0, 1.0);
                nearest = nearest.min((from + way * along).distance(place));
            }
            if is_over {
                normal.dot(place - a).abs()
            } else {
                nearest
            }
        });
        distances.fold(f64::INFINITY, f64::min)
    }

    /// The least of [`away`] along a core: it goes down, then up.
    fn least_away(hull: &Hull, centre: DVec3, half: DVec3) -> f64 {
        let at = |along: f64| away(hull, centre + half * along);
        let (mut low, mut high) = (-1.0, 1.0);
        for _ in 0..80 {
            let third = (high - low) / 3.0;
            if at(low + third) < at(high - third) {
                high -= third;
            } else {
                low += third;
            }
        }
        at(0.5 * (low + high))
    }

    #[test]
    fn what_is_round_touches_a_hull_where_it_is_the_nearest() {
        let mut drawn = Drawn(3);
        let (mut apart, mut entered, mut lying) = (0, 0, 0);
        for turn in 0..ROUNDS {
            let hull = Hull::new(&drawn.rock()).expect("a rock");
            let (flat, rolls) = (Shape::Hull(hull.clone()), rolling(&mut drawn));
            let axes = [drawn.turn(), drawn.turn()].map(Mat3::from_quat);
            let (first, second) = (Turned::new(&rolls, axes[0]), Turned::new(&flat, axes[1]));
            let half = (axes[0].y_axis * first.half_size.y).as_dvec3();
            let to_hull = axes[1].as_dmat3().transpose();
            let way = drawn.place().normalize_or(Vec3::Y);
            let mut offset = way * 4.0;
            let gap = |offset: Vec3| {
                let centre = to_hull * -offset.as_dvec3();
                least_away(&hull, centre, to_hull * half) - f64::from(first.radius)
            };
            for _ in 0..30 {
                offset -= way * (gap(offset) as f32).max(0.0);
            }
            offset -= way * first.radius * [-0.02, 0.0, 0.1, 0.8, 1.5][drawn.among(5)];
            let exact = gap(offset);
            let (one, other) = (
                Whole {
                    turned: &first,
                    solid: None,
                },
                Whole {
                    turned: &second,
                    solid: flat.solid(),
                },
            );
            let found = round(one, other, offset, Vec3::ZERO, 0.05).expect("it is near");
            let deepest = found.points.iter().flatten().map(|point| point.gap);
            let deepest = f64::from(deepest.fold(f32::INFINITY, f32::min));
            lying += usize::from(found.points[0].is_some() && found.points[1].is_some());
            if exact > -0.99 * f64::from(first.radius) {
                apart += 1;
                // What lies on a face, or along an edge, leans by a hair.
                let level = 1e-3 + 0.03 * f64::from(first.half_size.y);
                assert!(
                    (deepest - exact).abs() < level,
                    "{turn}: {deepest} for {exact}, {rolls:?}"
                );
            } else {
                entered += 1;
                // Once parted by as much, they no longer overlap, and it is no more than by the nearest face.
                let centre = to_hull * -offset.as_dvec3();
                let parted = centre - to_hull * found.normal.as_dvec3() * (-deepest);
                let left = least_away(&hull, parted, to_hull * half) - f64::from(first.radius);
                assert!(left > -2e-3, "{turn}: still {left} deep");
                let faces = hull.solid().planes.iter().map(|(normal, height)| {
                    normal.dot(centre) - normal.dot(to_hull * half).abs() - height
                });
                let faces = faces.fold(f64::NEG_INFINITY, f64::max) - f64::from(first.radius);
                assert!(deepest > faces - 2e-3, "{turn}: {deepest} for {faces}");
            }
        }
        println!("{apart} apart, {entered} entered, {lying} lying");
        assert!(apart > ROUNDS / 2 && entered > ROUNDS / 50);
    }

    const ROUNDS: usize = cases(3000);

    #[test]
    fn what_is_round_touches_the_corners_of_a_box_as_the_box() {
        let mut drawn = Drawn(9);
        let (mut alike, mut others) = (0, 0);
        for turn in 0..ROUNDS * 10 {
            let half_size = (drawn.place().abs() + Vec3::splat(0.1)) * 0.6;
            let side = |rank: usize, bit: usize| if rank >> bit & 1 == 0 { -1.0 } else { 1.0 };
            let corners: Vec<Vec3> = (0..8)
                .map(|rank| Vec3::new(side(rank, 0), side(rank, 1), side(rank, 2)) * half_size)
                .collect();
            let flat = Shape::Hull(Hull::new(&corners).expect("a box"));
            let rolls = rolling(&mut drawn);
            let axes = [drawn.turn(), drawn.turn()].map(Mat3::from_quat);
            let (first, second) = (Turned::new(&rolls, axes[0]), Turned::new(&flat, axes[1]));
            let offset = drawn.place().normalize_or(Vec3::Y) * (0.3 + drawn.next());
            let way = drawn.place() * [0.0, 0.01, 0.3][drawn.among(3)];
            let reach = 0.02 + way.length();
            let whole = |turned, solid| Whole { turned, solid };
            let found = [None, flat.solid()].map(|solid| {
                if turn % 2 == 0 {
                    round(
                        whole(&first, None),
                        whole(&second, solid),
                        offset,
                        way,
                        reach,
                    )
                } else {
                    round(
                        whole(&second, solid),
                        whole(&first, None),
                        offset,
                        way,
                        reach,
                    )
                }
            });
            let near = |one: &Point, two: &Point| {
                one.at.distance(two.at) < 1e-3 && (one.gap - two.gap).abs() < 1e-3
            };
            let same = |one: &Round, two: &Round| {
                // All but along an edge, the nearest place on it is where a rounding says, and the direction leans as the two.
                one.normal.distance(two.normal) < 1e-3
                    && one.offset.distance(two.offset) < 1e-4
                    && one
                        .points
                        .iter()
                        .zip(&two.points)
                        .all(|points| match points {
                            (Some(one), Some(two)) => near(one, two),
                            (one, two) => one.is_none() && two.is_none(),
                        })
            };
            let is_same = match &found {
                [Some(one), Some(two)] => same(one, two),
                [one, two] => one.is_none() && two.is_none(),
            };
            if is_same {
                alike += 1;
            } else {
                others += 1;
                if others < 8 {
                    println!("{turn}: {rolls:?} {half_size} {:?}", found);
                }
            }
        }
        println!("{alike} alike, {others} not");
        assert!(others * 200 < alike);
    }
}
