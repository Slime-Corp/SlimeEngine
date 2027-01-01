//! The shapes that bodies and walls have.
//!
//! Each is seen as all that lies within a *radius* of a *core*, a box along its own axes: the whole box, with no radius; the box flattened
//! to a point, for a ball; to a segment, for a capsule. What bounds a shape, and how far a turn takes it, are then told once for all. A [hull](crate::hull) is seen so as the box
//! around it, and what it is in this box is told apart.

use slime_math::{Quat, Vec3};

use crate::body::Refused;
use crate::hull::{Hull, Solid};

/// What a [`Body`](crate::Body) or a [`Wall`](crate::Wall) is, around its centre and along its own axes.
///
/// Each size is from 1 mm to 1 km, but for those of a hull, which [`Hull::new`] bounds.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A box.
    Box {
        /// Half its size along each of its axes, in metres. Boxes smaller than some 6 cm do not stay piled ten high.
        half_size: Vec3,
    },
    /// A ball.
    Ball {
        /// In metres.
        radius: f32,
    },
    /// A rod along the axis y, whose ends are halves of a ball.
    Capsule {
        /// Half the length of the rod without its round ends, in metres: the whole is `2 · (half_length + radius)` long.
        half_length: f32,
        /// Of the rod and of its ends, in metres.
        radius: f32,
    },
    /// The smallest convex shape around some points. Its centre of mass is wherever they put it: what places the shape places the origin that they are told from.
    Hull(Hull),
}

/// A size, in metres.
const SIZES: std::ops::RangeInclusive<f32> = 0.001..=1000.0;

impl Shape {
    /// Half the size of its core, along its axes.
    #[inline]
    pub(crate) fn core(&self) -> Vec3 {
        match *self {
            Self::Box { half_size } => half_size,
            Self::Ball { .. } => Vec3::ZERO,
            Self::Capsule { half_length, .. } => Vec3::new(0.0, half_length, 0.0),
            Self::Hull(ref hull) => hull.solid().half_size,
        }
    }

    /// What it is made of, if it is a hull.
    #[inline]
    pub(crate) fn solid(&self) -> Option<&Solid> {
        match self {
            Self::Hull(hull) => Some(hull.solid()),
            _ => None,
        }
    }

    /// Its centre of mass, from what places it: nothing but for a hull.
    #[inline]
    pub(crate) fn centre(&self) -> Vec3 {
        self.solid().map_or(Vec3::ZERO, |solid| solid.centre)
    }

    /// From the axes that it is told along to those that it can spin around without wandering; nothing if they are the same.
    #[inline]
    pub(crate) fn own(&self) -> Option<Quat> {
        self.solid().and_then(|solid| solid.own)
    }

    /// How far it goes around its core.
    #[inline]
    pub(crate) fn radius(&self) -> f32 {
        match *self {
            Self::Box { .. } | Self::Hull(_) => 0.0,
            Self::Ball { radius } | Self::Capsule { radius, .. } => radius,
        }
    }

    /// Refuses a shape of a size out of bounds.
    pub(crate) fn check(&self) -> Result<(), Refused> {
        let sizes = match *self {
            Self::Box { half_size } => half_size.to_array(),
            Self::Ball { radius } => [radius; 3],
            Self::Capsule {
                half_length,
                radius,
            } => [half_length, radius, radius],
            // Built within its bounds.
            Self::Hull(_) => return Ok(()),
        };
        if sizes.iter().all(|size| SIZES.contains(size)) {
            Ok(())
        } else {
            Err(Refused::Size)
        }
    }

    /// How hard it is to turn around each of its [`own`](Self::own) axes, in kg·m², its mass spread evenly through it.
    pub(crate) fn inertia(&self, mass: f32) -> Vec3 {
        match *self {
            Self::Box { half_size } => {
                let squares = half_size * half_size;
                let sums = Vec3::new(
                    squares.y + squares.z,
                    squares.z + squares.x,
                    squares.x + squares.y,
                );
                sums * (mass / 3.0)
            }
            Self::Ball { radius } => Vec3::splat(0.4 * mass * radius * radius),
            Self::Capsule {
                half_length,
                radius,
            } => {
                // A cylinder, and two halves of a ball whose centres of mass are 3/8 of a radius out of its ends. Their volumes are as
                // the half-length and two thirds of the radius.
                let cylinder = mass * (half_length / (half_length + radius * (2.0 / 3.0)));
                let ends = mass - cylinder;
                let (square, length) = (radius * radius, half_length * half_length);
                let along = (0.5 * cylinder + 0.4 * ends) * square;
                let across = cylinder * (0.25 * square + length / 3.0)
                    + ends * (0.4 * square + length + 0.75 * half_length * radius);
                Vec3::new(across, along, across)
            }
            Self::Hull(ref hull) => hull.solid().inertia(mass),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How hard it is to turn a kilogram of this shape around x and around y, by cutting it in small cubes.
    fn added_up(inside: impl Fn(Vec3) -> bool, half: Vec3) -> [f32; 2] {
        const CUTS: i32 = 80;
        let (mut count, mut around) = (0.0_f64, [0.0_f64; 2]);
        for x in 0..CUTS {
            for y in 0..CUTS {
                for z in 0..CUTS {
                    let cut = Vec3::new(x as f32, y as f32, z as f32);
                    let at = ((cut + Vec3::splat(0.5)) / (0.5 * CUTS as f32) - Vec3::ONE) * half;
                    if inside(at) {
                        count += 1.0;
                        around[0] += f64::from(at.y * at.y + at.z * at.z);
                        around[1] += f64::from(at.x * at.x + at.z * at.z);
                    }
                }
            }
        }
        around.map(|sum| (sum / count) as f32)
    }

    #[test]
    fn each_shape_is_as_hard_to_turn_as_what_it_is_made_of() {
        for (half_length, radius) in [(0.6, 0.3), (0.05, 0.4), (1.0, 0.1)] {
            let within = |at: Vec3, half_length: f32| {
                let nearest = Vec3::new(0.0, at.y.clamp(-half_length, half_length), 0.0);
                at.distance(nearest) <= radius
            };
            let capsule = Shape::Capsule {
                half_length,
                radius,
            };
            let whole = Vec3::new(radius, half_length + radius, radius);
            let ball = Shape::Ball { radius };
            for (shape, expected) in [
                (capsule, added_up(|at| within(at, half_length), whole)),
                (ball, added_up(|at| within(at, 0.0), Vec3::splat(radius))),
            ] {
                let inertia = shape.inertia(2.0) * 0.5;
                assert_eq!(inertia.x, inertia.z);
                for (found, expected) in [inertia.x, inertia.y].into_iter().zip(expected) {
                    let off = found / expected - 1.0;
                    assert!(off.abs() < 0.01, "{shape:?}: {found} for {expected}");
                }
            }
        }
    }
}
