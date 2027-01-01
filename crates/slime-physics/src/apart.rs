//! Whether two flat shapes, one of which is a hull, are too far apart to touch: what most of those that are near each other are, told at a small part of what it costs to tell where
//! they touch.
//!
//! The places of the second, seen from every place of the first, make a shape too, which is around the origin if the two overlap. The place of it that is the nearest to the
//! origin is looked for from one corner to the next (E. G. Gilbert, "An Iterative Procedure for Computing the Minimum of a Quadratic Form on a Convex Set", 1966). On the way there,
//! a direction along which the whole shape is far enough is a proof.

use slime_math::{Mat3, Vec3};

use crate::faceted::Shown;

/// How many directions are tried at most. Two that are all but touching could take hundreds: what compares every face tells them.
const ROUNDS: usize = 4;

/// Whether the second shape, turned along these axes and whose centre is there, is farther than `reach` from the first, whose centre is at 0. Never true of two that are nearer, but
/// maybe false of two that are not.
pub(crate) fn are_apart(
    first: &Shown,
    second: &Shown,
    axes: &Mat3,
    offset: Vec3,
    reach: f32,
) -> bool {
    let to_second = axes.transpose();
    let mut nearest = offset;
    for _ in 0..ROUNDS {
        let distance = nearest.length();
        if distance <= reach {
            return false;
        }
        let way = nearest / distance;
        let corner = *axes * second.lowest(to_second * way) + offset - first.lowest(-way);
        let gap = way.dot(corner);
        if gap > reach {
            return true;
        }
        // The nearest place to the origin of all those from that one to this corner.
        let to_corner = corner - nearest;
        let share = -nearest.dot(to_corner) / to_corner.length_squared();
        // Not above 0 once none is nearer, nor a number if they are one.
        if share <= 0.0 || share.is_nan() {
            return false;
        }
        nearest += to_corner * share.min(1.0);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collide::{Turned, Whole};
    use crate::drawn::{Drawn, cases};
    use crate::hull::Hull;
    use crate::shape::Shape;

    /// Two places, one in each, are never nearer than what is told; and two that are clearly apart are nearly always told to be.
    #[test]
    fn what_is_told_to_be_apart_is() {
        let mut drawn = Drawn(31);
        let (mut told, mut clear, mut missed) = (0, 0, 0);
        let rounds = cases(6_000);
        for round in 0..rounds {
            let rocks = [drawn.rock(), drawn.rock()];
            let [first, second] = rocks
                .each_ref()
                .map(|points| Hull::new(points).expect("a rock"));
            let half_size = points_reach(&rocks[1]);
            let shapes = [
                Shape::Hull(first),
                if round % 3 == 0 {
                    Shape::Box { half_size }
                } else {
                    Shape::Hull(second)
                },
            ];
            let axes = Mat3::from_quat(drawn.turn());
            let offset = drawn.place() * 3.0;
            let reach = [0.0, 0.02, 0.5][drawn.among(3)];
            let turned = shapes
                .each_ref()
                .map(|shape| Turned::new(shape, Mat3::IDENTITY));
            let [one, two] = [0, 1].map(|rank| {
                Shown::new(Whole {
                    turned: &turned[rank],
                    solid: shapes[rank].solid(),
                })
            });
            let is_told = are_apart(&one, &two, &axes, offset, reach);
            // The nearest of many places of each, each between corners that are the farthest some way.
            let mut place = |shown: &Shown| {
                let ends = [0; 3].map(|_| shown.lowest(drawn.place()));
                let (one, two) = (drawn.next(), drawn.next());
                ends[0].lerp(ends[1].lerp(ends[2], one), two)
            };
            let firsts: Vec<Vec3> = (0..40).map(|_| place(&one)).collect();
            let seconds: Vec<Vec3> = (0..40).map(|_| axes * place(&two) + offset).collect();
            let apart = firsts
                .iter()
                .flat_map(|a| seconds.iter().map(|b| a.distance(*b)));
            let apart = apart.fold(f32::INFINITY, f32::min);
            assert!(
                !is_told || apart > reach,
                "round {round}: {apart} m apart for {reach}"
            );
            told += usize::from(is_told);
            // Along the line between the two centres alone.
            let way = offset.normalize_or(Vec3::X);
            let ends = (axes * two.lowest(axes.transpose() * way) + offset).dot(way)
                - one.lowest(-way).dot(way);
            if ends > reach + 1e-3 {
                clear += 1;
                missed += usize::from(!is_told);
            }
        }
        assert!(
            told > rounds / 3 && told > clear,
            "{told} told, {clear} along the line"
        );
        assert_eq!(missed, 0);
    }

    fn points_reach(points: &[Vec3]) -> Vec3 {
        points
            .iter()
            .fold(Vec3::ZERO, |most, point| most.max(point.abs()))
    }
}
