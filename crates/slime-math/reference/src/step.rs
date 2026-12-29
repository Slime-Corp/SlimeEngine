// A large step of a simulation, a stand-in for the physics to come (docs/plan/m7.5a.md): 2,000 boxes in motion, each turned and moved,
// tried against its neighbour, and pushed by its contacts, eight times over; then what a game's rules ask, headings and turns.
// `main.rs` includes this file twice, on each library: `math` names it.

use super::math::{self, DVec3, Mat3, Quat, Vec3};

const BODIES: usize = 2_000;
const CONTACTS_OF_ONE: usize = 4;
const TURNS: usize = 8;
const STEP: f32 = 1.0 / 60.0;

struct Body {
    place: DVec3,
    rotation: Quat,
    speed: Vec3,
    spin: Vec3,
    half_size: Vec3,
    /// The inverse of its inertia, along its own axes, then along the world's.
    own_inertia: Vec3,
    inertia: Mat3,
}

/// A point where a body touches the next one, from the middle of each.
struct Contact {
    bodies: (usize, usize),
    arms: (Vec3, Vec3),
    normal: Vec3,
    tangents: (Vec3, Vec3),
    pushed: f32,
}

pub struct Scene {
    bodies: Vec<Body>,
    contacts: Vec<Contact>,
    step: u32,
}

impl Scene {
    pub fn new() -> Self {
        let bodies: Vec<Body> = (0..BODIES)
            .map(|n| {
                let angle = n as f32 * 0.37;
                let half_size = Vec3::new(0.4, 0.5, 0.6) + Vec3::splat((n % 7) as f32 * 0.05);
                Body {
                    place: DVec3::new((n % 50) as f64 * 1.1, (n / 2_500) as f64, (n / 50) as f64 * 1.1),
                    rotation: Quat::from_rotation_y(angle) * Quat::from_rotation_x(angle * 0.1),
                    speed: Vec3::new(math::sin(angle), 0.0, math::cos(angle)),
                    spin: Vec3::new(0.1, angle * 0.001, 0.2),
                    half_size,
                    own_inertia: Vec3::ONE / (half_size * half_size),
                    inertia: Mat3::IDENTITY,
                }
            })
            .collect();
        let contacts = (0..BODIES * CONTACTS_OF_ONE)
            .map(|n| {
                let angle = n as f32 * 0.61;
                let normal = Vec3::new(math::cos(angle), 2.0, math::sin(angle)).normalize();
                Contact {
                    bodies: (n / CONTACTS_OF_ONE, (n / CONTACTS_OF_ONE + 1) % BODIES),
                    arms: (normal * -0.5, normal * 0.5),
                    normal,
                    tangents: normal.any_orthonormal_pair(),
                    pushed: 0.0,
                }
            })
            .collect();
        Self { bodies, contacts, step: 0 }
    }

    /// Runs a step, and gives a number that holds all of its work.
    pub fn run(&mut self) -> f32 {
        self.step += 1;
        for body in &mut self.bodies {
            body.speed += Vec3::new(0.0, -9.81, 0.0) * STEP;
            let turned = Mat3::from_quat(body.rotation);
            body.inertia = turned * Mat3::from_diagonal(body.own_inertia) * turned.transpose();
        }
        let apart = self.separations();
        for _ in 0..TURNS {
            self.push_contacts();
        }
        for body in &mut self.bodies {
            body.speed = body.speed.clamp_length_max(5.0);
            body.spin = body.spin.clamp_length_max(5.0);
            body.place += (body.speed * STEP).as_dvec3();
            let half_turn = body.spin * (STEP * 0.5);
            let turn = Quat::from_xyzw(half_turn.x, half_turn.y, half_turn.z, 1.0);
            body.rotation = (turn * body.rotation).normalize();
        }
        apart + self.rules()
    }

    /// For each body and the next, the widest gap along the 15 axes that tell whether two boxes meet.
    fn separations(&self) -> f32 {
        let mut sum = 0.0;
        for pair in self.bodies.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let between = (b.place - a.place).as_vec3();
            let axes = |body: &Body| {
                [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| body.rotation * axis)
            };
            let (of_a, of_b) = (axes(a), axes(b));
            let reach = |axes: &[Vec3; 3], size: Vec3, along: Vec3| {
                axes[0].dot(along).abs() * size.x + axes[1].dot(along).abs() * size.y + axes[2].dot(along).abs() * size.z
            };
            let gap = |along: Vec3| {
                between.dot(along).abs() - reach(&of_a, a.half_size, along) - reach(&of_b, b.half_size, along)
            };
            let mut widest = f32::NEG_INFINITY;
            for axis in of_a.into_iter().chain(of_b) {
                widest = widest.max(gap(axis));
            }
            for first in of_a {
                for second in of_b {
                    if let Some(axis) = first.cross(second).try_normalize() {
                        widest = widest.max(gap(axis));
                    }
                }
            }
            sum += widest;
        }
        sum
    }

    fn push_contacts(&mut self) {
        for contact in &mut self.contacts {
            let (first, second) = contact.bodies;
            for (axis, only_apart) in [(contact.normal, true), (contact.tangents.0, false), (contact.tangents.1, false)] {
                let (a, b) = (&self.bodies[first], &self.bodies[second]);
                let speed = (b.speed + b.spin.cross(contact.arms.1)) - (a.speed + a.spin.cross(contact.arms.0));
                let (turn_a, turn_b) = (contact.arms.0.cross(axis), contact.arms.1.cross(axis));
                let (spin_a, spin_b) = (a.inertia * turn_a, b.inertia * turn_b);
                let weight = 2.0 + turn_a.dot(spin_a) + turn_b.dot(spin_b);
                let mut push = -speed.dot(axis) / weight;
                if only_apart {
                    let all = (contact.pushed + push).max(0.0);
                    push = all - contact.pushed;
                    contact.pushed = all;
                }
                let a = &mut self.bodies[first];
                a.speed -= axis * push;
                a.spin -= spin_a * push;
                let b = &mut self.bodies[second];
                b.speed += axis * push;
                b.spin += spin_b * push;
            }
        }
    }

    /// One body in eight chooses where to go: two angles, a turn, a distance.
    fn rules(&mut self) -> f32 {
        let mut sum = 0.0;
        for (n, body) in self.bodies.iter_mut().enumerate().skip(self.step as usize % 8).step_by(8) {
            let angle = (self.step as f32 + n as f32) * 0.02;
            let goal = Vec3::new(math::cos(angle), 0.0, math::sin(angle)) * 5.0;
            let heading = math::atan2(goal.x - body.speed.x, goal.z - body.speed.z);
            let facing = Quat::from_rotation_y(heading) * Vec3::Z;
            sum += facing.dot(goal) + math::exp(-goal.distance(body.speed)) + math::pow(goal.length(), 0.3);
        }
        sum
    }
}
