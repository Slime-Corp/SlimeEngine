//! Four numbers computed at once, by the processor's vector instructions where the crate is built for them, one after the other
//! elsewhere. Both give the same bits: each instruction does to every number what plain arithmetic does to one.
//!
//! The crate's only `unsafe` code is here, for the matrices and the rotations. The compiler finds these instructions by itself in a small
//! function, and loses them once it is inlined in a large one, as the renderer's: `docs/measurements.md` has the figures.

use crate::real::Real;

/// What a [`Real`] has besides what its documentation shows: the four of it that are computed at once.
pub trait Lanes: Sized {
    /// Four numbers of this type. Not for a crate's users: which type it is depends on the processor that the build is for.
    #[doc(hidden)]
    type Four: Four<Self>;
}

/// Four numbers, on each of which an operation does the same.
pub trait Four<T>: Copy {
    /// These numbers, in this order.
    fn new(numbers: [T; 4]) -> Self;
    /// The numbers, in their order.
    fn to_array(self) -> [T; 4];
    /// Four times one number.
    fn splat(number: T) -> Self;
    /// `self + other`.
    fn plus(self, other: Self) -> Self;
    /// `self · other`.
    fn times(self, other: Self) -> Self;
    /// `self · factor + term`, rounded once.
    fn times_plus(self, factor: Self, term: Self) -> Self;
    /// The opposites where `signs` is −0, the same numbers where it is 0.
    fn flipped_by(self, signs: Self) -> Self;
    /// The second number, the first, the fourth, the third.
    fn pairs_swapped(self) -> Self;
    /// The third number, the fourth, the first, the second.
    fn halves_swapped(self) -> Self;
}

/// One number after the other.
impl<T: Real> Four<T> for [T; 4] {
    #[inline]
    fn new(numbers: [T; 4]) -> Self {
        numbers
    }
    #[inline]
    fn to_array(self) -> [T; 4] {
        self
    }
    #[inline]
    fn splat(number: T) -> Self {
        [number; 4]
    }
    #[inline]
    fn plus(self, other: Self) -> Self {
        [
            self[0] + other[0],
            self[1] + other[1],
            self[2] + other[2],
            self[3] + other[3],
        ]
    }
    #[inline]
    fn times(self, other: Self) -> Self {
        [
            self[0] * other[0],
            self[1] * other[1],
            self[2] * other[2],
            self[3] * other[3],
        ]
    }
    #[inline]
    fn times_plus(self, factor: Self, term: Self) -> Self {
        [
            self[0].mul_add(factor[0], term[0]),
            self[1].mul_add(factor[1], term[1]),
            self[2].mul_add(factor[2], term[2]),
            self[3].mul_add(factor[3], term[3]),
        ]
    }
    #[inline]
    fn flipped_by(self, signs: Self) -> Self {
        [
            self[0] * signs[0].signum(),
            self[1] * signs[1].signum(),
            self[2] * signs[2].signum(),
            self[3] * signs[3].signum(),
        ]
    }
    #[inline]
    fn pairs_swapped(self) -> Self {
        [self[1], self[0], self[3], self[2]]
    }
    #[inline]
    fn halves_swapped(self) -> Self {
        [self[2], self[3], self[0], self[1]]
    }
}

// The oldest processor supported (docs/rules/engine/tiers.md) has them all, and the workspace is built for it.
#[cfg(all(
    target_arch = "x86_64",
    target_feature = "avx2",
    target_feature = "fma"
))]
mod instructions {
    use std::arch::x86_64 as x86;

    use super::{Four, Lanes};

    /// The four numbers held in one register, each operation one instruction.
    macro_rules! four {
        (
            $number:ident in $register:ident,
            $splat:ident, $add:ident, $multiply:ident, $multiply_add:ident, $flip:ident,
            $swap:ident by $pairs:literal and $halves:literal
        ) => {
            impl Lanes for $number {
                type Four = x86::$register;
            }

            #[expect(
                unsafe_code,
                reason = "vector instructions are unsafe to call, and without them the renderer works up to a fifth longer"
            )]
            impl Four<$number> for x86::$register {
                #[inline]
                fn new(numbers: [$number; 4]) -> Self {
                    // SAFETY: both are four numbers of this type side by side, and any bits make one.
                    unsafe { std::mem::transmute::<[$number; 4], Self>(numbers) }
                }
                #[inline]
                fn to_array(self) -> [$number; 4] {
                    // SAFETY: both are four numbers of this type side by side, and any bits make one.
                    unsafe { std::mem::transmute::<Self, [$number; 4]>(self) }
                }
                #[inline]
                fn splat(number: $number) -> Self {
                    // SAFETY: this module is compiled only for processors that have the instruction.
                    unsafe { x86::$splat(number) }
                }
                #[inline]
                fn plus(self, other: Self) -> Self {
                    // SAFETY: as in `splat`.
                    unsafe { x86::$add(self, other) }
                }
                #[inline]
                fn times(self, other: Self) -> Self {
                    // SAFETY: as in `splat`.
                    unsafe { x86::$multiply(self, other) }
                }
                #[inline]
                fn times_plus(self, factor: Self, term: Self) -> Self {
                    // SAFETY: as in `splat`.
                    unsafe { x86::$multiply_add(self, factor, term) }
                }
                #[inline]
                fn flipped_by(self, signs: Self) -> Self {
                    // SAFETY: as in `splat`.
                    unsafe { x86::$flip(self, signs) }
                }
                #[inline]
                fn pairs_swapped(self) -> Self {
                    // SAFETY: as in `splat`.
                    unsafe { x86::$swap::<$pairs>(self) }
                }
                #[inline]
                fn halves_swapped(self) -> Self {
                    // SAFETY: as in `splat`.
                    unsafe { x86::$swap::<$halves>(self) }
                }
            }
        };
    }

    four!(
        f32 in __m128,
        _mm_set1_ps, _mm_add_ps, _mm_mul_ps, _mm_fmadd_ps, _mm_xor_ps,
        _mm_permute_ps by 0b10_11_00_01 and 0b01_00_11_10
    );
    four!(
        f64 in __m256d,
        _mm256_set1_pd, _mm256_add_pd, _mm256_mul_pd, _mm256_fmadd_pd, _mm256_xor_pd,
        _mm256_permute4x64_pd by 0b10_11_00_01 and 0b01_00_11_10
    );
}

