"""What drives in an American street, without anybody's badge. Fronts are towards -y, wheels on z = 0."""

from core import *
from props import clothes, C


def lerp(a, b, t):
    return a + (b - a) * t


def along(points, y):
    """The height at y of a line of points."""
    if y <= points[0][0]:
        return points[0][1]
    for (a, p), (b, q) in zip(points, points[1:]):
        if y <= b:
            return lerp(p, q, (y - a) / max(b - a, 1e-6))
    return points[-1][1]


def hull(
    m,
    top,
    wide,
    wheels,
    R,
    low,
    paint,
    second=None,
    line=0.62,
    crown=0.035,
    tuck=0.06,
    under="black",
    plan=None,
):
    """The lower body: `top` is its upper line, `wide` its half width along y; it bulges at `line` and closes over the hood."""
    front_, back = top[0][0], top[-1][0]
    r = R + 0.075
    ys = {front_, back, *[p[0] for p in top], *[p[0] for p in wide]}
    ys |= {front_ + (back - front_) * i / 40 for i in range(41)}
    for c in wheels:
        ys |= {c + r * math.cos(math.radians(a)) for a in range(0, 181, 12)}
    ys = sorted(y for y in ys if front_ <= y <= back)
    rows = []
    for y in ys:
        foot = low
        for c in wheels:
            if abs(y - c) < r:
                foot = max(foot, R + math.sqrt(max(0, r * r - (y - c) ** 2)))
        t = along(top, y)
        w = along(wide, y)
        mid = max(foot + 0.01, min(t - 0.02, low + (t - low) * line))
        shoulder = max(mid + 0.005, t - 0.055)
        rows.append(
            [
                (w - tuck, foot),
                (w, mid),
                (w - 0.015, shoulder),
                (w - 0.06, t),
                (w * 0.55, t + crown * 0.8),
                (0, t + crown),
            ]
        )
    n = len(rows[0])
    v = [(s * x, y, z) for y, row in zip(ys, rows) for s in (-1, 1) for x, z in row]
    body, belt = [], []
    for i in range(len(ys) - 1):
        a, b = i * 2 * n, (i + 1) * 2 * n
        for k in range(n - 1):
            (belt if k == 0 and second else body).extend(
                [(a + k, a + k + 1, b + k + 1, b + k), (a + n + k, b + n + k, b + n + k + 1, a + n + k + 1)]
            )
    m.add(v, body, paint)
    if second:
        m.add(v, belt, second)
    m.add(v, [(a, a + 2 * n, a + 3 * n, a + n) for a in range(0, (len(ys) - 1) * 2 * n, 2 * n)], under)
    e = (len(ys) - 1) * 2 * n
    m.add(
        v,
        [(*range(n - 1, -1, -1), *range(n, 2 * n)), (*range(e, e + n), *range(e + 2 * n - 1, e + n - 1, -1))],
        paint,
    )
    for c in wheels:  # dark wells, and a lip that catches the light
        for s in (-1, 1):
            m.cyl(r - 0.01, 0.2, (s * (along(wide, c) - 0.26) - 0.1, c, R), "black", axis="x", sides=20)


def wheel(m, x, y, R, rim="steel", white=False, kind="steel", wide=0.23):
    """Its outer face towards the side where x is."""
    s = 1 if x > 0 else -1

    def T(q):
        return x + s * q

    m.tube(
        [
            (
                x - s * wide / 2 * 0,
                y + (R - 0.07) * math.cos(math.tau * k / 22),
                R + (R - 0.07) * math.sin(math.tau * k / 22),
            )
            for k in range(23)
        ],
        0.07,
        "black",
        8,
    )
    m.cyl(R - 0.012, wide * 0.8, (x - wide * 0.4, y, R), "black", axis="x", sides=26)
    f = T(wide * 0.4)

    def put(r, d, p, n=20):
        return m.cyl(r, abs(d), (f if s > 0 else f - abs(d), y, R), p, axis="x", sides=n)

    if white:
        put(R * 0.84, 0.008, "white a", 26)
    put(R * 0.66, 0.012, "iron")
    if kind == "steel":
        put(R * 0.60, 0.02, rim)
        put(R * 0.3, 0.05, "chrome")
        for q in (math.tau * k / 8 for k in range(8)):
            m.cyl(
                0.022,
                0.024,
                (f + (0 if s > 0 else -0.024), y + R * 0.46 * math.cos(q), R + R * 0.46 * math.sin(q)),
                "black",
                axis="x",
                sides=8,
            )
    elif kind == "cap":
        put(R * 0.62, 0.03, "chrome", 28)
        put(R * 0.5, 0.045, rim, 28)
        put(R * 0.16, 0.06, "chrome")
    else:
        put(R * 0.64, 0.014, "gunmetal", 26)
        n = 5
        for k in range(n):
            with m.turned((360 * k / n, 0, 0), (f + s * 0.012, y, R)):
                m.box((0.03, 0.075, R * 0.6), (0, 0, 0.02), rim)
        put(R * 0.17, 0.04, rim, 12)
        m.tube(
            [
                (
                    f + s * 0.012,
                    y + R * 0.62 * math.cos(math.tau * k / 24),
                    R + R * 0.62 * math.sin(math.tau * k / 24),
                )
                for k in range(25)
            ],
            0.014,
            rim,
            5,
        )


def cabin(
    m,
    a,
    b,
    c,
    d,
    z0,
    z1,
    w0,
    w1,
    paint,
    windows,
    front_glass=(0.08, 0.92),
    roof=None,
    glass="glass",
    frames="dark",
):
    """The upper body: from a to d at its foot, b to c at the roof; `windows`: pairs of places along its side, from 0 to 1."""

    def P(u, t, s, o=0):
        return (
            s * (lerp(w0, w1, t) + o),
            lerp(lerp(a, d, u), lerp(b, c, u), t),
            lerp(z0, z1, t),
        )

    e = 0.09
    q = [P(0, 0, -1), P(0, 0, 1), P(1, 0, 1), P(1, 0, -1)] + [
        P(0, 1, -1),
        P(0, 1, 1),
        P(1, 1, 1),
        P(1, 1, -1),
    ]
    i = [(s * (w1 - e), y, z1 + 0.045) for s, y in ((-1, b + e), (1, b + e), (1, c - e), (-1, c - e))]
    m.add(q + i, [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], paint)
    m.add(q + i, [(4, 5, 9, 8), (5, 6, 10, 9), (6, 7, 11, 10), (7, 4, 8, 11), (8, 9, 10, 11)], roof or paint)
    lo, hi = 0.1, 0.9
    for u0, u1 in windows:
        for s in (-1, 1):
            v = [P(u0, lo, s, 0.006), P(u1, lo, s, 0.006), P(u1, hi, s, 0.006), P(u0, hi, s, 0.006)]
            m.add(v, [(0, 1, 2, 3) if s > 0 else (3, 2, 1, 0)], glass)
            m.tube(
                [P(u0, lo, s, 0.008), P(u1, lo, s, 0.008)],
                0.010,
                "chrome" if frames == "chrome" else frames,
                4,
            )
    for u, sign in ((0, -1), (1, 1)):  # the windscreens, front and back
        g_ = front_glass if u == 0 else (0.1, 0.9)
        y0, y1 = lerp(a, d, u), lerp(b, c, u)
        v = [
            (x * lerp(w0, w1, t), lerp(y0, y1, t) + sign * 0.007, lerp(z0, z1, t))
            for x, t in ((-0.88, g_[0]), (0.88, g_[0]), (0.88, g_[1]), (-0.88, g_[1]))
        ]
        m.add(v, [(0, 1, 2, 3) if u == 0 else (3, 2, 1, 0)], glass)
    for x in (-0.5, 0.05):
        m.tube(
            [
                (x, lerp(a, b, 0.1) - 0.02, lerp(z0, z1, 0.1)),
                (x + 0.42, lerp(a, b, 0.2) - 0.025, lerp(z0, z1, 0.2)),
            ],
            0.006,
            "black",
            4,
        )


