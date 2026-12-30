"""Draws the matters of the street: small pictures that repeat without a seam, each with its colour, its relief and how rough it is.
Every one is computed here: nothing comes from elsewhere. Run with numpy, scipy and pillow: matter.py [name…]
A colour picture multiplies the paint. `matters.json`, which it writes beside itself, keeps the mean of each, by
which `wear.py` divides the paint, so that a thing keeps its paint's colour."""

import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree

PLACE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(PLACE, "..", "assets", "matter")


def noise(n, seed, low, high, slope=1.0, along=1.0):
    """A cloud that repeats, of bumps between `low` and `high` cycles a side; `along` stretches it along u. Mean 0, deviation 1."""
    rng = np.random.default_rng(seed)
    f = np.fft.fftfreq(n) * n
    x, y = np.meshgrid(f, f)
    r = np.hypot(x * along, y)
    keep = (r >= low) & (r <= high)
    a = np.where(keep, 1 / np.maximum(r, 1) ** slope, 0) * np.exp(2j * np.pi * rng.random((n, n)))
    z = np.fft.ifft2(a).real
    return (z - z.mean()) / z.std()


def cells(n, count, seed, jitter=1.0):
    """The nearest and second nearest of `count` stones for each point, in sides; and which stone."""
    rng = np.random.default_rng(seed)
    p = rng.random((count, 2))
    t = cKDTree(p, boxsize=1)
    g = (np.stack(np.meshgrid(np.arange(n), np.arange(n)), -1) + 0.5) / n
    d, i = t.query(g.reshape(-1, 2), k=2)
    return d[:, 0].reshape(n, n), d[:, 1].reshape(n, n), i[:, 0].reshape(n, n), rng


def soft(a, s):
    return gaussian_filter(a, s, mode="wrap")


def step(a, x, w):
    return np.clip((a - x) / w + 0.5, 0, 1)


def lines(n, count, seed, long, wide, bend=0.0, level=False):
    """Scratches: how deep each point lies in one."""
    rng = np.random.default_rng(seed)
    out = np.zeros((n, n))
    for _ in range(count):
        x, y = rng.random(2) * n
        t = rng.normal(0, 0.05) if level else rng.random() * np.pi
        q = int(rng.uniform(0.3, 1) * long * n)
        k = np.arange(q)
        t = t + bend * np.cumsum(rng.normal(0, 0.02, q))
        u = (x + np.cumsum(np.cos(t))).astype(int) % n
        v = (y + np.cumsum(np.sin(t))).astype(int) % n
        out[v, u] = np.maximum(out[v, u], rng.uniform(0.4, 1) * np.sin(np.pi * (k + 0.5) / q))
    return np.clip(soft(out, wide) * wide * 2.2, 0, 1)


def gray(a):
    return np.repeat(np.clip(a, 0, 1)[..., None], 3, -1)


def tone(a, *c):
    return np.clip(a[..., None] * np.array(c), 0, 1)


MADE = {}


def matter(name, side, n=1024, deep=1.0):
    """`side`: how many metres one picture covers; `deep`: how many metres a height of 1 stands for."""

    def keep(f):
        MADE[name] = (f, side, n, deep)
        return f

    return keep


# ---- masonry: real sizes, a brick of 194 by 57 mm with joints of 10; a block of 397 by 194
def courses(n, across, up, joint_u, joint_v, seed, header=0, wander=0.0):
    """For each point: how far it lies inside its brick (0 in the joint), and a number for each brick."""
    v, u = np.meshgrid((np.arange(n) + 0.5) / n * up, (np.arange(n) + 0.5) / n * across, indexing="ij")
    v = up - v
    w = noise(n, seed + 9, 4, 40) * wander
    u = u + w
    v = v + noise(n, seed + 8, 4, 40) * wander
    r = np.floor(v).astype(int) % up
    cross = (r % header == header - 1) if header else np.zeros_like(r, bool)
    u = np.where(cross, u * 2 + 0.5, u + (r % 2) * 0.5)
    c = np.floor(u).astype(int) % np.where(cross, across * 2, across)
    fu, fv = u - np.floor(u), v - np.floor(v)
    ju = np.where(cross, joint_u * 2, joint_u)
    inside = np.minimum(
        np.minimum(fu, 1 - fu) / ju * 2 - 1,
        (np.minimum(fv, 1 - fv) / joint_v * 2 - 1) * joint_v / joint_u * (1 / up) / (1 / across),
    )
    return inside, r * 1009 + c * 13


