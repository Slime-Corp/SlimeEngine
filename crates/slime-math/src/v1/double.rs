//! Numbers held in two doubles, where one does not keep enough digits.

/// The number `high + low`, `low` being too small to change `high` when the two are added.
#[derive(Clone, Copy, Debug)]
pub(super) struct Double {
    pub(super) high: f64,
    pub(super) low: f64,
}

impl From<(f64, f64)> for Double {
    fn from((high, low): (f64, f64)) -> Self {
        Self { high, low }
    }
}

impl From<f64> for Double {
    fn from(high: f64) -> Self {
        Self { high, low: 0.0 }
    }
}

impl Double {
    /// `a + b`, exactly.
    #[inline]
    pub(super) fn sum(a: f64, b: f64) -> Self {
        let high = a + b;
        let of_b = high - a;
        let low = (a - (high - of_b)) + (b - of_b);
        Self { high, low }
    }

    /// `a + b`, exactly, where `a` is zero or at least as large as `b`, signs aside.
    #[inline]
    pub(super) fn sum_of_ordered(a: f64, b: f64) -> Self {
        let high = a + b;
        Self {
            high,
            low: b - (high - a),
        }
    }

    /// `a · b`, exactly, where neither is above 2⁹⁹⁰ and the product is above 2⁻⁹⁶⁰, or zero.
    #[inline]
    pub(super) fn product(a: f64, b: f64) -> Self {
        let high = a * b;
        let (a_high, a_low) = halves(a);
        let (b_high, b_low) = halves(b);
        let low = a_low * b_low - (((high - a_high * b_high) - a_low * b_high) - a_high * b_low);
        Self { high, low }
    }

    /// The product by `other`, exact to some 2⁻¹⁰⁰ of itself, in [`product`](Self::product)'s range.
    #[inline]
    pub(super) fn times(self, other: Self) -> Self {
        let product = Self::product(self.high, other.high);
        let low = product.low + (self.high * other.low + self.low * other.high);
        Self::sum_of_ordered(product.high, low)
    }

    /// The square root of a number above zero, exact to some 2⁻¹⁰⁰ of itself, where it is above 2⁻⁹⁶⁰.
    #[inline]
    pub(super) fn root(self) -> Self {
        let root = self.high.sqrt();
        let again = Self::product(root, root);
        let rest = ((self.high - again.high) - again.low) + self.low;
        Self::sum_of_ordered(root, rest / (2.0 * root))
    }

    /// The nearest double.
    #[inline]
    pub(super) fn round(self) -> f64 {
        self.high + self.low
    }
}

impl std::ops::Neg for Double {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            high: -self.high,
            low: -self.low,
        }
    }
}

/// `a` as a sum of two numbers of 26 bits, whose products are exact.
#[inline]
pub(super) fn halves(a: f64) -> (f64, f64) {
    const SPLITTER: f64 = ((1_u64 << 27) + 1) as f64;
    let shifted = a * SPLITTER;
    let high = shifted - (shifted - a);
    (high, a - high)
}

/// The sum of `coefficients[n] · xⁿ`.
#[inline]
pub(super) fn polynomial<const N: usize>(coefficients: &[f64; N], x: f64) -> f64 {
    let mut sum = coefficients[N - 1];
    for &coefficient in coefficients[..N - 1].iter().rev() {
        sum = sum * x + coefficient;
    }
    sum
}

/// `x` to the nearest whole number, as a double and as an integer, where it is below 2⁵⁰, signs aside.
#[inline]
pub(super) fn nearest_whole(x: f64) -> (f64, i64) {
    // Added to this, a number loses its bits after the point, and the sum's lowest bits are the whole number.
    const SHIFT: f64 = 1.5 * (1_u64 << 52) as f64;
    let shifted = x + SHIFT;
    let whole = (shifted.to_bits() as i64).wrapping_sub(SHIFT.to_bits() as i64);
    (shifted - SHIFT, whole)
}

/// 2^by, from 2⁻¹⁰²² to 2¹⁰²³.
#[inline]
pub(super) fn power_of_two(by: i64) -> f64 {
    f64::from_bits(((by + 1023) as u64) << 52)
}

/// Every bit 1 for a number below zero, −0 among them, and every bit 0 for another.
///
/// Such a mask, in [`only_if`] and [`opposite_if`], chooses without a branch, which a processor would guess wrong one time in two. The
/// compiler makes a branch of an `if` between numbers, and of a mask made from a `bool`.
#[inline]
pub(super) fn below_zero(x: f64) -> u64 {
    (x.to_bits() as i64 >> 63) as u64
}

/// `x` where the mask is 1, and 0 where it is 0.
#[inline]
pub(super) fn only_if(mask: u64, x: f64) -> f64 {
    f64::from_bits(x.to_bits() & mask)
}

/// The opposite of `x` where the mask is 1, and `x` where it is 0.
#[inline]
pub(super) fn opposite_if(mask: u64, x: f64) -> f64 {
    f64::from_bits(x.to_bits() ^ (mask & 1 << 63))
}