def lamps(m, y, z, xs, r, paint="white c", shape="round", back=False, ring="chrome"):
    for x in xs:
        for s in (-1, 1):
            if shape == "round":
                m.cyl(r + 0.018, 0.05, (s * x, y - (0.02 if not back else 0.03), z), ring, axis="y", sides=20)
                m.cyl(r, 0.06, (s * x, y - (0.032 if not back else 0.022), z), paint, axis="y", sides=18)
            else:
                m.soft((r[0] + 0.03, 0.06, r[1] + 0.03), (s * x, y, z - r[1] / 2 - 0.015), ring, 0.01)
                m.soft((r[0], 0.075, r[1]), (s * x, y, z - r[1] / 2), paint, 0.012)


def plate(m, y, z, word="RQT 4821", back=True):
    t = 180 if back else 0
    with m.turned((0, 0, t), (0, y, z)):
        m.box((0.31, 0.012, 0.155), (0, 0, 0), "white a")
        m.quad(-0.15, 0.15, 0.118, 0.148, -0.0075, "sign blue")
        m.text(word, (0, -0.008, 0.03), 0.075, "navy", "plain", 0.002, wide=0.27)


def sides(m, wide, y, z, paint, what="handle"):
    for s in (-1, 1):
        m.soft((0.025, 0.15, 0.03), (s * (along(wide, y) + 0.004), y, z), paint, 0.008)


def seams(m, wide, at, z0, z1):
    for y in at:
        for s in (-1, 1):
            m.box((0.008, 0.012, z1 - z0), (s * (along(wide, y) + 0.001), y, z0), "black")


def mirrors(m, w, y, z, paint, big=False):
    for s in (-1, 1):
        m.tube([(s * (w - 0.06), y, z), (s * (w + 0.12), y - 0.02, z + 0.05)], 0.014, "black", 5)
        m.soft((0.17, 0.09, 0.13 if not big else 0.27), (s * (w + 0.16), y - 0.02, z - 0.01), paint, 0.03)
        m.add(
            [
                (s * (w + 0.16) + p, y + 0.027, z + q)
                for p, q in (
                    (0.07, 0.01),
                    (-0.07, 0.01),
                    (-0.07, 0.1 if not big else 0.23),
                    (0.07, 0.1 if not big else 0.23),
                )
            ],
            [(0, 1, 2, 3)],
            "mirror",
        )


def bumper(m, y, z, w, paint="chrome", h=0.16, d=0.14):
    m.soft((w, d, h), (0, y, z), paint, 0.05)
    for s in (-1, 1):
        m.soft((d, 0.34, h), (s * (w / 2 - 0.03), y + (0.14 if y < 0 else -0.14), z), paint, 0.05)


def sedan(m, paint, L=5.3, livery=None, seed=0):
    """The big square sedan of taxis and patrols."""
    f, b = -L / 2, L / 2
    fw, bw = f + 0.98, b - 1.18
    R = 0.345
    top = [
        (f, 0.70),
        (f + 0.06, 0.80),
        (f + 0.5, 0.86),
        (f + 1.55, 0.95),
        (b - 1.2, 0.98),
        (b - 0.1, 0.95),
        (b, 0.86),
    ]
    wide = [(f, 0.84), (f + 0.25, 0.955), (0, 0.985), (b - 0.3, 0.955), (b, 0.86)]
    hull(m, top, wide, (fw, bw), R, 0.24, paint)
    cabin(
        m,
        f + 1.42,
        f + 2.15,
        b - 1.95,
        b - 1.05,
        0.945,
        1.43,
        0.88,
        0.68,
        paint,
        ((0.215, 0.50), (0.53, 0.80)),
        roof=paint,
    )
    for x in (-1, 1):
        for y in (fw, bw):
            wheel(m, x * 0.86, y, R, "steel", kind="steel")
    m.soft((1.0, 0.06, 0.22), (0, f + 0.01, 0.56), "chrome", 0.015)
    for k in range(10):
        m.box((0.012, 0.07, 0.19), (-0.44 + k * 0.098, f + 0.0, 0.575), "black")
    lamps(m, f + 0.02, 0.66, (0.70,), (0.30, 0.17), "white c", "box")
    lamps(m, f + 0.05, 0.66, (0.89,), (0.05, 0.15), "orange", "box", ring="orange")
    lamps(m, b - 0.02, 0.76, (0.70,), (0.34, 0.17), "candy red", "box", True)
    bumper(m, f - 0.02, 0.34, 1.88, paint if livery else "plastic grey")
    bumper(m, b + 0.02, 0.36, 1.88, paint if livery else "plastic grey")
    seams(m, wide, (f + 1.72, f + 2.8, b - 1.62), 0.36, 0.9)
    sides(m, wide, f + 2.62, 0.82, "chrome")
    sides(m, wide, b - 1.78, 0.82, "chrome")
    mirrors(m, 0.93, f + 1.85, 0.99, paint)
    for s in (-1, 1):
        m.box((0.012, L - 1.2, 0.05), (s * 0.99, 0, 0.55), "black")
    plate(m, b + 0.1, 0.56)
    m.tube([(-0.6, b - 0.2, 0.24), (-0.6, b + 0.06, 0.23)], 0.03, "steel")
    if livery == "taxi":
        m.soft((0.62, 0.26, 0.2), (0, f + 2.55, 1.475), "white a", 0.03)
        for y in (f + 2.415,):
            m.text("TAXI", (0, y, 1.51), 0.13, "black", "poster", 0.004)
        for s in (-1, 1):
            for r in range(2):
                for k in range(22):
                    if (k + r) % 2 == 0:
                        m.box(
                            (0.006, 0.11, 0.055), (s * 0.992, f + 1.45 + k * 0.11, 0.66 + r * 0.055), "black"
                        )
            with m.turned((0, 0, 90 * s), (s * 0.995, -0.2, 0)):
                m.text("LEDGER CAB CO.", (0.15 * s, -0.003, 0.80), 0.1, "black", "poster", 0.003)
                m.text("9", (1.35 * s, -0.003, 0.5), 0.2, "black", "poster", 0.003)
    if livery == "police":
        for s in (-1, 1):
            m.box((0.008, 2.5, 0.5), (s * 0.985, 0.12, 0.4), "white a")
        for s in (-1, 1):
            with m.turned((0, 0, 90 * s), (s * 0.993, 0, 0)):
                m.text("NEW SLIME POLICE", (0, -0.004, 0.62), 0.17, "police navy", "poster", 0.004, wide=1.9)
                m.text("EMERGENCY  911", (0, -0.004, 0.46), 0.075, "police navy", "plain", 0.004)
                m.text("NSPD", (1.95 * s, -0.012, 0.60), 0.2, "white a", "poster", 0.004)
                m.text("4127", (-1.72 * s, -0.012, 0.62), 0.13, "white a", "plain", 0.004)
        m.soft((1.2, 0.26, 0.05), (0, f + 2.5, 1.475), "black", 0.01)
        for s in (-1, 1):
            m.soft((0.5, 0.24, 0.09), (s * 0.32, f + 2.5, 1.52), ("sign blue", "sign red")[s > 0], 0.03)
        m.soft((0.16, 0.22, 0.09), (0, f + 2.5, 1.52), "white c", 0.02)
        for s in (-1, 1):
            m.box((0.05, 0.06, 0.5), (s * 0.3, f - 0.13, 0.3), "black")
        m.box((1.0, 0.05, 0.05), (0, f - 0.14, 0.72), "black")
        m.box((1.0, 0.05, 0.05), (0, f - 0.14, 0.45), "black")
        m.cyl(0.055, 0.12, (-0.9, f + 1.75, 1.08), "chrome", 0.07, axis="y", sides=12)
        m.tube([(0.4, b - 0.7, 0.97), (0.42, b - 0.62, 1.75)], 0.004, "black", 4)


