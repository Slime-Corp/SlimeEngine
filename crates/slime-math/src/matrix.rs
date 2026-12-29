//! Matrices of three and four columns: what turns, stretches and moves vectors, which are columns at their right.

use std::fmt::{self, Display};
use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::lanes::Four;
use crate::quaternion::{EulerRot, Quaternion};
use crate::real::{Real, write_list};
use crate::vector::{Vector3, Vector4};

/// Three columns of three: a rotation, a scale, a shear, or several.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Matrix3<T> {
    /// Where the axis x goes.
    pub x_axis: Vector3<T>,
    /// Where the axis y goes.
    pub y_axis: Vector3<T>,
    /// Where the axis z goes.
    pub z_axis: Vector3<T>,
}

/// Four columns of four: a projection, or a transform with its move in the last column.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Matrix4<T> {
    /// Where the axis x goes.
    pub x_axis: Vector4<T>,
    /// Where the axis y goes.
    pub y_axis: Vector4<T>,
    /// Where the axis z goes.
    pub z_axis: Vector4<T>,
    /// Where the axis w goes: for a transform, where it moves the origin.
    pub w_axis: Vector4<T>,
}

impl<T: Real> Matrix3<T> {
    /// What changes nothing.
    pub const IDENTITY: Self = Self::from_cols(Vector3::X, Vector3::Y, Vector3::Z);
    /// What brings everything to the origin.
    pub const ZERO: Self = Self::from_cols(Vector3::ZERO, Vector3::ZERO, Vector3::ZERO);

    /// The matrix of these columns.
    #[inline]
    #[must_use]
    pub const fn from_cols(x_axis: Vector3<T>, y_axis: Vector3<T>, z_axis: Vector3<T>) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
        }
    }

    /// The matrix that scales each axis by a coordinate.
    #[inline]
    #[must_use]
    pub const fn from_diagonal(scale: Vector3<T>) -> Self {
        Self::from_cols(
            Vector3::new(scale.x, T::ZERO, T::ZERO),
            Vector3::new(T::ZERO, scale.y, T::ZERO),
            Vector3::new(T::ZERO, T::ZERO, scale.z),
        )
    }

    /// The rotation of a quaternion of length one.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_quat(rotation: Quaternion<T>) -> Self {
        debug_assert!(rotation.is_normalized(), "not a rotation: {rotation:?}");
        let Quaternion { x, y, z, w } = rotation;
        let (x2, y2, z2) = (x + x, y + y, z + z);
        let (xx, xy, xz) = (x * x2, x * y2, x * z2);
        let (yy, yz, zz) = (y * y2, y * z2, z * z2);
        let (wx, wy, wz) = (w * x2, w * y2, w * z2);
        Self::from_cols(
            Vector3::new(T::ONE - (yy + zz), xy + wz, xz - wy),
            Vector3::new(xy - wz, T::ONE - (xx + zz), yz + wx),
            Vector3::new(xz + wy, yz - wx, T::ONE - (xx + yy)),
        )
    }

    /// The first three rows and columns of a matrix of four.
    #[inline]
    #[must_use]
    pub const fn from_mat4(matrix: Matrix4<T>) -> Self {
        Self::from_cols(
            matrix.x_axis.truncate(),
            matrix.y_axis.truncate(),
            matrix.z_axis.truncate(),
        )
    }

    /// The numbers, column after column.
    #[inline]
    #[must_use]
    pub const fn to_cols_array(self) -> [T; 9] {
        let Self {
            x_axis: x,
            y_axis: y,
            z_axis: z,
        } = self;
        [x.x, x.y, x.z, y.x, y.y, y.z, z.x, z.y, z.z]
    }

    /// The matrix whose columns are this one's rows: a rotation's inverse.
    #[inline]
    #[must_use]
    pub fn transpose(self) -> Self {
        let Self {
            x_axis: x,
            y_axis: y,
            z_axis: z,
        } = self;
        Self::from_cols(
            Vector3::new(x.x, y.x, z.x),
            Vector3::new(x.y, y.y, z.y),
            Vector3::new(x.z, y.z, z.z),
        )
    }

    /// By how much the matrix multiplies a volume, below zero if it mirrors.
    #[inline]
    #[must_use]
    pub fn determinant(self) -> T {
        self.z_axis.dot(self.x_axis.cross(self.y_axis))
    }

    /// The matrix that undoes this one. Where the determinant is zero, none does, and the numbers are infinite or not numbers.
    #[inline]
    #[must_use]
    pub fn inverse(self) -> Self {
        let x = self.y_axis.cross(self.z_axis);
        let y = self.z_axis.cross(self.x_axis);
        let z = self.x_axis.cross(self.y_axis);
        let inverse = T::ONE / self.z_axis.dot(z);
        Self::from_cols(x * inverse, y * inverse, z * inverse).transpose()
    }

    /// The matrix of the numbers without their signs, which gives how far a box, turned by this one, reaches along each axis.
    #[inline]
    #[must_use]
    pub fn abs(self) -> Self {
        Self::from_cols(self.x_axis.abs(), self.y_axis.abs(), self.z_axis.abs())
    }

    /// The sum of the columns, each by a coordinate of `vector`.
    #[inline]
    pub(crate) fn turned(self, vector: Vector3<T>) -> T::Four {
        let columns = [
            self.x_axis.lanes(),
            self.y_axis.lanes(),
            self.z_axis.lanes(),
        ];
        columns_by(columns, vector)
    }

    /// Whether every number is finite.
    #[inline]
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x_axis.is_finite() && self.y_axis.is_finite() && self.z_axis.is_finite()
    }

    /// Whether no number is farther from the other matrix's than `most`.
    #[inline]
    #[must_use]
    pub fn abs_diff_eq(self, other: Self, most: T) -> bool {
        self.x_axis.abs_diff_eq(other.x_axis, most)
            && self.y_axis.abs_diff_eq(other.y_axis, most)
            && self.z_axis.abs_diff_eq(other.z_axis, most)
    }
}

