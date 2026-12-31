//! What a game gives to physics, and what is refused.

use std::error::Error;
use std::fmt;

use slime_math::{DVec3, Quat, Vec3, Vec4};

use crate::shape::Shape;

/// How many grains a metre holds: positions are whole numbers of them.
///
/// The difference of two positions is then exact, so that a pile settles alike wherever it stands: a `f64` holds whole grains up to
/// 17 million kilometres from the origin.
const GRAINS: f64 = (1 << 19) as f64;

/// The farthest a position may be along an axis, in metres. A body that goes on past it stays there.
const FARTHEST: f64 = 1e12;
/// The fastest a body may go along an axis, in metres a second. One that a long fall would take past it keeps to it.
const FASTEST: f64 = 1e5;
/// The fastest a body may turn around an axis, in radians a second. One that a blow would take past it keeps to it.
const FASTEST_TURN: f32 = 1e4;
/// A body's mass, in kilograms.
const MASSES: std::ops::RangeInclusive<f32> = 1e-6..=1e9;

/// The nearest position on the grid of [`GRAINS`].
#[inline]
pub(crate) fn on_grid(position: DVec3) -> DVec3 {
    (position * GRAINS).round() * (1.0 / GRAINS)
}

/// A position within the bounds that [`Body`] gives, on the grid.
#[inline]
pub(crate) fn bounded_position(position: DVec3) -> DVec3 {
    on_grid(position).clamp(DVec3::splat(-FARTHEST), DVec3::splat(FARTHEST))
}

/// A speed within the bounds that [`Body`] gives.
#[inline]
pub(crate) fn bounded_velocity(velocity: DVec3) -> DVec3 {
    velocity.clamp(DVec3::splat(-FASTEST), DVec3::splat(FASTEST))
}

/// A spin within the bounds that [`Body`] gives.
#[inline]
pub(crate) fn bounded_spin(spin: Vec3) -> Vec3 {
    spin.clamp(Vec3::splat(-FASTEST_TURN), Vec3::splat(FASTEST_TURN))
}

/// How much a surface may hold: far past what any slope or blow would tell from more.
const FRICTIONS: std::ops::RangeInclusive<f32> = 0.0..=1000.0;

/// How a body, or a wall, holds and sends back what it touches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// The share of the force that presses two things together which holds them from sliding, from 0 to 1,000: the tangent of the
    /// slope on which one begins to slide. Two surfaces that meet have the square root of the product of theirs.
    pub friction: f32,
    /// The share of the speed of a blow that is given back, from 0 to 1. Two surfaces that meet have the larger of theirs. A blow
    /// slower than 1 m/s gives nothing back, or what rests would never be still.
    pub restitution: f32,
    /// What holds a ball or a capsule from rolling, and from spinning on the spot, from 0 to 1,000: the tangent of the slope on which it begins to
    /// roll. On level ground, a ball that rolls loses 5/7 of `rolling · g` each second; with 0, it never stops. Two surfaces that
    /// meet have the larger of theirs: a ball of steel stops on sand. Between two boxes it does nothing.
    pub rolling: f32,
}

impl Default for Surface {
    /// Wood on wood, which does not bounce.
    fn default() -> Self {
        Self {
            friction: 0.6,
            restitution: 0.0,
            rolling: 0.01,
        }
    }
}

/// A shape moved by forces: as a game gives it to a [`World`](crate::World), and as it reads it back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// The place of its centre, in metres, at most 10¹² along each axis. It is kept to the nearest of a grid whose step is 2⁻¹⁹ m, some
    /// 2 µm: what is left of a move is added to the next. Past
    /// 17 million kilometres a `f64` is coarser than the grid, and a slow body goes less far than it should, or stays.
    pub position: DVec3,
    /// Its rotation, brought back to a length of one. One so short or so long that its square is 0 or infinite in an `f32` is refused.
    pub rotation: Quat,
    /// What it is, around its centre.
    pub shape: Shape,
    /// Its mass in kilograms, from 10⁻⁶ to 10⁹, spread evenly through its shape.
    pub mass: f32,
    /// The speed of its centre, in metres a second, at most 10⁵ along each axis.
    pub linear_velocity: DVec3,
    /// How it turns: around the vector's direction, by its length in radians a second, at most 10⁴ along each axis.
    pub angular_velocity: Vec3,
    /// How it holds and bounces.
    pub surface: Surface,
}

impl Default for Body {
    /// A crate of a metre and 100 kg, still, at the origin.
    fn default() -> Self {
        Self {
            position: DVec3::ZERO,
            rotation: Quat::IDENTITY,
            shape: Shape::Box {
                half_size: Vec3::splat(0.5),
            },
            mass: 100.0,
            linear_velocity: DVec3::ZERO,
            angular_velocity: Vec3::ZERO,
            surface: Surface::default(),
        }
    }
}