def finned(m, paint, second="white a", L=5.65):
    """Late fifties: chrome, fins, two colours, tyres with white walls."""
    f, b = -L / 2, L / 2
    fw, bw = f + 1.0, b - 1.35
    R = 0.36
    top = [
        (f, 0.74),
        (f + 0.08, 0.90),
        (f + 0.9, 0.97),
        (f + 1.75, 1.0),
        (b - 1.6, 1.0),
        (b - 0.12, 0.93),
        (b, 0.80),
    ]
    wide = [(f, 0.90), (f + 0.2, 0.99), (0, 1.0), (b - 0.4, 0.985), (b, 0.93)]
    hull(m, top, wide, (fw, bw), R, 0.22, paint, crown=0.05)
    cabin(
        m,
        f + 1.62,
        f + 2.0,
        b - 2.1,
        b - 1.45,
        0.985,
        1.47,
        0.90,
        0.72,
        paint,
        ((0.17, 0.49), (0.52, 0.83)),
        roof=second,
        frames="chrome",
    )
    for s in (-1, 1):
        q = [(b - 2.0, 1.0), (b - 0.9, 1.13), (b + 0.06, 1.36), (b + 0.02, 0.92), (b - 1.0, 0.93)]
        m.add(
            [(s * x, y, z) for x in (0.86, 0.985) for y, z in q],
            [(0, 1, 2, 3, 4), (9, 8, 7, 6, 5), (0, 5, 6, 1), (1, 6, 7, 2), (2, 7, 8, 3)]
            if s < 0
            else [(4, 3, 2, 1, 0), (5, 6, 7, 8, 9), (1, 6, 5, 0), (2, 7, 6, 1), (3, 8, 7, 2)],
            paint,
        )
        m.tube(
            [(s * 0.925, b - 1.9, 1.015), (s * 0.925, b - 0.9, 1.14), (s * 0.925, b + 0.05, 1.37)],
            0.014,
            "chrome",
            5,
        )
        for _ in ():
            m.lathe([(0.055, 0), (0.045, 0.05), (0.001, 0.15)], (0, 0, 0), "candy red", 12)
        m.cyl(0.06, 0.13, (s * 0.93, b - 0.02, 1.12), "candy red", 0.005, axis="y", sides=12)
        m.cyl(0.05, 0.08, (s * 0.93, b - 0.02, 0.98), "candy red", 0.02, axis="y", sides=12)
        m.add(
            [
                (s * 1.004, y, z)
                for y, z in (
                    (f + 0.5, 0.84),
                    (b - 1.5, 0.84),
                    (b - 0.25, 0.90),
                    (b - 0.25, 0.62),
                    (b - 1.6, 0.68),
                )
            ],
            [(0, 4, 3, 2, 1) if s < 0 else (0, 1, 2, 3, 4)],
            second,
        )
        m.tube(
            [(s * 1.008, f + 0.35, 0.845), (s * 1.008, b - 1.5, 0.845), (s * 1.0, b - 0.15, 0.90)],
            0.012,
            "chrome",
            5,
        )
        m.tube(
            [(s * 1.008, f + 0.5, 0.835), (s * 1.008, b - 1.6, 0.67), (s * 1.0, b - 0.15, 0.61)],
            0.012,
            "chrome",
            5,
        )
        for y in (fw, bw):
            wheel(m, s * 0.87, y, R, paint, True, "cap")
    m.soft((1.7, 0.1, 0.24), (0, f + 0.0, 0.50), "chrome", 0.04)
    for k in range(13):
        m.box((0.02, 0.11, 0.2), (-0.76 + k * 0.127, f - 0.01, 0.52), "black")
    lamps(m, f + 0.02, 0.80, (0.62, 0.80), 0.075)
    bumper(m, f - 0.06, 0.30, 1.96, h=0.2, d=0.2)
    for s in (-1, 1):
        m.cyl(0.07, 0.16, (s * 0.45, f - 0.2, 0.42), "chrome", 0.1, axis="y", sides=14)
    bumper(m, b + 0.04, 0.32, 1.94, h=0.2, d=0.18)
    mirrors(m, 0.94, f + 1.85, 1.0, "chrome")
    seams(m, wide, (f + 1.85, f + 2.95, b - 1.9), 0.34, 0.95)
    sides(m, wide, f + 2.8, 0.88, "chrome")
    m.lathe([(0.035, 0), (0.01, 0.03), (0.03, 0.07), (0.001, 0.16)], (0, f + 0.25, 0.99), "chrome", 8)
    plate(m, b + 0.14, 0.5, "PLX 2207")


