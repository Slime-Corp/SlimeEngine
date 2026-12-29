//! Rotations, as quaternions of length one.

use std::fmt::{self, Display};
use std::ops::{Add, Mul, Neg, Sub};

use crate::lanes::Four;
use crate::matrix::Matrix3;
use crate::real::{Real, write_list};
use crate::vector::{Vector3, Vector4};
use crate::{atan2, hypot, sin_cos};

/// A rotation, when its length is one: around the axis (x, y, z), by the angle whose half has the cosine w. The product of two
/// does the second, then the first, as with matrices.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Quaternion<T> {
    /// The axis's coordinate x, by the sine of half the angle.
    pub x: T,
    /// The axis's coordinate y, by the sine of half the angle.
    pub y: T,
    /// The axis's coordinate z, by the sine of half the angle.
    pub z: T,
    /// The cosine of half the angle.
    pub w: T,
}

/// In which order three rotations around the axes make one. Each turns the axes that the next one is around.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EulerRot {
    /// Around x, then around the y that it turned, then around the z that both turned.
    XYZ,
    /// Around y, then around the x that it turned, then around the z that both turned: a camera's heading, tilt and roll.
    YXZ,
}

impl<T: Real> Quaternion<T> {
    /// What turns nothing.
    pub const IDENTITY: Self = Self::from_xyzw(T::ZERO, T::ZERO, T::ZERO, T::ONE);

    /// The quaternion of these numbers, a rotation if their squares add up to one.
    #[inline]
    #[must_use]
    pub const fn from_xyzw(x: T, y: T, z: T, w: T) -> Self {
        Self { x, y, z, w }
    }

    /// The quaternion of the numbers x, y, z and w of an array.
    #[inline]
    #[must_use]
    pub const fn from_array([x, y, z, w]: [T; 4]) -> Self {
        Self::from_xyzw(x, y, z, w)
    }

    /// The numbers x, y, z and w.
    #[inline]
    #[must_use]
    pub const fn to_array(self) -> [T; 4] {
        [self.x, self.y, self.z, self.w]
    }

    #[inline]
    const fn from_vec4(vector: Vector4<T>) -> Self {
        Self::from_xyzw(vector.x, vector.y, vector.z, vector.w)
    }

    #[inline]
    const fn to_vec4(self) -> Vector4<T> {
        Vector4::new(self.x, self.y, self.z, self.w)
    }

    /// The axis, by the sine of half the angle.
    #[inline]
    #[must_use]
    pub const fn xyz(self) -> Vector3<T> {
        Vector3::new(self.x, self.y, self.z)
    }

