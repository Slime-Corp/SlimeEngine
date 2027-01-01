//! What a body weighs, where its centre of mass is, and how hard it is to turn, worked out from its parts.

use slime_math::{DMat3, DQuat, DVec3, Mat3, Quat, Vec3};

use crate::body::Part;

/// What a body is, which no step changes: it follows from its parts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Matter {
    pub mass: f32,
    pub inverse_mass: f32,
    /// How hard it is to turn around each of its [`own`](Self::own) axes, in kg·m².
    pub inertia: Vec3,
    /// From the axes that it is given along to its *own*, those around which it can spin without wandering; nothing if they are the same.
    pub own: Option<Quat>,
    /// Its centre of mass, from its origin and along the axes that it is given along.
    pub centre: Vec3,
    /// Whether it has one part.
    pub alone: bool,
}

impl Matter {
    /// Of a body made of these parts, one at least.
    pub fn of<'a>(parts: impl Iterator<Item = &'a Part> + Clone) -> Self {
        let mut first = parts.clone();
        match (first.next(), first.next()) {
            (Some(alone), None) => {
                let own = alone.own_rotation();
                Self {
                    mass: alone.mass,
                    inverse_mass: 1.0 / alone.mass,
                    inertia: alone.shape.inertia(alone.mass),
                    own: (own != Quat::IDENTITY).then_some(own),
                    centre: alone.centre(),
                    alone: true,
                }
            }
            _ => Self::of_several(parts),
        }
    }

    fn of_several<'a>(parts: impl Iterator<Item = &'a Part> + Clone) -> Self {
        let (mut mass, mut moment) = (0.0, DVec3::ZERO);
        for part in parts.clone() {
            mass += f64::from(part.mass);
            moment += part.centre().as_dvec3() * f64::from(part.mass);
        }
        let centre = moment / mass;
        // Around the centre of all, each part adds what it is around its own, and its mass by the square of how far it is (Huygens and Steiner).
        let mut inertia = DMat3::ZERO;
        for part in parts {
            let own = part.shape.inertia(part.mass).as_dvec3();
            let axes = DMat3::from_quat(part.own_rotation().as_dquat());
            let away = part.centre().as_dvec3() - centre;
            let mass = f64::from(part.mass);
            let square = away.length_squared();
            let scaled = DMat3::from_cols(
                axes.x_axis * own.x,
                axes.y_axis * own.y,
                axes.z_axis * own.z,
            );
            let from_away = DMat3::from_cols(
                (DVec3::X * square - away * away.x) * mass,
                (DVec3::Y * square - away * away.y) * mass,
                (DVec3::Z * square - away * away.z) * mass,
            );
            inertia = inertia + scaled * axes.transpose() + from_away;
        }
        let (along, own) = own_axes(&inertia);
        Self {
            mass: mass as f32,
            inverse_mass: (1.0 / mass) as f32,
            inertia: along.as_vec3(),
            own: own.map(DQuat::as_quat),
            centre: centre.as_vec3(),
            alone: false,
        }
    }

    /// How its own axes are turned, for a body turned so.
    #[inline]
    pub fn own_rotation(&self, rotation: DQuat) -> DQuat {
        self.own
            .map_or(rotation, |own| rotation * own.as_dquat().normalize())
    }

    /// How the body is turned, whose own axes are turned so: what undoes [`own_rotation`](Self::own_rotation).
    #[inline]
    pub fn body_rotation(&self, own_rotation: DQuat) -> DQuat {
        self.own.map_or(own_rotation, |own| {
            (own_rotation * own.as_dquat().normalize().inverse()).normalize()
        })
    }

    /// How much it turns, in rad/s, for 1 N·m·s around the axis that it turns around the most easily.
    pub fn turns_most(&self) -> f32 {
        1.0 / self.inertia.min_element()
    }

    /// Whether it is as hard to turn around any axis: its spin then never changes by itself.
    pub fn turns_alike(&self) -> bool {
        self.inertia.x == self.inertia.y && self.inertia.y == self.inertia.z
    }

    /// The inverse of its inertia along the world's axes, its own turned so.
    pub fn inverse_inertia(&self, axes: &Mat3) -> Mat3 {
        let scaled = Mat3::from_cols(
            axes.x_axis / self.inertia.x,
            axes.y_axis / self.inertia.y,
            axes.z_axis / self.inertia.z,
        );
        scaled * axes.transpose()
    }
}