def muscle(m, paint, stripe="black", L=4.85, cover=False):
    """Around 1970: a long hood, a short deck, a roof that falls to the tail."""
    f, b = -L / 2, L / 2
    fw, bw = f + 0.92, b - 1.02
    R = 0.345
    top = [
        (f, 0.64),
        (f + 0.05, 0.78),
        (f + 1.1, 0.87),
        (f + 1.95, 0.92),
        (b - 0.95, 0.97),
        (b - 0.12, 0.99),
        (b, 0.90),
    ]
    wide = [(f, 0.87), (f + 0.3, 0.94), (0, 0.93), (bw - 0.2, 0.98), (b - 0.2, 0.95), (b, 0.90)]
    hull(m, top, wide, (fw, bw), R, 0.21, paint)
    cabin(
        m,
        f + 1.82,
        f + 2.52,
        b - 1.75,
        b - 0.55,
        0.915,
        1.29,
        0.84,
        0.62,
        paint,
        ((0.24, 0.56), (0.59, 0.74)),
    )
    for s in (-1, 1):
        for y in (fw, bw):
            wheel(m, s * 0.85, y, R, "chrome", kind="spoke", wide=0.26)
    for s in (-1, 1):  # the stripes follow the hood, the roof and the tail
        for ys in ([f + 0.1 + k * 0.1 for k in range(18)], [b - 0.5 + k * 0.05 for k in range(10)]):
            v = [(s * x, y, along(top, y) + 0.034) for y in ys for x in (0.10, 0.30)]
            m.add(
                v,
                [
                    (
                        (2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2)
                        if s > 0
                        else (2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1)
                    )
                    for i in range(len(ys) - 1)
                ],
                stripe,
            )
        m.flat(*sorted((s * 0.1, s * 0.3)), f + 2.62, b - 1.85, 1.342, stripe)
    m.soft((0.62, 0.7, 0.09), (0, f + 1.15, 0.885), paint, 0.03)
    m.box((0.5, 0.02, 0.05), (0, f + 0.80, 0.91), "black")
    m.box((1.52, 0.06, 0.2), (0, f - 0.0, 0.52), "black")
    for k in range(5):
        m.box((1.46, 0.07, 0.008), (0, f - 0.0, 0.55 + k * 0.035), "gunmetal")
    lamps(m, f - 0.0, 0.62, (0.50, 0.66), 0.072)
    m.soft((1.7, 0.1, 0.09), (0, f - 0.05, 0.36), "chrome", 0.03)
    m.soft((1.7, 0.1, 0.1), (0, b + 0.03, 0.46), "chrome", 0.03)
    m.box((1.6, 0.04, 0.14), (0, b - 0.0, 0.68), "black")
    lamps(m, b + 0.0, 0.75, (0.38, 0.58), (0.17, 0.1), "candy red", "box", True, "black")
    m.soft((1.6, 0.26, 0.04), (0, b - 0.12, 1.05), paint, 0.012)
    for s in (-1, 1):
        m.box((0.05, 0.16, 0.07), (s * 0.6, b - 0.14, 0.99), paint)
    seams(m, wide, (f + 2.0, f + 3.25), 0.32, 0.88)
    sides(m, wide, f + 3.08, 0.78, "chrome")
    mirrors(m, 0.88, f + 2.2, 0.94, paint)
    for s in (-1, 1):
        m.tube([(s * 0.55, b - 0.3, 0.24), (s * 0.55, b + 0.07, 0.24)], 0.04, "chrome", 8)
    plate(m, b + 0.06, 0.5, "RTB 9014")
    for s in (-1, 1):
        m.box((0.01, 1.0, 0.05), (s * 0.955, 0.1, 0.26), "chrome")


def pickup(m, paint, L=5.9, load=True, seed=1, old=False):
    """The full-size truck: a crew cab, a bed, a grille like a wall."""
    f, b = -L / 2, L / 2
    fw, bw = f + 1.02, b - 1.28
    R = 0.42
    bed = b - 1.98
    top = [(f, 0.95), (f + 0.05, 1.14), (f + 1.4, 1.2), (bed, 1.2), (bed + 0.02, 1.27), (b, 1.27)]
    wide = [(f, 0.94), (f + 0.2, 1.0), (0, 1.0), (b, 0.99)]
    hull(m, top[:4], wide, (fw,), R, 0.40, paint, crown=0.03)
    for _ in ():
        pass
    # The bed: two sides, a tailgate, a floor.
    y0, y1 = bed + 0.03, b
    for s in (-1, 1):
        q = (
            [(y0, 0.42)]
            + [(bw - R - 0.08, 0.42)]
            + [
                (bw + (R + 0.08) * math.cos(math.radians(a)), R + (R + 0.08) * math.sin(math.radians(a)))
                for a in range(170, 5, -15)
            ]
            + [(bw + R + 0.08, 0.42), (y1, 0.46), (y1, 1.28), (y0, 1.28)]
        )
        [(y, z) for y, z in q]
        ys = sorted({p[0] for p in q})

        def foot(y):
            return R + math.sqrt(max(0, (R + 0.08) ** 2 - (y - bw) ** 2)) if abs(y - bw) < R + 0.08 else 0.42

        v = [
            (s * x, y, z)
            for y in ys
            for x, z in ((0.90, 1.28), (0.995, 1.28), (1.0, max(foot(y) + 0.01, 0.85)), (0.96, foot(y)))
        ]
        m.add(
            v,
            [
                (
                    (4 * i + k, 4 * i + k + 1, 4 * i + 5 + k, 4 * i + 4 + k)
                    if s < 0
                    else (4 * i + k, 4 * i + 4 + k, 4 * i + 5 + k, 4 * i + k + 1)
                )
                for i in range(len(ys) - 1)
                for k in range(3)
            ],
            paint,
        )
        m.box((0.04, y1 - y0, 0.6), (s * 0.89, (y0 + y1) / 2, 0.68), "plastic grey")
        m.box((0.12, y1 - y0, 0.02), (s * 0.94, (y0 + y1) / 2, 1.28), "black")
        m.cyl(R + 0.06, 0.3, (s * 0.72 - 0.15, bw, R), "black", axis="x", sides=20)
        for y in (fw, bw):
            wheel(
                m,
                s * 0.87,
                y,
                R,
                "chrome" if not old else "steel",
                kind="spoke" if not old else "steel",
                wide=0.27,
            )
        m.box((0.1, 2.1, 0.05), (s * 0.98, -0.55, 0.38), "black")
    m.box((1.8, y1 - y0, 0.05), (0, (y0 + y1) / 2, 0.66), "plastic grey")
    m.box((1.96, 0.06, 0.84), (0, b - 0.02, 0.45), paint)
    m.box((1.8, 0.07, 0.5), (0, bed + 0.04, 0.7), paint)
    m.box((1.9, y1 - y0, 0.06), (0, (y0 + y1) / 2, 0.42), "black")
    with m.turned((0, 0, 180), (0, b + 0.012, 0)):
        m.box((0.3, 0.02, 0.05), (0, 0, 1.12), "black")
        m.text("V8", (0, -0.004, 0.82), 0.14, "gunmetal", "poster", 0.004)
    cabin(
        m,
        f + 1.38,
        f + 1.95,
        bed - 0.06,
        bed - 0.0,
        1.18,
        1.86,
        0.93,
        0.76,
        paint,
        ((0.12, 0.46), (0.50, 0.88)),
    )
    m.soft((1.62, 0.1, 0.5), (0, f + 0.0, 0.62), "chrome", 0.04)
    m.box((1.4, 0.11, 0.38), (0, f - 0.005, 0.68), "black")
    for k in range(3):
        m.box((1.4, 0.12, 0.035), (0, f - 0.008, 0.74 + k * 0.11), "chrome")
    lamps(m, f + 0.03, 1.0, (0.80,), (0.24, 0.3), "white c", "box")
    lamps(m, b + 0.0, 1.03, (0.90,), (0.14, 0.38), "candy red", "box", True)
    bumper(m, f - 0.04, 0.42, 1.98, h=0.24, d=0.18)
    bumper(m, b + 0.08, 0.44, 1.94, h=0.2, d=0.16)
    mirrors(m, 0.96, f + 1.85, 1.24, "black", True)
    seams(m, wide, (f + 1.62, f + 2.78, bed - 0.1), 0.55, 1.16)
    sides(m, wide, f + 2.6, 1.06, "chrome")
    sides(m, wide, bed - 0.28, 1.06, "chrome")
    plate(m, b + 0.17, 0.47, "CKW 3386")
    m.tube([(0.9, f + 1.5, 1.2), (0.93, f + 1.6, 2.1)], 0.004, "black", 4)
    if load:
        for k in range(5):
            m.box((0.05, 1.75, 0.12), (-0.5 + k * 0.06, bed + 1.0, 0.72 + k * 0.02), "wood pale")
        m.soft((0.6, 0.4, 0.3), (0.45, bed + 0.4, 0.71), "gunmetal", 0.03)
        m.cyl(0.16, 0.4, (0.5, b - 0.5, 0.71), "orange", sides=14)
        clothes(m, 0.1, bed + 1.2, 0.71, seed, 2, 0.15, ("sign blue",))
        for k in range(3):
            m.lathe(
                [(0.17, 0), (0.05, 0.5), (0.03, 0.52)],
                (-0.1, b - 0.5 - k * 0.02, 0.71 + k * 0.08),
                "hi vis",
                14,
            )