impl<T: Real> Matrix4<T> {
    /// What changes nothing.
    pub const IDENTITY: Self = Self::from_cols(Vector4::X, Vector4::Y, Vector4::Z, Vector4::W);
    /// Every number 0.
    pub const ZERO: Self =
        Self::from_cols(Vector4::ZERO, Vector4::ZERO, Vector4::ZERO, Vector4::ZERO);

    /// The matrix of these columns.
    #[inline]
    #[must_use]
    pub const fn from_cols(
        x_axis: Vector4<T>,
        y_axis: Vector4<T>,
        z_axis: Vector4<T>,
        w_axis: Vector4<T>,
    ) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
            w_axis,
        }
    }

    /// The matrix of these numbers, column after column.
    #[inline]
    #[must_use]
    pub const fn from_cols_array(array: &[T; 16]) -> Self {
        let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = *array;
        Self::from_cols(
            Vector4::new(a, b, c, d),
            Vector4::new(e, f, g, h),
            Vector4::new(i, j, k, l),
            Vector4::new(m, n, o, p),
        )
    }

    /// The numbers, column after column.
    #[inline]
    #[must_use]
    pub const fn to_cols_array(self) -> [T; 16] {
        let Self {
            x_axis: x,
            y_axis: y,
            z_axis: z,
            w_axis: w,
        } = self;
        [
            x.x, x.y, x.z, x.w, y.x, y.y, y.z, y.w, z.x, z.y, z.z, z.w, w.x, w.y, w.z, w.w,
        ]
    }

    /// A move.
    #[inline]
    #[must_use]
    pub const fn from_translation(translation: Vector3<T>) -> Self {
        Self::placed(Matrix3::IDENTITY, translation)
    }

    /// A scale of each axis.
    #[inline]
    #[must_use]
    pub const fn from_scale(scale: Vector3<T>) -> Self {
        Self::placed(Matrix3::from_diagonal(scale), Vector3::ZERO)
    }

    /// The rotation of a quaternion of length one.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_quat(rotation: Quaternion<T>) -> Self {
        Self::placed(Matrix3::from_quat(rotation), Vector3::ZERO)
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

    /// Three rotations, as [`Quaternion::from_euler`] composes them.
    #[inline]
    #[must_use]
    pub fn from_euler(order: EulerRot, first: T, second: T, third: T) -> Self {
        Self::from_quat(Quaternion::from_euler(order, first, second, third))
    }

    /// A rotation, then a move.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_rotation_translation(rotation: Quaternion<T>, translation: Vector3<T>) -> Self {
        Self::placed(Matrix3::from_quat(rotation), translation)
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
        Self::placed(
            Matrix3::from_cols(
                turned.x_axis * scale.x,
                turned.y_axis * scale.y,
                turned.z_axis * scale.z,
            ),
            translation,
        )
    }

    /// A matrix of three, then a move.
    #[inline]
    pub(crate) const fn placed(matrix: Matrix3<T>, translation: Vector3<T>) -> Self {
        Self::from_cols(
            matrix.x_axis.extend(T::ZERO),
            matrix.y_axis.extend(T::ZERO),
            matrix.z_axis.extend(T::ZERO),
            translation.extend(T::ONE),
        )
    }

    /// The row of a rank from 0 to 3.
    ///
    /// # Panics
    ///
    /// Past the last row.
    #[inline]
    #[must_use]
    pub fn row(self, rank: usize) -> Vector4<T> {
        Vector4::new(
            self.x_axis[rank],
            self.y_axis[rank],
            self.z_axis[rank],
            self.w_axis[rank],
        )
    }

    /// The matrix whose columns are this one's rows.
    #[inline]
    #[must_use]
    pub fn transpose(self) -> Self {
        Self::from_cols(self.row(0), self.row(1), self.row(2), self.row(3))
    }

    /// The determinant: for a transform, by how much it multiplies a volume, below zero if it mirrors.
    #[inline]
    #[must_use]
    pub fn determinant(self) -> T {
        let (above, below) = self.minors();
        above.determinant_with(&below)
    }

    /// The matrix that undoes this one. Where the determinant is zero, none does, and the numbers are infinite or not numbers.
    #[inline]
    #[must_use]
    pub fn inverse(self) -> Self {
        let Self {
            x_axis: x,
            y_axis: y,
            z_axis: z,
            w_axis: w,
        } = self;
        let (above, below) = self.minors();
        let inverse = T::ONE / above.determinant_with(&below);
        // Each number is a cofactor: three products of a number by a minor of the two rows where it is not.
        let columns = [
            Vector4::new(
                y.y * below.zw - z.y * below.yw + w.y * below.yz,
                z.y * below.xw - x.y * below.zw - w.y * below.xz,
                x.y * below.yw - y.y * below.xw + w.y * below.xy,
                y.y * below.xz - x.y * below.yz - z.y * below.xy,
            ),
            Vector4::new(
                z.x * below.yw - y.x * below.zw - w.x * below.yz,
                x.x * below.zw - z.x * below.xw + w.x * below.xz,
                y.x * below.xw - x.x * below.yw - w.x * below.xy,
                x.x * below.yz - y.x * below.xz + z.x * below.xy,
            ),
            Vector4::new(
                y.w * above.zw - z.w * above.yw + w.w * above.yz,
                z.w * above.xw - x.w * above.zw - w.w * above.xz,
                x.w * above.yw - y.w * above.xw + w.w * above.xy,
                y.w * above.xz - x.w * above.yz - z.w * above.xy,
            ),
            Vector4::new(
                z.z * above.yw - y.z * above.zw - w.z * above.yz,
                x.z * above.zw - z.z * above.xw + w.z * above.xz,
                y.z * above.xw - x.z * above.yw - w.z * above.xy,
                x.z * above.yz - y.z * above.xz + z.z * above.xy,
            ),
        ];
        let [x, y, z, w] = columns.map(|column| column * inverse);
        Self::from_cols(x, y, z, w)
    }

    /// The minors of the first two rows, then of the last two.
    #[inline]
    fn minors(self) -> (Minors<T>, Minors<T>) {
        (
            Minors::new(self.row(0), self.row(1)),
            Minors::new(self.row(2), self.row(3)),
        )
    }

    /// Where the matrix, a transform without projection, brings a point.
    #[inline]
    #[must_use]
    pub fn transform_point3(self, point: Vector3<T>) -> Vector3<T> {
        let moved = self.turned(point).plus(self.w_axis.lanes());
        Vector3::from_lanes(moved)
    }

    /// What the matrix, a transform without projection, makes of a direction, which it does not move.
    #[inline]
    #[must_use]
    pub fn transform_vector3(self, vector: Vector3<T>) -> Vector3<T> {
        Vector3::from_lanes(self.turned(vector))
    }

    /// The sum of the first three columns, each by a coordinate of `vector`.
    #[inline]
    fn turned(self, vector: Vector3<T>) -> T::Four {
        let columns = [
            self.x_axis.lanes(),
            self.y_axis.lanes(),
            self.z_axis.lanes(),
        ];
        columns_by(columns, vector)
    }

    /// Where the matrix, a projection, brings a point, once divided by the fourth coordinate.
    #[inline]
    #[must_use]
    pub fn project_point3(self, point: Vector3<T>) -> Vector3<T> {
        let projected = self * point.extend(T::ONE);
        projected.truncate() * (T::ONE / projected.w)
    }

    /// Whether every number is finite.
    #[inline]
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x_axis.is_finite()
            && self.y_axis.is_finite()
            && self.z_axis.is_finite()
            && self.w_axis.is_finite()
    }

    /// Whether no number is farther from the other matrix's than `most`.
    #[inline]
    #[must_use]
    pub fn abs_diff_eq(self, other: Self, most: T) -> bool {
        self.x_axis.abs_diff_eq(other.x_axis, most)
            && self.y_axis.abs_diff_eq(other.y_axis, most)
            && self.z_axis.abs_diff_eq(other.z_axis, most)
            && self.w_axis.abs_diff_eq(other.w_axis, most)
    }
}