/// A shape that never moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    /// The place of its centre, as a [`Body`]'s.
    pub position: DVec3,
    /// Its rotation, as a [`Body`]'s.
    pub rotation: Quat,
    /// What it is, around its centre.
    pub shape: Shape,
    /// How it holds and bounces.
    pub surface: Surface,
}

/// Which body of a [`World`](crate::World). It names no other for as long as that world runs on; one given after a copy was taken
/// names nothing, or the body added in its turn, once the copy is put back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BodyId {
    pub(crate) slot: u32,
    pub(crate) generation: u32,
}

/// Why physics did not take what it was given. The world is as it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refused {
    /// A position that is not a number, or too far.
    Position,
    /// A rotation of no length, or too long, or that is not a number.
    Rotation,
    /// A side, a length or a radius too short, too long, or that is not a number.
    Size,
    /// A mass too small, too large, or that is not a number.
    Mass,
    /// A linear or an angular velocity too large, or that is not a number.
    Velocity,
    /// A friction or a hold against rolling outside of 0 to 1,000, or a restitution outside of 0 to 1.
    Surface,
    /// A pull that is not a number, or above 10⁴ m/s² along an axis.
    Pull,
    /// A step shorter than 0.1 ms or longer than 0.1 s.
    Step,
    /// More than two thousand million bodies or walls.
    Count,
}

impl fmt::Display for Refused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Position => "the position is not a number, or is too far from the origin",
            Self::Rotation => "the rotation has no length, or is not a number",
            Self::Size => "half a side, half a length or a radius is not between 1 mm and 1 km",
            Self::Mass => "the mass is not between a milligram and a million tonnes",
            Self::Velocity => "a velocity is not a number, or is too large",
            Self::Surface => {
                "the friction or the hold against rolling is not between 0 and 1,000, or the restitution not between 0 and 1"
            }
            Self::Pull => "the pull is not a number, or is too strong",
            Self::Step => "the step does not last between 0.1 ms and 0.1 s",
            Self::Count => "there are too many bodies or walls",
        })
    }
}

impl Error for Refused {}

/// Whether every coordinate is a number between −`most` and `most`. A comparison with what is not a number says no.
fn within(vector: DVec3, most: f64) -> bool {
    vector.abs().cmple(DVec3::splat(most)).all()
}

/// The pose of what is well made: its position on the grid, its rotation of length one.
pub(crate) fn checked_pose(position: DVec3, rotation: Quat) -> Result<(DVec3, Quat), Refused> {
    if !within(position, FARTHEST) {
        return Err(Refused::Position);
    }
    let Quat { x, y, z, w } = rotation;
    let unit = Vec4::new(x, y, z, w)
        .try_normalize()
        .ok_or(Refused::Rotation)?;
    Ok((on_grid(position), Quat::from_array(unit.to_array())))
}

impl Surface {
    /// Refuses a surface that is not well made.
    pub(crate) fn check(&self) -> Result<(), Refused> {
        let holds = [self.friction, self.rolling];
        if holds.iter().all(|hold| FRICTIONS.contains(hold))
            && (0.0..=1.0).contains(&self.restitution)
        {
            Ok(())
        } else {
            Err(Refused::Surface)
        }
    }

    /// Of two that meet.
    pub(crate) fn meet(&self, other: &Self) -> Self {
        let larger = |one: f32, two: f32| if one > two { one } else { two };
        Self {
            friction: (self.friction * other.friction).sqrt(),
            restitution: larger(self.restitution, other.restitution),
            rolling: larger(self.rolling, other.rolling),
        }
    }
}

impl Body {
    /// This body, its position on the grid and its rotation of length one, or why it is refused.
    pub(crate) fn checked(mut self) -> Result<Self, Refused> {
        (self.position, self.rotation) = checked_pose(self.position, self.rotation)?;
        self.shape.check()?;
        self.surface.check()?;
        if !MASSES.contains(&self.mass) {
            return Err(Refused::Mass);
        }
        let turns = within(self.angular_velocity.as_dvec3(), f64::from(FASTEST_TURN));
        if !turns || !within(self.linear_velocity, FASTEST) {
            return Err(Refused::Velocity);
        }
        Ok(self)
    }
}

/// The pull of a world, or why it is refused.
pub(crate) fn checked_pull(pull: Vec3) -> Result<Vec3, Refused> {
    if within(pull.as_dvec3(), 1e4) {
        Ok(pull)
    } else {
        Err(Refused::Pull)
    }
}
