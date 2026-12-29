//! The sine, the cosine and the tangent.
//!
//! The angle is brought between −π/4 and π/4 by taking away quarter turns, then a polynomial gives the sine or the
//! cosine of what is left, whichever the count of quarters asks.

use std::f64::consts::{FRAC_2_PI, FRAC_PI_4};

use super::double::{Double, nearest_whole, opposite_if, polynomial};
use super::tables::{
    COSINE, COSINE_F32, HALF_PI, HALF_PI_REST, MINUS_SIXTH, SINE, SINE_F32, TWO_OVER_PI,
};

/// Up to this angle, π/2 in three doubles is exact enough for the count of quarter turns to be taken away.
const LARGEST_BY_PARTS: f64 = (1_u64 << 20) as f64;

/// Below this, signs aside, an angle is its own sine and its own tangent, and its cosine is 1.
const TINY: f64 = 1.0 / (1_u64 << 27) as f64;

pub(super) fn sin(x: f64) -> f64 {
    if x.abs() < TINY {
        return x;
    }
    let (quarters, angle) = reduce(x);
    match quarters & 3 {
        0 => sine(angle).round(),
        1 => cosine(angle).round(),
        2 => -sine(angle).round(),
        _ => -cosine(angle).round(),
    }
}

pub(super) fn cos(x: f64) -> f64 {
    if x.abs() < TINY {
        return 1.0;
    }
    let (quarters, angle) = reduce(x);
    match quarters & 3 {
        0 => cosine(angle).round(),
        1 => -sine(angle).round(),
        2 => -cosine(angle).round(),
        _ => sine(angle).round(),
    }
}

pub(super) fn sin_cos(x: f64) -> (f64, f64) {
    if x.abs() < TINY {
        return (x, 1.0);
    }
    let (quarters, angle) = reduce(x);
    let (sine, cosine) = (sine(angle).round(), cosine(angle).round());
    turn(quarters, sine, cosine)
}

pub(super) fn tan(x: f64) -> f64 {
    if x.abs() < TINY {
        return x;
    }
    let (quarters, angle) = reduce(x);
    let (sine, cosine) = (sine(angle).normalized(), cosine(angle).normalized());
    // A quarter turn more turns the tangent into minus its inverse.
    let (above, below) = if quarters & 1 == 0 {
        (sine, cosine)
    } else {
        (-cosine, sine)
    };
    let quotient = above.high / below.high;
    // What a quotient leaves is exact.
    let rest =
        (-quotient).mul_add(below.high, above.high) + (-quotient).mul_add(below.low, above.low);
    quotient + rest / below.high
}

pub(super) fn sin_f32(x: f32) -> f32 {
    if x.abs() < TINY as f32 {
        return x;
    }
    let (quarters, angle) = reduce_f32(x);
    let value = if quarters & 1 == 0 {
        sine_f32(angle)
    } else {
        cosine_f32(angle)
    };
    opposite_if(third_or_fourth(quarters), value) as f32
}

pub(super) fn cos_f32(x: f32) -> f32 {
    let (quarters, angle) = reduce_f32(x);
    let value = if quarters & 1 == 0 {
        cosine_f32(angle)
    } else {
        sine_f32(angle)
    };
    opposite_if(third_or_fourth(quarters + 1), value) as f32
}

pub(super) fn sin_cos_f32(x: f32) -> (f32, f32) {
    if x.abs() < TINY as f32 {
        return (x, 1.0);
    }
    let (quarters, angle) = reduce_f32(x);
    let (sine, cosine) = turn(quarters, sine_f32(angle), cosine_f32(angle));
    (sine as f32, cosine as f32)
}

pub(super) fn tan_f32(x: f32) -> f32 {
    if x.abs() < TINY as f32 {
        return x;
    }
    let (quarters, angle) = reduce_f32(x);
    let (sine, cosine) = (sine_f32(angle), cosine_f32(angle));
    (if quarters & 1 == 0 {
        sine / cosine
    } else {
        -cosine / sine
    }) as f32
}

/// The sine and the cosine of an angle, from those of the angle less that many quarter turns.
#[inline]
fn turn(quarters: i64, sine: f64, cosine: f64) -> (f64, f64) {
    let (sine, cosine) = if quarters & 1 == 0 {
        (sine, cosine)
    } else {
        (cosine, sine)
    };
    (
        opposite_if(third_or_fourth(quarters), sine),
        opposite_if(third_or_fourth(quarters + 1), cosine),
    )
}

/// Every bit 1 where the count of quarter turns is 2 or 3 past whole turns: where a sine is below zero.
#[inline]
fn third_or_fourth(quarters: i64) -> u64 {
    (quarters << 62 >> 63) as u64
}

/// The sine of an angle between −π/4 and π/4, and above 2⁻⁶², signs aside.
#[inline]
fn sine(angle: Double) -> Halfway {
    let (y, tail) = (angle.high, angle.low);
    // Most of the error of a sine is that of its cube, here in two doubles.
    let square = Double::product(y, y);
    let cube = Double::product(y, square.high);
    let small = (y * square.high * square.high).mul_add(
        polynomial(&SINE, square.high),
        // The tail counts for its product by the cosine, 1 − y²/2.
        tail * (-0.5_f64).mul_add(square.high, 1.0),
    );
    let small = cube.high.mul_add(MINUS_SIXTH.1, small);
    let small = y
        .mul_add(square.low, cube.low)
        .mul_add(MINUS_SIXTH.0, small);
    Halfway {
        most: y,
        rest: cube.high.mul_add(MINUS_SIXTH.0, small),
    }
}

