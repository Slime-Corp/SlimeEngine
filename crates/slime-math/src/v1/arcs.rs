//! The arc tangent, and the arc sine and cosine, which are arc tangents.
//!
//! The angle of a point is found in the eighth of a turn above the axis x. There its slope is close to one of 17,
//! k/16, whose angles are in a table, and a short polynomial gives the angle from that one to the point.

use std::f64::consts::{FRAC_PI_2, PI};

use super::double::{
    Double, below_zero, halves, nearest_whole, only_if, opposite_if, polynomial, power_of_two,
};
use super::tables::{ARC_TANGENT, ARC_TANGENT_F32, ARC_TANGENTS, HALF_PI};

/// Below this, signs aside, a sine or a tangent is its angle.
const TINY: f64 = 1.0 / (1_u64 << 27) as f64;

pub(super) fn atan(x: f64) -> f64 {
    if x.is_nan() || x.abs() < TINY {
        return x;
    }
    // Past 2⁶⁰, the angle is π/2 to the last digit.
    let slope = x.abs().min((1_u64 << 60) as f64);
    eighth(slope.into(), 1.0.into()).copysign(x)
}

pub(super) fn atan2(y: f64, x: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    let (across, up) = (x.abs(), y.abs());
    if up == 0.0 || across == 0.0 || across.is_infinite() || up.is_infinite() {
        return on_an_axis(up, x).copysign(y);
    }
    let apart = exponent(up) - exponent(across);
    let angle = if apart > 60 {
        FRAC_PI_2
    } else if apart < -60 {
        // So near the axis that the angle is its tangent, which may be too small for more than a few digits.
        if x > 0.0 { up / across } else { PI }
    } else {
        // Both brought near 1, so that no product is too large or too small.
        let middle = exponent(up).max(exponent(across));
        let point = (scaled(up, -middle), scaled(across, -middle));
        half_turn(point.0.into(), point.1.into(), x < 0.0)
    };
    angle.copysign(y)
}

pub(super) fn asin(x: f64) -> f64 {
    if x.abs() < TINY {
        return x;
    }
    if x.abs() == 1.0 {
        return FRAC_PI_2.copysign(x);
    }
    eighth(x.abs().into(), other_side(x)).copysign(x)
}

pub(super) fn acos(x: f64) -> f64 {
    if x.abs() == 1.0 {
        return if x > 0.0 { 0.0 } else { PI };
    }
    half_turn(other_side(x), x.abs().into(), x < 0.0)
}

pub(super) fn atan_f32(x: f32) -> f32 {
    if x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return (FRAC_PI_2 as f32).copysign(x);
    }
    (eighth_f32(f64::from(x.abs()), 1.0) as f32).copysign(x)
}

pub(super) fn atan2_f32(y: f32, x: f32) -> f32 {
    if x.is_nan() || y.is_nan() {
        return f32::NAN;
    }
    let (across, up) = (f64::from(x.abs()), f64::from(y.abs()));
    let angle = if up == 0.0 || across == 0.0 || across.is_infinite() || up.is_infinite() {
        on_an_axis(up, f64::from(x))
    } else {
        half_turn_f32(up, across, below_zero(f64::from(x)))
    };
    (angle as f32).copysign(y)
}

pub(super) fn asin_f32(x: f32) -> f32 {
    let wide = f64::from(x.abs());
    (eighth_f32(wide, (1.0 - wide * wide).sqrt()) as f32).copysign(x)
}

pub(super) fn acos_f32(x: f32) -> f32 {
    let wide = f64::from(x.abs());
    half_turn_f32((1.0 - wide * wide).sqrt(), wide, below_zero(f64::from(x))) as f32
}

/// The angle, from 0 to π, of a point on an axis or infinitely far.
fn on_an_axis(up: f64, x: f64) -> f64 {
    let across = x.abs();
    if up == 0.0 {
        // On the axis x, the origin included, whose zero has a sign.
        if x.is_sign_negative() { PI } else { 0.0 }
    } else if up.is_infinite() && across.is_infinite() {
        if x > 0.0 { PI / 4.0 } else { 3.0 * (PI / 4.0) }
    } else if across.is_infinite() {
        if x > 0.0 { 0.0 } else { PI }
    } else {
        FRAC_PI_2
    }
}

/// √(1 − x²): the cosine whose sine is `x`, or the sine whose cosine is `x`. Not a number past 1.
#[inline]
fn other_side(x: f64) -> Double {
    let square = Double::product(x, x);
    let left = Double::sum(1.0, -square.high);
    Double::sum_of_ordered(left.high, left.low - square.low).root()
}