def brick(tones, mortar, seed, painted=False, dark=0.06):
    n = 2048
    inside, who = courses(n, 16, 48, 0.049, 0.148, seed, 6, 0.008)
    rng = np.random.default_rng(seed)
    body = step(inside, 0.15, 0.5)
    q = rng.random(1009 * 48 + 999 * 13)
    t = q[who]
    grain = noise(n, seed + 1, 60, 700, 0.3)
    big = noise(n, seed + 2, 1, 6, 1)
    pits = step(noise(n, seed + 3, 80, 400, 0.2), 2.3, 0.5)
    tilt = q[(who * 7 + 5) % len(q)] - 0.5
    h = (
        body * (0.8 + 0.25 * tilt)
        + soft(grain, 1) * 0.05 * body
        + noise(n, seed + 4, 100, 600, 0.2) * 0.05 * (1 - body)
        - pits * 0.3 * body
    )
    if painted:
        worn = step(noise(n, seed + 5, 3, 60, 0.8) + (1 - body) * 0.3, 2.6, 0.3)
        a = 1 - 0.16 * (1 - body) + 0.035 * (t - 0.5) * 2 * body + 0.015 * grain + 0.035 * big
        c = gray(a * 0.80 * (1 - 0.22 * worn))
        rough = 0.82 + 0.05 * grain * 0.4 + 0.1 * worn
    else:
        pick = np.array(tones)[np.minimum((t * len(tones)).astype(int), len(tones) - 1)]
        c = pick * (1 + 0.07 * grain + 0.10 * tilt + 0.05 * big)[..., None] * (1 - 0.35 * pits)[..., None]
        burnt = q[(who * 3 + 1) % len(q)] < dark
        c = np.where(burnt[..., None], c * 0.55, c)
        m = np.array(mortar) * (1 + 0.08 * noise(n, seed + 6, 80, 500, 0.2) + 0.06 * big)[..., None]
        c = m * (1 - body[..., None]) + c * body[..., None]
        rough = 0.93 - 0.05 * body + 0.02 * grain
    return c, h, rough


@matter("brick_red", 3.25, 2048, 0.0042)
def _():
    return brick(
        [
            (0.31, 0.098, 0.062),
            (0.27, 0.082, 0.052),
            (0.35, 0.125, 0.080),
            (0.30, 0.105, 0.075),
            (0.235, 0.072, 0.050),
        ],
        (0.33, 0.29, 0.245),
        3,
    )


@matter("brick_brown", 3.25, 2048, 0.0042)
def _():
    return brick(
        [(0.185, 0.092, 0.060), (0.155, 0.075, 0.050), (0.21, 0.11, 0.072), (0.17, 0.09, 0.066)],
        (0.25, 0.22, 0.19),
        4,
    )


@matter("brick_tan", 3.25, 2048, 0.0042)
def _():
    return brick(
        [
            (0.50, 0.36, 0.225),
            (0.45, 0.31, 0.185),
            (0.55, 0.41, 0.27),
            (0.47, 0.35, 0.24),
            (0.42, 0.28, 0.17),
        ],
        (0.44, 0.40, 0.34),
        5,
        dark=0.03,
    )


@matter("brick_painted", 3.25, 2048, 0.0030)
def _():
    return brick(None, None, 6, True)


@matter("block_painted", 1.625, 1024, 0.0034)
def _():
    n = 1024
    inside, who = courses(n, 4, 8, 0.026, 0.052, 7, 0, 0.003)
    q = np.random.default_rng(7).random(20000)[who]
    body = step(inside, 0.2, 0.6)
    pores = step(noise(n, 8, 60, 400, 0.3), 1.7, 0.5) * body
    grain = noise(n, 9, 80, 500, 0.3)
    big = noise(n, 10, 1, 5)
    return (
        gray(
            0.80 * (1 - 0.13 * (1 - body) - 0.09 * pores + 0.03 * (q - 0.5) * 2 + 0.012 * grain + 0.03 * big)
        ),
        body * 0.8 + 0.1 * (q - 0.5) - pores * 0.35 + grain * 0.03,
        0.84 + 0.03 * grain + 0.05 * pores,
    )


# ---- the ground
@matter("asphalt", 2.0, 1024, 0.0022)
def _():
    n = 1024
    a, b, i, r = cells(n, 26000, 11)
    t = r.random(26000)[i]
    stone = step(b - a, 0.0018, 0.002)
    fine = noise(n, 12, 100, 500, 0.1)
    big = noise(n, 13, 1, 7)
    lost = step(noise(n, 14, 8, 60, 0.6), 1.6, 0.5)
    return (
        gray(
            0.60
            * (
                1
                + (0.55 * (t - 0.42) * stone - 0.20 * (1 - stone)) * (1 - 0.6 * lost)
                + 0.05 * fine
                + 0.07 * big
            )
            * (1 - 0.12 * lost)
        ),
        stone * (0.5 + 0.5 * t) * (1 - 0.8 * lost) + 0.08 * fine,
        0.93 - 0.10 * stone * t + 0.02 * fine,
    )


@matter("concrete", 2.0, 1024, 0.0011)
def _():
    n = 1024
    big = noise(n, 21, 1, 8, 1.2)
    mid = noise(n, 22, 8, 60, 1)
    fine = noise(n, 23, 80, 500, 0.2)
    pores = step(noise(n, 24, 90, 300, 0.1), 2.6, 0.5)
    sand = step(noise(n, 25, 150, 512, 0), 2.0, 0.6)
    return (
        gray(0.78 * (1 + 0.055 * big + 0.05 * mid + 0.028 * fine - 0.30 * pores - 0.10 * sand)),
        0.3 * mid * 0.3 + 0.12 * fine - 0.8 * pores,
        0.90 + 0.03 * mid + 0.02 * fine,
    )


