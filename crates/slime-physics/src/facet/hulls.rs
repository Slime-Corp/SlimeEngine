//! Where a hull touches a triangle of a ground: as a box does, by its own faces and edges.

use slime_math::Vec3;

use super::{Facet, Feature, Mover, Side, Touching, Try};
use crate::bearing::may_bear;
use crate::collide::Flat;
use crate::faceted::{Faceted, Rim};
use crate::hull::Solid;

/// A hull near a ground.
#[derive(Clone, Copy)]
pub(crate) struct Hulled<'a> {
    pub solid: &'a Solid,
    /// Along the axes of the ground, and from the centre of the hull.
    pub seen: &'a Faceted,
}

/// What looks for where a hull and a triangle touch, kept only so that its memory is.
#[derive(Default)]
pub(crate) struct Laying {
    tries: Vec<Try>,
    face: Rim<f32>,
    triangle: Rim<f64>,
}

/// How a flat shape lies along a triangle.
#[derive(Clone, Copy)]
pub(crate) struct Lies {
    /// Of a hull, the face that is laid on the triangle.
    face: usize,
}

impl Mover<'_> {
    /// How a flat shape lies along a triangle; nothing for a hull that is beside it, farther than what it may reach.
    pub fn lies(&self, facet: &Facet) -> Option<Lies> {
        let Some(Hulled { solid, seen }) = self.hull else {
            return Some(Lies { face: 0 });
        };
        let is_beside = |side: &Side| seen.lowest(side.out) - side.beyond > self.reach;
        let face = || seen.face_against(solid, facet.normal);
        (!facet.sides.iter().any(is_beside)).then(|| Lies { face: face() })
    }

    /// As [`box_on`](Self::box_on), for a hull.
    pub(super) fn hull_on(
        &self,
        hull: Hulled,
        facet: &Facet,
        lies: Lies,
        laying: &mut Laying,
        flat: &mut Flat,
    ) -> Option<Touching> {
        if !self.look_at(hull, facet, &mut laying.tries) {
            return None;
        }
        let (best, share) = self.best_of(&laying.tries, facet)?;
        let normal = best.normal;
        if facet.height <= 0.0 && best.gap <= hull.seen.lowest(normal) {
            return None;
        }
        let gaps = laying.tries.iter().map(|one| one.gap);
        let deepest = gaps.fold(f32::NEG_INFINITY, f32::max).min(0.0);
        flat.begin(normal);
        match best.feature {
            Feature::Facet => {
                self.lay_hull_on(hull, facet, lies, (share, deepest), &mut laying.face, flat);
            }
            Feature::Face(face) => {
                let moved = (self.way * share).as_dvec3();
                let triangle = &mut laying.triangle;
                triangle.begin(facet.corners.iter().map(|&corner| corner - moved));
                for side in hull.solid.sides(face) {
                    let out = (self.shape.axes * side.out).as_dvec3();
                    triangle.cut(out, f64::from(side.beyond));
                }
                let lowest = hull.solid.faces[face].height;
                for &corner in &triangle.corners {
                    let corner = (corner + moved).as_vec3();
                    let gap = -lowest - normal.dot(corner);
                    flat.add(corner + normal * (0.5 * gap), gap.max(deepest), self.reach);
                }
            }
            Feature::Edges(edge, side) => {
                let (edge, side) = (hull.seen.edge(edge), &facet.sides[side]);
                let moved = self.way * share;
                let apart = side.foot - (edge.from + moved);
                let (on_edge, on_side) =
                    edge.nearest(apart, side.along, (side.ends[0], side.ends[1]));
                let at = (edge.at(on_edge) + side.at(on_side) - moved) * 0.5;
                flat.add(at, best.gap.max(deepest), self.reach);
            }
        }
        (!flat.points().is_empty()).then_some(Touching {
            normal,
            is_across: matches!(best.feature, Feature::Facet),
        })
    }

    /// As [`box_over`](Self::box_over), for a hull.
    pub(super) fn hull_over(
        &self,
        hull: Hulled,
        facet: &Facet,
        lies: Lies,
        laying: &mut Laying,
        flat: &mut Flat,
    ) -> Option<Touching> {
        flat.begin(facet.normal);
        let reach = may_bear(self.reach);
        let face = &mut laying.face;
        self.cut_face(hull, facet, lies, 0.0, face);
        self.add_soon(hull, facet, lies, 0.0, face);
        for &corner in &face.corners {
            if self.stays_over(facet, corner) {
                let gap = facet.over(corner);
                flat.add(corner - facet.normal * (0.5 * gap), gap, reach);
            }
        }
        (!flat.points().is_empty()).then_some(Touching::over(facet))
    }

    /// Writes in `tries` the directions in which a hull and a triangle may push each other, that across the triangle first; or says that they are farther from each other than
    /// what matters.
    ///
    /// Those of the faces and of the edges of the hull are told by the same rule as between [two hulls](crate::faceted), for a triangle is the shape that has two faces back to
    /// back: a side of it is looked at by what is out of it, all the way from over the triangle to under it.
    fn look_at(&self, hull: Hulled, facet: &Facet, tries: &mut Vec<Try>) -> bool {
        let Hulled { seen, .. } = hull;
        tries.clear();
        let across = Try {
            gap: facet.height + seen.lowest(facet.normal),
            closing: -facet.normal.dot(self.way),
            behind: seen.lowest(-facet.normal) - facet.height,
            normal: facet.normal,
            feature: Feature::Facet,
        };
        if across.gap > self.reach {
            return false;
        }
        tries.push(across);
        let along = |normal: Vec3| {
            let wide = normal.as_dvec3();
            let [a, b, c] = facet.corners.map(|corner| wide.dot(corner));
            (a.min(b).min(c) as f32, a.max(b).max(c) as f32)
        };
        for (rank, plane) in seen.planes.iter().enumerate() {
            let (least, most) = along(plane.normal);
            let gap = least - plane.height;
            if gap > self.reach {
                return false;
            }
            tries.push(Try {
                gap,
                closing: plane.normal.dot(self.way),
                behind: plane.lowest - most,
                normal: -plane.normal,
                feature: Feature::Face(rank),
            });
        }
        for (side_rank, side) in facet.sides.iter().enumerate() {
            // Of the triangle, the side is the farthest that way, and the corner that is not on it the least far.
            let opposite = facet.corners[(side_rank + 2) % 3];
            for (rank, normal) in seen.edges_across(side.along, side.out) {
                // By the farthest corners of the hull, as between two: an edge of a millimetre may lean to its faces.
                let gap = seen.lowest(normal) - normal.dot(side.foot);
                if gap > self.reach {
                    return false;
                }
                let least = normal.as_dvec3().dot(opposite) as f32;
                tries.push(Try {
                    gap,
                    closing: -normal.dot(self.way),
                    behind: least + seen.lowest(-normal),
                    normal,
                    feature: Feature::Edges(rank, side_rank),
                });
            }
        }
        true
    }

    /// As [`lay_on`](Self::lay_on), for a hull.
    fn lay_hull_on(
        &self,
        hull: Hulled,
        facet: &Facet,
        lies: Lies,
        (share, deepest): (f32, f32),
        face: &mut Rim<f32>,
        flat: &mut Flat,
    ) {
        let reach = may_bear(self.reach);
        self.cut_face(hull, facet, lies, share, face);
        self.add_soon(hull, facet, lies, share, face);
        for &corner in &face.corners {
            let gap = facet.over(corner);
            flat.add(corner - facet.normal * (0.5 * gap), gap.max(deepest), reach);
        }
    }

    /// The part of the face of a hull that looks at a triangle which is over it, at this share of the way.
    fn cut_face(&self, hull: Hulled, facet: &Facet, lies: Lies, share: f32, face: &mut Rim<f32>) {
        let Hulled { solid, seen } = hull;
        let moved = self.way * share;
        face.begin(seen.rim(solid, lies.face));
        for side in &facet.sides {
            face.cut(side.out, side.beyond - side.out.dot(moved));
        }
    }

    /// Adds the corners of a hull on none of its faces that is laid, over a triangle and that may come down on it within the step, as between [two hulls](Rim::lay). Not if its centre is
    /// behind the triangle: they are then what is over a sheet of what is under it.
    fn add_soon(&self, hull: Hulled, facet: &Facet, lies: Lies, share: f32, face: &mut Rim<f32>) {
        if facet.height <= 0.0 {
            return;
        }
        let Hulled { solid, seen } = hull;
        let soon = may_bear(self.reach);
        let moved = self.way * share;
        for corner in seen.corners_out_of(solid, lies.face) {
            let is_within = |side: &Side| side.out.dot(corner + moved) <= side.beyond;
            if facet.over(corner) <= soon && facet.sides.iter().all(is_within) {
                face.corners.push(corner);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use slime_math::Mat3;

    use super::*;
    use crate::collide::{Point, Turned, Whole};
    use crate::drawn::{Drawn, cases};
    use crate::faceted::Shown;
    use crate::hull::Hull;
    use crate::shape::Shape;
    use crate::triangles::Triangles;

    #[test]
    fn the_corners_of_a_box_touch_triangles_as_the_box() {
        let mut drawn = Drawn(21);
        let (mut laying, mut flat, mut expected) =
            (Laying::default(), Flat::default(), Flat::default());
        let (mut touched, mut others) = (0, 0);
        for _ in 0..ROUNDS {
            let (columns, steep) = (5, [0.0, 0.1, 1.0, 3.0][drawn.among(4)]);
            let heights: Vec<f32> = (0..columns * columns)
                .map(|_| drawn.next() * steep)
                .collect();
            let triangles = Triangles::from_heights(columns, 1.0, &heights).expect("heights");
            let built = triangles.built();
            let half_size = (drawn.place().abs() + Vec3::splat(0.05)) * 0.8;
            let side = |rank: usize, bit: usize| if rank >> bit & 1 == 0 { -1.0 } else { 1.0 };
            let corners: Vec<Vec3> = (0..8)
                .map(|rank| Vec3::new(side(rank, 0), side(rank, 1), side(rank, 2)) * half_size)
                .collect();
            let hull = Shape::Hull(Hull::new(&corners).expect("a box"));
            let shape = Turned::new(&hull, Mat3::from_quat(drawn.turn()));
            let centre = Vec3::new(1.0, 0.0, 1.0) * (1.0 + drawn.next())
                + Vec3::Y * (drawn.next() * (steep + 1.0));
            let way = drawn.place() * [0.0, 0.002, 0.3][drawn.among(3)];
            let mut seen = Faceted::default();
            let whole = Whole {
                turned: &shape,
                solid: hull.solid(),
            };
            seen.see(Shown::new(whole), &shape.axes, Vec3::ZERO);
            let hulled = hull.solid().map(|solid| Hulled { solid, seen: &seen });
            let mover = |hull| Mover {
                built,
                shape,
                hull,
                way,
                reach: 0.03 + way.length(),
                turns: 0.01,
            };
            let (mover, as_box) = (mover(hulled), mover(None));
            for index in 0..built.count() {
                let facet = Facet::new(index, &built.corners(index), centre.as_dvec3());
                let lies = mover.lies(&facet);
                for over in [false, true] {
                    let (found, its) = if over {
                        (
                            lies.and_then(|lies| {
                                mover.flat_over(&facet, lies, &mut laying, &mut flat)
                            }),
                            as_box.box_over(&facet, &mut expected),
                        )
                    } else {
                        (
                            lies.and_then(|lies| {
                                mover.flat_on(&facet, lies, &mut laying, &mut flat)
                            }),
                            as_box.box_on(&facet, &mut expected),
                        )
                    };
                    let has = |flat: &Flat, point: &Point| {
                        flat.points().iter().any(|other| {
                            other.at.distance(point.at) < 1e-3
                                && (other.gap - point.gap).abs() < 1e-4
                        })
                    };
                    // What comes down within the step is told too, which of a box is beside its face.
                    let is_corner = |point: &Point| {
                        corners.iter().any(|corner| {
                            let away = (shape.axes * *corner).distance(point.at);
                            (away - 0.5 * point.gap.abs()).abs() < 1e-3 || point.gap > mover.reach
                        })
                    };
                    let is_same = match (found, its) {
                        (Some(one), Some(two)) => {
                            one.normal.distance(two.normal) < 1e-4
                                && one.is_across == two.is_across
                                && flat
                                    .points()
                                    .iter()
                                    .all(|point| has(&expected, point) || is_corner(point))
                                && expected.points().iter().all(|point| has(&flat, point))
                        }
                        (Some(_), None) => flat.points().iter().all(is_corner),
                        (one, _) => one.is_none() && its.is_none(),
                    };
                    touched += usize::from(its.is_some());
                    // A box is also looked at along directions that are of none of its edges: deep in a slope, one of these may be kept.
                    let mut points = flat.points().iter().chain(expected.points());
                    let is_deep = points.any(|point| point.gap < -0.03);
                    others += usize::from(!is_same && !is_deep);
                }
            }
        }
        println!("{touched} touch, {others} otherwise");
        assert!(others * 200 < touched);
    }

    const ROUNDS: usize = cases(5000);
}