def suv(m, paint, L=5.3):
    f, b = -L / 2, L / 2
    fw, bw = f + 0.95, b - 1.08
    R = 0.41
    top = [(f, 0.86), (f + 0.05, 1.04), (f + 1.35, 1.12), (b - 0.05, 1.12), (b, 1.02)]
    wide = [(f, 0.92), (f + 0.2, 0.99), (0, 1.0), (b - 0.1, 0.98), (b, 0.94)]
    hull(m, top, wide, (fw, bw), R, 0.34, paint)
    cabin(
        m,
        f + 1.3,
        f + 1.9,
        b - 0.22,
        b - 0.04,
        1.10,
        1.82,
        0.94,
        0.78,
        paint,
        ((0.12, 0.37), (0.40, 0.64), (0.67, 0.93)),
        glass="screen",
    )
    for s in (-1, 1):
        for y in (fw, bw):
            wheel(m, s * 0.87, y, R, "chrome", kind="spoke", wide=0.26)
    m.soft((1.3, 0.1, 0.34), (0, f + 0.0, 0.66), "chrome", 0.03)
    m.box((1.2, 0.11, 0.26), (0, f - 0.005, 0.70), "black")
    for k in range(11):
        m.box((0.03, 0.12, 0.26), (-0.55 + k * 0.11, f - 0.01, 0.70), "chrome")
    lamps(m, f + 0.03, 0.93, (0.78,), (0.28, 0.18), "white c", "box")
    bumper(m, f - 0.02, 0.38, 1.96, paint, 0.24)
    bumper(m, b + 0.02, 0.40, 1.92, paint, 0.24)
    lamps(m, b - 0.0, 1.1, (0.88,), (0.13, 0.5), "candy red", "box", True)
    mirrors(m, 0.95, f + 1.75, 1.16, paint, True)
    seams(m, wide, (f + 1.6, f + 2.7, b - 1.5), 0.5, 1.08)
    sides(m, wide, f + 2.52, 0.98, paint)
    sides(m, wide, b - 1.7, 0.98, paint)
    for s in (-1, 1):
        m.tube([(s * 0.7, f + 2.1, 1.93), (s * 0.7, b - 0.4, 1.93)], 0.02, "chrome", 6)
    plate(m, b + 0.1, 0.74, "SVN 7150")
    m.box((0.1, 2.6, 0.04), (0.99, -0.0, 0.34), "black")
    m.box((0.1, 2.6, 0.04), (-0.99, 0, 0.34), "black")


def wagon(m, paint, L=5.45):
    """The family's car of 1978, its sides in false wood."""
    f, b = -L / 2, L / 2
    fw, bw = f + 1.0, b - 1.25
    R = 0.345
    top = [(f, 0.74), (f + 0.05, 0.86), (f + 1.5, 0.93), (b - 0.05, 0.97), (b, 0.9)]
    wide = [(f, 0.92), (f + 0.15, 0.97), (b - 0.1, 0.97), (b, 0.93)]
    hull(m, top, wide, (fw, bw), R, 0.24, paint, crown=0.02)
    cabin(
        m,
        f + 1.5,
        f + 2.15,
        b - 0.35,
        b - 0.06,
        0.93,
        1.43,
        0.89,
        0.70,
        paint,
        ((0.17, 0.40), (0.43, 0.64), (0.67, 0.94)),
        frames="chrome",
    )
    for s in (-1, 1):
        for p, q in ((f + 0.15, fw - 0.5), (fw + 0.5, bw - 0.5), (bw + 0.5, b - 0.12)):
            m.add(
                [(s * 0.978, y0, z) for y0, z in ((p, 0.52), (q, 0.52), (q, 0.82), (p, 0.82))],
                [(0, 1, 2, 3) if s > 0 else (3, 2, 1, 0)],
                "wood red",
            )
        m.tube([(s * 0.985, f + 0.1, 0.84), (s * 0.985, b - 0.1, 0.84)], 0.012, "wood pale", 4)
        for y in (fw, bw):
            wheel(m, s * 0.86, y, R, "steel", True, "cap")
        m.tube([(s * 0.62, f + 2.4, 1.53), (s * 0.62, b - 0.5, 1.53)], 0.014, "chrome", 5)
    for y in (f + 2.6, b - 1.6, b - 0.7):
        m.tube([(-0.62, y, 1.53), (0.62, y, 1.53)], 0.012, "chrome", 5)
    m.soft((0.9, 0.62, 0.24), (-0.05, b - 1.2, 1.55), "maroon", 0.04)
    m.soft((0.6, 0.5, 0.2), (0.1, f + 2.9 + 0.2, 1.55), "teal", 0.05)
    plug = [(-0.55, b - 1.2, 1.55), (-0.05, b - 1.2, 1.82), (0.5, b - 1.2, 1.55)]
    m.tube(plug, 0.008, "yellow", 4)
    m.box((1.0, 0.06, 0.2), (0, f - 0.0, 0.58), "chrome")
    for k in range(5):
        m.box((0.95, 0.07, 0.012), (0, f - 0.0, 0.61 + k * 0.035), "black")
    lamps(m, f + 0.0, 0.69, (0.62, 0.80), (0.15, 0.13), "white c", "box")
    lamps(m, b + 0.0, 0.82, (0.86,), (0.11, 0.3), "candy red", "box", True)
    bumper(m, f - 0.04, 0.34, 1.9)
    bumper(m, b + 0.04, 0.36, 1.9)
    mirrors(m, 0.92, f + 1.95, 0.97, "chrome")
    seams(m, wide, (f + 1.75, f + 2.75, b - 1.75), 0.35, 0.9)
    plate(m, b + 0.13, 0.55, "QHD 6642")


