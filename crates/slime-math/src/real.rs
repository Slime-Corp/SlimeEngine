//! What the vectors, rotations and matrices ask of their coordinates.

use std::fmt::{self, Debug, Display};
use std::iter::Sum;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::lanes::Lanes;
use crate::v1::Number;

/// The type of a coordinate: `f32` or `f64`, no other.
///
/// Its methods give the same bits on every system, those of the standard library that do and, for the others, the crate's own.
pub trait Real:
    Number
    + Lanes
    + PartialEq
    + PartialOrd
    + Default
    + Debug
    + Display
    + Neg<Output = Self>
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
    + Sum
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// −1.
    const NEG_ONE: Self;
    /// 1/2.
    const HALF: Self;
    /// 2.
    const TWO: Self;
    /// π.
    const PI: Self;
    /// Infinity.
    const INFINITY: Self;
    /// Minus infinity.
    const NEG_INFINITY: Self;
    /// The distance from 1 to the next number.
    const EPSILON: Self;
    /// The smallest number above zero with all its digits.
    const MIN_POSITIVE: Self;
    /// How far from 1 the squared length of a vector *of length one* may be: what a few roundings in `f32` leave, in `f64` too, whose
    /// rotations and directions are often `f32` ones made wider.
    const UNIT_TOLERANCE: Self;

    /// The number without its sign.
    #[must_use]
    fn abs(self) -> Self;
    /// `self · factor + term`, rounded once.
    #[must_use]
    fn mul_add(self, factor: Self, term: Self) -> Self;
    /// The square root.
    #[must_use]
    fn sqrt(self) -> Self;
    /// The largest whole number that is not above.
    #[must_use]
    fn floor(self) -> Self;
    /// The smallest whole number that is not below.
    #[must_use]
    fn ceil(self) -> Self;
    /// The nearest whole number, away from zero when two are as near.
    #[must_use]
    fn round(self) -> Self;
    /// The whole number without what follows the point.
    #[must_use]
    fn trunc(self) -> Self;
    /// 1 or −1, by the sign, a zero's too.
    #[must_use]
    fn signum(self) -> Self;
    /// Whether it is neither infinite nor not a number.
    #[must_use]
    fn is_finite(self) -> bool;

    /// The smaller of the two: `other` when they are equal, and the one that is a number when the other is not.
    /// `f32::min` leaves open which of 0 and −0 it gives, and processors differ.
    #[must_use]
    #[inline]
    #[expect(clippy::eq_op, reason = "a number that is not one differs from itself")]
    fn min(self, other: Self) -> Self {
        if self < other || other != other {
            self
        } else {
            other
        }
    }

    /// The larger of the two, as [`min`](Self::min) gives the smaller.
    #[must_use]
    #[inline]
    #[expect(clippy::eq_op, reason = "a number that is not one differs from itself")]
    fn max(self, other: Self) -> Self {
        if self > other || other != other {
            self
        } else {
            other
        }
    }
}

macro_rules! real {
    ($number:ident, $unit_tolerance:literal) => {
        impl Real for $number {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const NEG_ONE: Self = -1.0;
            const HALF: Self = 0.5;
            const TWO: Self = 2.0;
            const PI: Self = std::$number::consts::PI;
            const INFINITY: Self = Self::INFINITY;
            const NEG_INFINITY: Self = Self::NEG_INFINITY;
            const EPSILON: Self = Self::EPSILON;
            const MIN_POSITIVE: Self = Self::MIN_POSITIVE;
            const UNIT_TOLERANCE: Self = $unit_tolerance;

            #[inline]
            fn abs(self) -> Self {
                self.abs()
            }
            #[inline]
            fn mul_add(self, factor: Self, term: Self) -> Self {
                self.mul_add(factor, term)
            }
            #[inline]
            fn sqrt(self) -> Self {
                self.sqrt()
            }
            #[inline]
            fn floor(self) -> Self {
                self.floor()
            }
            #[inline]
            fn ceil(self) -> Self {
                self.ceil()
            }
            #[inline]
            fn round(self) -> Self {
                self.round()
            }
            #[inline]
            fn trunc(self) -> Self {
                self.trunc()
            }
            #[inline]
            fn signum(self) -> Self {
                self.signum()
            }
            #[inline]
            fn is_finite(self) -> bool {
                self.is_finite()
            }
        }
    };
}

real!(f32, 2e-4);
real!(f64, 2e-4);

/// Writes coordinates, or columns, as `[1, 2, 3]`, each with the precision and the width asked.
pub(crate) fn write_list(
    items: &[impl Display],
    formatter: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    formatter.write_str("[")?;
    for (rank, item) in items.iter().enumerate() {
        if rank > 0 {
            formatter.write_str(", ")?;
        }
        item.fmt(formatter)?;
    }
    formatter.write_str("]")
}
