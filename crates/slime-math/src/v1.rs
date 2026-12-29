//! The functions of mathematics, version 1.
//!
//! **A version's results never change,** to the last bit, once something kept rests on them: a world made from a seed is
//! made again from the same functions, years later. From then on, a change that would move a bit makes a version 2 beside
//! this one, which the crate's root then gives, and this one stays for the generators that name it: they call
//! `slime_math::v1::sin`, never `slime_math::sin`. The crate's rotations follow the root's: such a generator makes its
//! own from [`sin_cos`].
//!
//! Each function takes an `f32` or an `f64` and gives the same type. The error is counted in *units in the last place*,
//! the distance between two neighbouring numbers of that type: half a unit is the least that rounding leaves. It is within
//! 0.501 for an `f32` and 0.85 for an `f64`, unless the function says otherwise: no case tried has passed it, among them every `f32`
//! for the functions of one number, and tens of millions of angles in `f64`. What is not a number gives what is not one,
//! whose bits are not promised: processors differ there.

mod arcs;
mod double;
mod exponentials;
mod plain;
#[expect(
    clippy::approx_constant,
    reason = "a table is written whole by its script, constants of the standard library's or not"
)]
#[rustfmt::skip]
mod tables;
mod trigonometry;

mod sealed {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// The types that the functions take: `f32` and `f64`, no other.
///
/// Its methods are the functions of this module, which are what to call.
pub trait Number: Copy + sealed::Sealed {
    #[doc(hidden)]
    fn sin(x: Self) -> Self;
    #[doc(hidden)]
    fn cos(x: Self) -> Self;
    #[doc(hidden)]
    fn sin_cos(x: Self) -> (Self, Self);
    #[doc(hidden)]
    fn tan(x: Self) -> Self;
    #[doc(hidden)]
    fn asin(x: Self) -> Self;
    #[doc(hidden)]
    fn acos(x: Self) -> Self;
    #[doc(hidden)]
    fn atan(x: Self) -> Self;
    #[doc(hidden)]
    fn atan2(y: Self, x: Self) -> Self;
    #[doc(hidden)]
    fn exp(x: Self) -> Self;
    #[doc(hidden)]
    fn exp2(x: Self) -> Self;
    #[doc(hidden)]
    fn ln(x: Self) -> Self;
    #[doc(hidden)]
    fn log2(x: Self) -> Self;
    #[doc(hidden)]
    fn log10(x: Self) -> Self;
    #[doc(hidden)]
    fn pow(x: Self, y: Self) -> Self;
    #[doc(hidden)]
    fn hypot(x: Self, y: Self) -> Self;
    #[doc(hidden)]
    fn powi(x: Self, n: i32) -> Self;
}

impl Number for f32 {
    #[inline]
    fn sin(x: Self) -> Self {
        trigonometry::sin_f32(x)
    }

    #[inline]
    fn cos(x: Self) -> Self {
        trigonometry::cos_f32(x)
    }

    #[inline]
    fn sin_cos(x: Self) -> (Self, Self) {
        trigonometry::sin_cos_f32(x)
    }

    #[inline]
    fn tan(x: Self) -> Self {
        trigonometry::tan_f32(x)
    }

    #[inline]
    fn asin(x: Self) -> Self {
        arcs::asin_f32(x)
    }

    #[inline]
    fn acos(x: Self) -> Self {
        arcs::acos_f32(x)
    }

    #[inline]
    fn atan(x: Self) -> Self {
        arcs::atan_f32(x)
    }

    #[inline]
    fn atan2(y: Self, x: Self) -> Self {
        arcs::atan2_f32(y, x)
    }

    #[inline]
    fn exp(x: Self) -> Self {
        exponentials::exp_f32(x)
    }

    #[inline]
    fn exp2(x: Self) -> Self {
        exponentials::exp2_f32(x)
    }

    #[inline]
    fn ln(x: Self) -> Self {
        exponentials::ln_f32(x)
    }

    #[inline]
    fn log2(x: Self) -> Self {
        exponentials::log2_f32(x)
    }

    #[inline]
    fn log10(x: Self) -> Self {
        exponentials::log10_f32(x)
    }

    #[inline]
    fn pow(x: Self, y: Self) -> Self {
        exponentials::pow_f32(x, y)
    }

    #[inline]
    fn hypot(x: Self, y: Self) -> Self {
        plain::hypot_f32(x, y)
    }

    #[inline]
    fn powi(x: Self, n: i32) -> Self {
        plain::powi_f32(x, n)
    }
}

impl Number for f64 {
    #[inline]
    fn sin(x: Self) -> Self {
        trigonometry::sin(x)
    }

    #[inline]
    fn cos(x: Self) -> Self {
        trigonometry::cos(x)
    }

    #[inline]
    fn sin_cos(x: Self) -> (Self, Self) {
        trigonometry::sin_cos(x)
    }

    #[inline]
    fn tan(x: Self) -> Self {
        trigonometry::tan(x)
    }