def step_van(m, paint="delivery brown", word="TRI-STATE\nPARCEL", ink="brass", L=6.4):
    f, b = -L / 2, L / 2
    W = 1.06
    fw, bw = f + 0.95, b - 1.45
    R = 0.42
    m.soft((2 * W, L - 1.0, 2.35), (0, 0.5, 0.62), paint, 0.05)
    m.prism  # the box
    v = [
        (s * W, y, z)
        for s in (-1, 1)
        for y, z in (
            (f + 1.02, 0.62),
            (f + 0.08, 0.62),
            (f + 0.02, 1.25),
            (f + 0.35, 1.5),
            (f + 0.75, 2.75),
            (f + 1.02, 2.9),
        )
    ]
    m.add(
        v,
        [
            (5, 4, 3, 2, 1, 0),
            (6, 7, 8, 9, 10, 11),
            (0, 1, 7, 6),
            (1, 2, 8, 7),
            (2, 3, 9, 8),
            (3, 4, 10, 9),
            (4, 5, 11, 10),
        ],
        paint,
    )
    m.add(
        [
            (s, lerp(f + 0.35, f + 0.75, t) - 0.008, lerp(1.5, 2.75, t))
            for s, t in ((-0.98, 0.06), (0.98, 0.06), (0.94, 0.72), (-0.94, 0.72))
        ],
        [(0, 1, 2, 3)],
        "glass",
    )
    for s in (-1, 1):
        m.add(
            [
                (s * (W + 0.006), y, z)
                for y, z in ((f + 0.62, 1.45), (f + 1.35, 1.45), (f + 1.35, 2.35), (f + 0.9, 2.35))
            ],
            [(0, 1, 2, 3) if s > 0 else (3, 2, 1, 0)],
            "glass",
        )
        m.box((0.01, 0.015, 2.0), (s * (W + 0.002), f + 1.5, 0.7), "black")
        for y in (fw, bw):
            wheel(m, s * 0.88, y, R, "steel", kind="steel", wide=0.27)
        for y in (fw, bw):
            m.cyl(R + 0.07, 0.06, (s * (W - 0.02) - 0.03, y, R), "black", axis="x", sides=22)
        if s > 0:
            mirrors(m, W, f + 0.55, 1.75, "black", True)
    for s in (-1, 1):
        with m.turned((0, 0, 90 * s), (s * (W + 0.004), 0.8, 0)):
            m.text(word, (0, -0.004, 1.35), 1.0, ink, "slab", 0.004, wide=3.4)
            m.quad(-2.2, 2.2, 1.05, 1.12, -0.003, ink)
    m.box((1.9, 0.1, 0.3), (0, f + 0.0, 0.75), "black")
    lamps(m, f + 0.04, 1.0, (0.82,), 0.1)
    bumper(m, f - 0.04, 0.42, 2.05, "black", 0.2)
    bumper(m, b + 0.04, 0.42, 2.0, "black", 0.2)
    for s in (-1, 1):
        m.box((0.98, 0.03, 2.0), (s * 0.5, b + 0.0, 0.75), paint)
    for s in (-1, 1):
        m.box((0.04, 0.06, 0.3), (s * 0.06, b + 0.03, 1.6), "chrome")
    lamps(m, b + 0.0, 0.9, (0.95,), 0.06, "candy red", back=True)
    plate(m, b + 0.13, 0.46, "AP 40718")
    for x in (-0.4, 0, 0.4):
        m.soft((0.08, 0.06, 0.04), (x, f + 1.0, 2.96), "orange", 0.01)


def school_bus(m, L=9.6):
    p = "school bus"
    f, b = -L / 2, L / 2
    W = 1.16
    fw, bw = f + 1.2, b - 2.3
    R = 0.46
    y0 = f + 2.0
    m.soft((2 * W, b - y0, 1.95), (0, (b + y0) / 2, 0.72), p, 0.06)
    n = 14
    arc_ = [(W * math.cos(math.pi * k / n), 2.6 + 0.38 * math.sin(math.pi * k / n)) for k in range(n + 1)]
    v = [(x, y, z) for y in (y0, b) for x, z in arc_]
    m.add(v, [(k, k + 1, n + 2 + k, n + 1 + k) for k in range(n)], "white a")
    m.add(v, [tuple(range(n, -1, -1)), tuple(range(n + 1, 2 * n + 2))], p)
    hull(
        m,
        [(f, 0.95), (f + 0.06, 1.25), (f + 1.0, 1.42), (y0 + 0.1, 1.5)],
        [(f, 0.80), (f + 0.3, 0.92), (y0, 1.0)],
        (fw,),
        R,
        0.5,
        p,
    )
    m.box((1.0, 0.08, 0.55), (0, f - 0.0, 0.72), "black")
    for k in range(5):
        m.box((0.95, 0.09, 0.02), (0, f - 0.0, 0.78 + k * 0.1), "chrome")
    lamps(m, f + 0.02, 1.05, (0.70,), 0.1)
    bumper(m, f - 0.05, 0.48, 2.2, "black", 0.24)
    bumper(m, b + 0.05, 0.48, 2.25, "black", 0.24)
    m.quad(-1.04, 1.04, 1.62, 2.5, y0 - 0.008, "glass")
    m.box((0.05, 0.03, 0.9), (0, y0 - 0.01, 1.6), p)
    m.soft((1.5, 0.06, 0.3), (0, y0 - 0.01, 2.6), p, 0.02)
    m.text("SCHOOL BUS", (0, y0 - 0.045, 2.65), 0.2, "black", "poster", 0.004)
    for s in (-1, 1):
        for k in range(9):
            y = y0 + 0.75 + k * 0.74
            (s < 0 and k == 99) or m.box((0.012, 0.60, 0.62), (s * W, y, 1.78), "glass")
            m.box((0.016, 0.60, 0.02), (s * W, y, 2.08), p)
        for z in (0.95, 1.32, 1.66):
            m.box((0.03, b - y0 - 0.1, 0.05), (s * (W + 0.005), (b + y0) / 2, z), "black")
        for y in (fw, bw):
            wheel(m, s * 0.95, y, R, "steel", kind="steel", wide=0.28)
        m.cyl(R + 0.1, 0.1, (s * (W - 0.03) - 0.05, bw, R), "black", axis="x", sides=24)
        m.tube([(s * 0.8, f + 0.2, 1.2), (s * 1.25, f + 0.1, 1.55)], 0.014, "black")
        m.soft((0.18, 0.08, 0.28), (s * 1.28, f + 0.1, 1.5), "black", 0.03)
        with m.turned((0, 0, 90 * s), (s * (W + 0.02), (b + y0) / 2, 0)):
            m.text("NEW SLIME CITY SCHOOLS", (0, -0.004, 1.42), 0.16, "black", "poster", 0.004)
    for s in (-1, 1):
        m.cyl(0.09, 0.05, (s * 0.85, y0 - 0.06, 2.78), "candy red" if s > 0 else "orange", axis="y", sides=14)
    for s in (-1, 1):
        m.cyl(0.09, 0.05, (s * 0.85, b, 2.72), "candy red", axis="y", sides=14)
    with m.turned((0, 0, 0), (-W - 0.06, y0 + 0.9, 1.25)):
        m.cyl(0.23, 0.02, (0, 0, 0), "sign red", axis="x", sides=8)
    with m.turned((0, 0, 180), (0, b + 0.01, 0)):
        m.box((0.7, 0.03, 1.7), (0, 0, 0.85), p)
        m.quad(-0.3, 0.3, 1.75, 2.35, -0.03, "glass")
        for s in (-1, 1):
            m.quad(s * 0.72 - 0.3, s * 0.72 + 0.3, 1.75, 2.35, -0.012, "glass")
        m.text("EMERGENCY DOOR", (0, -0.035, 1.55), 0.08, "black", "poster", 0.003)
    m.solid(-W, W, f, b, 0, 2.9)