    /// The rotation around an axis of length one, by an angle in radians: from y to z around x, z to x around y, x to y around z.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_axis_angle(axis: Vector3<T>, angle: T) -> Self {
        debug_assert!(axis.is_normalized(), "not an axis: {axis:?}");
        let (sine, cosine) = sin_cos(angle * T::HALF);
        let Vector3 { x, y, z } = axis * sine;
        Self::from_xyzw(x, y, z, cosine)
    }

    /// The rotation around a vector, by its length in radians, which must be finite: a spin by the time it lasts.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_scaled_axis(vector: Vector3<T>) -> Self {
        let (axis, angle) = vector.direction_and_length();
        debug_assert!(
            vector.is_finite() && angle.is_finite(),
            "not a turn: {vector:?}"
        );
        if angle == T::ZERO {
            Self::IDENTITY
        } else {
            Self::from_axis_angle(axis, angle)
        }
    }

    /// The rotation around the axis x, from y towards z.
    #[inline]
    #[must_use]
    pub fn from_rotation_x(angle: T) -> Self {
        let (sine, cosine) = sin_cos(angle * T::HALF);
        Self::from_xyzw(sine, T::ZERO, T::ZERO, cosine)
    }

    /// The rotation around the axis y, from z towards x.
    #[inline]
    #[must_use]
    pub fn from_rotation_y(angle: T) -> Self {
        let (sine, cosine) = sin_cos(angle * T::HALF);
        Self::from_xyzw(T::ZERO, sine, T::ZERO, cosine)
    }

    /// The rotation around the axis z, from x towards y.
    #[inline]
    #[must_use]
    pub fn from_rotation_z(angle: T) -> Self {
        let (sine, cosine) = sin_cos(angle * T::HALF);
        Self::from_xyzw(T::ZERO, T::ZERO, sine, cosine)
    }

    /// Three rotations around the axes, in that order.
    #[inline]
    #[must_use]
    pub fn from_euler(order: EulerRot, first: T, second: T, third: T) -> Self {
        match order {
            EulerRot::XYZ => {
                Self::from_rotation_x(first)
                    * Self::from_rotation_y(second)
                    * Self::from_rotation_z(third)
            }
            EulerRot::YXZ => {
                Self::from_rotation_y(first)
                    * Self::from_rotation_x(second)
                    * Self::from_rotation_z(third)
            }
        }
    }

    /// The angles that [`from_euler`](Self::from_euler) makes this rotation from, the second from −π/2 to π/2. Where it is one
    /// of these two, the first and the third turn around one axis: the third is then 0.
    #[must_use]
    pub fn to_euler(self, order: EulerRot) -> (T, T, T) {
        let Matrix3 {
            x_axis: x,
            y_axis: y,
            z_axis: z,
        } = Matrix3::from_quat(self);
        // The sine of the second angle, and the first and the third by their tangents, or the first alone.
        let (sine, first, third, alone) = match order {
            EulerRot::XYZ => (z.x, (-z.y, z.z), (-y.x, x.x), (y.z, y.y)),
            EulerRot::YXZ => (-z.y, (z.x, z.z), (x.y, y.y), (-x.z, x.x)),
        };
        let cosine = hypot(first.0, first.1);
        let second = atan2(sine, cosine);
        if cosine > T::EPSILON * (T::TWO + T::TWO) * (T::TWO + T::TWO) {
            (atan2(first.0, first.1), second, atan2(third.0, third.1))
        } else {
            (atan2(alone.0, alone.1), second, T::ZERO)
        }
    }

    /// The rotation of a matrix, whose columns must be of length one and square to each other, without a mirror. By Mike Day's
    /// method, "Converting a Rotation Matrix to a Quaternion": the largest of the four numbers is found first.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_mat3(matrix: &Matrix3<T>) -> Self {
        let Matrix3 {
            x_axis: x,
            y_axis: y,
            z_axis: z,
        } = *matrix;
        debug_assert!(
            x.is_normalized() && y.is_normalized() && z.is_normalized(),
            "not a rotation: {matrix:?}"
        );
        let (numbers, largest) = if z.z <= T::ZERO {
            if y.y <= x.x {
                let largest = T::ONE - z.z + (x.x - y.y);
                (
                    Self::from_xyzw(largest, x.y + y.x, x.z + z.x, y.z - z.y),
                    largest,
                )
            } else {
                let largest = T::ONE - z.z + (y.y - x.x);
                (
                    Self::from_xyzw(x.y + y.x, largest, y.z + z.y, z.x - x.z),
                    largest,
                )
            }
        } else if x.x + y.y <= T::ZERO {
            let largest = T::ONE + z.z - (x.x + y.y);
            (
                Self::from_xyzw(x.z + z.x, y.z + z.y, largest, x.y - y.x),
                largest,
            )
        } else {
            let largest = T::ONE + z.z + (x.x + y.y);
            (
                Self::from_xyzw(y.z - z.y, z.x - x.z, x.y - y.x, largest),
                largest,
            )
        };
        // Each number is there by four times the largest, of which `largest` is four times the square.
        numbers * (T::HALF / largest.sqrt())
    }

    /// The shortest rotation that turns the direction `from` into `to`, both of length one. For opposite ones, a half turn around
    /// one of the axes that do.
    #[must_use]
    #[track_caller]
    pub fn from_rotation_arc(from: Vector3<T>, to: Vector3<T>) -> Self {
        debug_assert!(
            from.is_normalized() && to.is_normalized(),
            "not directions: {from:?}, {to:?}"
        );
        let almost_one = T::ONE - T::TWO * T::EPSILON;
        let cosine = from.dot(to);
        if cosine > almost_one {
            Self::IDENTITY
        } else if cosine < -almost_one {
            Self::from_axis_angle(from.any_orthonormal_vector(), T::PI)
        } else {
            let axis = from.cross(to);
            Self::from_xyzw(axis.x, axis.y, axis.z, T::ONE + cosine).normalize()
        }
    }

    /// The rotation that undoes this one, which is of length one.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn inverse(self) -> Self {
        debug_assert!(self.is_normalized(), "not a rotation: {self:?}");
        Self::from_xyzw(-self.x, -self.y, -self.z, self.w)
    }

    /// The sum of the products of the four numbers.
    #[inline]
    #[must_use]
    pub fn dot(self, other: Self) -> T {
        self.to_vec4().dot(other.to_vec4())
    }

    /// The length, one for a rotation.
    #[inline]
    #[must_use]
    pub fn length(self) -> T {
        self.to_vec4().length()
    }

    /// The square of the length.
    #[inline]
    #[must_use]
    pub fn length_squared(self) -> T {
        self.to_vec4().length_squared()
    }

    /// The quaternion brought back to length one, which it drifts from as products follow one another.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn normalize(self) -> Self {
        Self::from_vec4(self.to_vec4().normalize())
    }

    /// Whether the length is one, but for what a few roundings leave.
    #[inline]
    #[must_use]
    pub fn is_normalized(self) -> bool {
        self.to_vec4().is_normalized()
    }

    /// Whether the four numbers are finite.
    #[inline]
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.to_vec4().is_finite()
    }

    /// Whether no number is farther from the other quaternion's than `most`. The opposite quaternion is the same rotation, and is
    /// far from this one.
    #[inline]
    #[must_use]
    pub fn abs_diff_eq(self, other: Self, most: T) -> bool {
        self.to_vec4().abs_diff_eq(other.to_vec4(), most)
    }

    /// The angle of the rotation that goes from one to the other, from 0 to π, exact for close ones too.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn angle_between(self, other: Self) -> T {
        debug_assert!(
            self.is_normalized() && other.is_normalized(),
            "not rotations: {self:?}, {other:?}"
        );
        // Two quaternions are apart by half the angle between their rotations; that angle's own half has for tangent the ratio
        // of their difference to their sum.
        let (apart, along) = ((self - other).length(), (self + other).length());
        (T::TWO + T::TWO) * atan2(apart.min(along), apart.max(along))
    }

    /// The rotation at the share `share` of the way to `other`, the shorter way round, straight and brought back to length one:
    /// its speed varies a little on the way, unlike [`slerp`](Self::slerp)'s, for much less.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn lerp(self, other: Self, share: T) -> Self {
        debug_assert!(
            self.is_normalized() && other.is_normalized(),
            "not rotations: {self:?}, {other:?}"
        );
        let other = self.nearer(other);
        (self * (T::ONE - share) + other * share).normalize()
    }

    /// The rotation at the share `share` of the way to `other`, the shorter way round, at an even speed.
    #[must_use]
    #[track_caller]
    pub fn slerp(self, other: Self, share: T) -> Self {
        debug_assert!(
            self.is_normalized() && other.is_normalized(),
            "not rotations: {self:?}, {other:?}"
        );
        let other = self.nearer(other);
        let apart = (self - other).length();
        if apart * apart <= T::EPSILON {
            // So close that the arc is straight, and that its sine would lose its digits.
            return self.lerp(other, share);
        }
        let angle = T::TWO * atan2(apart, (self + other).length());
        // The shares are sin((1 − share) · angle) and sin(share · angle), by sin(angle), the first written with the second's.
        let (sine, cosine) = sin_cos(angle);
        let (part_sine, part_cosine) = sin_cos(angle * share);
        let of_other = part_sine / sine;
        self * (part_cosine - cosine * of_other) + other * of_other
    }

    /// `other`, or its opposite, which is the same rotation, whichever is nearer.
    #[inline]
    fn nearer(self, other: Self) -> Self {
        if self.dot(other) < T::ZERO {
            -other
        } else {
            other
        }
    }
}

