//! What keeps the parts of bodies on the side of a ground that they were on.
//!
//! A ground has no inside: what ends a step behind it falls for ever. What is thin does when one of its ends strikes: thrown into a spin of many turns a second, a knife has its
//! middle under the ground before the step is over. So once the bodies have moved, the way of each part's centre is looked at as a ray is, which passes between no two triangles. One that
//! went into a ground is brought back over it, and is pushed out by what holds it from the next step on.

use slime_math::{DVec3, Quat, Vec3};
use slime_tasks::Team;

use crate::body::bounded_velocity;
use crate::ray::Line;
use crate::sight::first_unlike;
use crate::state::{Pose, State, Velocity};
use crate::step::BLOCK;
use crate::walls::Walls;

/// How far over the plane of a triangle, in metres, what went into it is brought back. Half of it is far more than what a place loses on its grid, ten million kilometres from
/// the origin: what ends nearer than that to the plane, and would soon be in, is brought back too.
const OVER: f64 = 1e-4;

/// How many times the parts of a body are looked at, each time that one of them brought it back.
const ROUNDS: usize = 4;

/// What went into grounds, found again at each step.
#[derive(Debug, Default)]
pub(crate) struct Crossing {
    /// By rank of body, where it was as the step began, and how it was turned.
    before: Vec<(DVec3, Quat)>,
    /// By rank of body, as [`Found::clear`](crate::footing::Found::clear).
    pub clear: Vec<f32>,
}

/// How a body is brought back.
struct Back {
    body: usize,
    pose: Pose,
    /// Out of the grounds that it went into.
    out: Vec<DVec3>,
    /// Whether it is still in one: it is wedged between several.
    is_wedged: bool,
}

impl Crossing {
    /// Keeps where the bodies are before they move.
    pub fn begin(&mut self, state: &State) {
        self.before.clear();
        self.before.extend(
            state
                .poses
                .iter()
                .map(|pose| (pose.position, pose.rotation)),
        );
        self.clear.clear();
    }

    /// Brings back the bodies that went into a ground since. One that is wedged is put where the step found it, still: it was over them all there.
    pub fn end(&self, team: &Team, state: &mut State, walls: &Walls) {
        let blocks = self.before.chunks(BLOCK).enumerate();
        let found = team.map(blocks, |(block, before)| {
            let bodies = (block * BLOCK..).zip(before);
            let found = bodies.filter_map(|(body, &before)| self.back(body, before, state, walls));
            found.collect::<Vec<_>>()
        });
        for back in found.into_iter().flatten() {
            let Back {
                body,
                pose,
                out,
                is_wedged,
            } = back;
            if is_wedged {
                let (position, rotation) = self.before[body];
                let pose = &mut state.poses[body];
                (pose.position, pose.rotation) = (position, rotation);
                state.velocities[body] = Velocity {
                    linear: DVec3::ZERO,
                    angular: Vec3::ZERO,
                };
                continue;
            }
            state.poses[body] = pose;
            let linear = &mut state.velocities[body].linear;
            for out in out {
                *linear -= out * linear.dot(out).min(0.0);
            }
            *linear = bounded_velocity(*linear);
        }
    }

    fn back(
        &self,
        body: usize,
        before: (DVec3, Quat),
        state: &State,
        walls: &Walls,
    ) -> Option<Back> {
        let mut back = Back {
            body,
            pose: state.poses[body],
            out: Vec::new(),
            is_wedged: true,
        };
        for _ in 0..ROUNDS {
            let known = back.out.len();
            for part in state.parts_of(body) {
                let centre = state.pieces[part].part.centre() - state.matters[body].centre;
                // A step begins to the bit where the one before ended, or a part might be over a ground as the one ends, and behind it as the other begins.
                let at =
                    |position: DVec3, rotation: Quat| position + (rotation * centre).as_dvec3();
                let from = at(before.0, before.1);
                let way = at(back.pose.position, back.pose.rotation) - from;
                // All that rests stops here.
                if way.length() + OVER < f64::from(self.clear[body]) {
                    continue;
                }
                if let Some((deep, out)) = walls.entered(from, way) {
                    back.pose.advance(out * (deep + OVER));
                    back.out.push(out);
                }
            }
            if back.out.len() == known {
                back.is_wedged = false;
                break;
            }
        }
        (!back.out.is_empty()).then_some(back)
    }
}

