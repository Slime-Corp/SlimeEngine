#!/usr/bin/env python3
"""Writes tests/reference/, the exact results that slime-math's functions are judged by, computed by exact.py.

    crates/slime-math/tools/reference.py                              writes the files that the tests read
    crates/slime-math/tools/reference.py --count 20000 --to <folder>  writes many more cases, which SLIME_MATH_REFERENCE names to the tests

One file for each function and type. A line holds the bits of the arguments, then those of the nearest double to the exact result, and of what
it leaves, in units in the last place of the type.
"""

import argparse
import random
import struct
import sys
from concurrent.futures import ProcessPoolExecutor
from fractions import Fraction
from math import frexp, inf
from pathlib import Path

sys.dont_write_bytecode = True
import exact  # noqa: E402

FOLDER = Path(__file__).resolve().parent.parent / "tests/reference"
LARGEST = {"f32": 127, "f64": 1023}
DIGITS = {"f32": 23, "f64": 52}
SMALLEST = {"f32": -149, "f64": -1074}


def held(x, kind):
    """`x` rounded to a number of that type."""
    if kind == "f64":
        return x
    try:
        return struct.unpack("<f", struct.pack("<f", x))[0]
    except OverflowError:
        return inf


def any_size(rng, low, high):
    """A number of either sign, its exponent anywhere between the two."""
    return rng.choice((-1, 1)) * (1 + rng.random()) * 2.0 ** rng.randint(low, high - 1)


def angles(rng, kind):
    """Angles of every size, and the numbers nearest to a multiple of a quarter turn, where most digits cancel."""
    way = rng.randrange(5)
    if way == 0:
        return (rng.uniform(-10, 10),)
    if way == 1:
        return (any_size(rng, -30, 20),)
    if way == 4:
        # Near an odd count of eighths of a turn, where the polynomials are at their worst.
        return ((rng.randint(-1000, 1000) + 0.5) * float(exact.pi()) / 2 + rng.uniform(-0.05, 0.05),)
    if way == 2:
        return (any_size(rng, SMALLEST[kind] // 2, LARGEST[kind]),)
    return (float(round(2 ** rng.uniform(0, 30 if kind == "f64" else 12)) * exact.pi() / 2),)


def sines(rng, kind):
    way = rng.randrange(3)
    if way == 0:
        return (rng.uniform(-1, 1),)
    if way == 1:
        return (any_size(rng, -40, 0),)
    return (rng.choice((-1, 1)) * (1 - 2 ** rng.uniform(-50 if kind == "f64" else -23, -1)),)


def slopes(rng, kind):
    return (any_size(rng, -40, 40) if rng.randrange(2) else rng.uniform(-3, 3),)


def points(rng, kind):
    if rng.randrange(2):
        return (rng.uniform(-3, 3), rng.uniform(-3, 3))
    size = rng.randint(SMALLEST[kind] + 60, LARGEST[kind] - 40)
    return (any_size(rng, size - 35, size + 35), any_size(rng, size - 35, size + 35))


def exponents(rng, kind):
    way = rng.randrange(4)
    if way == 0:
        return (any_size(rng, -40, 3),)
    if way == 1:
        # Where the results begin to hold fewer digits.
        return (rng.uniform(-712, -704) if kind == "f64" else rng.uniform(-90, -85),)
    return (rng.uniform(-745, 709) if kind == "f64" else rng.uniform(-103, 88),)


def binary_exponents(rng, kind):
    return (exponents(rng, kind)[0] / 0.6931471805599453,)


def above_zero(rng, kind):
    way = rng.randrange(3)
    if way == 0:
        return (rng.uniform(0.5, 2),)
    if way == 1:
        return (1 + any_size(rng, -50 if kind == "f64" else -22, -2),)
    return (abs(any_size(rng, SMALLEST[kind], LARGEST[kind])),)


def powers(rng, kind):
    """A number and an exponent whose power the type holds; now and then below zero, to a whole power."""
    x = above_zero(rng, kind)[0]
    if held(x, kind) in (0, 1):
        return (3.0, 7.0)
    ln = float(exact.log(Fraction(held(x, kind))))
    most = (700 if kind == "f64" else 85) / abs(ln)
    if rng.randrange(4) == 0:
        return (x, exponents(rng, kind)[0] / ln)
    if rng.randrange(3) == 0 and most > 2:
        return (rng.choice((-1, 1)) * x, float(round(rng.uniform(-1, 1) * min(most, 300))))
    return (x, rng.uniform(-1, 1) * most)


def signed_power(x, y):
    return exact.power(abs(x), y) * (-1 if x < 0 and y % 2 == 1 else 1)


def whole_powers(rng, kind):
    return (rng.uniform(-3, 3), float(rng.randint(-16, 16)))


FUNCTIONS = {
    "sin": (angles, lambda x: exact.sin_cos(x)[0]),
    "cos": (angles, lambda x: exact.sin_cos(x)[1]),
    "tan": (angles, lambda x: (lambda both: both[0] / both[1])(exact.sin_cos(x))),
    "asin": (sines, exact.asin),
    "acos": (sines, exact.acos),
    "atan": (slopes, exact.atan),
    "atan2": (points, exact.atan2),
    "exp": (exponents, exact.exp),
    "exp2": (binary_exponents, exact.exp2),
    "ln": (above_zero, exact.log),
    "log2": (above_zero, exact.log2),
    "log10": (above_zero, exact.log10),
    "pow": (powers, signed_power),
    "powi": (whole_powers, lambda x, n: x ** int(n)),
    "hypot": (points, exact.hypot),
}


def bits(x, kind):
    return struct.pack(">f" if kind == "f32" else ">d", x).hex()


def lines(name, kind, count):
    """The cases of a function, the same at each run."""
    draw, function = FUNCTIONS[name]
    rng = random.Random(f"{name} {kind}")
    written = []
    while len(written) < count:
        arguments = [held(x, kind) for x in draw(rng, kind)]
        if any(x == 0 or abs(x) == inf for x in arguments):
            continue
        result = function(*map(Fraction, arguments))
        try:
            high = float(result)
        except OverflowError:
            continue
        if held(high, kind) in (0, inf, -inf):
            continue
        # What is past `high`, in units: the smallest numbers have none smaller to hold it.
        # A result a little below a power of two, which `high` is rounded to, has the smaller unit of what is below.
        below = abs(frexp(high)[0]) == 0.5 and abs(result) < abs(Fraction(high))
        unit = max(frexp(high)[1] - 1 - below - DIGITS[kind], SMALLEST[kind])
        low = float((result - Fraction(high)) / Fraction(2) ** unit)
        written.append(" ".join([*(bits(x, kind) for x in arguments), bits(high, "f64"), bits(low, "f64")]) + "\n")
    return "".join(written)


def write(case):
    name, kind, count, folder = case
    (folder / f"{name}_{kind}.txt").write_text(lines(name, kind, count))


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--count", type=int, default=100)
    arguments.add_argument("--to", type=Path, default=FOLDER)
    chosen = arguments.parse_args()
    chosen.to.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor(4) as pool:
        list(pool.map(write, [(name, kind, chosen.count, chosen.to) for name in FUNCTIONS for kind in ("f32", "f64")]))


if __name__ == "__main__":
    main()
