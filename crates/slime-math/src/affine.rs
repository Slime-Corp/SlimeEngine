//! Transforms: a matrix of three, then a move.

use std::fmt::{self, Display};
use std::ops::Mul;

use crate::lanes::Four;
use crate::matrix::{Matrix3, Matrix4};
use crate::quaternion::Quaternion;
use crate::real::{Real, write_list};
use crate::vector::Vector3;

/// What turns, scales or shears, then moves: a [`Matrix4`] without the last row, which costs less.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Affine<T> {
    /// What it does to directions.
    pub matrix3: Matrix3<T>,
    /// Where it moves the origin.
    pub translation: Vector3<T>,
}

impl<T: Real> Affine<T> {
    /// What changes nothing.
    pub const IDENTITY: Self = Self::from_translation(Vector3::ZERO);

    /// A move.
    #[inline]
    #[must_use]
    pub const fn from_translation(translation: Vector3<T>) -> Self {
        Self {
            matrix3: Matrix3::IDENTITY,
            translation,
        }
    }

    /// A scale of each axis.
    #[inline]
    #[must_use]
    pub const fn from_scale(scale: Vector3<T>) -> Self {
        Self {
            matrix3: Matrix3::from_diagonal(scale),
            translation: Vector3::ZERO,
        }
    }

    /// The rotation of a quaternion of length one.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_quat(rotation: Quaternion<T>) -> Self {
        Self::from_rotation_translation(rotation, Vector3::ZERO)
    }

    /// A rotation around the axis x.
    #[inline]
    #[must_use]
    pub fn from_rotation_x(angle: T) -> Self {
        Self::from_quat(Quaternion::from_rotation_x(angle))
    }

    /// A rotation around the axis y.
    #[inline]
    #[must_use]
    pub fn from_rotation_y(angle: T) -> Self {
        Self::from_quat(Quaternion::from_rotation_y(angle))
    }

    /// A rotation around the axis z.
    #[inline]
    #[must_use]
    pub fn from_rotation_z(angle: T) -> Self {
        Self::from_quat(Quaternion::from_rotation_z(angle))
    }

    /// A rotation, then a move.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_rotation_translation(rotation: Quaternion<T>, translation: Vector3<T>) -> Self {
        Self {
            matrix3: Matrix3::from_quat(rotation),
            translation,
        }
    }

    /// A scale of each axis, then a rotation, then a move.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_scale_rotation_translation(
        scale: Vector3<T>,
        rotation: Quaternion<T>,
        translation: Vector3<T>,
    ) -> Self {
        let turned = Matrix3::from_quat(rotation);
        Self {
            matrix3: Matrix3::from_cols(
                turned.x_axis * scale.x,
                turned.y_axis * scale.y,
                turned.z_axis * scale.z,
            ),
            translation,
        }
    }

    /// The transform of a matrix whose last row is 0, 0, 0, 1; another's last row is lost.
    #[inline]
    #[must_use]
    pub const fn from_mat4(matrix: Matrix4<T>) -> Self {
        Self {
            matrix3: Matrix3::from_mat4(matrix),
            translation: matrix.w_axis.truncate(),
        }
    }

    /// The numbers, column after column, the move last.
    #[inline]
    #[must_use]
    pub const fn to_cols_array(self) -> [T; 12] {
        let Matrix3 {
            x_axis: x,
            y_axis: y,
            z_axis: z,
        } = self.matrix3;
        let to = self.translation;
        [
            x.x, x.y, x.z, y.x, y.y, y.z, z.x, z.y, z.z, to.x, to.y, to.z,
        ]
    }

    /// The scale, the rotation and the move that make this transform, where it has no shear and no scale of zero. A mirror is a
    /// scale of x below zero.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_scale_rotation_translation(self) -> (Vector3<T>, Quaternion<T>, Vector3<T>) {
        let Matrix3 {
            x_axis: x,
            y_axis: y,
            z_axis: z,
        } = self.matrix3;
        let scale = Vector3::new(
            x.length() * self.matrix3.determinant().signum(),
            y.length(),
            z.length(),
        );
        let rotation = Quaternion::from_mat3(&Matrix3::from_cols(
            x * (T::ONE / scale.x),
            y * (T::ONE / scale.y),
            z * (T::ONE / scale.z),
        ));
        (scale, rotation, self.translation)
    }

    /// Where a point goes.
    #[inline]
    #[must_use]
    pub fn transform_point3(self, point: Vector3<T>) -> Vector3<T> {
        Vector3::from_lanes(self.matrix3.turned(point).plus(self.translation.lanes()))
    }

    /// What a direction becomes, which is not moved.
    #[inline]
    #[must_use]
    pub fn transform_vector3(self, vector: Vector3<T>) -> Vector3<T> {
        self.matrix3 * vector
    }

    /// The transform that undoes this one. Where this one flattens, none does, and the numbers are infinite or not numbers.
    #[inline]
    #[must_use]
    pub fn inverse(self) -> Self {
        let matrix3 = self.matrix3.inverse();
        Self {
            matrix3,
            translation: -(matrix3 * self.translation),
        }
    }

    /// Whether every number is finite.
    #[inline]
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.matrix3.is_finite() && self.translation.is_finite()
    }

    /// Whether no number is farther from the other transform's than `most`.
    #[inline]
    #[must_use]
    pub fn abs_diff_eq(self, other: Self, most: T) -> bool {
        self.matrix3.abs_diff_eq(other.matrix3, most)
            && self.translation.abs_diff_eq(other.translation, most)
    }
}

/// As its matrix's columns, then its move: `[[1, 0, 0], [0, 1, 0], [0, 0, 1], [4, 5, 6]]`.
impl<T: Real> Display for Affine<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Matrix3 {
            x_axis,
            y_axis,
            z_axis,
        } = self.matrix3;
        write_list(&[x_axis, y_axis, z_axis, self.translation], formatter)
    }
}

impl<T: Real> Default for Affine<T> {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// The transform that does what `other` does, then what `self` does.
impl<T: Real> Mul for Affine<T> {
    type Output = Self;

    #[inline]
    fn mul(self, other: Self) -> Self {
        Self {
            matrix3: self.matrix3 * other.matrix3,
            translation: self.transform_point3(other.translation),
        }
    }
}

impl<T: Real> From<Affine<T>> for Matrix4<T> {
    #[inline]
    fn from(affine: Affine<T>) -> Self {
        Self::placed(affine.matrix3, affine.translation)
    }
}