@matter("dirt", 2.0, 1024, 0.010)
def _():
    n = 1024
    a, b, i, r = cells(n, 2600, 31)
    t = r.random(2600)[i]
    peb = step(b - a, 0.004, 0.004) * (t > 0.72) * step(0.012 - a, 0, 0.004)
    big = noise(n, 32, 1, 9, 1)
    mid = noise(n, 33, 9, 90, 1)
    fine = noise(n, 34, 80, 500, 0.3)
    c = gray(0.66 * (1 + 0.13 * big + 0.12 * mid + 0.07 * fine)) * (1 - peb[..., None]) + tone(
        peb * (0.45 + 0.45 * r.random(2600)[i]), 1, 0.95, 0.88
    )
    return c, 0.35 * mid * 0.4 + 0.06 * fine + peb * 0.5, 0.95 - 0.06 * peb + 0.01 * fine


@matter("gravel", 1.0, 1024, 0.012)
def _():
    n = 1024
    a, b, i, r = cells(n, 2300, 41)
    t, u = r.random(2300)[i], r.random(2300)[i]
    round_ = np.clip((b - a) / 0.012, 0, 1) ** 0.6
    fine = noise(n, 42, 60, 500, 0.4)
    v = 0.30 + 0.48 * t
    c = (
        np.stack([v * (1 + 0.10 * u), v * (1 + 0.03 * u), v], -1)
        * (0.30 + 0.70 * round_ + 0.06 * fine)[..., None]
    )
    return np.clip(c, 0, 1), round_ * (0.6 + 0.4 * u) + fine * 0.03, 0.92 + 0.03 * fine


@matter("lawn", 1.6, 1024, 0.03)
def _():
    n = 1024
    rng = np.random.default_rng(51)
    h = np.zeros((n, n))
    c = np.zeros((n, n))
    big = noise(n, 52, 1, 6)
    for k in range(26000):  # blades, the last over the others
        x, y = rng.random(2) * n
        t = rng.random() * 2 * np.pi
        q = int(rng.uniform(14, 44))
        s = np.arange(q)
        bend = t + s * rng.normal(0, 0.02)
        u = x + np.cumsum(np.cos(bend))
        v = y + np.cumsum(np.sin(bend))
        w = s / q
        tone_ = rng.uniform(0.5, 1) * (1.0 if rng.random() < 0.86 else 1.35)
        for o in (0, 1):
            U, V = (u + o).astype(int) % n, v.astype(int) % n
            c[V, U] = tone_ * (0.55 + 0.45 * w)
            h[V, U] = k / 26000 * 0.4 + w * 0.6
    c = soft(c, 0.6) * 0.72 * (1 + 0.12 * big)
    r = np.stack([c * (1 + 0.05 * noise(n, 53, 1, 9)), c, c * 0.92], -1)
    return np.clip(r + 0.04, 0, 1), soft(h, 0.7), 0.92 + 0 * c


# ---- wood, cloth, paper
@matter("wood", 1.2, 1024, 0.0009)
def _():
    n = 1024
    bend = noise(n, 61, 1, 4, 1.2, 4) * 0.014
    v, u = np.meshgrid(np.arange(n) / n, np.arange(n) / n, indexing="ij")
    ring = noise(n, 62, 2, 60, 0.7, 14)
    rings = map_coordinates(ring, [((v + bend) * n) % n, u * n], order=1, mode="wrap")
    fibre = noise(n, 63, 60, 500, 0.1, 30)
    pore = step(noise(n, 64, 60, 400, 0.1, 18), 1.8, 0.5)
    return (
        tone(
            0.74 * (1 + 0.085 * rings + 0.05 * fibre - 0.22 * pore + 0.05 * noise(n, 65, 1, 4)),
            1.0,
            0.97,
            0.93,
        ),
        0.10 * rings + 0.10 * fibre - 0.5 * pore,
        0.80 - 0.05 * rings + 0.05 * pore,
    )


@matter("panelling", 1.2, 1024, 0.0035)
def _():  # upright boards with a groove between them
    n = 1024
    v, u = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(n) + 0.5) / n, indexing="ij")
    x = u * 12
    b = np.floor(x).astype(int)
    f = x - b
    edge = np.minimum(f, 1 - f)
    body = step(edge, 0.05, 0.05)
    t = np.random.default_rng(69).random(12)[b]
    ring = noise(n, 62, 2, 60, 0.7, 14).T
    ring = ring[(np.arange(n)[:, None] + (t * 1e4).astype(int)) % n, np.arange(n)[None, :]]
    fibre = noise(n, 63, 60, 500, 0.1, 30).T
    return (
        tone(
            0.74 * (1 + 0.085 * ring + 0.05 * fibre + 0.16 * (t - 0.5)) * (0.45 + 0.55 * body),
            1.0,
            0.97,
            0.93,
        ),
        body * 0.6 + 0.02 * fibre,
        0.72 + 0.2 * (1 - body),
    )


