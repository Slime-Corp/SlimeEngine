//! Vectors of two, three and four coordinates.

use std::fmt::{self, Display};
use std::iter::Sum;
use std::ops::{
    Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Not, Sub, SubAssign,
};

use crate::real::{Real, write_list};
use crate::{atan2, sin_cos};

/// What a comparison of two vectors gives: an answer for each coordinate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mask<const N: usize>(pub [bool; N]);

impl<const N: usize> Mask<N> {
    /// Whether every coordinate's answer is yes.
    #[inline]
    #[must_use]
    pub fn all(self) -> bool {
        self.0 == [true; N]
    }

    /// Whether one coordinate's answer at least is yes.
    #[inline]
    #[must_use]
    pub fn any(self) -> bool {
        self.0 != [false; N]
    }
}

impl<const N: usize> Not for Mask<N> {
    type Output = Self;

    #[inline]
    fn not(self) -> Self {
        Self(self.0.map(|yes| !yes))
    }
}

/// Whether the square of a length is one that the type holds with all its digits: a smaller one has lost some, and a larger one is
/// infinite.
#[inline]
fn holds_its_digits<T: Real>(squared: T) -> bool {
    squared >= T::MIN_POSITIVE && squared.is_finite()
}

/// Writes a vector's type, with all that does not depend on how many coordinates it has: its axes and their ranks, then
/// those after the first again, for what adds them up.
macro_rules! vector {
    ($vector:ident, $count:literal, $what:literal, $($axis:ident $rank:tt),+; x $($next:ident)+) => {
        #[doc = $what]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        #[repr(C)]
        pub struct $vector<T> {
            $(
                #[doc = concat!("The coordinate ", stringify!($axis), ".")]
                pub $axis: T,
            )+
        }

        impl<T: Real> $vector<T> {
            /// Every coordinate 0.
            pub const ZERO: Self = Self::splat(T::ZERO);
            /// Every coordinate 1.
            pub const ONE: Self = Self::splat(T::ONE);
            /// Every coordinate −1.
            pub const NEG_ONE: Self = Self::splat(T::NEG_ONE);
            /// Every coordinate infinite.
            pub const INFINITY: Self = Self::splat(T::INFINITY);
            /// Every coordinate minus infinity.
            pub const NEG_INFINITY: Self = Self::splat(T::NEG_INFINITY);

            /// The vector of these coordinates.
            #[inline]
            #[must_use]
            pub const fn new($($axis: T),+) -> Self {
                Self { $($axis),+ }
            }

            /// The vector whose every coordinate is `value`.
            #[inline]
            #[must_use]
            pub const fn splat(value: T) -> Self {
                Self { $($axis: value),+ }
            }

            /// The vector of the coordinates of an array, in order.
            #[inline]
            #[must_use]
            pub const fn from_array(array: [T; $count]) -> Self {
                Self { $($axis: array[$rank]),+ }
            }

            /// The coordinates, in order.
            #[inline]
            #[must_use]
            pub const fn to_array(self) -> [T; $count] {
                [$(self.$axis),+]
            }

            /// The vector of the first values of a slice.
            ///
            /// # Panics
            ///
            /// If the slice holds fewer values than the vector has coordinates.
            #[inline]
            #[must_use]
            pub fn from_slice(slice: &[T]) -> Self {
                Self { $($axis: slice[$rank]),+ }
            }

            /// The vector of what a function gives for each coordinate.
            #[inline]
            #[must_use]
            pub fn map<U>(self, function: impl Fn(T) -> U) -> $vector<U> {
                $vector { $($axis: function(self.$axis)),+ }
            }

            /// The sum of the coordinates.
            #[inline]
            #[must_use]
            pub fn element_sum(self) -> T {
                self.x $(+ self.$next)+
            }

            /// The smallest coordinate.
            #[inline]
            #[must_use]
            pub fn min_element(self) -> T {
                self.x$(.min(self.$next))+
            }

            /// The largest coordinate.
            #[inline]
            #[must_use]
            pub fn max_element(self) -> T {
                self.x$(.max(self.$next))+
            }

            /// The rank of the largest coordinate, the first of those that are equal.
            #[inline]
            #[must_use]
            pub fn max_position(self) -> usize {
                let mut position = 0;
                $(
                    if self.$axis > self[position] {
                        position = $rank;
                    }
                )+
                position
            }

            /// The sum of the products of the coordinates: the cosine of the angle between two vectors of length one. The products after
            /// the first are not rounded before their sum: two vectors square to each other may give a little more or less than 0.
            #[inline]
            #[must_use]
            pub fn dot(self, other: Self) -> T {
                let sum = self.x * other.x;
                $(let sum = self.$next.mul_add(other.$next, sum);)+
                sum
            }

            /// The length.
            #[inline]
            #[must_use]
            pub fn length(self) -> T {
                self.length_squared().sqrt()
            }

            /// The square of the length, for less than the length.
            #[inline]
            #[must_use]
            pub fn length_squared(self) -> T {
                self.dot(self)
            }

            /// How far two points are from each other.
            #[inline]
            #[must_use]
            pub fn distance(self, other: Self) -> T {
                (self - other).length()
            }

            /// The square of the distance, for less than the distance.
            #[inline]
            #[must_use]
            pub fn distance_squared(self, other: Self) -> T {
                (self - other).length_squared()
            }

            /// The vector of length one in the same direction.
            ///
            /// The vector must have one: a debug build stops where [`try_normalize`](Self::try_normalize) gives nothing.
            #[inline]
            #[must_use]
            #[track_caller]
            pub fn normalize(self) -> Self {
                let squared = self.length_squared();
                debug_assert!(holds_its_digits(squared), "no direction: {self:?}");
                self * (T::ONE / squared.sqrt())
            }

            /// The vector of length one in the same direction, or nothing if there is none or if it would not be exact: where the
            /// square of the length is zero, infinite, not a number, or so small that the type holds it with fewer digits.
            #[inline]
            #[must_use]
            pub fn try_normalize(self) -> Option<Self> {
                let squared = self.length_squared();
                holds_its_digits(squared).then(|| self * (T::ONE / squared.sqrt()))
            }

            /// The vector of length one in the same direction, and the length, of any finite vector; one of zeros has neither, and
            /// is given back with 0.
            #[inline]
            pub(crate) fn direction_and_length(self) -> (Self, T) {
                let squared = self.length_squared();
                if holds_its_digits(squared) {
                    let length = squared.sqrt();
                    return (self * (T::ONE / length), length);
                }
                // The square is out of range, not the vector: brought near 1 first, by its largest coordinate.
                let largest = self.abs().max_element();
                if largest == T::ZERO {
                    return (self, largest);
                }
                let near = self / largest;
                let length = near.length();
                (near * (T::ONE / length), length * largest)
            }

            /// The vector of length one in the same direction, or `otherwise` where [`try_normalize`](Self::try_normalize)
            /// gives nothing.
            #[inline]
            #[must_use]
            pub fn normalize_or(self, otherwise: Self) -> Self {
                self.try_normalize().unwrap_or(otherwise)
            }

            /// The vector of length one in the same direction, or zero where [`try_normalize`](Self::try_normalize) gives
            /// nothing.
            #[inline]
            #[must_use]
            pub fn normalize_or_zero(self) -> Self {
                self.normalize_or(Self::ZERO)
            }

            /// Whether the length is one, but for what a few roundings leave.
            #[inline]
            #[must_use]
            pub fn is_normalized(self) -> bool {
                (self.length_squared() - T::ONE).abs() <= T::UNIT_TOLERANCE
            }

            /// The vector itself, or shortened to `most`, which is not below zero, if it is longer.
            #[inline]
            #[must_use]
            #[track_caller]
            pub fn clamp_length_max(self, most: T) -> Self {
                debug_assert!(most >= T::ZERO, "not a length: {most:?}");
                let (direction, length) = self.direction_and_length();
                if length > most { direction * most } else { self }
            }

            /// Whether every coordinate is finite.
            #[inline]
            #[must_use]
            pub fn is_finite(self) -> bool {
                true $(&& self.$axis.is_finite())+
            }

            /// Each coordinate without its sign.
            #[inline]
            #[must_use]
            pub fn abs(self) -> Self {
                self.map(T::abs)
            }

            /// 1 or −1 for each coordinate, by its sign.
            #[inline]
            #[must_use]
            pub fn signum(self) -> Self {
                self.map(T::signum)
            }

            /// Each coordinate brought down to a whole number.
            #[inline]
            #[must_use]
            pub fn floor(self) -> Self {
                self.map(T::floor)
            }

            /// Each coordinate brought up to a whole number.
            #[inline]
            #[must_use]
            pub fn ceil(self) -> Self {
                self.map(T::ceil)
            }

            /// Each coordinate brought to the nearest whole number.
            #[inline]
            #[must_use]
            pub fn round(self) -> Self {
                self.map(T::round)
            }

            /// What follows the point in each coordinate, with its sign.
            #[inline]
            #[must_use]
            pub fn fract(self) -> Self {
                self.map(|value| value - value.trunc())
            }

            /// The smaller of the two for each coordinate, as [`Real::min`] chooses it.
            #[inline]
            #[must_use]
            pub fn min(self, other: Self) -> Self {
                Self { $($axis: self.$axis.min(other.$axis)),+ }
            }

            /// The larger of the two for each coordinate, as [`Real::max`] chooses it.
            #[inline]
            #[must_use]
            pub fn max(self, other: Self) -> Self {
                Self { $($axis: self.$axis.max(other.$axis)),+ }
            }

            /// Each coordinate brought between those of `least` and `most`, the first of which must not be above the second.
            #[inline]
            #[must_use]
            #[track_caller]
            pub fn clamp(self, least: Self, most: Self) -> Self {
                debug_assert!(least.cmple(most).all(), "no range from {least:?} to {most:?}");
                self.max(least).min(most)
            }

            /// The point at the share `share` of the way to `other`: `self` at 0 and `other` at 1, exactly but for the sign
            /// of a zero, and past them outside.
            #[inline]
            #[must_use]
            pub fn lerp(self, other: Self, share: T) -> Self {
                self * (T::ONE - share) + other * share
            }

            /// Whether no coordinate is farther from the other's than `most`.
            #[inline]
            #[must_use]
            pub fn abs_diff_eq(self, other: Self, most: T) -> bool {
                (self - other).abs().cmple(Self::splat(most)).all()
            }

            /// Whether each coordinate is below the other's.
            #[inline]
            #[must_use]
            pub fn cmplt(self, other: Self) -> Mask<$count> {
                Mask([$(self.$axis < other.$axis),+])
            }

            /// Whether each coordinate is not above the other's.
            #[inline]
            #[must_use]
            pub fn cmple(self, other: Self) -> Mask<$count> {
                Mask([$(self.$axis <= other.$axis),+])
            }

            /// Whether each coordinate is not below the other's.
            #[inline]
            #[must_use]
            pub fn cmpge(self, other: Self) -> Mask<$count> {
                Mask([$(self.$axis >= other.$axis),+])
            }

            /// The coordinates of `self` where the mask says yes, those of `other` where it says no.
            #[inline]
            #[must_use]
            pub fn select(mask: Mask<$count>, yes: Self, no: Self) -> Self {
                Self { $($axis: if mask.0[$rank] { yes.$axis } else { no.$axis }),+ }
            }
        }

        /// As `[1, 2, 3]`.
        impl<T: Real> Display for $vector<T> {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write_list(&self.to_array(), formatter)
            }
        }

        impl<T: Real> Neg for $vector<T> {
            type Output = Self;

            #[inline]
            fn neg(self) -> Self {
                Self { $($axis: -self.$axis),+ }
            }
        }

        vector!(@operator $vector, Add add AddAssign add_assign, $($axis),+);
        vector!(@operator $vector, Sub sub SubAssign sub_assign, $($axis),+);
        vector!(@operator $vector, Mul mul MulAssign mul_assign, $($axis),+);
        vector!(@operator $vector, Div div DivAssign div_assign, $($axis),+);
        vector!(@number_first $vector, f32);
        vector!(@number_first $vector, f64);

        impl<T: Real> Sum for $vector<T> {
            fn sum<I: Iterator<Item = Self>>(vectors: I) -> Self {
                vectors.fold(Self::ZERO, Add::add)
            }
        }

        impl<'a, T: Real> Sum<&'a Self> for $vector<T> {
            fn sum<I: Iterator<Item = &'a Self>>(vectors: I) -> Self {
                vectors.copied().sum()
            }
        }

        impl<T: Real> From<[T; $count]> for $vector<T> {
            #[inline]
            fn from(array: [T; $count]) -> Self {
                Self::from_array(array)
            }
        }

        impl<T: Real> From<$vector<T>> for [T; $count] {
            #[inline]
            fn from(vector: $vector<T>) -> Self {
                vector.to_array()
            }
        }

        /// The coordinate of a rank, from 0; a panic past the last.
        impl<T> Index<usize> for $vector<T> {
            type Output = T;

            #[inline]
            fn index(&self, rank: usize) -> &T {
                match rank {
                    $($rank => &self.$axis,)+
                    _ => panic!("no coordinate {rank} in a vector of {}", $count),
                }
            }
        }

        impl<T> IndexMut<usize> for $vector<T> {
            #[inline]
            fn index_mut(&mut self, rank: usize) -> &mut T {
                match rank {
                    $($rank => &mut self.$axis,)+
                    _ => panic!("no coordinate {rank} in a vector of {}", $count),
                }
            }
        }
    };

    // An operator between two vectors, coordinate by coordinate, and between a vector and a number.
    (@operator $vector:ident, $operator:ident $method:ident $assign:ident $assign_method:ident, $($axis:ident),+) => {
        impl<T: Real> $operator for $vector<T> {
            type Output = Self;

            #[inline]
            fn $method(self, other: Self) -> Self {
                Self { $($axis: self.$axis.$method(other.$axis)),+ }
            }
        }

        impl<T: Real> $operator<T> for $vector<T> {
            type Output = Self;

            #[inline]
            fn $method(self, number: T) -> Self {
                Self { $($axis: self.$axis.$method(number)),+ }
            }
        }

        impl<T: Real> $assign for $vector<T> {
            #[inline]
            fn $assign_method(&mut self, other: Self) {
                *self = (*self).$method(other);
            }
        }

        impl<T: Real> $assign<T> for $vector<T> {
            #[inline]
            fn $assign_method(&mut self, number: T) {
                *self = (*self).$method(number);
            }
        }
    };

    (@number_first $vector:ident, $number:ident) => {
        impl Mul<$vector<$number>> for $number {
            type Output = $vector<$number>;

            #[inline]
            fn mul(self, vector: $vector<$number>) -> $vector<$number> {
                vector * self
            }
        }
    };
}