/// As `[x, y, z, w]`.
impl<T: Real> Display for Quaternion<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_list(&self.to_array(), formatter)
    }
}

impl<T: Real> Default for Quaternion<T> {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// The rotation that does what `other` does, then what `self` does.
impl<T: Real> Mul for Quaternion<T> {
    type Output = Self;

    #[inline]
    fn mul(self, other: Self) -> Self {
        let by = |number: T, lanes: T::Four| T::Four::splat(number).times(lanes);
        let (plus, minus) = (T::ZERO, -T::ZERO);
        let xyzw = other.to_vec4().lanes();
        let zwxy = xyzw.halves_swapped();
        let (yxwz, wzyx) = (xyzw.pairs_swapped(), zwxy.pairs_swapped());
        // Each product rounded alone: those of a turn around x, y or z by its inverse then cancel, and give exactly no rotation.
        let sum = by(self.w, xyzw)
            .plus(by(self.x, wzyx).flipped_by(T::Four::new([plus, minus, plus, minus])))
            .plus(by(self.y, zwxy).flipped_by(T::Four::new([plus, plus, minus, minus])))
            .plus(by(self.z, yxwz).flipped_by(T::Four::new([minus, plus, plus, minus])));
        Self::from_vec4(Vector4::from_lanes(sum))
    }
}

/// The vector, turned.
impl<T: Real> Mul<Vector3<T>> for Quaternion<T> {
    type Output = Vector3<T>;