impl Walls {
    /// How far what goes this way from there ends behind the plane of the first triangle that it goes into, and the direction out of it; nothing if it goes into none. One
    /// that it ends over, by less than half of [`OVER`], counts as gone into if it would be by going on for as long again. What is brought back so, and not to where it went in, keeps its way along the ground.
    fn entered(&self, from: DVec3, way: DVec3) -> Option<(f64, DVec3)> {
        let length = way.length();
        if length == 0.0 {
            return None;
        }
        let line = Line {
            from,
            direction: way / length,
            // What goes on so for as long again would be in what it ends over.
            length: 2.0 * length + OVER,
        };
        let deep_of = |distance: f64, out: DVec3| (distance - length) * out.dot(line.direction);
        let mut first: Option<(f64, DVec3)> = None;
        self.along_grounds(
            &line,
            line.length,
            // What is behind a ground, by however little, is left there.
            false,
            |_| true,
            |ground, _, entry, _| {
                let out = ground.axes * entry.normal.unwrap_or(DVec3::ZERO).normalize_or_zero();
                let numbers = |(distance, out): (f64, DVec3)| [distance, out.x, out.y, out.z];
                let found = (entry.distance, out);
                if deep_of(entry.distance, out) <= -0.5 * OVER {
                    return first.map_or(line.length, |(distance, _)| distance);
                }
                let nearest = match first {
                    Some(first) if first_unlike(&numbers(first), &numbers(found)).is_le() => first,
                    _ => found,
                };
                first = Some(nearest);
                nearest.0
            },
        );
        first.map(|(distance, out)| (deep_of(distance, out), out))
    }
}

#[cfg(test)]
mod tests {
    use slime_tasks::Priority;

    use super::*;
    use crate::body::{Body, Part};
    use crate::ground::Ground;
    use crate::shape::Shape;
    use crate::triangles::Triangles;

    /// How far over a ground that leans two thin plates of one body are, and how they go, which were a millimetre over it and went into it by two at this speed, less than they
    /// are thick, when nothing is told to be nearer than this. Then the direction out of the ground.
    fn goes_down(clear: f32, speed: DVec3) -> (f64, DVec3, DVec3) {
        let square = Triangles::from_heights(2, 2.0, &[0.0; 4]).expect("a square");
        let rotation = Quat::from_scaled_axis(Vec3::new(0.7, 0.0, 0.4));
        let up = rotation.as_dquat() * DVec3::Y;
        let ground = Ground {
            position: rotation.as_dquat() * DVec3::new(-1.0, 0.0, -1.0),
            rotation,
            ..square.into()
        };
        let none = Walls::new([]).expect("no wall");
        let walls = none.with_grounds([ground]).expect("a ground that leans");
        let mut state = State::new(Vec3::ZERO, 1.0 / 60.0);
        let shape = Shape::Box {
            half_size: Vec3::new(0.1, 0.005, 0.1),
        };
        let parts = [-0.3, 0.3].map(|x| Part {
            position: Vec3::X * x,
            shape: shape.clone(),
            ..Part::default()
        });
        let body = Body {
            position: up * 0.001,
            rotation,
            linear_velocity: speed,
            ..Body::default()
        };
        state.add(&body, &parts).expect("two plates");
        let mut crossing = Crossing::default();
        crossing.begin(&state);
        crossing.clear.push(clear);
        state.poses[0].advance(up * -0.003);
        slime_tasks::team(Priority::Frame, 1, |team| {
            crossing.end(team, &mut state, &walls);
        });
        let height = state.poses[0].position.dot(up);
        (height, state.velocities[0].linear, up)
    }

    #[test]
    fn what_goes_in_is_brought_back_however_slowly_it_goes() {
        // Both plates went in: it is brought back once.
        let slow = DVec3::Y * -0.18;
        let (height, speed, up) = goes_down(0.001, slow);
        assert!((0.0..1.1 * OVER).contains(&height), "{height}");
        assert!(speed.dot(up).abs() < 1e-6, "{speed}");
        assert!(speed.length() > 0.05, "it slides on: {speed}");
        // Nor is what goes less far than anything is near looked at, which is all that rests.
        assert!(goes_down(0.005, slow).0 < -0.0019);
    }

