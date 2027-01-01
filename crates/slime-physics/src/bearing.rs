//! Which of many points bear a rock.
//!
//! A contact has few points. Those that are the widest hold a box, all of whose corners below are in a plane. A rock stands on a few of its corners, the others a little above,
//! and one that comes down by a corner turns around it within the step, to be borne by others, on other faces. So of all those that could touch, the ones that the contact needs
//! are those by which it would go through if it were held by the others alone. They are found as such, one after the other, the deepest first, each time working out how those found
//! until then would stop the two.

use slime_math::{Mat3, Vec3};

use crate::collide::{Chosen, PREFERENCE, Point, SAME, go_around, way_of, widest_four};
use crate::near::REACH;
use crate::state::State;

/// How many times at most the pushes of the points found are worked out again, each from the others, until none moves what it holds by more than [`DEEP`].
const ROUNDS: usize = 32;

/// A body, as what strikes sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Struck {
    /// From its centre of mass to what the points are told from.
    pub arm: Vec3,
    pub linear: Vec3,
    /// What the pull adds to it over the step.
    pub pulled: Vec3,
    pub angular: Vec3,
    /// Nothing for a wall.
    pub inverse_mass: f32,
    pub inverse_inertia: Mat3,
}

impl Struck {
    /// The body of this rank as it is pulled, whose inverse inertia along the world's axes is this.
    pub fn body(state: &State, rank: usize, inverse_inertias: &[Mat3], arm: Vec3) -> Self {
        let velocity = state.velocities[rank];
        Self {
            arm,
            linear: velocity.linear.as_vec3(),
            pulled: state.pull * state.duration as f32,
            angular: velocity.angular,
            inverse_mass: state.matters[rank].inverse_mass,
            inverse_inertia: inverse_inertias[rank],
        }
    }

    pub fn wall() -> Self {
        Self {
            arm: Vec3::ZERO,
            linear: Vec3::ZERO,
            pulled: Vec3::ZERO,
            angular: Vec3::ZERO,
            inverse_mass: 0.0,
            inverse_inertia: Mat3::ZERO,
        }
    }
}

/// How far from what it strikes a corner may be and bear within the step, in metres, for what may touch it from `reach`.
///
/// It may turn faster than it came: a corner is looked at three times as far as it could go before the blow.
pub(crate) fn may_bear(reach: f32) -> f32 {
    reach.max(3.0 * (reach - REACH))
}

/// A point, and what a push there does.
#[derive(Clone, Copy, Debug)]
struct Lever {
    at: Vec3,
    /// The turn that a push along the normal gives to each body, before and after its inertia.
    turns: [Vec3; 2],
    gives: [Vec3; 2],
    /// By how much a push there takes the two apart there, over the step.
    own: f32,
    /// How far apart the two are there at the end of the step, if nothing holds them.
    left: f32,
    /// How far it is from the middle, seen along the normal: more for one that bore before.
    wide: f32,
    /// Whether it bore before.
    bore: bool,
    /// Whether it is kept, or in the place of one that is: two triangles side by side have points in common.
    is_taken: bool,
}

/// What the pushes of the points kept do, all together.
#[derive(Clone, Copy, Debug, Default)]
struct Pushed {
    push: f32,
    gives: [Vec3; 2],
}

/// Two bodies, one of which has a hull that touches the other, as they press each other.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pressing {
    pub bodies: [Struck; 2],
    /// How long the step is.
    pub seconds: f32,
    /// How far from each other, in metres, what touches within the step may be.
    pub reach: f32,
}

