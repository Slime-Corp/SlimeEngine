//! Eight numbers at once.
//!
//! Each operation does to each of the eight what plain arithmetic does to one, in a loop that the compiler turns into one instruction
//! of the processor where it has it: the same bits everywhere, and no `unsafe` code.

use std::ops::{Add, Div, Mul, Neg, Sub};

use slime_math::Vec3;

/// How many numbers are computed at once: what a register of AVX2 holds.
pub(crate) const LANES: usize = 8;

/// Eight numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C, align(32))]
pub(crate) struct Wide(pub [f32; LANES]);

/// Eight vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct WideVec3 {
    pub x: Wide,
    pub y: Wide,
    pub z: Wide,
}

impl Wide {
    pub const ZERO: Self = Self([0.0; LANES]);

    #[inline(always)]
    pub fn splat(number: f32) -> Self {
        Self([number; LANES])
    }

    #[inline(always)]
    fn with(self, other: Self, each: impl Fn(f32, f32) -> f32) -> Self {
        let mut result = [0.0; LANES];
        for (lane, result) in result.iter_mut().enumerate() {
            *result = each(self.0[lane], other.0[lane]);
        }
        Self(result)
    }

    /// `self · factor + term`, rounded once.
    #[inline(always)]
    pub fn mul_add(self, factor: Self, term: Self) -> Self {
        let mut result = [0.0; LANES];
        for (lane, result) in result.iter_mut().enumerate() {
            *result = self.0[lane].mul_add(factor.0[lane], term.0[lane]);
        }
        Self(result)
    }

    /// The smaller of each two. `f32::min` leaves open which of 0 and −0 it gives.
    #[inline(always)]
    pub fn min(self, other: Self) -> Self {
        self.with(other, |a, b| if a < b { a } else { b })
    }

    /// The larger of each two.
    #[inline(always)]
    pub fn max(self, other: Self) -> Self {
        self.with(other, |a, b| if a > b { a } else { b })
    }

    #[inline(always)]
    pub fn sqrt(self) -> Self {
        let mut result = self.0;
        for number in &mut result {
            *number = number.sqrt();
        }
        Self(result)
    }

    /// Where `self` is above zero, `yes`; elsewhere, `no`.
    #[inline(always)]
    pub fn above_zero(self, yes: Self, no: Self) -> Self {
        let mut result = [0.0; LANES];
        for (lane, result) in result.iter_mut().enumerate() {
            *result = if self.0[lane] > 0.0 {
                yes.0[lane]
            } else {
                no.0[lane]
            };
        }
        Self(result)
    }
}

impl Add for Wide {
    type Output = Self;
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        self.with(other, |a, b| a + b)
    }
}

impl Sub for Wide {
    type Output = Self;
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        self.with(other, |a, b| a - b)
    }
}

impl Mul for Wide {
    type Output = Self;
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        self.with(other, |a, b| a * b)
    }
}

impl Div for Wide {
    type Output = Self;
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        self.with(other, |a, b| a / b)
    }
}

impl Neg for Wide {
    type Output = Self;
    #[inline(always)]
    fn neg(self) -> Self {
        self.with(self, |a, _| -a)
    }
}

impl WideVec3 {
    #[inline(always)]
    pub fn splat(vector: Vec3) -> Self {
        Self {
            x: Wide::splat(vector.x),
            y: Wide::splat(vector.y),
            z: Wide::splat(vector.z),
        }
    }

    #[inline(always)]
    pub fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    #[inline(always)]
    pub fn dot(self, other: Self) -> Wide {
        let first = self.x * other.x;
        self.z.mul_add(other.z, self.y.mul_add(other.y, first))
    }

    /// `self + direction · by`.
    #[inline(always)]
    pub fn plus(self, direction: Self, by: Wide) -> Self {
        Self {
            x: direction.x.mul_add(by, self.x),
            y: direction.y.mul_add(by, self.y),
            z: direction.z.mul_add(by, self.z),
        }
    }

    pub fn set(&mut self, lane: usize, vector: Vec3) {
        self.x.0[lane] = vector.x;
        self.y.0[lane] = vector.y;
        self.z.0[lane] = vector.z;
    }

    pub fn get(&self, lane: usize) -> Vec3 {
        Vec3::new(self.x.0[lane], self.y.0[lane], self.z.0[lane])
    }
}

impl Sub for WideVec3 {
    type Output = Self;
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}