@matter("glazed", 1.0, 512, 0.0003)
def _():  # a waxed floor that people walk on
    n = 512
    a = noise(n, 191, 1, 12, 1)
    s = lines(n, 50, 192, 0.15, 0.7, 0.4)
    return gray(0.92 * (1 + 0.035 * a - 0.05 * s)), -0.4 * s, 0.74 + 0.10 * a + 0.1 * s


@matter("wood_painted", 1.2, 1024, 0.0007)
def _():
    n = 1024
    fibre = noise(n, 66, 40, 400, 0.2, 30)
    big = noise(n, 67, 1, 6)
    chip = step(noise(n, 68, 10, 120, 0.6, 4), 3.0, 0.3)
    return (
        gray(0.90 * (1 + 0.010 * fibre + 0.02 * big - 0.25 * chip)),
        0.10 * fibre - chip,
        0.80 + 0.03 * big + 0.1 * chip,
    )


@matter("cloth", 0.25, 512, 0.0012)
def _():
    n = 512
    v, u = np.meshgrid(np.arange(n) / n, np.arange(n) / n, indexing="ij")
    k = 64
    a, b = np.abs(np.sin(np.pi * k * u)), np.abs(np.sin(np.pi * k * v))
    over = (np.floor(u * k) + np.floor(v * k)) % 2
    h = np.where(over > 0, a * 0.55 + b * 0.45 * 0.6, b * 0.55 + a * 0.45 * 0.6)
    slub = noise(n, 71, 2, 40, 0.6, 6) + noise(n, 72, 2, 40, 0.6, 6).T
    return (
        gray(0.80 * (0.72 + 0.42 * h + 0.035 * slub + 0.03 * noise(n, 73, 60, 256, 0))),
        h + 0.1 * slub,
        0.96 - 0.04 * h,
    )


@matter("carpet", 0.5, 1024, 0.006)
def _():
    n = 1024
    a, b, i, r = cells(n, 22000, 75)
    t = r.random(22000)[i]
    tuft = np.clip(1 - a / 0.0055, 0, 1)
    return (
        gray(0.66 * (0.62 + 0.5 * tuft) * (0.88 + 0.24 * t) * (1 + 0.06 * noise(n, 76, 1, 8))),
        tuft * (0.7 + 0.3 * t),
        0.97 + 0 * t,
    )


@matter("leather", 0.4, 1024, 0.0003)
def _():
    n = 1024
    a, b, i, r = cells(n, 9000, 81)
    fold = step(b - a, 0.0012, 0.0022)
    big = noise(n, 82, 1, 10)
    return (
        gray(0.84 * (0.86 + 0.14 * fold + 0.03 * big)),
        soft(fold, 1.2) + 0.1 * big,
        0.74 + 0.10 * (1 - fold) + 0.05 * big,
    )


@matter("paper", 0.6, 512, 0.0006)
def _():
    n = 512
    fibre = noise(n, 85, 30, 256, 0.3, 3) + noise(n, 86, 30, 256, 0.3, 3).T
    stain = noise(n, 87, 1, 6, 1)
    return (
        tone(0.90 * (1 + 0.018 * fibre + 0.035 * stain), 1, 0.985, 0.955),
        0.2 * fibre + 0.5 * noise(n, 88, 2, 12),
        0.92 + 0.01 * fibre,
    )


# ---- metals
@matter("steel_painted", 1.0, 1024, 0.0002)
def _():
    n = 1024
    s = lines(n, 70, 91, 0.10, 0.7, 0.3)
    peel = noise(n, 92, 60, 200, 0.3)
    dust = noise(n, 93, 1, 12, 1)
    chips = step(noise(n, 94, 20, 200, 0.5), 3.0, 0.2)
    return (
        gray(0.88 * (1 + 0.035 * dust + 0.10 * s - 0.45 * chips + 0.01 * peel)),
        0.10 * peel - 0.5 * s - chips,
        0.78 + 0.08 * dust + 0.25 * chips + 0.10 * s,
    )


@matter("steel_bare", 0.8, 1024, 0.0008)
def _():  # the flowers of zinc
    n = 1024
    a, b, i, r = cells(n, 1500, 95)
    t = r.random(1500)[i]
    g = r.random(1500)[i] * np.pi
    v, u = np.meshgrid(np.arange(n), np.arange(n), indexing="ij")
    feather = np.sin((u * np.cos(g) + v * np.sin(g)) * 0.8)
    s = lines(n, 60, 96, 0.16, 0.7, 0.2)
    dirt = noise(n, 97, 1, 14, 1)
    return (
        gray(0.80 * (0.86 + 0.20 * t + 0.025 * feather + 0.05 * dirt - 0.12 * s)),
        0.06 * feather - 0.4 * s,
        0.72 + 0.20 * t - 0.06 * dirt + 0.1 * s,
    )


@matter("brushed", 0.5, 1024, 0.0004)
def _():
    n = 1024
    f = noise(n, 101, 40, 512, 0, 60)
    d = noise(n, 102, 1, 10, 1)
    return gray(0.90 * (1 + 0.04 * f + 0.025 * d)), 0.3 * f, 0.74 + 0.10 * f + 0.07 * d