    #[inline]
    #[track_caller]
    fn mul(self, vector: Vector3<T>) -> Vector3<T> {
        debug_assert!(self.is_normalized(), "not a rotation: {self:?}");
        let axis = self.xyz();
        let across = axis.cross(vector) * T::TWO;
        vector + across * self.w + axis.cross(across)
    }
}

/// The four numbers multiplied, which no longer make a rotation.
impl<T: Real> Mul<T> for Quaternion<T> {
    type Output = Self;

    #[inline]
    fn mul(self, number: T) -> Self {
        Self::from_vec4(self.to_vec4() * number)
    }
}

impl<T: Real> Add for Quaternion<T> {
    type Output = Self;

    #[inline]
    fn add(self, other: Self) -> Self {
        Self::from_vec4(self.to_vec4() + other.to_vec4())
    }
}

impl<T: Real> Sub for Quaternion<T> {
    type Output = Self;

    #[inline]
    fn sub(self, other: Self) -> Self {
        Self::from_vec4(self.to_vec4() - other.to_vec4())
    }
}

/// The same rotation, by the opposite numbers.
impl<T: Real> Neg for Quaternion<T> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::from_vec4(-self.to_vec4())
    }
}

impl Quaternion<f32> {
    /// The same quaternion in `f64`, exactly.
    #[inline]
    #[must_use]
    pub fn as_dquat(self) -> Quaternion<f64> {
        Quaternion::from_vec4(self.to_vec4().as_dvec4())
    }
}

impl Quaternion<f64> {
    /// The nearest quaternion in `f32`.
    #[inline]
    #[must_use]
    pub fn as_quat(self) -> Quaternion<f32> {
        Quaternion::from_vec4(self.to_vec4().as_vec4())
    }
}
