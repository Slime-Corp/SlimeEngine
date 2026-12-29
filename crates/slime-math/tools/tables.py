#!/usr/bin/env python3
"""Writes src/v1/tables.rs, the constants of the functions of version 1, each computed here from its definition.

    crates/slime-math/tools/tables.py           writes the file, and prints how far each polynomial is from what it stands for
    crates/slime-math/tools/tables.py --check   fails if the file is not what this script writes

A polynomial goes through its function at Chebyshev's nodes, which comes within a bit of the best one of its length.
"""

import sys
from fractions import Fraction
from math import cos, factorial, pi as rough_pi
from pathlib import Path

sys.dont_write_bytecode = True
import exact  # noqa: E402

FILE = Path(__file__).resolve().parent.parent / "src/v1/tables.rs"
errors = []


def round_to(x, step):
    """`x` to the nearest multiple of 2^step."""
    unit = Fraction(2) ** step
    return round(x / unit) * unit


def double(x):
    """`x` as a literal: the nearest double, in its shortest digits."""
    text = repr(float(x))
    return text if text != "-0.0" else "0.0"


def pair(x):
    """`x` as two doubles, the second what the first leaves."""
    high = Fraction(float(x))
    return f"({double(high)}, {double(x - high)})"


def power_series(coefficient, z):
    """The sum of `coefficient(k) z^k`, |z| below 0.7, to 200 bits."""
    total, power, k = Fraction(0), Fraction(1), 0
    while abs(power) > Fraction(1, 1 << 200):
        total += coefficient(k) * power
        power = round_to(power * z, -260)
        k += 1
    return total


def polynomial(name, what, coefficient, low, high, count, weight):
    """`count` coefficients, the constant first, of the polynomial that goes through a power series between `low` and `high`.
    `weight(z)` turns its error into that of the function's result, relative to it."""
    middle, half = (low + high) / 2, (high - low) / 2
    nodes = [middle + half * Fraction(cos(rough_pi * (2 * k + 1) / (2 * count))) for k in range(count)]
    # Newton's divided differences, then his form opened into powers of z.
    table = [power_series(coefficient, z) for z in nodes]
    for level in range(1, count):
        for k in range(count - 1, level - 1, -1):
            table[k] = (table[k] - table[k - 1]) / (nodes[k] - nodes[k - level])
    terms = [table[-1]]
    for k in range(count - 2, -1, -1):
        shifted = [Fraction(0)] + terms
        for n, term in enumerate(terms):
            shifted[n] -= nodes[k] * term
        shifted[0] += table[k]
        terms = shifted
    terms = [Fraction(float(term)) for term in terms]

    worst = 0
    for k in range(201):
        z = low + (high - low) * Fraction(k, 200)
        found = sum(term * z**n for n, term in enumerate(terms))
        worst = max(worst, abs((found - power_series(coefficient, z)) * weight(z)))
    bits = exact.exponent(worst)
    errors.append(f"{name}: {count} coefficients, within 2^{bits + 1}")
    lines = "".join(f"    {double(term)},\n" for term in terms)
    return f"/// {what}\n/// Within 2^{bits + 1} of the function, relative to it.\npub(super) const {name}: [f64; {count}] = [\n{lines}];\n"


def trigonometry():
    half_pi = exact.pi() / 2
    first = Fraction(int(half_pi * 2**32), 2**32)
    second = Fraction(int((half_pi - first) * 2**65), 2**65)
    third = Fraction(int((half_pi - first - second) * 2**98), 2**98)
    rest = half_pi - first - second - third
    # What is left past a quarter turn's eighth, and a little more: the rounding of the count of quarters.
    top = (exact.pi() / 4 + Fraction(1, 1000)) ** 2

    def sine(k):
        return Fraction((-1) ** (k + 1), factorial(2 * k + 3))

    def sine_past_cube(k):
        return Fraction((-1) ** k, factorial(2 * k + 5))

    def cosine(k):
        return Fraction((-1) ** k, factorial(2 * k + 4))

    bits = int(2 / exact.pi(1400) * 2**1280)
    words = "".join(f"    {(bits >> (1280 - 64 * (k + 1))) & (2**64 - 1):#018x},\n" for k in range(20))
    return [
        f"""/// π/2 cut in four: three parts of 33 bits at most, whose product by a count below 2²⁰ is exact, then the rest.
pub(super) const HALF_PI_PARTS: [f64; 4] = [
    {double(first)},
    {double(second)},
    {double(third)},
    {double(rest)},
];
/// What [`HALF_PI_PARTS`] holds past its first part, in one double, for an `f32`.
pub(super) const HALF_PI_REST: f64 = {double(half_pi - first)};
""",
        f"""/// The bits of 2/π after the point, after a word of zeros: 1,280 of them, enough for the largest double.
pub(super) const TWO_OVER_PI: [u64; 21] = [
    0,
{words}];
""",
        f"/// −1/6 in two doubles, by which the cube of an angle counts in its sine.\npub(super) const MINUS_SIXTH: (f64, f64) = {pair(Fraction(-1, 6))};\n",
        polynomial("SINE", "(sin(√z) / √z − 1 + z/6) / z², for z up to (π/4)².", sine_past_cube, Fraction(0), top, 6, lambda z: z * z),
        polynomial("COSINE", "(cos(√z) − 1 + z/2) / z², for z up to (π/4)².", cosine, Fraction(0), top, 6, lambda z: z * z * Fraction(10, 7)),
        polynomial("SINE_F32", "(sin(√z) / √z − 1) / z, for z up to (π/4)², for an `f32`.", sine, Fraction(0), top, 4, lambda z: z),
        polynomial("COSINE_F32", "As [`COSINE`], for an `f32`.", cosine, Fraction(0), top, 4, lambda z: z * z * Fraction(10, 7)),
    ]