def bucket_truck(m):
    """The truck of the power company, its arm folded: they are waiting for a part, too."""
    p = "work white"
    L = 7.2
    f, b = -L / 2, L / 2
    fw, bw = f + 1.15, b - 1.7
    R = 0.47
    hull(
        m,
        [(f, 1.05), (f + 0.06, 1.3), (f + 1.2, 1.4), (f + 2.6, 1.42)],
        [(f, 0.92), (f + 0.3, 1.0), (f + 2.6, 1.02)],
        (fw,),
        R,
        0.5,
        p,
    )
    cabin(m, f + 1.25, f + 1.75, f + 2.5, f + 2.6, 1.38, 2.15, 0.96, 0.82, p, ((0.14, 0.8),))
    m.box((2.1, L - 2.75, 0.5), (0, f + 2.75 + (L - 2.75) / 2, 0.75), p)
    m.box((0.9, L - 0.3, 0.2), (0, 0.1, 0.5), "black")
    for s in (-1, 1):
        m.box((0.45, L - 2.8, 0.75), (s * 0.83, f + 2.75 + (L - 2.75) / 2, 1.2), p)
        for k in range(5):
            m.box((0.01, 0.7, 0.55), (s * 1.06, f + 3.2 + k * 0.82, 1.3), "white b")
        for k in range(5):
            m.box((0.02, 0.12, 0.03), (s * 1.065, f + 3.2 + k * 0.82, 1.72), "chrome")
        m.box((0.012, L - 2.8, 0.1), (s * 1.062, f + 2.75 + (L - 2.75) / 2, 1.05), "hi vis")
        for y in (fw, bw):
            wheel(m, s * 0.88, y, R, "steel", kind="steel", wide=0.3)
    for s in (-1, 1):
        with m.turned((0, 0, 90 * s), (s * 1.03, f + 1.9, 0)):
            m.text("NEW SLIME POWER\n& LIGHT", (0, -0.004, 0.78), 0.34, "sign blue", "poster", 0.004)
    m.cyl(0.32, 0.7, (0, b - 2.6, 1.25), "hi vis", sides=18)
    m.tube([(0, b - 2.6, 2.0), (0, b - 0.3, 2.35)], 0.13, p, 8)
    m.tube([(0, b - 0.3, 2.5), (0.0, f + 1.2, 2.72)], 0.10, p, 8)
    m.cyl(0.16, 0.3, (-0.15, b - 0.3, 2.42), "iron", axis="x", sides=14)
    m.soft((0.62, 0.62, 0.95), (0.0, f + 0.9, 2.3), "hi vis", 0.06)
    m.box((0.5, 0.5, 0.02), (0, f + 0.9, 3.25), "black")
    m.box((1.0, 0.1, 0.3), (0, f, 0.82), "black")
    lamps(m, f + 0.02, 1.1, (0.76,), (0.24, 0.2), "white c", "box")
    bumper(m, f - 0.05, 0.5, 2.05, "chrome", 0.24)
    bumper(m, b + 0.03, 0.5, 2.05, "black", 0.2)
    m.soft((0.9, 0.2, 0.1), (0, f + 1.95, 2.2), "orange", 0.03)
    mirrors(m, 0.98, f + 1.65, 1.5, "black", True)
    for k in range(4):
        m.lathe(
            [(0.17, 0), (0.05, 0.55), (0.03, 0.57)], (-0.75, b + 0.0 - 0.2, 1.98 + k * 0.07), "hi vis", 14
        )
    plate(m, b + 0.14, 0.52, "GV 10552")
    m.solid(-1.05, 1.05, f, b, 0, 2.6)


def box_truck(m):
    L = 6.6
    f, b = -L / 2, L / 2
    fw, bw = f + 1.0, b - 1.6
    R = 0.42
    hull(
        m,
        [(f, 0.95), (f + 0.06, 1.15), (f + 1.05, 1.25), (f + 2.0, 1.28)],
        [(f, 0.9), (f + 0.3, 0.98), (f + 2, 1.0)],
        (fw,),
        R,
        0.42,
        "work white",
    )
    cabin(m, f + 1.05, f + 1.5, f + 1.95, f + 2.0, 1.25, 1.98, 0.94, 0.80, "work white", ((0.14, 0.85),))
    m.soft((2.2, L - 2.1, 2.3), (0, 1.05, 0.85), "work white", 0.03)
    m.box((2.22, L - 2.1, 0.3), (0, 1.05, 0.9), "sunset")
    m.box((2.1, 1.0, 0.75), (0, f + 1.65, 2.4), "work white")
    m.box((0.9, L - 0.4, 0.2), (0, 0.1, 0.5), "black")
    for s in (-1, 1):
        with m.turned((0, 0, 90 * s), (s * 1.112, 1.05, 0)):
            m.text("MOVE IT YOURSELF", (0, -0.004, 2.2), 0.42, "sunset", "poster", 0.004, wide=3.9)
            m.text("$29.95 A DAY", (0, -0.004, 1.6), 0.26, "navy", "poster", 0.004)
            m.quad(-2.1, 2.1, 2.05, 2.09, -0.004, "navy")
        for y in (fw, bw):
            wheel(m, s * 0.87, y, R, "steel", kind="steel", wide=0.27)
    m.box((1.1, 0.1, 0.3), (0, f, 0.66), "black")
    lamps(m, f + 0.02, 0.98, (0.74,), (0.26, 0.2), "white c", "box")
    bumper(m, f - 0.04, 0.42, 1.96)
    mirrors(m, 0.96, f + 1.4, 1.35, "black", True)
    for k in range(8):
        m.box((2.0, 0.02, 0.03), (0, b + 0.0, 1.0 + k * 0.26), "steel")
    m.box((2.05, 0.35, 0.05), (0, b + 0.15, 0.62), "steel")
    lamps(m, b + 0.02, 0.78, (0.95,), 0.06, "candy red", back=True)
    plate(m, b + 0.34, 0.6, "TR 88216")
    m.solid(-1.1, 1.1, f, b, 0, 3.1)