    #[test]
    fn each_part_ends_over_the_ground_by_as_much_as_places_lose() {
        let level = Triangles::from_heights(3, 1_000.0, &[0.0; 9]).expect("a level ground");
        for far in [0.0, 1e6, 1e10] {
            let corner = DVec3::new(far, 0.0, far);
            let ground = Ground {
                position: corner - DVec3::new(1_000.0, 0.0, 1_000.0),
                ..level.clone().into()
            };
            let none = Walls::new([]).expect("no wall");
            let walls = none.with_grounds([ground]).expect("a level ground");
            for rank in 0..400 {
                // A sheet at each end of a rod, or of a kilometre: both over the ground, then slid along it while it comes down and leans.
                let share = |step: f64| (f64::from(rank) * step).fract();
                let arm = [0.5, 3.0, 400.0][rank as usize % 3];
                let parts = [-arm, arm].map(|x| Part {
                    position: Vec3::X * x,
                    shape: Shape::Box {
                        half_size: Vec3::new(0.3, 0.001, 0.3),
                    },
                    ..Part::default()
                });
                let body = Body {
                    position: corner + DVec3::Y * (2.0 * OVER * (1.0 + share(0.618))),
                    rotation: Quat::from_rotation_y(6.0 * share(0.414) as f32),
                    linear_velocity: DVec3::new(8.0, -0.01, 0.0),
                    ..Body::default()
                };
                let mut state = State::new(Vec3::ZERO, 1.0 / 60.0);
                state.add(&body, &parts).expect("two sheets");
                let mut crossing = Crossing::default();
                crossing.begin(&state);
                crossing.clear.push(0.0);
                let down = -5.0 * OVER * share(0.732);
                state.poses[0].advance(DVec3::new(0.13 * share(0.236), down, 0.0));
                let lean = 2.0 * OVER * share(0.302) / f64::from(arm);
                state.poses[0].rotation =
                    (Quat::from_rotation_z(lean as f32) * body.rotation).normalize();
                slime_tasks::team(Priority::Frame, 1, |team| {
                    crossing.end(team, &mut state, &walls);
                });
                let pose = &state.poses[0];
                for part in &parts {
                    let height = pose.position.y + f64::from((pose.rotation * part.position).y);
                    assert!(height > 0.4 * OVER, "{rank}, at {far} m: {height}");
                }
            }
        }
    }

    #[test]
    fn what_goes_through_several_grounds_is_brought_back_over_the_first() {
        let sheet = |height: f64| Ground {
            position: DVec3::new(-5.0, height, -5.0),
            ..Triangles::from_heights(2, 10.0, &[0.0; 4])
                .expect("a square")
                .into()
        };
        // More of them than it is looked at.
        let down = [0.0, -0.01, -0.02, -0.03, -0.04, -0.045];
        let mut up = down;
        up.reverse();
        for heights in [down, up] {
            let none = Walls::new([]).expect("no wall");
            let walls = none.with_grounds(heights.map(sheet)).expect("six sheets");
            let mut state = State::new(Vec3::ZERO, 1.0 / 60.0);
            let body = Body {
                position: DVec3::new(0.3, 0.1, 0.2),
                ..Body::default()
            };
            state.add(&body, &[Part::default()]).expect("a crate");
            let mut crossing = Crossing::default();
            crossing.begin(&state);
            crossing.clear.push(0.0);
            state.poses[0].advance(DVec3::Y * -0.15);
            slime_tasks::team(Priority::Frame, 1, |team| {
                crossing.end(team, &mut state, &walls);
            });
            let height = state.poses[0].position.y;
            assert!((0.0..2.0 * OVER).contains(&height), "{heights:?}: {height}");
        }
    }

    #[test]
    fn what_ended_a_hair_over_the_ground_begins_over_it() {
        let level = Triangles::from_heights(3, 1_000.0, &[0.0; 9]).expect("a level ground");
        let ground = Ground {
            position: DVec3::new(-1_000.0, 0.0, -1_000.0),
            ..level.into()
        };
        let none = Walls::new([]).expect("no wall");
        let walls = none.with_grounds([ground]).expect("a level ground");
        let arm = Vec3::new(300.0, -200.0, 100.0);
        let parts = [arm, -arm].map(|position| Part {
            position,
            ..Part::default()
        });
        for rank in 0..200 {
            let angle = 0.0003 * rank as f32;
            let body = Body {
                rotation: Quat::from_scaled_axis(Vec3::new(angle, 2.0 * angle, 0.0)),
                ..Body::default()
            };
            let mut state = State::new(Vec3::ZERO, 1.0 / 60.0);
            state.add(&body, &parts).expect("two crates");
            let low = |pose: &Pose| pose.position.y + f64::from((pose.rotation * arm).y);
            state.poses[0].position.y -= low(&state.poses[0]) - 1e-9;
            assert!(low(&state.poses[0]) > 0.0);
            let mut crossing = Crossing::default();
            crossing.begin(&state);
            crossing.clear.push(0.0);
            state.poses[0].position.y -= 0.001;
            slime_tasks::team(Priority::Frame, 1, |team| {
                crossing.end(team, &mut state, &walls);
            });
            let height = low(&state.poses[0]);
            assert!(height > 0.4 * OVER, "{rank}: {height}");
        }
    }

    #[test]
    fn what_is_brought_back_is_no_faster_than_a_body_may_be() {
        // Without what goes into a ground that leans, a speed may be faster along one of the axes.
        for signs in 0..8 {
            let along = |axis: i32| if signs >> axis & 1 == 0 { 1e5 } else { -1e5 };
            let speed = DVec3::new(along(0), along(1), along(2));
            let (_, after, _) = goes_down(0.001, speed);
            assert!(after.abs().max_element() <= 1e5, "{speed}, then {after}");
        }
    }
}