/// How many times at most the corners of an inertia are brought to zero. Five or six do.
const SWEEPS: usize = 32;

/// The share of what is on the diagonal below which a corner is but what the roundings left.
const NOTHING: f64 = 1e-9;

/// The axes around which a body of this inertia spins without wandering, from those that it is given along, and how hard it is to turn around each;
/// no axes if they are those that it has.
///
/// One corner after the other is brought to zero by a turn around the axis across it, which makes the others smaller (C. G. J. Jacobi, 1846; G. H. Golub
/// and C. F. Van Loan, "Matrix Computations", 8.5).
pub(crate) fn own_axes(inertia: &DMat3) -> (DVec3, Option<DQuat>) {
    let columns = |matrix: &DMat3| {
        [matrix.x_axis, matrix.y_axis, matrix.z_axis].map(|column| column.to_array())
    };
    let mut inertia = columns(inertia);
    let mut axes = columns(&DMat3::IDENTITY);
    let mut turned = false;
    for _ in 0..SWEEPS {
        let mut done = true;
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            let (one, two, corner) = (inertia[p][p], inertia[q][q], inertia[p][q]);
            if corner * corner <= NOTHING * NOTHING * one * two {
                continue;
            }
            (done, turned) = (false, true);
            let ratio = (two - one) / (2.0 * corner);
            let tangent = ratio.signum() / (ratio.abs() + (ratio * ratio + 1.0).sqrt());
            let cosine = 1.0 / (tangent * tangent + 1.0).sqrt();
            let sine = tangent * cosine;
            let turn = |a: f64, b: f64| (cosine * a - sine * b, sine * a + cosine * b);
            for row in 0..3 {
                (inertia[p][row], inertia[q][row]) = turn(inertia[p][row], inertia[q][row]);
                (axes[p][row], axes[q][row]) = turn(axes[p][row], axes[q][row]);
            }
            for column in &mut inertia {
                (column[p], column[q]) = turn(column[p], column[q]);
            }
        }
        if done {
            break;
        }
    }
    let along = DVec3::new(inertia[0][0], inertia[1][1], inertia[2][2]);
    let own = turned.then(|| {
        let [x, y, z] = axes.map(DVec3::from_array);
        DQuat::from_mat3(&DMat3::from_cols(x, y, z)).normalize()
    });
    (along, own)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Surface;
    use crate::shape::Shape;

    fn part(position: Vec3, half_size: Vec3, mass: f32) -> Part {
        Part {
            position,
            shape: Shape::Box { half_size },
            mass,
            surface: Surface::default(),
            ..Part::default()
        }
    }

    /// A box cut by a plane across each of its axes, in eight unlike boxes.
    fn cut(half_size: Vec3, mass: f32, at: Vec3) -> Vec<Part> {
        let pieces = |half: f32, at: f32| [(-half, at), (at, half)];
        let volume = 8.0 * half_size.x * half_size.y * half_size.z;
        let mut parts = Vec::new();
        for (x0, x1) in pieces(half_size.x, at.x) {
            for (y0, y1) in pieces(half_size.y, at.y) {
                for (z0, z1) in pieces(half_size.z, at.z) {
                    let (low, high) = (Vec3::new(x0, y0, z0), Vec3::new(x1, y1, z1));
                    let size = high - low;
                    let share = size.x * size.y * size.z / volume;
                    parts.push(part((low + high) * 0.5, size * 0.5, mass * share));
                }
            }
        }
        parts
    }

    /// Checks a body's inertia, along the axes that it is given along, as what it does to three spins.
    fn assert_as_hard_to_turn(matter: &Matter, expected: &DMat3) {
        let own = DMat3::from_quat(matter.own_rotation(DQuat::IDENTITY));
        let scaled = DMat3::from_diagonal(matter.inertia.as_dvec3());
        let found = own * scaled * own.transpose();
        let most = expected.x_axis.length() + expected.y_axis.length() + expected.z_axis.length();
        assert!(
            found.abs_diff_eq(*expected, 3e-7 * most),
            "{found:?} for {expected:?}"
        );
    }

    #[test]
    fn a_box_cut_in_eight_weighs_and_turns_as_the_box() {
        for (half, at) in [
            (Vec3::splat(0.5), Vec3::ZERO),
            (Vec3::new(0.5, 0.2, 1.5), Vec3::new(0.1, -0.05, 1.0)),
            (Vec3::new(0.02, 0.02, 300.0), Vec3::new(0.01, 0.0, -200.0)),
        ] {
            let whole = Matter::of([part(Vec3::ZERO, half, 70.0)].iter());
            let expected = DMat3::from_diagonal(whole.inertia.as_dvec3());
            let parts = cut(half, 70.0, at);
            let matter = Matter::of(parts.iter());
            assert!((matter.mass / whole.mass - 1.0).abs() < 1e-6);
            assert!((matter.inverse_mass / whole.inverse_mass - 1.0).abs() < 1e-6);
            assert!(matter.centre.length() < 1e-6 * half.length(), "{matter:?}");
            assert_as_hard_to_turn(&matter, &expected);
            // Given along other axes and from another place, it is the same box, turned and put there.
            let (turn, there) = (
                Quat::from_scaled_axis(Vec3::new(0.7, -1.1, 0.4)),
                Vec3::new(3.0, -2.0, 0.5),
            );
            let moved = parts.iter().map(|part| Part {
                position: turn * part.position + there,
                rotation: turn,
                ..part.clone()
            });
            let matter = Matter::of(moved.collect::<Vec<_>>().iter());
            let off = matter.centre.distance(there);
            assert!(off < 1e-6 * (half.length() + there.length()), "{off} m");
            let turn = DMat3::from_quat(turn.as_dquat().normalize());
            assert_as_hard_to_turn(&matter, &(turn * expected * turn.transpose()));
        }
    }

    #[test]
    fn one_part_away_from_the_origin_turns_as_it_does_alone() {
        let turn = Quat::from_scaled_axis(Vec3::new(0.3, 0.2, -2.0));
        let alone = part(Vec3::ZERO, Vec3::new(0.1, 0.2, 0.3), 5.0);
        let moved = Part {
            position: Vec3::X,
            rotation: turn,
            ..alone.clone()
        };
        let (alone, moved) = (Matter::of([alone].iter()), Matter::of([moved].iter()));
        assert_eq!(
            (moved.inertia, moved.own, moved.centre),
            (alone.inertia, Some(turn), Vec3::X)
        );
    }

    #[test]
    fn a_rod_of_specks_far_apart_is_still_hard_to_turn() {
        // A thousand million times harder to turn across than along: the roundings of an `f64` leave the least to some thousandths.
        let mut seed = 1_u32;
        let mut number = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / (1 << 23) as f32 - 1.0
        };
        let mut worst = 9.0_f32;
        for count in 0..20_000 {
            let way = Vec3::new(number(), number(), number()).normalize() * 1000.0;
            let parts: Vec<_> = (0..2 + count % 7)
                .map(|rank| Part {
                    position: way * [-1.0, 1.0, number()][rank.min(2)],
                    shape: Shape::Ball { radius: 0.001 },
                    mass: 10.0_f32.powf(3.0 * number()),
                    ..Part::default()
                })
                .collect();
            let least: f32 = parts.iter().map(|part| 0.4 * part.mass * 1e-6).sum();
            let matter = Matter::of(parts.iter());
            worst = worst.min(matter.inertia.min_element() / least);
        }
        assert!(worst > 0.99, "{worst}");
    }
}
