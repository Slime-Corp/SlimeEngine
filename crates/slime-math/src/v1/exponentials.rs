//! The exponentials, the logarithms and the powers.
//!
//! An exponential is a power of two, a 64th of one from a table, and a short polynomial for what is left. A logarithm
//! takes the exponent of its number apart, and a table brings the mantissa so near 1 that a short polynomial does the
//! rest. A power is the exponential of a logarithm that keeps two doubles.

use super::double::{Double, nearest_whole, polynomial, power_of_two};
use super::tables::{
    EXPONENTIAL, EXPONENTIAL_F32, FIRST_MANTISSA, LN_2, LN_2_OVER_64, LOGARITHM, LOGARITHM_F32,
    LOGARITHMS, ONE_OVER_LN_2, ONE_OVER_LN_10, POWERS_OF_TWO, STEPS_OF_E,
};

pub(super) fn exp(x: f64) -> f64 {
    exponential(x.into())
}

pub(super) fn exp2(x: f64) -> f64 {
    // Past what a double holds: infinity, or zero.
    if x.is_nan() {
        return x;
    }
    let x = x.clamp(-1100.0, 1100.0);
    let (count, steps) = nearest_whole(x * 64.0);
    grown(steps, (x - count / 64.0) * std::f64::consts::LN_2)
}

pub(super) fn exp_f32(x: f32) -> f32 {
    exponential_f32(f64::from(x))
}

pub(super) fn exp2_f32(x: f32) -> f32 {
    exponential_f32(f64::from(x) * std::f64::consts::LN_2)
}

pub(super) fn ln(x: f64) -> f64 {
    logarithm(x, |ln| ln)
}

pub(super) fn log2(x: f64) -> f64 {
    logarithm(x, |ln| ln.times(ONE_OVER_LN_2.into()))
}

pub(super) fn log10(x: f64) -> f64 {
    logarithm(x, |ln| ln.times(ONE_OVER_LN_10.into()))
}

pub(super) fn ln_f32(x: f32) -> f32 {
    logarithm_f32(x, 1.0)
}

pub(super) fn log2_f32(x: f32) -> f32 {
    logarithm_f32(x, ONE_OVER_LN_2.0)
}

pub(super) fn log10_f32(x: f32) -> f32 {
    logarithm_f32(x, ONE_OVER_LN_10.0)
}

pub(super) fn pow(x: f64, y: f64) -> f64 {
    let Raised::Of { size, negative } = Raised::new(x, y) else {
        return special_power(x, y);
    };
    let ln = ln_in_two(size);
    // Past 2⁶⁴, the result is infinite or zero whatever the digits: no number but 1 has a logarithm below 2⁻⁵³. Below
    // 2⁻⁶⁴, it is 1. Between them, the products below are within range.
    let most = (1_u128 << 64) as f64;
    let y = if y.abs() < 1.0 / most {
        0.0
    } else {
        y.clamp(-most, most)
    };
    let whole = Double::product(ln.high, y);
    let power = exponential(Double {
        high: whole.high,
        low: ln.low.mul_add(y, whole.low),
    });
    if negative { -power } else { power }
}

pub(super) fn pow_f32(x: f32, y: f32) -> f32 {
    let (wide, exponent) = (f64::from(x), f64::from(y));
    let Raised::Of { size, negative } = Raised::new(wide, exponent) else {
        return special_power(wide, exponent) as f32;
    };
    let power = exponential_f32(ln_of_f32(size) * exponent);
    if negative { -power } else { power }
}

/// Whether a power is worked out by its logarithm.
enum Raised {
    /// Yes: that of `size`, the number without its sign, the result then `negative` or not.
    Of { size: f64, negative: bool },
    /// No: [`special_power`] says what it is.
    Special,
}

impl Raised {
    #[inline]
    fn new(x: f64, y: f64) -> Self {
        if !finite_past_zero(y) {
            return Self::Special;
        }
        if finite_above_zero(x) && x != 1.0 {
            return Self::Of {
                size: x,
                negative: false,
            };
        }
        if finite_above_zero(-x)
            && let Some(odd) = parity(y)
        {
            return Self::Of {
                size: -x,
                negative: odd,
            };
        }
        Self::Special
    }
}

/// Whether a number is finite and above zero. By its bits: from comparisons, the compiler makes a test that some processors
/// begin only once the call before has ended.
#[inline]
fn finite_above_zero(x: f64) -> bool {
    x.to_bits().wrapping_sub(1) < f64::INFINITY.to_bits() - 1
}

/// Whether a number is finite, on one side of zero or the other.
#[inline]
fn finite_past_zero(x: f64) -> bool {
    (x.to_bits() << 1).wrapping_sub(1) < (f64::INFINITY.to_bits() << 1) - 1
}

