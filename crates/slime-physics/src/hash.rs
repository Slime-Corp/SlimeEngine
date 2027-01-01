//! One number that stands for many, the same on every system.

use slime_math::{DVec3, Quat, Vec3};

use crate::body::Surface;
use crate::shape::Shape;

/// The hash of the numbers written to it, in their order. It tells two states apart; it hides nothing from whoever would forge one.
pub(crate) struct Hash(u64);

impl Hash {
    pub fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    pub fn word(&mut self, word: u64) {
        // A multiplication carries what differs upwards only: the shift brings it back down.
        self.0 = (self.0 ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 ^= self.0 >> 32;
    }

    pub fn number(&mut self, number: f32) {
        self.word(u64::from(number.to_bits()));
    }

    pub fn vector(&mut self, vector: Vec3) {
        for number in vector.to_array() {
            self.number(number);
        }
    }

    pub fn place(&mut self, place: DVec3) {
        for number in place.to_array() {
            self.word(number.to_bits());
        }
    }

    pub fn rotation(&mut self, rotation: Quat) {
        for number in rotation.to_array() {
            self.number(number);
        }
    }

    /// Of a core and of what is around it, which no two shapes share, but for hulls, which have a hash of their own.
    pub fn shape(&mut self, shape: &Shape) {
        self.vector(shape.core());
        self.number(shape.radius());
        if let Some(solid) = shape.solid() {
            self.word(solid.hash);
        }
    }

    pub fn surface(&mut self, surface: &Surface) {
        let Surface {
            friction,
            restitution,
            rolling,
        } = surface;
        for number in [friction, restitution, rolling] {
            self.number(*number);
        }
    }

    pub fn finish(self) -> u64 {
        self.0
    }
}