/// The sum of three columns, each by a coordinate of `vector`: what every product by a matrix begins with, in the same order, on which its
/// last bits depend.
#[inline]
fn columns_by<T: Real>([x, y, z]: [T::Four; 3], vector: Vector3<T>) -> T::Four {
    let sum = x.times(T::Four::splat(vector.x));
    let sum = y.times_plus(T::Four::splat(vector.y), sum);
    z.times_plus(T::Four::splat(vector.z), sum)
}

/// The determinants of the pairs of columns of two rows, each named by its columns.
struct Minors<T> {
    xy: T,
    xz: T,
    xw: T,
    yz: T,
    yw: T,
    zw: T,
}

impl<T: Real> Minors<T> {
    #[inline]
    fn new(a: Vector4<T>, b: Vector4<T>) -> Self {
        Self {
            xy: a.x * b.y - a.y * b.x,
            xz: a.x * b.z - a.z * b.x,
            xw: a.x * b.w - a.w * b.x,
            yz: a.y * b.z - a.z * b.y,
            yw: a.y * b.w - a.w * b.y,
            zw: a.z * b.w - a.w * b.z,
        }
    }

    /// The determinant of the matrix whose first two rows gave `self`, and the last two `below`.
    #[inline]
    fn determinant_with(&self, below: &Self) -> T {
        self.xy * below.zw - self.xz * below.yw + self.xw * below.yz + self.yz * below.xw
            - self.yw * below.xz
            + self.zw * below.xy
    }
}