@matter("rust", 1.0, 1024, 0.004)
def _():
    n = 1024
    big = noise(n, 105, 1, 10, 1)
    mid = noise(n, 106, 8, 90, 0.9)
    fine = noise(n, 107, 60, 500, 0.3)
    q = np.clip(0.5 + 0.22 * big + 0.20 * mid + 0.08 * fine, 0, 1)[..., None]
    return (
        np.array([0.13, 0.055, 0.032]) * (1 - q) + np.array([0.42, 0.175, 0.070]) * q,
        0.3 * mid + 0.15 * fine,
        0.93 - 0.06 * big * 0.5,
    )


@matter("ribs", 2.4, 1024, 0.02)
def _():  # ribbed sheets, eight to the picture
    n = 1024
    v, u = np.meshgrid(np.arange(n) / n, np.arange(n) / n, indexing="ij")
    x = (u * 8) % 1
    d = np.abs(x - 0.5)
    up = np.clip((0.17 - d) / 0.06, 0, 1)
    edge = np.clip(1 - np.abs(d - 0.17) / 0.03, 0, 1)
    lap = step(-np.abs(v - 0.5), -0.004, 0.003)
    screw = np.zeros((n, n))
    for k in range(8):
        for q in (0.25, 0.47, 0.75, 0.97):
            screw.__setitem__(
                (
                    slice(int(n * q) - 3, int(n * q) + 3),
                    slice(int(n * (k + 0.28) / 8) - 3, int(n * (k + 0.28) / 8) + 3),
                ),
                1,
            )
    run = noise(n, 111, 2, 40, 0.7, 0.08)
    return (
        gray(
            0.84
            * (
                1
                - 0.20 * edge * (x > 0.5)
                + 0.06 * edge * (x < 0.5)
                - 0.22 * lap
                - 0.30 * screw
                + 0.05 * run
                + 0.03 * noise(n, 112, 1, 8)
            )
        ),
        up + 0.15 * screw,
        0.80 + 0.06 * run,
    )


# ---- roofs, floors, skins
@matter("shingles", 2.44, 1024, 0.008)
def _():
    n = 1024
    v, u = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(n) + 0.5) / n, indexing="ij")
    V = (1 - v) * 17
    r = np.floor(V).astype(int)
    f = V - r
    U = u * 16 + (r % 2) * 0.5 + (r % 3) * 0.13
    c = np.floor(U).astype(int) % 16
    g = U - np.floor(U)
    t = np.random.default_rng(121).random((17, 16))[r % 17, c]
    slot = step(0.03 - np.minimum(g, 1 - g), 0, 0.02) * (f < 0.92)
    foot = np.clip(1 - f / 0.10, 0, 1)
    grit = noise(n, 122, 120, 512, 0)
    big = noise(n, 123, 1, 6)
    return (
        gray(0.66 * (0.84 + 0.34 * t + 0.07 * grit + 0.05 * big) * (1 - 0.55 * slot) * (1 - 0.45 * foot)),
        (1 - f) * 0.9 * (1 - slot) + 0.05 * grit,
        0.95 + 0.02 * grit,
    )


@matter("clapboard", 1.83, 1024, 0.012)
def _():
    n = 1024
    v, u = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(n) + 0.5) / n, indexing="ij")
    V = (1 - v) * 16
    r = np.floor(V).astype(int)
    f = V - r
    t = np.random.default_rng(131).random(16)[r % 16]
    shade = np.clip(1 - (1 - f) / 0.11, 0, 1)
    grain = noise(n, 132, 30, 400, 0.2, 20)
    peel = step(noise(n, 133, 6, 90, 0.7, 3), 2.7, 0.3)
    return (
        gray(0.86 * (1 + 0.03 * (t - 0.5) + 0.015 * grain - 0.35 * peel) * (1 - 0.42 * shade)),
        (1 - f) + 0.02 * grain - 0.06 * peel,
        0.82 + 0.1 * peel,
    )


@matter("plaster", 1.6, 1024, 0.0002)
def _():  # paint laid with a roller
    n = 1024
    peel = noise(n, 141, 90, 330, 0.2)
    mid = noise(n, 142, 4, 40, 0.8)
    big = noise(n, 143, 1, 5)
    return (
        gray(0.92 * (1 + 0.022 * big + 0.010 * mid + 0.008 * peel)),
        0.25 * peel + 0.25 * mid * 0.5,
        0.88 + 0.02 * mid,
    )


@matter("stucco", 1.6, 1024, 0.0022)
def _():
    n = 1024
    lump = noise(n, 145, 40, 260, 0.5)
    big = noise(n, 146, 1, 6, 1)
    streak = noise(n, 147, 2, 40, 0.8, 0.10)
    return (
        gray(0.82 * (1 + 0.05 * big + 0.035 * streak + 0.05 * np.clip(lump, -2, 1))),
        0.3 * lump,
        0.92 + 0.01 * lump,
    )