impl Pressing {
    /// The points that hold them, `MOST` at the most: those that bear, those that did `before` and still touch, those that come in fast, then the widest until they are four.
    ///
    /// They go around the normal, which is from the first body to the second. The part that they are told from has these axes.
    pub fn hold<const MOST: usize>(
        &self,
        points: &[Point],
        before: impl Iterator<Item = Vec3> + Clone,
        normal: Vec3,
        axes: &Mat3,
    ) -> Chosen<MOST> {
        let mut kept = Chosen::default();
        let way = way_of(axes);
        let levers = &mut self.levers(points, &before, normal);
        self.bear(levers, &mut kept);
        let least = points.iter().map(|point| point.gap).reduce(f32::min);
        // What is farther than that does not touch: held by it alone, a rock would stop in the air.
        if let Some(least) = least.filter(|least| *least <= self.reach) {
            for (rank, point) in points.iter().enumerate() {
                if levers[rank].bore && !levers[rank].is_taken && point.gap < PREFERENCE {
                    take(levers, rank, &mut kept);
                }
            }
            self.stop(levers, normal, &mut kept);
            // What is higher than the nearest by more than what rests looks at counts for where the nearest is.
            let highest = self.reach.min(least.max(0.0) + REACH);
            let is_least = |point: &Point| point.gap <= least;
            let nearest = points.iter().position(is_least).unwrap_or(0);
            let near = |rank: usize| {
                if points[rank].gap <= highest {
                    rank
                } else {
                    nearest
                }
            };
            let (four, _) = widest_four(|rank| points[near(rank)].at, points.len(), normal, way);
            for rank in four {
                if kept.ranks().len() < 4 {
                    kept.add(near(rank));
                }
            }
        }
        go_around(points, normal, way, kept.ranks_mut());
        kept
    }

    fn levers(
        &self,
        points: &[Point],
        before: &(impl Iterator<Item = Vec3> + Clone),
        normal: Vec3,
    ) -> Vec<Lever> {
        let [first, second] = &self.bodies;
        let masses = first.inverse_mass + second.inverse_mass;
        let closing = second.linear - first.linear + second.pulled - first.pulled;
        let closing = closing.dot(normal);
        let lever = |&Point { at, gap }: &Point| {
            let turns = [first.arm + at, second.arm + at].map(|arm| arm.cross(normal));
            let gives = [
                first.inverse_inertia * turns[0],
                second.inverse_inertia * turns[1],
            ];
            let parting = closing + second.angular.dot(turns[1]) - first.angular.dot(turns[0]);
            let is_there = |before: Vec3| before.distance_squared(at) < SAME * SAME;
            let bore = before.clone().any(is_there);
            Lever {
                at,
                turns,
                gives,
                own: masses + turns[0].dot(gives[0]) + turns[1].dot(gives[1]),
                left: gap + parting * self.seconds,
                wide: at.cross(normal).length() * if bore { WIDER } else { 1.0 },
                bore,
                is_taken: false,
            }
        };
        points.iter().map(lever).collect()
    }

    /// Keeps those of these points that would go in fast were nothing there, the deepest first: what pushes along another direction may turn the rock on any of them.
    fn stop<const MOST: usize>(&self, levers: &mut [Lever], normal: Vec3, kept: &mut Chosen<MOST>) {
        let [first, second] = &self.bodies;
        // But for the pull, which what rests goes in by too.
        let pulled = (second.pulled - first.pulled).dot(normal) * self.seconds;
        while kept.ranks().len() < MOST {
            let fast = levers.iter().enumerate();
            let deepest = fast
                .filter(|(_, lever)| lever.left - pulled < -PREFERENCE && !lever.is_taken)
                .reduce(|one, other| {
                    if other.1.left < one.1.left {
                        other
                    } else {
                        one
                    }
                });
            let Some((deepest, _)) = deepest else {
                return;
            };
            take(levers, deepest, kept);
        }
    }