vector!(Vector2, 2, "Two coordinates.", x 0, y 1; x y);
vector!(Vector3, 3, "Three coordinates.", x 0, y 1, z 2; x y z);
vector!(Vector4, 4, "Four coordinates.", x 0, y 1, z 2, w 3; x y z w);

impl<T: Real> Vector2<T> {
    /// Along the axis x.
    pub const X: Self = Self::new(T::ONE, T::ZERO);
    /// Along the axis y.
    pub const Y: Self = Self::new(T::ZERO, T::ONE);
    /// Against the axis x.
    pub const NEG_X: Self = Self::new(T::NEG_ONE, T::ZERO);
    /// Against the axis y.
    pub const NEG_Y: Self = Self::new(T::ZERO, T::NEG_ONE);

    /// The vector of length one at this angle from the axis x, towards the axis y.
    #[inline]
    #[must_use]
    pub fn from_angle(angle: T) -> Self {
        let (sine, cosine) = sin_cos(angle);
        Self::new(cosine, sine)
    }

    /// `other` turned by the angle of `self`, a vector of length one as [`from_angle`](Self::from_angle) gives.
    #[inline]
    #[must_use]
    pub fn rotate(self, other: Self) -> Self {
        Self::new(
            self.x * other.x - self.y * other.y,
            self.y * other.x + self.x * other.y,
        )
    }