@matter("tiles", 0.87, 1024, 0.0014)
def _():  # small wall tiles, eight each way
    n = 1024
    v, u = np.meshgrid((np.arange(n) + 0.5) / n * 8, (np.arange(n) + 0.5) / n * 8, indexing="ij")
    d = np.minimum(np.minimum(u % 1, 1 - u % 1), np.minimum(v % 1, 1 - v % 1))
    body = step(d, 0.024, 0.016)
    t = np.random.default_rng(151).random((8, 8))[v.astype(int) % 8, u.astype(int) % 8]
    pillow = np.clip(d / 0.12, 0, 1)
    dirt = noise(n, 152, 2, 60, 0.8)
    return (
        gray(0.88 * ((1 + 0.05 * (t - 0.5)) * body + (0.60 + 0.06 * dirt) * (1 - body))),
        body * 0.7 + pillow * 0.3,
        0.30 * body + 0.95 * (1 - body) + 0.04 * dirt * body,
    )


@matter("speckled", 0.6, 1024, 0.0004)
def _():  # vinyl tiles and linoleum
    n = 1024
    a, b, i, r = cells(n, 5000, 161)
    t = r.random(5000)[i]
    chip = noise(n, 162, 10, 120, 0.6, 2.5)
    wear = noise(n, 163, 1, 9, 1)
    s = lines(n, 60, 164, 0.10, 0.7, 0.4)
    return (
        gray(
            0.80
            * (1 + 0.10 * (t - 0.5) * (chip > 0.4) - 0.12 * step(chip, 1.7, 0.3) + 0.03 * wear - 0.05 * s)
        ),
        -0.6 * s + 0.05 * chip,
        0.76 + 0.10 * wear + 0.15 * s,
    )


@matter("bark", 0.8, 1024, 0.008)
def _():
    n = 1024
    ridge = noise(n, 171, 3, 60, 0.8, 0.22)
    crack = np.abs(ridge)
    fine = noise(n, 172, 40, 400, 0.4, 0.5)
    return (
        tone(0.62 * (0.68 + 0.28 * np.clip(crack, 0, 1.6) + 0.05 * fine), 1.05, 1, 0.95),
        np.clip(crack, 0, 1.4) + 0.06 * fine,
        0.95 + 0.01 * fine,
    )


@matter("smudges", 1.0, 512, 0.0002)
def _():  # what hands and dust leave on what shines: colour hardly moves
    n = 512
    a = noise(n, 181, 1, 14, 0.9)
    s = lines(n, 40, 182, 0.2, 0.7, 0.5)
    return gray(0.96 * (1 + 0.008 * a)), -0.4 * s, 0.85 + 0.04 * a + 0.1 * s


def cluster(seed, draw, count):
    """What one card of a crown shows: a cluster cut out of the card, each leaf with its shade and its tilt."""

    n = 1024
    rng = np.random.default_rng(seed)
    cut_, shade, tx, ty = (Image.new("F", (n, n), v) for v in (0, 0, 0, 0))
    pens = [ImageDraw.Draw(q) for q in (cut_, shade, tx, ty)]
    for k in range(count):
        t = rng.random() * 2 * np.pi
        r = rng.random() ** 0.6 * 0.43
        at = np.array([0.5 + r * np.cos(t), 0.5 + r * np.sin(t)])
        values = (1, rng.uniform(0.55, 1) * (0.75 + 0.25 * k / count), *rng.normal(0, 0.28, 2))
        for shape, dim in draw(rng, at, t):
            for pen, v in zip(pens, (values[0], values[1] * dim, *values[2:])):
                pen.polygon([tuple(q * n) for q in shape], fill=float(v))

    def small(q):
        return np.asarray(q).reshape(512, 2, 512, 2).mean((1, 3))

    a, c, x, y = map(small, (cut_, shade, tx, ty))
    full = a > 0.02
    c = np.where(full, c / np.maximum(a, 0.02), 0.75)
    q = np.sqrt(x * x + y * y + 1)
    return np.dstack([gray(c * 0.95), a]), np.stack([x / q, y / q, 1 / q], -1), 0.85 + 0 * a


def leaf(at, t, long, wide):
    d = np.array([np.cos(t), np.sin(t)])
    p = np.array([-d[1], d[0]])

    def half(s):
        return [
            at,
            at + d * long * 0.3 + p * wide * s,
            at + d * long * 0.62 + p * wide * 0.8 * s,
            at + d * long,
        ]

    return [(half(1), 1.0), (half(-1), 0.84)]


@matter("leaves", 1.0, 512)
def _():
    return cluster(
        201,
        lambda rng, at, t: leaf(
            at, t + rng.normal(0, 0.8), rng.uniform(0.045, 0.078), rng.uniform(0.012, 0.020)
        ),
        560,
    )


@matter("needles", 1.0, 512)
def _():
    return cluster(
        202,
        lambda rng, at, t: [
            s
            for k in np.linspace(-1.1, 1.1, 11)
            for s in leaf(at, t + k + rng.normal(0, 0.08), rng.uniform(0.06, 0.09), 0.0034)
        ],
        260,
    )