    #[inline]
    fn asin(x: Self) -> Self {
        arcs::asin(x)
    }

    #[inline]
    fn acos(x: Self) -> Self {
        arcs::acos(x)
    }

    #[inline]
    fn atan(x: Self) -> Self {
        arcs::atan(x)
    }

    #[inline]
    fn atan2(y: Self, x: Self) -> Self {
        arcs::atan2(y, x)
    }

    #[inline]
    fn exp(x: Self) -> Self {
        exponentials::exp(x)
    }

    #[inline]
    fn exp2(x: Self) -> Self {
        exponentials::exp2(x)
    }

    #[inline]
    fn ln(x: Self) -> Self {
        exponentials::ln(x)
    }

    #[inline]
    fn log2(x: Self) -> Self {
        exponentials::log2(x)
    }

    #[inline]
    fn log10(x: Self) -> Self {
        exponentials::log10(x)
    }

    #[inline]
    fn pow(x: Self, y: Self) -> Self {
        exponentials::pow(x, y)
    }

    #[inline]
    fn hypot(x: Self, y: Self) -> Self {
        plain::hypot(x, y)
    }

    #[inline]
    fn powi(x: Self, n: i32) -> Self {
        plain::powi(x, n)
    }
}

/// The sine of an angle in radians, however large; not a number for an infinite one.
#[inline]
#[must_use]
pub fn sin<T: Number>(x: T) -> T {
    T::sin(x)
}

/// The cosine of an angle in radians, however large; not a number for an infinite one.
#[inline]
#[must_use]
pub fn cos<T: Number>(x: T) -> T {
    T::cos(x)
}

/// The sine and the cosine of an angle, the same bits as [`sin`] and [`cos`], for less than the two.
#[inline]
#[must_use]
pub fn sin_cos<T: Number>(x: T) -> (T, T) {
    T::sin_cos(x)
}

/// The tangent of an angle in radians, however large; not a number for an infinite one. Within 1.25 units in the last place for an
/// `f64`.
#[inline]
#[must_use]
pub fn tan<T: Number>(x: T) -> T {
    T::tan(x)
}

/// The angle from −π/2 to π/2 whose sine is `x`; not a number past 1, signs aside.
#[inline]
#[must_use]
pub fn asin<T: Number>(x: T) -> T {
    T::asin(x)
}

/// The angle from 0 to π whose cosine is `x`; not a number past 1, signs aside.
#[inline]
#[must_use]
pub fn acos<T: Number>(x: T) -> T {
    T::acos(x)
}

/// The angle from −π/2 to π/2 whose tangent is `x`.
#[inline]
#[must_use]
pub fn atan<T: Number>(x: T) -> T {
    T::atan(x)
}

/// The angle from −π to π of the point (`x`, `y`), from the axis x towards the axis y. The origin gives 0 or π, by the
/// signs of its zeros, as the standard IEEE 754 sets it.
#[inline]
#[must_use]
pub fn atan2<T: Number>(y: T, x: T) -> T {
    T::atan2(y, x)
}

/// *e* to the power `x`.
#[inline]
#[must_use]
pub fn exp<T: Number>(x: T) -> T {
    T::exp(x)
}

/// 2 to the power `x`, exact for a whole `x`.
#[inline]
#[must_use]
pub fn exp2<T: Number>(x: T) -> T {
    T::exp2(x)
}

/// The natural logarithm: minus infinity for 0, not a number below.
#[inline]
#[must_use]
pub fn ln<T: Number>(x: T) -> T {
    T::ln(x)
}

/// The logarithm in base 2, exact for a power of 2: minus infinity for 0, not a number below.
#[inline]
#[must_use]
pub fn log2<T: Number>(x: T) -> T {
    T::log2(x)
}

/// The logarithm in base 10, exact for a power of 10 that the type holds exactly: minus infinity for 0, not a number
/// below.
#[inline]
#[must_use]
pub fn log10<T: Number>(x: T) -> T {
    T::log10(x)
}

/// `x` to the power `y`. A number below zero has whole powers alone, and the special cases are those of the standard
/// IEEE 754: anything to the power 0 is 1.
#[inline]
#[must_use]
pub fn pow<T: Number>(x: T, y: T) -> T {
    T::pow(x, y)
}

/// The length of the vector (`x`, `y`), √(x² + y²), without a square too large or too small for the type.
#[inline]
#[must_use]
pub fn hypot<T: Number>(x: T, y: T) -> T {
    T::hypot(x, y)
}

/// `x` to a whole power, by products alone: faster than [`pow`] for a small one, and exact where every product is.
/// 1 for the power 0.
///
/// The products are made in `f64`, whose error grows with the power: within `n` units in the last place of an `f64`, past which
/// [`pow`] is nearer. A power below zero is the inverse of the power above, and so 0 where that one is out of range, though
/// [`pow`] may still give one of the smallest numbers.
#[inline]
#[must_use]
pub fn powi<T: Number>(x: T, n: i32) -> T {
    T::powi(x, n)
}