    /// The vector with a third coordinate.
    #[inline]
    #[must_use]
    pub const fn extend(self, z: T) -> Vector3<T> {
        Vector3::new(self.x, self.y, z)
    }
}

impl<T: Real> Vector3<T> {
    /// Along the axis x.
    pub const X: Self = Self::new(T::ONE, T::ZERO, T::ZERO);
    /// Along the axis y.
    pub const Y: Self = Self::new(T::ZERO, T::ONE, T::ZERO);
    /// Along the axis z.
    pub const Z: Self = Self::new(T::ZERO, T::ZERO, T::ONE);
    /// Against the axis x.
    pub const NEG_X: Self = Self::new(T::NEG_ONE, T::ZERO, T::ZERO);
    /// Against the axis y.
    pub const NEG_Y: Self = Self::new(T::ZERO, T::NEG_ONE, T::ZERO);
    /// Against the axis z.
    pub const NEG_Z: Self = Self::new(T::ZERO, T::ZERO, T::NEG_ONE);

    /// The vector square to both, as long as the area of their parallelogram, on the side of the axis z for x and y.
    #[inline]
    #[must_use]
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// The angle between two vectors of any length but zero, from 0 to π, exact for close directions too.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn angle_between(self, other: Self) -> T {
        debug_assert!(
            self != Self::ZERO && other != Self::ZERO,
            "no direction: {self:?}, {other:?}"
        );
        let (one, two) = (
            self.direction_and_length().0,
            other.direction_and_length().0,
        );
        atan2(one.cross(two).length(), one.dot(two))
    }

    /// A vector square to this one, which is not zero. Its length may be any but zero.
    #[inline]
    #[must_use]
    pub fn any_orthogonal_vector(self) -> Self {
        // Crossed with the axis, x or y, that it is farther from.
        if self.x.abs() > self.y.abs() {
            Self::new(-self.z, T::ZERO, self.x)
        } else {
            Self::new(T::ZERO, self.z, -self.y)
        }
    }

    /// A vector of length one square to this one, of length one too.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn any_orthonormal_vector(self) -> Self {
        self.any_orthonormal_pair().1
    }

    /// Two vectors of length one that make, with this one of length one, three axes square to each other: `self` is the first
    /// crossed with the second. By the method of Duff and others, "Building an Orthonormal Basis, Revisited", 2017.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn any_orthonormal_pair(self) -> (Self, Self) {
        debug_assert!(self.is_normalized(), "not of length one: {self:?}");
        let sign = self.z.signum();
        let a = T::NEG_ONE / (sign + self.z);
        let b = self.x * self.y * a;
        (
            Self::new(
                T::ONE + sign * self.x * self.x * a,
                sign * b,
                -sign * self.x,
            ),
            Self::new(b, sign + self.y * self.y * a, -self.y),
        )
    }

    /// This vector by a number, plus another vector, each coordinate rounded once.
    #[inline]
    pub(crate) fn times_plus(self, factor: T, term: Self) -> Self {
        Self::new(
            self.x.mul_add(factor, term.x),
            self.y.mul_add(factor, term.y),
            self.z.mul_add(factor, term.z),
        )
    }

    /// The vector with a fourth coordinate.
    #[inline]
    #[must_use]
    pub const fn extend(self, w: T) -> Vector4<T> {
        Vector4::new(self.x, self.y, self.z, w)
    }

    /// The vector without its third coordinate.
    #[inline]
    #[must_use]
    pub const fn truncate(self) -> Vector2<T> {
        Vector2::new(self.x, self.y)
    }
}