/// The angle of the point `across` right of the origin, or left of it if `behind`, and `up` above: from 0 to π.
#[inline]
fn half_turn(up: Double, across: Double, behind: bool) -> f64 {
    if !behind {
        return eighth(up, across);
    }
    let angle = eighth_in_two(up, across);
    let from = Double::sum_of_ordered(2.0 * HALF_PI.0, -angle.high);
    from.high + (from.low + (2.0 * HALF_PI.1 - angle.low))
}

/// As [`half_turn`], `behind` a mask.
#[inline]
fn half_turn_f32(up: f64, across: f64, behind: u64) -> f64 {
    only_if(behind, PI) + opposite_if(behind, eighth_f32(up, across))
}

/// The angle of a point of the first quarter turn, from 0 to π/2, rounded.
#[inline]
fn eighth(up: Double, across: Double) -> f64 {
    eighth_in_two(up, across).round()
}

/// The angle of a point of the first quarter turn, neither coordinate below 2⁻⁶² of the other, both near 1.
#[inline]
fn eighth_in_two(up: Double, across: Double) -> Double {
    // Past the diagonal, the angle is counted back from the axis y.
    let steep = up.high > across.high;
    let (rise, run) = if steep { (across, up) } else { (up, across) };
    let (nearest, k) = nearest_slope(rise.high, run.high);

    // The tangent of the angle left: (rise − k/16 · run) / (run + k/16 · rise), each product exact in two parts.
    let (run_high, run_low) = halves(run.high);
    let above = (rise.high - nearest * run_high) - nearest * run_low;
    let above_rest = rise.low - nearest * run.low;
    let (rise_high, rise_low) = halves(rise.high);
    let lifted = nearest * rise.high;
    let lifted_rest = (nearest * rise_high - lifted) + nearest * rise_low;
    let below = Double::sum(run.high, lifted);
    let below_rest = below.low + lifted_rest + (run.low + nearest * rise.low);
    let tangent = above / below.high;
    let whole = Double::product(tangent, below.high);
    let rest = ((above - whole.high) - whole.low) + (above_rest - tangent * below_rest);

    let square = tangent * tangent;
    let bend = tangent * (square * polynomial(&ARC_TANGENT, square)) + rest / below.high;
    let (high, low) = ARC_TANGENTS[k];
    let angle = Double::sum_of_ordered(high, tangent);
    let angle = Double::sum_of_ordered(angle.high, angle.low + (low + bend));
    if steep {
        let from = Double::sum_of_ordered(HALF_PI.0, -angle.high);
        Double::sum_of_ordered(from.high, from.low + (HALF_PI.1 - angle.low))
    } else {
        angle
    }
}

#[inline]
fn eighth_f32(up: f64, across: f64) -> f64 {
    let steep = below_zero(across - up);
    // Each chosen alone, which takes no branch, as one choice of both would.
    let rise = if up > across { across } else { up };
    let run = if up > across { up } else { across };
    let (nearest, k) = nearest_slope(rise, run);
    let tangent = (rise - nearest * run) / (run + nearest * rise);
    let square = tangent * tangent;
    let angle =
        ARC_TANGENTS[k].0 + (tangent + tangent * (square * polynomial(&ARC_TANGENT_F32, square)));
    only_if(steep, HALF_PI.0) + opposite_if(steep, angle)
}

/// The nearest k/16 to a slope from 0 to 1, and k. A slope that is not a number gives neither, and the angle then is not one either.
#[inline]
fn nearest_slope(rise: f64, run: f64) -> (f64, usize) {
    let (count, k) = nearest_whole(rise / run * 16.0);
    (count / 16.0, (k as usize).min(16))
}

/// The exponent of a number above zero, one of the smallest ones' too.
#[inline]
fn exponent(x: f64) -> i64 {
    let kept = (x.to_bits() >> 52) as i64;
    if kept == 0 {
        // Below 2⁻¹⁰²², as many less as it has zeros before its first bit.
        -1011 - i64::from(x.to_bits().leading_zeros())
    } else {
        kept - 1023
    }
}

/// `x · 2^by`, exactly, where the result is neither too large nor too small.
#[inline]
fn scaled(x: f64, by: i64) -> f64 {
    // In two steps: 2^by alone may be out of range.
    let half = by / 2;
    x * power_of_two(half) * power_of_two(by - half)
}
