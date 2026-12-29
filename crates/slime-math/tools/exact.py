"""The functions of mathematics on fractions, with far more digits than a double holds: what the tables of slime-math are computed from
and what its results are judged by. Python's integers alone, so that no library of mathematics is trusted.

Each function takes and gives a `Fraction`, exact to at least 160 significant bits.
"""

from fractions import Fraction
from functools import lru_cache
from math import isqrt

# The bits kept after the point; an argument as large as a double can be asks for as many more to be reduced.
BITS = 320


def fixed(x, bits):
    """`x` as an integer count of 2^-bits, to the nearest."""
    return (2 * x.numerator * (1 << bits) + x.denominator) // (2 * x.denominator)


def series(first, ratio, start, step, bits, alternating, factorial):
    """`first`, then each term the last one's by `ratio`, divided as `1/(n)` or `1/(n!)` asks, `n` from `start` by `step`; all in fixed point."""
    # On what is not negative: a negative number shifted to the right stops at -1, never at 0.
    if first < 0:
        return -series(-first, ratio, start, step, bits, alternating, factorial)
    if ratio < 0:
        return series(first, -ratio, start, step, bits, not alternating, factorial)
    total, power, n = 0, first, start
    sign = 1
    while power:
        total += sign * (power if factorial else power // n)
        power = (power * ratio) >> bits
        if factorial:
            for k in range(n + 1, n + step + 1):
                power //= k
        n += step
        sign = -sign if alternating else 1
    return total


@lru_cache(maxsize=None)
def pi(bits=BITS):
    """Machin's formula, 16 atan(1/5) - 4 atan(1/239)."""
    more = bits + 32
    one = 1 << more

    def inverse_atan(n):
        return series(one // n, one // (n * n), 1, 2, more, True, False)

    return Fraction(16 * inverse_atan(5) - 4 * inverse_atan(239), one)


@lru_cache(maxsize=None)
def ln2(bits=BITS):
    """ln 2 = 2 atanh(1/3)."""
    more = bits + 32
    one = 1 << more
    return Fraction(2 * series(one // 3, one // 9, 1, 2, more, False, False), one)


def exponent(x):
    """The `e` for which 2^e <= |x| < 2^(e+1)."""
    e = abs(x.numerator).bit_length() - x.denominator.bit_length()
    return e if abs(x) >= Fraction(2) ** e else e - 1


def sin_cos(x):
    """The sine and the cosine of `x`."""
    if x == 0:
        return Fraction(0), Fraction(1)
    size = max(0, exponent(x))
    half_pi = pi(BITS + 2 * size + 64) / 2
    quarter = round(x / half_pi)
    y = x - quarter * half_pi
    # A small sine keeps its significant bits: as many more after the point as it has zeros there.
    bits = BITS + max(0, -exponent(y) if y else 0)
    one = 1 << bits
    r = fixed(y, bits)
    square = (r * r) >> bits
    sine = Fraction(series(r, square, 1, 2, bits, True, True), one)
    cosine = Fraction(series(one, square, 0, 2, bits, True, True), one)
    return ((sine, cosine), (cosine, -sine), (-sine, -cosine), (-cosine, sine))[quarter % 4]


def sqrt(x):
    """The square root of `x`, which is not negative."""
    if x == 0:
        return Fraction(0)
    shift = 2 * (BITS + abs(exponent(x)))
    return Fraction(isqrt((x.numerator << shift) // x.denominator), 1 << (shift // 2))


def atan(x):
    """The arc tangent of `x`, from -pi/2 to pi/2."""
    if x < 0:
        return -atan(-x)
    if x == 0:
        return Fraction(0)
    if x > 1:
        return pi() / 2 - atan(1 / x)
    bits = BITS + max(0, -exponent(x))
    doublings = 0
    # atan(x) = 2 atan(x / (1 + sqrt(1 + x^2))), until the series ends fast.
    while x > Fraction(1, 64):
        x = Fraction(fixed(x / (1 + sqrt(1 + x * x)), bits + 32), 1 << (bits + 32))
        doublings += 1
    one = 1 << bits
    r = fixed(x, bits)
    return Fraction(series(r, (r * r) >> bits, 1, 2, bits, True, False), one) * 2**doublings


def atan2(y, x):
    """The angle of the point (x, y), from -pi to pi; not both zero."""
    if x > 0:
        return atan(y / x)
    if x < 0:
        return atan(y / x) + (pi() if y >= 0 else -pi())
    return pi() / 2 if y > 0 else -pi() / 2


def asin(x):
    """The arc sine of `x`, from -1 to 1."""
    return atan2(x, sqrt(1 - x * x))


def acos(x):
    """The arc cosine of `x`, from -1 to 1."""
    return atan2(sqrt(1 - x * x), x)


def exp(x):
    """e^x."""
    turns = round(x / ln2())
    r = x - turns * ln2(BITS + 32)
    one = 1 << BITS
    return Fraction(series(one, fixed(r, BITS), 0, 1, BITS, False, True), one) * Fraction(2) ** turns


def log(x):
    """The natural logarithm of `x`, above zero."""
    if x == 1:
        return Fraction(0)
    e = exponent(x)
    mantissa = x / Fraction(2) ** e
    if mantissa > Fraction(4, 3):
        mantissa /= 2
        e += 1
    # ln m = 2 atanh((m - 1) / (m + 1)); near 1, with as many more bits as it has zeros after the point.
    ratio = (mantissa - 1) / (mantissa + 1)
    bits = BITS + (max(0, -exponent(ratio)) if ratio else 0)
    r = fixed(ratio, bits)
    return Fraction(2 * series(r, (r * r) >> bits, 1, 2, bits, False, False), 1 << bits) + e * ln2()


def log2(x):
    """The logarithm of `x` in base 2."""
    e = exponent(x)
    return Fraction(e) if x == Fraction(2) ** e else log(x) / ln2()


def log10(x):
    """The logarithm of `x` in base 10."""
    return log(x) / log(Fraction(10))


def exp2(x):
    """2^x."""
    return exp(x * ln2())


def power(x, y):
    """x^y, `x` above zero."""
    return exp(y * log(x))


def hypot(x, y):
    """The length of (x, y)."""
    return sqrt(x * x + y * y)