/// The powers whose result is set by convention, those of the standard IEEE 754.
#[cold]
fn special_power(x: f64, y: f64) -> f64 {
    if y == 0.0 || x == 1.0 {
        return 1.0;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if y.is_infinite() {
        return if x == -1.0 {
            1.0
        } else if (x.abs() > 1.0) == (y > 0.0) {
            f64::INFINITY
        } else {
            0.0
        };
    }
    if x == 0.0 || x.is_infinite() {
        let size = if (x == 0.0) == (y > 0.0) {
            0.0
        } else {
            f64::INFINITY
        };
        return if parity(y) == Some(true) {
            f64::copysign(size, x)
        } else {
            size
        };
    }
    // A number below zero, to a power that is not whole.
    f64::NAN
}

/// Whether a finite number is odd, or nothing if it is not whole.
fn parity(y: f64) -> Option<bool> {
    if y.trunc() != y {
        None
    } else {
        // From 2⁵³ on, every double is even.
        Some(y.abs() < (1_u64 << 53) as f64 && y as i64 & 1 == 1)
    }
}

/// e^x.
#[inline]
fn exponential(x: Double) -> f64 {
    if x.high.is_nan() {
        return x.high;
    }
    // Past what a double holds: infinity, or zero.
    if x.high.abs() > 800.0 {
        return if x.high > 0.0 { f64::INFINITY } else { 0.0 };
    }
    let (count, steps) = nearest_whole(x.high * STEPS_OF_E);
    let left = (-count).mul_add(LN_2_OVER_64.0, x.high);
    let left = (-count).mul_add(LN_2_OVER_64.1, left);
    grown(steps, left + x.low)
}

/// 2^(steps/64) · e^r, `r` within ln 2 / 128 of zero.
#[inline]
fn grown(steps: i64, r: f64) -> f64 {
    let (power, missing) = POWERS_OF_TWO[(steps & 63) as usize];
    let growth = (r * r).mul_add(polynomial(&EXPONENTIAL, r), missing + r);
    let result = power.mul_add(growth, power);
    let exponent = steps >> 6;
    if exponent < -1022 || (exponent == -1022 && result < 1.0) {
        // Among the smallest numbers, below 2⁻¹⁰²², which hold fewer digits: beside 1, a sum is rounded to as many as they do, once.
        let scale = power_of_two(exponent.max(-1080) + 1022);
        let beside = Double::sum_of_ordered(1.0, power * scale);
        let rounded = beside.high + (power * scale).mul_add(growth, beside.low);
        return (rounded - 1.0) * power_of_two(-1022);
    }
    if exponent > 1024 {
        return f64::INFINITY;
    }
    // In two steps: 2^1024 is out of range, and the largest numbers are a little less.
    let half = exponent >> 1;
    result * power_of_two(half) * power_of_two(exponent - half)
}

#[inline]
fn exponential_f32(x: f64) -> f32 {
    if x.is_nan() {
        return f32::NAN;
    }
    let (count, steps) = nearest_whole(x.clamp(-200.0, 200.0) * STEPS_OF_E);
    let r = (-count).mul_add(LN_2_OVER_64.0, x.clamp(-200.0, 200.0));
    let r = (-count).mul_add(LN_2_OVER_64.1, r);
    let (power, _) = POWERS_OF_TWO[(steps & 63) as usize];
    let growth = (r * r).mul_add(polynomial(&EXPONENTIAL_F32, r), r);
    (power.mul_add(growth, power) * power_of_two(steps >> 6)) as f32
}

/// A logarithm rounded once, from the natural one in two doubles.
#[inline]
fn logarithm(x: f64, base: impl Fn(Double) -> Double) -> f64 {
    if x > 0.0 && x < f64::INFINITY {
        base(ln_in_two(x)).round()
    } else {
        no_logarithm(x)
    }
}

#[inline]
fn logarithm_f32(x: f32, one_over_ln_base: f64) -> f32 {
    if x > 0.0 && x < f32::INFINITY {
        (ln_of_f32(f64::from(x)) * one_over_ln_base) as f32
    } else {
        no_logarithm(f64::from(x)) as f32
    }
}

/// The logarithm of what is not a finite number above zero.
#[cold]
fn no_logarithm(x: f64) -> f64 {
    if x == 0.0 {
        f64::NEG_INFINITY
    } else if x == f64::INFINITY {
        x
    } else {
        f64::NAN
    }
}

/// ln x, exact to some 2⁻⁶⁷ of itself, for a finite `x` above zero.
#[inline]
fn ln_in_two(x: f64) -> Double {
    let (exponent, mantissa, (inverse, high, rest)) = taken_apart(x);
    // mantissa · inverse = 1 + r, exactly.
    let product = Double::product(mantissa, inverse);
    let r = Double::sum_of_ordered(product.high - 1.0, product.low);

    // exponent · ln 2 − ln(inverse) + r − r²/2, each sum in two doubles, then the polynomial.
    let known = exponent * LN_2.0 + high;
    let first = Double::sum(known, r.high);
    let square = Double::product(r.high, -0.5 * r.high);
    let second = Double::sum(first.high, square.high);
    let low = exponent.mul_add(LN_2.1, rest) + r.low;
    let low = low + first.low + second.low + (-r.high).mul_add(r.low, square.low);
    let low = (r.high * r.high * r.high).mul_add(polynomial(&LOGARITHM, r.high), low);
    Double::sum_of_ordered(second.high, low)
}

/// ln x in one double, for a finite `x` above zero that was an `f32`.
#[inline]
fn ln_of_f32(x: f64) -> f64 {
    let (exponent, mantissa, (inverse, high, rest)) = taken_apart(x);
    let r = mantissa.mul_add(inverse, -1.0);
    let bend = r.mul_add(polynomial(&LOGARITHM_F32, r), -0.5);
    let low = (r * r).mul_add(bend, exponent.mul_add(LN_2.1, rest));
    exponent.mul_add(LN_2.0, high) + (r + low)
}

/// `x` as mantissa · 2^exponent, the mantissa from about 0.7 to 1.4, and the row of [`LOGARITHMS`] that serves it.
#[inline]
fn taken_apart(x: f64) -> (f64, f64, (f64, f64, f64)) {
    let small = x < f64::MIN_POSITIVE;
    let bits = if small {
        (x * (1_u64 << 54) as f64).to_bits()
    } else {
        x.to_bits()
    };
    let past = bits.wrapping_sub(FIRST_MANTISSA);
    let exponent = past as i64 >> 52;
    let mantissa = f64::from_bits(bits.wrapping_sub((exponent as u64) << 52));
    let row = LOGARITHMS[(past >> 45) as usize & 127];
    let exponent = if small { exponent - 54 } else { exponent };
    (exponent as f64, mantissa, row)
}