    /// Keeps those of these points that bear within the step.
    ///
    /// One that bore before goes on, unless it comes out by more than [`HELD`]: what is not needed at a step is at the next, and the rock would fall on it again, and so on without
    /// end. Nor do those of a rock that slides change then at each step, none of which would have the push that holds it.
    fn bear<const MOST: usize>(&self, levers: &mut [Lever], kept: &mut Chosen<MOST>) {
        let masses = self.bodies[0].inverse_mass + self.bodies[1].inverse_mass;
        let mut pushes = [0.0_f32; MOST];
        let mut pushed = Pushed::default();
        for count in 1..=MOST {
            // Each that is needed, with how far apart the two are left there.
            let needed = levers.iter().enumerate().filter_map(|(rank, lever)| {
                let left = lever.left(&pushed, masses);
                let is_needed = !lever.is_taken && left < if lever.bore { HELD } else { -DEEP };
                is_needed.then_some((rank, left))
            });
            let least = needed
                .clone()
                .map(|(_, left)| left)
                .fold(f32::INFINITY, f32::min);
            let level = needed.filter(|(_, left)| *left <= least + HELD);
            let widest = level.reduce(|best, other| {
                if levers[other.0].wide > levers[best.0].wide {
                    other
                } else {
                    best
                }
            });
            let Some((widest, _)) = widest else {
                return;
            };
            take(levers, widest, kept);
            for _ in 0..ROUNDS {
                let mut most = 0.0_f32;
                for (push, &rank) in pushes[..count].iter_mut().zip(kept.ranks()) {
                    let its = &levers[rank];
                    let apart = its.left(&pushed, masses);
                    let more = (*push - apart / its.own).max(0.0) - *push;
                    most = most.max(more.abs() * its.own);
                    *push += more;
                    pushed.push += more;
                    for (all, gives) in pushed.gives.iter_mut().zip(its.gives) {
                        *all += gives * more;
                    }
                }
                if most < DEEP {
                    break;
                }
            }
        }
    }
}

/// Keeps a point, and none of the others that are where it is.
fn take<const MOST: usize>(levers: &mut [Lever], rank: usize, kept: &mut Chosen<MOST>) {
    kept.add(rank);
    let at = levers[rank].at;
    for lever in levers {
        lever.is_taken |= lever.at.distance_squared(at) < SAME * SAME;
    }
}

impl Lever {
    /// How far apart the two are there at the end of the step, held by these pushes. The two have this for inverse masses, added up.
    fn left(&self, pushed: &Pushed, masses: f32) -> f32 {
        let turned = self.turns[0].dot(pushed.gives[0]) + self.turns[1].dot(pushed.gives[1]);
        self.left + masses * pushed.push + turned
    }
}

/// How deep, in metres, a point may go without being needed.
const DEEP: f32 = 1e-4;

/// How far out, in metres, a point that bore before may come at the end of the step and bear still: less than what is [level](crate::collide::PREFERENCE).
const HELD: f32 = 5e-4;

