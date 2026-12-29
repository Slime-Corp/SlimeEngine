//! The matrices of a camera, in one convention, that of the engine's renderer: a camera looks along −z of its own space, +x at its
//! right and +y up; a projection brings what is seen between −1 and 1 on x and y, +y up, and between 0 and 1 in depth.

use crate::matrix::Matrix4;
use crate::real::Real;
use crate::tan;
use crate::vector::{Vector3, Vector4};

impl<T: Real> Matrix4<T> {
    /// From the world to the space of a camera at `eye` that looks along `direction`, the direction `up` at the top of its image.
    /// Both are of length one, and not along one line.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn look_to(eye: Vector3<T>, direction: Vector3<T>, up: Vector3<T>) -> Self {
        debug_assert!(
            direction.is_normalized() && up.is_normalized(),
            "not directions: {direction:?}, {up:?}"
        );
        let right = direction.cross(up).normalize();
        let above = right.cross(direction);
        Self::from_cols(
            Vector4::new(right.x, above.x, -direction.x, T::ZERO),
            Vector4::new(right.y, above.y, -direction.y, T::ZERO),
            Vector4::new(right.z, above.z, -direction.z, T::ZERO),
            Vector4::new(-eye.dot(right), -eye.dot(above), eye.dot(direction), T::ONE),
        )
    }

    /// [`look_to`](Self::look_to) towards the point `target`, which is not `eye`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn look_at(eye: Vector3<T>, target: Vector3<T>, up: Vector3<T>) -> Self {
        Self::look_to(eye, (target - eye).normalize(), up)
    }

    /// The projection in perspective of what is seen in the vertical angle `fov_y`, in radians, from `near` on, on an image `aspect`
    /// times as wide as high. The depth is 1 at `near` and falls to 0 at infinity. All three are above zero, and the angle below π.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn perspective_infinite_reverse(fov_y: T, aspect: T, near: T) -> Self {
        debug_assert!(
            fov_y > T::ZERO && fov_y < T::PI && aspect > T::ZERO && near > T::ZERO,
            "not a perspective: an angle of {fov_y}, an aspect of {aspect}, from {near}"
        );
        let height = T::ONE / tan(T::HALF * fov_y);
        Self::from_cols(
            Vector4::new(height / aspect, T::ZERO, T::ZERO, T::ZERO),
            Vector4::new(T::ZERO, height, T::ZERO, T::ZERO),
            Vector4::new(T::ZERO, T::ZERO, T::ZERO, T::NEG_ONE),
            Vector4::new(T::ZERO, T::ZERO, near, T::ZERO),
        )
    }

    /// The projection of a box, along its depth: 0 at the distance `near` and 1 at `far`, or reversed where they are given in each
    /// other's place. No two sides are the same.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn orthographic(left: T, right: T, bottom: T, top: T, near: T, far: T) -> Self {
        debug_assert!(
            left != right && bottom != top && near != far,
            "not a box: {left} to {right}, {bottom} to {top}, {near} to {far}"
        );
        let (width, height, depth) = (
            T::ONE / (right - left),
            T::ONE / (top - bottom),
            T::ONE / (near - far),
        );
        Self::from_cols(
            Vector4::new(T::TWO * width, T::ZERO, T::ZERO, T::ZERO),
            Vector4::new(T::ZERO, T::TWO * height, T::ZERO, T::ZERO),
            Vector4::new(T::ZERO, T::ZERO, depth, T::ZERO),
            Vector4::new(
                -(left + right) * width,
                -(top + bottom) * height,
                near * depth,
                T::ONE,
            ),
        )
    }
}