/// As its columns, `[[1, 2, 3], [4, 5, 6], [7, 8, 9]]`.
impl<T: Real> Display for Matrix3<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_list(&[self.x_axis, self.y_axis, self.z_axis], formatter)
    }
}

/// As its columns, as a [`Matrix3`] is.
impl<T: Real> Display for Matrix4<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let columns = [self.x_axis, self.y_axis, self.z_axis, self.w_axis];
        write_list(&columns, formatter)
    }
}

impl<T: Real> Default for Matrix3<T> {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl<T: Real> Default for Matrix4<T> {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl<T: Real> Mul<Vector3<T>> for Matrix3<T> {
    type Output = Vector3<T>;

    #[inline]
    fn mul(self, vector: Vector3<T>) -> Vector3<T> {
        Vector3::from_lanes(self.turned(vector))
    }
}

impl<T: Real> Mul<Vector4<T>> for Matrix4<T> {
    type Output = Vector4<T>;

    #[inline]
    fn mul(self, vector: Vector4<T>) -> Vector4<T> {
        let sum = self.turned(vector.truncate());
        Vector4::from_lanes((self.w_axis.lanes()).times_plus(T::Four::splat(vector.w), sum))
    }
}

/// The matrix that does what `other` does, then what `self` does. By [`mul_add`](Real::mul_add): a rotation by its transpose is
/// near the identity, seldom exactly it.
impl<T: Real> Mul for Matrix3<T> {
    type Output = Self;