def motorcycle(m, paint="burgundy"):
    f, b = -0.82, 0.78
    R = 0.33
    for y in (f, b):
        m.tube(
            [
                (
                    0,
                    y + (R - 0.06) * math.cos(math.tau * k / 24),
                    R + (R - 0.06) * math.sin(math.tau * k / 24),
                )
                for k in range(25)
            ],
            0.062,
            "black",
            8,
        )
        m.cyl(0.05, 0.1, (-0.05, y, R), "chrome", axis="x", sides=12)
        for q in (math.tau * k / 16 for k in range(16)):
            m.tube([(0, y, R), (0, y + 0.24 * math.cos(q), R + 0.24 * math.sin(q))], 0.003, "chrome", 3)
    for x in (-0.09, 0.09):
        m.tube([(x, f, R), (x, -0.38, 1.0)], 0.022, "chrome")
    m.tube(
        [(-0.42, -0.2, 1.05), (-0.3, -0.38, 1.02), (0.3, -0.38, 1.02), (0.42, -0.2, 1.05)], 0.014, "chrome"
    )
    m.cyl(0.1, 0.14, (0, -0.52, 0.92), "chrome", 0.06, axis="y", sides=16)
    m.lathe([(0.001, -0.1), (0.13, -0.02), (0.12, 0.1), (0.001, 0.16)], (0, -0.12, 0.80), paint, 14)
    m.soft((0.24, 0.5, 0.16), (0, -0.1, 0.74), paint, 0.07)
    m.soft((0.28, 0.36, 0.1), (0, 0.28, 0.68), "black", 0.04)
    m.soft((0.22, 0.3, 0.1), (0, 0.6, 0.72), "black", 0.04)
    m.cyl(0.13, 0.34, (0, -0.08, 0.36), "chrome", sides=14)
    with m.turned((38, 0, 0), (0, 0.02, 0.42)):
        m.cyl(0.1, 0.3, (0, 0, 0), "steel bright", sides=14)
    with m.turned((-38, 0, 0), (0, 0.02, 0.42)):
        m.cyl(0.1, 0.3, (0, 0, 0), "steel bright", sides=14)
    m.soft((0.24, 0.4, 0.22), (0, 0.1, 0.24), "gunmetal", 0.04)
    for s in (1,):
        m.tube([(s * 0.14, 0.0, 0.3), (s * 0.17, 0.3, 0.24), (s * 0.17, 0.95, 0.26)], 0.035, "chrome")
    m.soft((0.16, 0.5, 0.06), (0, 0.74, 0.68), paint, 0.03)
    m.soft((0.16, 0.36, 0.05), (0, f - 0.02, 0.67), paint, 0.02)
    m.cyl(0.05, 0.05, (0, 0.98, 0.72), "candy red", axis="y", sides=12)
    for s in (-1, 1):
        m.soft((0.13, 0.36, 0.28), (s * 0.2, 0.66, 0.42), "wood dark", 0.04)
    m.tube([(-0.1, 0.1, 0.3), (-0.28, 0.16, 0.0)], 0.012, "chrome")
    m.solid(-0.3, 0.3, -1.05, 1.05, 0, 1.0)


def flat_tyre(m, paint="champagne"):
    """A sedan that has seen better days: a door of another colour, a spare wheel, a window in tape."""
    sedan(m, paint, 5.0)
    [
        m.add(
            [(0.992, y, z) for y, z in ((-0.78, 0.36), (0.24, 0.36), (0.24, 0.9), (-0.78, 0.9))],
            [(0, 1, 2, 3)],
            "primer",
        )
    ]
    m.box((0.02, 0.5, 0.02), (0.90, 0.6, 1.02), "steel")


def under_cover(m):
    """A car under its tarpaulin, whose shape tells what it is."""
    f, b = -2.45, 2.45
    top = [
        (f, 0.60),
        (f + 0.15, 0.84),
        (f + 1.7, 0.95),
        (f + 2.5, 1.33),
        (b - 1.7, 1.34),
        (b - 0.6, 1.02),
        (b, 0.8),
    ]
    ys = [f - 0.04 + (b - f + 0.08) * k / 30 for k in range(31)]
    C(3)
    v = []
    for i, y in enumerate(ys):
        t = along(top, y) + 0.02
        w = 0.95 if t < 1.05 else 0.86
        fold = 0.035 * math.sin(i * 1.9)
        v += [
            (-1.02 - fold, y, 0.06),
            (-1.0 + fold * 0.5, y, 0.55),
            (-w, y, min(t, 0.98)),
            (-w * 0.74, y, t),
            (0, y, t + 0.03),
            (w * 0.74, y, t),
            (w, y, min(t, 0.98)),
            (1.0 - fold * 0.5, y, 0.55),
            (1.02 + fold, y, 0.06),
        ]
    m.add(
        v,
        [(9 * i + k, 9 * i + k + 1, 9 * i + 10 + k, 9 * i + 9 + k) for i in range(30) for k in range(8)],
        "sage",
    )
    e = 270
    m.add(v, [tuple(range(8, -1, -1)), tuple(range(e, e + 9))], "sage")
    for y in (-1.2, 1.3):
        m.tube([(-1.03, y, 0.3), (0, y, along(top, y) + 0.07), (1.03, y, 0.3)], 0.01, "orange", 4)
    m.solid(-1, 1, f, b, 0, 1.35)


def boxed(m, build, w, l, h, *a, **k):
    build(m, *a, **k)
    m.solid(-w / 2, w / 2, -l / 2, l / 2, 0, h)


CARS = dict(
    st_car_taxi=(sedan, 1.95, 5.3, 1.5, "cab yellow", 5.3, "taxi"),
    st_car_police=(sedan, 1.95, 5.3, 1.5, "police navy", 5.3, "police"),
    st_car_sedan=(sedan, 1.95, 5.3, 1.5, "burgundy"),
    st_car_finned=(finned, 2.0, 5.65, 1.5, "seafoam"),
    st_car_muscle=(muscle, 1.9, 4.85, 1.35, "sunset"),
    st_car_muscle_blue=(muscle, 1.9, 4.85, 1.35, "navy", "white a"),
    st_car_pickup=(pickup, 2.0, 5.9, 1.95, "candy red"),
    st_car_pickup_white=(pickup, 2.0, 5.9, 1.95, "work white", 5.9, False, 1, True),
    st_car_suv=(suv, 2.0, 5.3, 1.9, "gunmetal"),
    st_car_wagon=(wagon, 1.95, 5.45, 1.5, "champagne"),
    st_car_van=(step_van, 2.12, 6.4, 2.9),
    st_car_old=(flat_tyre, 1.95, 5.0, 1.5),
)


def add_to(T):
    for n, (f, w, l, h, *a) in CARS.items():
        T[n] = (boxed, (f, w, l, h, *a), {})
    for n, f in dict(
        st_car_bus=school_bus,
        st_car_power=bucket_truck,
        st_car_moving=box_truck,
        st_motorcycle=motorcycle,
        st_car_cover=under_cover,
    ).items():
        T[n] = (f, (), {})