/// How many times wider than another a point that bore before counts for.
const WIDER: f32 = 1.1;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawn::{Drawn, cases};

    const SECONDS: f32 = 1.0 / 60.0;

    /// What comes down so, pulled as on Earth, on a wall under it.
    fn comes_down(linear: Vec3, angular: Vec3) -> Pressing {
        let body = Struck {
            arm: Vec3::ZERO,
            linear,
            pulled: Vec3::Y * -9.81 * SECONDS,
            angular,
            inverse_mass: 1.0,
            inverse_inertia: Mat3::from_diagonal(Vec3::splat(20.0)),
        };
        Pressing {
            bodies: [body, Struck::wall()],
            seconds: SECONDS,
            reach: REACH + (linear.length() + angular.length() * 0.5) * SECONDS,
        }
    }

    fn held(pressing: &Pressing, points: &[Point], before: &[Vec3]) -> Vec<usize> {
        let before = before.iter().copied();
        let held: Chosen<8> = pressing.hold(points, before, Vec3::NEG_Y, &Mat3::IDENTITY);
        let mut ranks = held.ranks().to_vec();
        ranks.sort_unstable();
        ranks
    }

    fn point(x: f32, z: f32, gap: f32) -> Point {
        Point {
            at: Vec3::new(x, -0.3, z),
            gap,
        }
    }

    #[test]
    fn a_rock_at_rest_is_held_by_the_corners_that_it_stands_on() {
        let still = comes_down(Vec3::ZERO, Vec3::ZERO);
        // A tripod, and wider than it, corners that are some millimetres up.
        let points = [
            point(-0.3, -0.3, 0.004),
            point(0.1, 0.0, 0.0),
            point(0.3, -0.3, 0.004),
            point(-0.1, 0.1, 0.0),
            point(0.3, 0.3, 0.004),
            point(-0.1, -0.1, 0.0),
            point(-0.3, 0.3, 0.004),
        ];
        let kept = held(&still, &points, &[]);
        assert!([1, 3, 5].iter().all(|rank| kept.contains(rank)), "{kept:?}");
        // Those that bore go on, of others as near.
        let level = points.map(|Point { at, .. }| Point { at, gap: 0.0 });
        let before = [1, 3, 5].map(|rank| points[rank].at);
        let kept = held(&still, &level, &before);
        assert!([1, 3, 5].iter().all(|rank| kept.contains(rank)), "{kept:?}");
    }

    #[test]
    fn what_is_too_far_to_touch_holds_nothing() {
        let along = comes_down(Vec3::X * 3.0, Vec3::ZERO);
        let points = [point(-0.3, 0.0, 0.09), point(0.3, 0.0, 0.1)];
        assert!(held(&along, &points, &[]).is_empty());
        // Unless it comes down on it.
        let down = comes_down(Vec3::Y * -6.0, Vec3::ZERO);
        assert_eq!(held(&down, &points, &[]), [0, 1]);
    }

    /// Held by the points kept alone, pushed until none moves, the body ends the step through none of the others.
    #[test]
    fn nothing_goes_through_between_the_points_kept() {
        let mut drawn = Drawn(7);
        let (mut needed, mut full) = (0, 0);
        let rounds = cases(3_000);
        for round in 0..rounds {
            let speed = [0.0, 1.0, 10.0][drawn.among(3)];
            let linear = (drawn.place() - Vec3::Y) * speed;
            let pressing = comes_down(linear, drawn.place() * speed * 2.0);
            let points: Vec<Point> = (0..3 + drawn.among(12))
                .map(|_| {
                    let place = drawn.place() * 0.4;
                    point(place.x, place.z, (drawn.next() - 0.1) * 0.05)
                })
                .collect();
            let kept = held(&pressing, &points, &[]);
            if kept.len() == 8 {
                full += 1;
                continue;
            }
            // How far down a point ends, for a body that goes so.
            let body = pressing.bodies[0];
            let (mut linear, mut angular) = (body.linear + body.pulled, body.angular);
            let ends = |point: &Point, linear: Vec3, angular: Vec3| {
                point.gap + (linear + angular.cross(point.at)).y * SECONDS
            };
            let mut pushes = vec![0.0_f32; kept.len()];
            for _ in 0..5_000 {
                for (push, &rank) in pushes.iter_mut().zip(&kept) {
                    let arm = points[rank].at.cross(Vec3::Y);
                    let with = 1.0 + 20.0 * arm.length_squared();
                    let more = -ends(&points[rank], linear, angular) / SECONDS / with;
                    let pushed = (*push + more).max(0.0);
                    linear += Vec3::Y * (pushed - *push);
                    angular += arm * (20.0 * (pushed - *push));
                    *push = pushed;
                }
            }
            for (rank, point) in points.iter().enumerate() {
                let end = ends(point, linear, angular);
                assert!(
                    end > -1e-3,
                    "round {round}: {rank} ends {end} m in, beside {kept:?} of {points:?}"
                );
            }
            needed += usize::from(pushes.iter().filter(|push| **push > 0.0).count() > 1);
        }
        assert!(
            needed.min(rounds - full) > rounds / 3,
            "{needed} needed, {full} full"
        );
    }
}