    #[inline]
    fn mul(self, other: Self) -> Self {
        Self::from_cols(
            self * other.x_axis,
            self * other.y_axis,
            self * other.z_axis,
        )
    }
}

/// The matrix that does what `other` does, then what `self` does. By [`mul_add`](Real::mul_add): a rotation by its transpose is
/// near the identity, seldom exactly it.
impl<T: Real> Mul for Matrix4<T> {
    type Output = Self;

    #[inline]
    fn mul(self, other: Self) -> Self {
        Self::from_cols(
            self * other.x_axis,
            self * other.y_axis,
            self * other.z_axis,
            self * other.w_axis,
        )
    }
}

impl<T: Real> Mul<T> for Matrix3<T> {
    type Output = Self;

    #[inline]
    fn mul(self, number: T) -> Self {
        Self::from_cols(
            self.x_axis * number,
            self.y_axis * number,
            self.z_axis * number,
        )
    }
}

impl<T: Real> Div<T> for Matrix3<T> {
    type Output = Self;

    #[inline]
    fn div(self, by: T) -> Self {
        Self::from_cols(self.x_axis / by, self.y_axis / by, self.z_axis / by)
    }
}

impl<T: Real> Add for Matrix3<T> {
    type Output = Self;

    #[inline]
    fn add(self, other: Self) -> Self {
        Self::from_cols(
            self.x_axis + other.x_axis,
            self.y_axis + other.y_axis,
            self.z_axis + other.z_axis,
        )
    }
}

impl<T: Real> Sub for Matrix3<T> {
    type Output = Self;

    #[inline]
    fn sub(self, other: Self) -> Self {
        Self::from_cols(
            self.x_axis - other.x_axis,
            self.y_axis - other.y_axis,
            self.z_axis - other.z_axis,
        )
    }
}

impl<T: Real> Neg for Matrix3<T> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::from_cols(-self.x_axis, -self.y_axis, -self.z_axis)
    }
}

impl Matrix3<f32> {
    /// The same matrix in `f64`, exactly.
    #[inline]
    #[must_use]
    pub fn as_dmat3(self) -> Matrix3<f64> {
        Matrix3::from_cols(
            self.x_axis.as_dvec3(),
            self.y_axis.as_dvec3(),
            self.z_axis.as_dvec3(),
        )
    }
}

impl Matrix3<f64> {
    /// The nearest matrix in `f32`.
    #[inline]
    #[must_use]
    pub fn as_mat3(self) -> Matrix3<f32> {
        Matrix3::from_cols(
            self.x_axis.as_vec3(),
            self.y_axis.as_vec3(),
            self.z_axis.as_vec3(),
        )
    }
}

impl Matrix4<f32> {
    /// The same matrix in `f64`, exactly.
    #[inline]
    #[must_use]
    pub fn as_dmat4(self) -> Matrix4<f64> {
        Matrix4::from_cols(
            self.x_axis.as_dvec4(),
            self.y_axis.as_dvec4(),
            self.z_axis.as_dvec4(),
            self.w_axis.as_dvec4(),
        )
    }
}

impl Matrix4<f64> {
    /// The nearest matrix in `f32`.
    #[inline]
    #[must_use]
    pub fn as_mat4(self) -> Matrix4<f32> {
        Matrix4::from_cols(
            self.x_axis.as_vec4(),
            self.y_axis.as_vec4(),
            self.z_axis.as_vec4(),
            self.w_axis.as_vec4(),
        )
    }
}