impl<T: Real> Vector4<T> {
    /// Along the axis x.
    pub const X: Self = Self::new(T::ONE, T::ZERO, T::ZERO, T::ZERO);
    /// Along the axis y.
    pub const Y: Self = Self::new(T::ZERO, T::ONE, T::ZERO, T::ZERO);
    /// Along the axis z.
    pub const Z: Self = Self::new(T::ZERO, T::ZERO, T::ONE, T::ZERO);
    /// Along the axis w.
    pub const W: Self = Self::new(T::ZERO, T::ZERO, T::ZERO, T::ONE);

    /// This vector by a number, plus another vector, each coordinate rounded once.
    #[inline]
    pub(crate) fn times_plus(self, factor: T, term: Self) -> Self {
        Self::new(
            self.x.mul_add(factor, term.x),
            self.y.mul_add(factor, term.y),
            self.z.mul_add(factor, term.z),
            self.w.mul_add(factor, term.w),
        )
    }

    /// The vector without its fourth coordinate.
    #[inline]
    #[must_use]
    pub const fn truncate(self) -> Vector3<T> {
        Vector3::new(self.x, self.y, self.z)
    }
}

macro_rules! converted {
    ($($vector:ident $to_f64:ident $to_f32:ident),+) => {
        $(
            impl $vector<f32> {
                /// The same vector in `f64`, exactly.
                #[inline]
                #[must_use]
                pub fn $to_f64(self) -> $vector<f64> {
                    self.map(f64::from)
                }
            }

            impl $vector<f64> {
                /// The nearest vector in `f32`.
                #[inline]
                #[must_use]
                pub fn $to_f32(self) -> $vector<f32> {
                    self.map(|value| value as f32)
                }
            }
        )+
    };
}

converted!(Vector2 as_dvec2 as_vec2, Vector3 as_dvec3 as_vec3, Vector4 as_dvec4 as_vec4);