def arcs():
    angles = "".join(f"    {pair(exact.atan(Fraction(k, 16)))},\n" for k in range(17))

    def tangent(k):
        return Fraction((-1) ** (k + 1), 2 * k + 3)

    top = Fraction(1, 31) ** 2
    return [
        f"/// atan(k/16), k from 0 to 16, each in two doubles.\npub(super) const ARC_TANGENTS: [(f64, f64); 17] = [\n{angles}];\n",
        f"/// π/2 in two doubles.\npub(super) const HALF_PI: (f64, f64) = {pair(exact.pi() / 2)};\n",
        polynomial("ARC_TANGENT", "(atan(√z) / √z − 1) / z, for z up to (1/31)².", tangent, Fraction(0), top, 5, lambda z: z),
        polynomial("ARC_TANGENT_F32", "As [`ARC_TANGENT`], for an `f32`.", tangent, Fraction(0), top, 3, lambda z: z),
    ]


def exponentials():
    powers = "".join(
        f"    ({double(high)}, {double(exact.exp2(Fraction(k, 64)) / high - 1)}),\n"
        for k in range(64)
        for high in [Fraction(float(exact.exp2(Fraction(k, 64))))]
    )
    step = exact.ln2() / 64
    first = Fraction(int(step * 2**42), 2**42)
    edge = step / 2 + Fraction(1, 1 << 20)

    def growth(k):
        return Fraction(1, factorial(k + 2))

    return [
        f"""/// 2^(k/64), k from 0 to 63: the nearest double, and what is missing, relative to it.
pub(super) const POWERS_OF_TWO: [(f64, f64); 64] = [
{powers}];
""",
        f"""/// ln 2 / 64 cut in two: 36 bits, whose product by a count below 2¹⁷ is exact, then the rest.
pub(super) const LN_2_OVER_64: (f64, f64) = ({double(first)}, {double(step - first)});
/// 64 / ln 2.
pub(super) const STEPS_OF_E: f64 = {double(1 / step)};
""",
        polynomial("EXPONENTIAL", "(eʳ − 1 − r) / r², for |r| up to ln 2 / 128.", growth, -edge, edge, 4, lambda r: r * r),
        polynomial("EXPONENTIAL_F32", "As [`EXPONENTIAL`], for an `f32`.", growth, -edge, edge, 2, lambda r: r * r),
    ]


def logarithms():
    # The mantissas from 0.703125, less half a step, to twice that, in 128 steps, one of them around 1 (`v1::logarithm`).
    start = int.from_bytes(__import__("struct").pack(">d", 0.703125), "big") - (1 << 44)
    rows, widest = [], Fraction(0)
    for k in range(128):
        edges = []
        for n in (k, k + 1):
            bits = start + (n << 45)
            edges.append(Fraction(__import__("struct").unpack(">d", bits.to_bytes(8, "big"))[0]))
        inverse = Fraction(1) if edges[0] < 1 < edges[1] else Fraction(round(1024 * 2 / (edges[0] + edges[1])), 1024)
        widest = max(widest, *(abs(edge * inverse - 1) for edge in edges))
        value = -exact.log(inverse)
        high = round_to(value, -42)
        rows.append(f"    ({double(inverse)}, {double(high)}, {double(value - high)}),\n")
    first = round_to(exact.ln2(), -42)

    def logarithm(k):
        return Fraction((-1) ** k, k + 3)

    return [
        f"""/// The bits of the smallest mantissa that [`LOGARITHMS`] serves, 0.703125 less half a step.
pub(super) const FIRST_MANTISSA: u64 = {start:#018x};
/// For each 128th of the mantissas from [`FIRST_MANTISSA`] on: an inverse of 11 bits at most, its product by any of
/// them within {float(widest):.4f} of 1; then −ln of that inverse, its bits up to 2⁻⁴², and the rest.
pub(super) const LOGARITHMS: [(f64, f64, f64); 128] = [
{"".join(rows)}];
""",
        f"""/// ln 2 cut in two: its bits up to 2⁻⁴², whose product by an exponent is exact, then the rest.
pub(super) const LN_2: (f64, f64) = ({double(first)}, {double(exact.ln2() - first)});
/// 1 / ln 2 in two doubles.
pub(super) const ONE_OVER_LN_2: (f64, f64) = {pair(1 / exact.ln2())};
/// 1 / ln 10 in two doubles.
pub(super) const ONE_OVER_LN_10: (f64, f64) = {pair(1 / exact.log(Fraction(10)))};
""",
        polynomial("LOGARITHM", "(ln(1 + r) − r + r²/2) / r³, for |r| up to 0.0053.", logarithm, -widest, widest, 7, lambda r: r * r),
        polynomial("LOGARITHM_F32", "As [`LOGARITHM`], for an `f32`.", logarithm, -widest, widest, 3, lambda r: r * r),
    ]


HEAD = """//! The constants of the functions of version 1. Written by `tools/tables.py`, from their definitions: never edited by hand.

"""


def main():
    text = HEAD + "\n".join(trigonometry() + arcs() + exponentials() + logarithms())
    if "--check" in sys.argv[1:]:
        if FILE.read_text() != text:
            sys.exit(f"{FILE.name} is not what tools/tables.py writes")
        return
    FILE.write_text(text)
    print("\n".join(errors))


main()
