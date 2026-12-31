//! What keeps the parts of bodies on the side of a ground that they were on.
//!
//! A ground has no inside: what ends a step behind it falls for ever. What is thin does when one of its ends strikes: thrown into a spin of many turns a second, a knife has its
//! middle under the ground before the step is over. So once the bodies have moved, the way of each part's centre is looked at as a ray is, which passes between no two triangles. One that
//! went into a ground is brought back to where it did, and is pushed out by what holds it from the next step on.

use slime_math::{DVec3, Quat, Vec3};
use slime_tasks::Team;

use crate::contact::Link;
use crate::near::Placed;
use crate::ray::Line;
use crate::sight::first_unlike;
use crate::state::{State, Velocity};
use crate::step::{BLOCK, Met};
use crate::walls::Walls;

/// How far over a ground, in metres, what went into it is brought back: more than what a place loses on its grid, ten million kilometres from the origin.
const OVER: f64 = 1e-4;

/// How many times the parts of a body are looked at, each time that one of them brought it back.
const ROUNDS: usize = 4;

/// What went into grounds, found again at each step.
#[derive(Debug, Default)]
pub(crate) struct Crossing {
    /// By rank of body, where it was as the step began, and how it was turned.
    before: Vec<(DVec3, Quat)>,
    /// By rank of body, how deep in a ground it was, in metres; without end if no ground held it, which says nothing.
    sunk: Vec<f32>,
}

/// How a body is brought back.
struct Back {
    body: usize,
    way: DVec3,
    /// Out of the grounds that it went into.
    out: Vec<DVec3>,
    /// Whether it is still in one: it is wedged between several.
    is_wedged: bool,
}

impl Crossing {
    /// Keeps where the bodies are before they move, and how deep in the grounds what holds them there says that they are.
    pub fn begin<'a>(
        &mut self,
        state: &State,
        held: impl Iterator<Item = (&'a Link, &'a Option<Met>)>,
    ) {
        self.before.clear();
        self.before.extend(
            state
                .poses
                .iter()
                .map(|pose| (pose.position, pose.rotation)),
        );
        self.sunk.clear();
        self.sunk.resize(state.poses.len(), f32::INFINITY);
        for (link, met) in held {
            let sunk = &mut self.sunk[link.body as usize];
            if *sunk == f32::INFINITY {
                *sunk = 0.0;
            }
            for (point, _) in met.iter().flat_map(|met| met.points.iter().flatten()) {
                *sunk = sunk.max(-point.gap);
            }
        }
    }

    /// Brings back the bodies that went into a ground since. One that is wedged is put where the step found it, still: it was over them all there.
    pub fn end(&self, team: &Team, state: &mut State, walls: &Walls, placed: &[Placed]) {
        let blocks = self.before.chunks(BLOCK).enumerate();
        let found = team.map(blocks, |(block, before)| {
            let bodies = (block * BLOCK..).zip(before);
            let found = bodies
                .filter_map(|(body, &(before, _))| self.back(body, before, state, walls, placed));
            found.collect::<Vec<_>>()
        });
        for back in found.into_iter().flatten() {
            let Back {
                body,
                way,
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
            state.poses[body].advance(way);
            let linear = &mut state.velocities[body].linear;
            for out in out {
                *linear -= out * linear.dot(out).min(0.0);
            }
        }
    }

    fn back(
        &self,
        body: usize,
        before: DVec3,
        state: &State,
        walls: &Walls,
        placed: &[Placed],
    ) -> Option<Back> {
        let pose = &state.poses[body];
        let mut back = Back {
            body,
            way: DVec3::ZERO,
            out: Vec::new(),
            is_wedged: true,
        };
        for _ in 0..ROUNDS {
            let known = back.out.len();
            for part in state.parts_of(body) {
                let here = &placed[part];
                let centre = state.pieces[part].part.position - state.matters[body].centre;
                let from = before + here.arm.as_dvec3();
                let to = pose.position + back.way + (pose.rotation * centre).as_dvec3();
                let way = to - from;
                // Its centre was over the ground by as much as it is thin, but for how deep it was.
                if way.length() + f64::from(self.sunk[body]) < f64::from(here.shape.thinnest()) {
                    continue;
                }
                if let Some((to_ground, out)) = walls.entered(from, way) {
                    back.way += from + to_ground - to;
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
    /// How far what goes this way from there may go before it is in a ground, and the direction out of that; nothing if it goes into none.
    fn entered(&self, from: DVec3, way: DVec3) -> Option<(DVec3, DVec3)> {
        let length = way.length();
        if length == 0.0 {
            return None;
        }
        let line = Line {
            from,
            direction: way / length,
            length,
        };
        let mut first: Option<(f64, DVec3)> = None;
        self.along_grounds(
            &line,
            length,
            |_| true,
            |ground, _, entry, _| {
                let out = ground.axes * entry.normal.unwrap_or(DVec3::ZERO).normalize_or_zero();
                let numbers = |(distance, out): (f64, DVec3)| [distance, out.x, out.y, out.z];
                let found = (entry.distance, out);
                let nearest = match first {
                    Some(first) if first_unlike(&numbers(first), &numbers(found)).is_le() => first,
                    _ => found,
                };
                first = Some(nearest);
                nearest.0
            },
        );
        first.map(|(distance, out)| {
            let closing = -out.dot(line.direction);
            let short = if closing * distance > OVER {
                OVER / closing
            } else {
                distance
            };
            (line.direction * (distance - short), out)
        })
    }
}

#[cfg(test)]
mod tests {
    use slime_math::Mat3;
    use slime_tasks::Priority;

    use super::*;
    use crate::body::{Body, Part};
    use crate::collide::Turned;
    use crate::contact::Kind;
    use crate::ground::Ground;
    use crate::shape::Shape;
    use crate::triangles::Triangles;

    /// How far over a ground that leans two thin plates of one body are, and how fast they leave it, which were a millimetre over it and went into it by two, less than they
    /// are thick, held by something or by nothing.
    fn goes_down(is_held: bool) -> (f64, f64) {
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
            shape,
            ..Part::default()
        });
        let body = Body {
            position: up * 0.001,
            rotation,
            linear_velocity: up * -0.18,
            ..Body::default()
        };
        state.add(&body, &parts).expect("two plates");
        let axes = Mat3::from_quat(rotation);
        let placed = parts.map(|part| Placed {
            shape: Turned::new(&shape, axes),
            arm: axes * part.position,
            ..Placed::default()
        });
        let link = Link {
            body: 0,
            other: None,
            kind: Kind::Flat,
        };
        let mut crossing = Crossing::default();
        crossing.begin(&state, is_held.then_some((&link, &None)).into_iter());
        state.poses[0].advance(up * -0.003);
        slime_tasks::team(Priority::Frame, 1, |team| {
            crossing.end(team, &mut state, &walls, &placed);
        });
        let after = state.poses[0].position.dot(up);
        (after, state.velocities[0].linear.dot(up))
    }

    #[test]
    fn what_nothing_holds_is_brought_back_however_slowly_it_goes() {
        // Both plates went in: it is brought back once.
        let (height, speed) = goes_down(false);
        assert!((0.0..1.1 * OVER).contains(&height), "{height}");
        assert!(speed.abs() < 1e-6, "{speed}");
        // What holds it brings it back itself: this is not done for all that rests.
        assert!(goes_down(true).0 < -0.0019);
    }
}
