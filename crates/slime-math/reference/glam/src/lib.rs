//! slime-math under glam's names, those that the engine calls.

pub use slime_math::*;

/// A camera's matrices, which slime-math gives as functions of `Mat4`.
pub mod camera {
    pub mod rh {
        pub mod view {
            use slime_math::{Mat4, Vec3};

            pub fn look_to_mat4(eye: Vec3, direction: Vec3, up: Vec3) -> Mat4 {
                Mat4::look_to(eye, direction, up)
            }

            pub fn look_at_mat4(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
                Mat4::look_at(eye, target, up)
            }
        }

        pub mod proj {
            pub mod directx {
                use slime_math::Mat4;

                pub fn perspective_infinite_reverse(fov_y: f32, aspect: f32, near: f32) -> Mat4 {
                    Mat4::perspective_infinite_reverse(fov_y, aspect, near)
                }

                pub fn orthographic(
                    left: f32,
                    right: f32,
                    bottom: f32,
                    top: f32,
                    near: f32,
                    far: f32,
                ) -> Mat4 {
                    Mat4::orthographic(left, right, bottom, top, near, far)
                }
            }
        }
    }
}

/// The same in `f64`.
pub mod dcamera {
    pub mod rh {
        pub mod view {
            use slime_math::{DMat4, DVec3};

            pub fn look_at_mat4(eye: DVec3, target: DVec3, up: DVec3) -> DMat4 {
                DMat4::look_at(eye, target, up)
            }
        }
    }
}
