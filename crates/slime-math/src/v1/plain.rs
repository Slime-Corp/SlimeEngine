//! The functions that need no more than products and a square root.

use super::double::{Double, power_of_two};

pub(super) fn hypot(x: f64, y: f64) -> f64 {
    if x.is_infinite() || y.is_infinite() {
        return f64::INFINITY;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    let largest = if x.abs() > y.abs() { x.abs() } else { y.abs() };
    // Squares neither infinite nor short of digits: otherwise, both numbers are brought within that range, exactly.
    if largest == 0.0 {
        0.0
    } else if largest > power_of_two(500) {
        let scale = power_of_two(-600);
        length(x * scale, y * scale) * power_of_two(600)
    } else if largest < power_of_two(-450) {
        let scale = power_of_two(600);
        length(x * scale, y * scale) * power_of_two(-600)
    } else {
        length(x, y)
    }
}

pub(super) fn hypot_f32(x: f32, y: f32) -> f32 {
    if x.is_infinite() || y.is_infinite() {
        return f32::INFINITY;
    }
    // Their squares are exact, and never out of a double's range.
    let (x, y) = (f64::from(x), f64::from(y));
    (x * x + y * y).sqrt() as f32
}

/// √(x² + y²), the squares and their sum in two doubles.
#[inline]
fn length(x: f64, y: f64) -> f64 {
    let (across, up) = (Double::product(x, x), Double::product(y, y));
    let sum = Double::sum(across.high, up.high);
    Double::sum_of_ordered(sum.high, sum.low + (across.low + up.low))
        .root()
        .round()
}

pub(super) fn powi(x: f64, n: i32) -> f64 {
    let (mut power, mut square, mut left) = (1.0, x, n.unsigned_abs());
    while left > 0 {
        if left & 1 == 1 {
            power *= square;
        }
        left >>= 1;
        if left > 0 {
            square *= square;
        }
    }
    if n < 0 { 1.0 / power } else { power }
}

pub(super) fn powi_f32(x: f32, n: i32) -> f32 {
    powi(f64::from(x), n) as f32
}