@matter("canopy", 5.0, 512, 0.3)
def _():  # a wood seen from far: heaps of leaves
    n = 512
    a, b, i, r = cells(n, 260, 203)
    t = r.random(260)[i]
    fine = noise(n, 204, 20, 200, 0.4)
    lump = np.clip(1 - a / 0.055, 0, 1)
    return (
        gray(0.62 * (0.45 + 0.62 * lump) * (0.8 + 0.4 * t) * (1 + 0.20 * fine)),
        lump + 0.1 * fine,
        0.95 + 0 * t,
    )


def fallen(seed, count, needles, side):
    """Last autumn's leaves as they lie: oak, tulip tree and beech, needles between; each with its brown and its tilt. It repeats."""
    n, big = 2048, 4096
    rng = np.random.default_rng(seed)
    layers = [Image.new("F", (big, big), v) for v in (0, 0.10, 0.06, 0.035, 0, 0)]
    pens = [ImageDraw.Draw(q) for q in layers]
    browns = np.array([(0.46, 0.27, 0.13), (0.36, 0.20, 0.10), (0.27, 0.155, 0.085), (0.55, 0.37, 0.20), (0.42, 0.31, 0.20)])
    lobes = {
        "oak": [(0, 0.03), (0.12, 0.16), (0.2, 0.09), (0.36, 0.33), (0.45, 0.13), (0.62, 0.36), (0.7, 0.14), (0.86, 0.2), (1, 0.0)],
        "tulip": [(0, 0.04), (0.06, 0.36), (0.34, 0.40), (0.46, 0.27), (0.9, 0.36), (0.8, 0.0)],
        "beech": [(0, 0.02), (0.2, 0.2), (0.45, 0.27), (0.75, 0.17), (1, 0)],
    }
    kinds = rng.choice(["oak", "oak", "beech", "beech", "tulip", "needle"], count + needles)
    for k in range(count + needles):
        needle = k % (1 + count // max(1, needles)) == 0 if needles < count else rng.random() < needles / (count + needles)
        at, t = rng.random(2), rng.random() * 2 * np.pi
        d = np.array([np.cos(t), np.sin(t)])
        p = np.array([-d[1], d[0]])
        depth = 0.5 + 0.5 * k / (count + needles)
        if needle or kinds[k] == "needle":
            long = rng.uniform(0.09, 0.18) / side
            shapes = [[at, at + d * long + p * w * long, at + d * long + p * (w * long + 0.0022 / side), at + p * 0.0022 / side] for w in (-0.06, 0.05)]
            color, tilts = np.array((0.50, 0.29, 0.13)) * rng.uniform(0.7, 1.15) * depth, [(0, 0), (0, 0)]
        else:
            long = rng.uniform(0.07, 0.135) / side
            color = browns[rng.integers(len(browns))] * rng.uniform(0.75, 1.2) * depth
            shapes = [[at + d * a * long + p * b * s * long * rng.uniform(0.9, 1.1) for a, b in lobes[kinds[k]]] for s in (1, -1)]
            lean, fold = rng.normal(0, 0.16, 2), rng.uniform(-0.1, 0.3)
            tilts = [lean + p * fold, lean - p * fold]
        over = [(i, j) for i in (-1, 0, 1) for j in (-1, 0, 1) if -0.06 < at[0] + i < 1.06 and -0.06 < at[1] + j < 1.06]
        for h, (shape, tilt) in enumerate(zip(shapes, tilts)):
            values = (1, *(color * (1 - 0.13 * h)), *tilt)
            for i, j in over:
                points = [((q[0] + i) * big, (q[1] + j) * big) for q in shape]
                for pen, v in zip(pens, values):
                    pen.polygon(points, fill=float(v))
    a, r, g, b, x, y = (np.asarray(q).reshape(n, 2, n, 2).mean((1, 3)) for q in layers)
    q = np.sqrt(x * x + y * y + 1)
    earth = (1 - a)[..., None] * np.array([0.10, 0.06, 0.035])
    lit = np.dstack([r, g, b]) - earth
    return lit + earth, np.stack([x / q, -y / q, 1 / q], -1), 0.88 + 0 * a


@matter("litter", 3.2, 2048)
def _():  # the floor of a wood of leaves and pines
    c, normal, r = fallen(301, 5200, 2600, 3.2)
    return c * (1 + 0.10 * noise(2048, 302, 1, 7, 0.8))[..., None], normal, r


@matter("furrows", 1.0, 1024, 0.016)
def _():  # the bark of an old oak or tulip tree: ridges that part and meet again
    n = 1024
    bend = noise(n, 311, 1, 5, 1.2) * 9
    v, u = np.meshgrid(np.arange(n), np.arange(n), indexing="ij")
    ridge = map_coordinates(noise(n, 312, 4, 11, 0.2, 0.2), [v, u + bend], order=1, mode="wrap")
    fine = noise(n, 313, 30, 300, 0.5, 0.4)
    top = np.clip(np.abs(ridge) * 1.5, 0, 1) ** 0.7
    return tone(0.62 * (0.34 + 0.66 * top) * (1 + 0.11 * fine), 1.04, 1, 0.95), top + 0.07 * fine, 0.95 + 0.01 * fine


def level(*parts):
    """The share of the picture that is lower than each point: 0 to 1, evenly."""
    a = sum(parts)
    q = np.empty(a.size)
    q[np.argsort(a, axis=None)] = np.arange(a.size) / a.size
    return q.reshape(a.shape)


def stain(name, side, share, seed, *bands):
    """Dirt cut out of nothing, denser where `share` says so, from 0 at its foot to 1 at its top."""

    @matter(name, side, 512, 0.0)
    def _():
        n = 512
        v, u = np.meshgrid(1 - (np.arange(n) + 0.5) / n, np.arange(n) / n, indexing="ij")
        q = level(*(w * noise(n, seed + k, *b) for k, (w, *b) in enumerate(bands)))
        a = np.clip((share(u, v) - q) * 14 + 0.5, 0, 1)
        return np.dstack([gray(0.8 + 0.1 * noise(n, seed + 7, 2, 60) * 0.5), a]), 0 * q, 0.92 + 0 * q


stain("grime", 2.0, lambda u, v: 0.78 * (1 - v) ** 1.7, 211, (1, 2, 24, 0.9), (0.8, 20, 200, 0.4))
stain(
    "runs",
    2.4,
    lambda u, v: 0.46 * v**1.2,
    221,
    (1.2, 0.3, 3, 0.3, 0.05),
    (0.5, 2, 9, 0.2, 0.05),
    (0.22, 40, 250, 0.1),
)
stain(
    "rubber", 6.0, lambda u, v: 0.60 * np.sin(np.pi * v) ** 1.2, 231, (0.7, 2, 40, 0.8, 5), (1.0, 30, 250, 0)
)
stain("moss", 1.6, lambda u, v: 0.40 * np.sin(np.pi * v) ** 0.7, 241, (1, 2, 30, 0.8), (0.6, 40, 200, 0.3))


def road_paint(name, lost, seed):
    """Paint laid on a road: it chips over the stones of the asphalt first, then whole flakes go."""

    @matter(name, 1.7, 1024, 0.0004)
    def _():
        n = 1024
        stones = noise(n, seed, 60, 400, 0.2)
        flakes = noise(n, seed + 1, 3, 90, 0.9)
        q = level(0.75 * flakes + 0.55 * stones)
        a = np.clip((q - lost) * 16 + 0.5, 0, 1)
        dirty = noise(n, seed + 2, 2, 40, 0.8)
        return (
            np.dstack([gray(0.80 + 0.05 * dirty + 0.03 * stones), a]),
            a * 0.5 + 0.1 * stones,
            0.80 + 0.05 * dirty,
        )


road_paint("road_paint", 0.10, 251)
road_paint("road_paint_worn", 0.34, 261)
STRIPS = ("grime", "runs", "rubber", "moss")


def srgb(a):
    a = np.clip(a, 0, 1)
    return np.where(a <= 0.0031308, a * 12.92, 1.055 * a ** (1 / 2.4) - 0.055)


def save(name):
    f, side, n, deep = MADE[name]
    c, h, r = f()
    k = n / side * deep
    shape = c[..., 3] if c.shape[-1] == 4 else None
    c = c[..., :3]
    seen = shape > 0.4 if shape is not None else np.ones(c.shape[:2], bool)
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) / 2 * k
    dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) / 2 * k
    q = np.sqrt(dx * dx + dy * dy + 1) if h.ndim == 2 else None
    normal = np.stack([-dx / q, dy / q, 1 / q], -1) if h.ndim == 2 else h
    r = np.clip(r, 0.04, 1)

    def put(a, kind):
        return Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)).save(
            os.path.join(OUT, f"{name}_{kind}.png"), optimize=True
        )

    put(srgb(c) if shape is None else np.dstack([srgb(c), shape]), "color")
    put(normal * 0.5 + 0.5, "normal")
    small = Image.fromarray(
        (np.stack([np.ones_like(r), r, np.ones_like(r)], -1) * 255 + 0.5).astype(np.uint8)
    )
    small.resize((n // 2, n // 2), Image.BOX).save(os.path.join(OUT, f"{name}_rough.png"), optimize=True)
    return dict(
        side=side,
        color=[float(x) for x in np.clip(c, 0, 1)[seen].mean(0)],
        rough=float(r.mean()),
        **({} if shape is None else {"cut": True}),
        **({"strip": True} if name in STRIPS else {}),
        **({"laid": True} if name.startswith("road_paint") else {}),
    )


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    path = os.path.join(PLACE, "matters.json")
    known = {}
    if os.path.exists(path):
        with open(path) as file:
            known = json.load(file)
    names = sys.argv[1:] or list(MADE)
    with ProcessPoolExecutor(4) as p:
        known.update(zip(names, p.map(save, names)))
    with open(path, "w") as file:
        json.dump(known, file, indent=1)
        file.write("\n")
    for q in names:
        print(q, known[q])
