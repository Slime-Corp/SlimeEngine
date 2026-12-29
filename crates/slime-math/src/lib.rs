#![doc = include_str!("../README.md")]

pub mod v1;

mod affine;
mod lanes;
mod matrix;
mod quaternion;
mod real;
mod vector;
mod view;

pub use affine::Affine;
pub use matrix::{Matrix3, Matrix4};
pub use quaternion::{EulerRot, Quaternion};
pub use real::Real;
pub use v1::{
    Number, acos, asin, atan, atan2, cos, exp, exp2, hypot, ln, log2, log10, pow, powi, sin,
    sin_cos, tan,
};
pub use vector::{Mask, Vector2, Vector3, Vector4};

/// Two coordinates in `f32`.
pub type Vec2 = Vector2<f32>;
/// Three coordinates in `f32`.
pub type Vec3 = Vector3<f32>;
/// Four coordinates in `f32`.
pub type Vec4 = Vector4<f32>;
/// A rotation in `f32`.
pub type Quat = Quaternion<f32>;
/// Three columns of three in `f32`.
pub type Mat3 = Matrix3<f32>;
/// Four columns of four in `f32`.
pub type Mat4 = Matrix4<f32>;
/// A transform in `f32`.
pub type Affine3 = Affine<f32>;

/// Two coordinates in `f64`.
pub type DVec2 = Vector2<f64>;
/// Three coordinates in `f64`: a place in a world.
pub type DVec3 = Vector3<f64>;
/// Four coordinates in `f64`.
pub type DVec4 = Vector4<f64>;
/// A rotation in `f64`.
pub type DQuat = Quaternion<f64>;
/// Three columns of three in `f64`.
pub type DMat3 = Matrix3<f64>;
/// Four columns of four in `f64`.
pub type DMat4 = Matrix4<f64>;
/// A transform in `f64`: from a thing's space to its world's.
pub type DAffine3 = Affine<f64>;