#[cfg(not(all(
    target_arch = "x86_64",
    target_feature = "avx2",
    target_feature = "fma"
)))]
mod instructions {
    use super::Lanes;

    impl Lanes for f32 {
        type Four = [Self; 4];
    }
    impl Lanes for f64 {
        type Four = [Self; 4];
    }
}

#[cfg(test)]
mod tests {
    use super::{Four, Lanes};
    use crate::real::Real;

    /// Zeros of both signs, the smallest and the largest numbers, infinities, one that is not a number, and plain ones.
    fn numbers<T: Real>() -> Vec<T> {
        let tiny = T::MIN_POSITIVE * T::EPSILON;
        let huge = T::ONE / T::MIN_POSITIVE;
        let third = T::ONE / (T::ONE + T::TWO);
        let above_zero = [
            T::ZERO,
            tiny,
            T::MIN_POSITIVE,
            third,
            T::ONE,
            T::ONE + T::EPSILON,
            T::PI,
            huge,
            huge * T::PI,
            T::INFINITY,
        ];
        let opposites = above_zero.map(|number| -number);
        let not_a_number = T::INFINITY + T::NEG_INFINITY;
        [&above_zero[..], &opposites, &[not_a_number]].concat()
    }

    /// Whether two numbers have the same bits, any two that are not numbers counting as the same.
    fn same<T: Real>(a: T, b: T) -> bool {
        let is_nan = |x: T| x.partial_cmp(&x).is_none();
        (a == b && a.signum() == b.signum()) || (is_nan(a) && is_nan(b))
    }

    /// Each operation on four numbers against the plain one on each, for every three of [`numbers`], each in turn in every lane.
    fn each_lane_is_computed_as_alone<T: Real + Lanes>() {
        let numbers = numbers::<T>();
        let count = numbers.len();
        let four = |from: usize| std::array::from_fn::<T, 4, _>(|n| numbers[(from + n) % count]);
        let check = |name: &str, found: T::Four, expected: [T; 4]| {
            let found = found.to_array();
            let all_same = found.iter().zip(&expected).all(|(&a, &b)| same(a, b));
            assert!(all_same, "{name}: {found:?} for {expected:?}");
        };
        for i in 0..count {
            let a = four(i);
            let lanes = T::Four::new(a);
            check("new", lanes, a);
            check("splat", T::Four::splat(a[0]), [a[0]; 4]);
            check(
                "pairs_swapped",
                lanes.pairs_swapped(),
                [a[1], a[0], a[3], a[2]],
            );
            check(
                "halves_swapped",
                lanes.halves_swapped(),
                [a[2], a[3], a[0], a[1]],
            );
            let signs = T::Four::new([T::ZERO, -T::ZERO, -T::ZERO, T::ZERO]);
            check(
                "flipped_by",
                lanes.flipped_by(signs),
                [a[0], -a[1], -a[2], a[3]],
            );
            for j in 0..count {
                let b = four(j);
                let other = T::Four::new(b);
                check(
                    "plus",
                    lanes.plus(other),
                    std::array::from_fn(|n| a[n] + b[n]),
                );
                check(
                    "times",
                    lanes.times(other),
                    std::array::from_fn(|n| a[n] * b[n]),
                );
                // Miri, which looks at how memory is used rather than at results, would take minutes.
                for k in 0..if cfg!(miri) { 1 } else { count } {
                    let c = four(k);
                    let expected = std::array::from_fn(|n| a[n].mul_add(b[n], c[n]));
                    let found = lanes.times_plus(other, T::Four::new(c));
                    check("times_plus", found, expected);
                }
            }
        }
    }

    #[test]
    fn each_lane_is_computed_as_alone_in_f32() {
        each_lane_is_computed_as_alone::<f32>();
    }

    #[test]
    fn each_lane_is_computed_as_alone_in_f64() {
        each_lane_is_computed_as_alone::<f64>();
    }
}