/// The cosine of an angle between −π/4 and π/4.
#[inline]
fn cosine(angle: Double) -> Halfway {
    let (y, tail) = (angle.high, angle.low);
    // 1 − y²/2, exactly, in three parts: these two, and what the square leaves.
    let square = Double::product(y, y);
    let most = Double::sum_of_ordered(1.0, -0.5 * square.high);
    let small = (-0.5_f64).mul_add(square.low, most.low) - y * tail;
    Halfway {
        most: most.high,
        rest: (square.high * square.high).mul_add(polynomial(&COSINE, square.high), small),
    }
}

/// The number `most + rest`, `rest` below an eighth of `most`: what a sine is one rounding before its end.
#[derive(Clone, Copy)]
struct Halfway {
    most: f64,
    rest: f64,
}

impl Halfway {
    #[inline]
    fn round(self) -> f64 {
        self.most + self.rest
    }

    #[inline]
    fn normalized(self) -> Double {
        Double::sum_of_ordered(self.most, self.rest)
    }
}

#[inline]
fn sine_f32(y: f64) -> f64 {
    let square = y * y;
    y.mul_add(square * polynomial(&SINE_F32, square), y)
}

#[inline]
fn cosine_f32(y: f64) -> f64 {
    let square = y * y;
    square.mul_add(square.mul_add(polynomial(&COSINE_F32, square), -0.5), 1.0)
}

/// `x` less the nearest count of quarter turns, and that count, but for a multiple of four. Not a number for an `x`
/// that is infinite or not one.
#[inline]
fn reduce(x: f64) -> (i64, Double) {
    if x.abs() <= FRAC_PI_4 {
        return (0, x.into());
    }
    if x.abs() >= LARGEST_BY_PARTS || x.is_nan() {
        return reduce_large(x);
    }
    let (count, quarters) = nearest_whole(x * FRAC_2_PI);
    // Exact: x and the product are both multiples of 2⁻⁵³, and what is left is below 1.
    let left = (-count).mul_add(HALF_PI.0, x);
    let second = Double::product(count, HALF_PI.1);
    let angle = Double::sum(left, -second.high);
    let low = (angle.low - second.low) - count * HALF_PI_REST;
    (quarters, Double::sum_of_ordered(angle.high, low))
}

/// As [`reduce`], in one double, whose digits are enough for an `f32`'s result.
#[inline]
fn reduce_f32(x: f32) -> (i64, f64) {
    let x = f64::from(x);
    if x.abs() <= FRAC_PI_4 {
        return (0, x);
    }
    if x.abs() >= LARGEST_BY_PARTS || x.is_nan() {
        let (quarters, angle) = reduce_large(x);
        return (quarters, angle.high);
    }
    let (count, quarters) = nearest_whole(x * FRAC_2_PI);
    let left = (-count).mul_add(HALF_PI.0, x);
    (quarters, (-count).mul_add(HALF_PI.1, left))
}

/// [`reduce`] for an angle of a million and more: its product by 2/π, of which only the bits that say the place within
/// a turn are worked out, in whole numbers. The method is Payne and Hanek's, of 1983.
#[cold]
fn reduce_large(x: f64) -> (i64, Double) {
    if !x.is_finite() {
        return (0, f64::NAN.into());
    }
    let bits = x.abs().to_bits();
    // x = mantissa · 2^exponent, a whole number at its left.
    let mantissa = (bits & ((1 << 52) - 1)) | (1 << 52);
    let exponent = (bits >> 52) as i64 - 1075;

    // The bit of 2/π of rank r is worth 2^-r. Times 2^exponent, those before the rank `exponent - 1` are worth multiples of
    // four, whole turns. 192 bits from there on leave out less than 2^-137 of a quarter turn, where no double is nearer
    // than some 2^-62 to a multiple of π/2. The table begins with 64 zeros, and `exponent` is -32 at least.
    let first = usize::try_from(exponent + 62).expect("an angle above a million");
    let word = |n: usize| {
        let (at, shift) = (first / 64 + n, first % 64);
        let next = TWO_OVER_PI.get(at + 1).copied().unwrap_or(0);
        if shift == 0 {
            TWO_OVER_PI[at]
        } else {
            TWO_OVER_PI[at] << shift | next >> (64 - shift)
        }
    };
    // The product, less whole turns: 192 bits, the two highest the quarters.
    let low = u128::from(word(2)) * u128::from(mantissa);
    let middle = u128::from(word(1)) * u128::from(mantissa) + (low >> 64);
    let high = word(0)
        .wrapping_mul(mantissa)
        .wrapping_add((middle >> 64) as u64);
    let quarters = high >> 62;
    // What follows them, a fraction of a quarter turn from 0 to 1 in 126 bits, then from -1/2 to 1/2.
    let fraction =
        (u128::from(high) << 64 | u128::from(middle as u64)) << 2 | u128::from(low as u64 >> 62);
    let past_half = fraction >> 127 == 1;
    let quarters = quarters as i64 + i64::from(past_half);
    let distance = if past_half {
        fraction.wrapping_neg()
    } else {
        fraction
    };

    // Its first 106 bits that count, as two doubles, each exact. It is not zero: no double is a multiple of π/2.
    let zeros = distance.leading_zeros();
    let shifted = distance << zeros;
    let scale = f64::from_bits(u64::from(1023 - zeros) << 52);
    let part = Double {
        high: (shifted >> 75) as f64 / (1_u64 << 53) as f64 * scale,
        low: (shifted << 53 >> 75) as f64 / (1_u64 << 53) as f64 / (1_u64 << 53) as f64 * scale,
    };
    let angle = part.times(HALF_PI.into());
    // A negative `x` turns the other way.
    (
        if x < 0.0 { -quarters } else { quarters },
        if past_half == (x < 0.0) {
            angle
        } else {
            -angle
        },
    )
}
