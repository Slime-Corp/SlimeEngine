"""The road and its walks: several ages of asphalt, what was dug and closed again, worn paint, kerbs of granite, pavers that roots lift. World's axes: x east, z south."""

from core import *
from street import outline

MATERIALS.update(
    {
        "asphalt old": P(0.142, 0.138, 0.130, r=0.92),
        "asphalt mid": P(0.098, 0.096, 0.094, r=0.86),
        "asphalt new": P(0.038, 0.038, 0.041, r=0.72),
        "asphalt patch": P(0.056, 0.055, 0.056, r=0.8),
        "asphalt track": P(0.074, 0.073, 0.074, r=0.62),
        "asphalt pale": P(0.140, 0.136, 0.128, r=0.95),
        "sealant": P(0.014, 0.013, 0.013, r=0.45),
        "crack": P(0.028, 0.026, 0.024, r=1),
        "grit": P(0.185, 0.170, 0.145, r=1),
        "oil spot": P(0.030, 0.029, 0.030, r=0.5),
        "granite a": P(0.34, 0.335, 0.325, r=0.85),
        "granite b": P(0.29, 0.285, 0.28, r=0.85),
        "granite c": P(0.40, 0.39, 0.375, r=0.85),
        "hex a": P(0.305, 0.295, 0.275, r=0.9),
        "hex b": P(0.265, 0.255, 0.24, r=0.9),
        "hex c": P(0.345, 0.33, 0.305, r=0.9),
        "hex d": P(0.225, 0.22, 0.205, r=0.9),
        "walk a": P(0.40, 0.385, 0.35, r=0.9),
        "walk b": P(0.355, 0.34, 0.31, r=0.9),
        "walk c": P(0.445, 0.43, 0.39, r=0.9),
        "walk new": P(0.50, 0.49, 0.455, r=0.9),
        "gum": P(0.085, 0.080, 0.076, r=0.95),
        "tactile": P(0.36, 0.085, 0.045, r=0.8),
        "spray blue": P(0.02, 0.20, 0.62, r=0.8),
        "spray orange": P(0.86, 0.20, 0.015, r=0.8),
        "spray yellow": P(0.80, 0.58, 0.02, r=0.8),
        "spray red": P(0.70, 0.03, 0.03, r=0.8),
        "spray white": P(0.68, 0.68, 0.66, r=0.8),
        "spray green": P(0.03, 0.36, 0.10, r=0.8),
        "yellow worn": P(0.44, 0.285, 0.055, r=0.8),
        "white worn": P(0.42, 0.415, 0.39, r=0.8),
        "cast iron": P(0.105, 0.085, 0.070, r=0.6, m=0.4),
        "cast iron worn": P(0.20, 0.175, 0.15, r=0.45, m=0.6),
        "plate steel": P(0.150, 0.115, 0.088, r=0.55, m=0.6),
        "clay": P(0.36, 0.145, 0.070, r=1),
        "clay thin": P(0.27, 0.150, 0.095, r=1),
        "brick walk a": P(0.27, 0.095, 0.062, r=0.9),
        "brick walk b": P(0.22, 0.078, 0.052, r=0.9),
        "brick walk c": P(0.31, 0.12, 0.08, r=0.9),
        "tile blue": P(0.035, 0.085, 0.22, r=0.3),
    }
)


def f(m, x0, x1, z0, z1, h, c):
    m.flat(*sorted((x0, x1)), *sorted((-z0, -z1)), h, c)


def poly(m, pts, h, c):
    """A flat shape on the ground, whichever way its points turn."""
    v = [(x, -z, h) for x, z in pts]
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(v, v[1:] + v[:1]))
    m.add(v if area > 0 else v[::-1], [tuple(range(len(v)))], c)


def blot(m, x, z, w, d, h, c, seed, rough=0.25, n=18):
    poly(m, [(x + a, z + b) for a, b in outline(seed, w, d, n, rough)], h, c)


def ribbon(m, pts, w, h, c, pick=None):
    """A line on the ground whose width varies a little."""
    v = []
    for i, (x, z) in enumerate(pts):
        a, b = pts[max(0, i - 1)], pts[min(len(pts) - 1, i + 1)]
        dx, dz = b[0] - a[0], b[1] - a[1]
        l = math.hypot(dx, dz) or 1
        k = w / 2 * (pick.uniform(0.6, 1.35) if pick else 1)
        v += [(x - dz / l * k, -(z + dx / l * k), h), (x + dz / l * k, -(z - dx / l * k), h)]
    m.add(v, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(len(pts) - 1)], c)
    m.add(v, [(2 * i + 2, 2 * i + 3, 2 * i + 1, 2 * i) for i in range(len(pts) - 1)], c)


def wander(pick, x, z, a, n, step=0.3, bend=0.45):
    pts = [(x, z)]
    for _ in range(n):
        b = a + pick.uniform(-bend, bend)
        x += math.cos(b) * step
        z += math.sin(b) * step
        pts.append((x, z))
    return pts


def write(m, words, x, z, high, h, c, turn=0, font="brush", wide=None):
    """Words on the ground; at 0 they are read looking north."""
    with m.turned((0, 0, turn), (x, -z, h)):
        with m.turned((-90, 0, 0)):
            m.text(words, (0, 0, 0), high, c, font, 0.001, wide=wide)


def worn_line(m, x0, x1, z0, z1, h, c, pick, keep=0.93, step=0.34):
    """A line of road paint; its picture holds what tyres have eaten, more of it when little is kept."""
    f(m, x0, x1, z0, z1, h, "white worn" if c == "road white" and keep < 0.9 else c)


def cover(m, x, z, r, words, patch, h=0.0135):
    """A cast lid in its ring, in the square that was mended around it."""
    if patch:
        (blot(m, x, z, r * 3.4, r * 3.2, h - 0.0012, patch, int(x * 77 + z), 0.10))
    m.cyl(r + 0.05, 0.004, (x, -z, h - 0.001), "crack", sides=28)
    m.cyl(r + 0.035, 0.006, (x, -z, h - 0.001), "cast iron worn", sides=28)
    m.cyl(r, 0.003, (x, -z, h + 0.005), "cast iron", sides=28)
    top = h + 0.0085
    for i in range(-5, 6):
        for j in range(-5, 6):
            a, b = i * r * 0.17, j * r * 0.17
            if math.hypot(a, b) < r * 0.9 and not abs(b) < r * 0.2:
                f(
                    m,
                    x + a - r * 0.055,
                    x + a + r * 0.055,
                    z + b - r * 0.055,
                    z + b + r * 0.055,
                    top,
                    "cast iron worn",
                )
    write(m, words, x, z + r * 0.1, r * 0.24, top, "cast iron worn", 0, "plain", r * 1.5)


def valve(m, x, z, words="WATER", h=0.0165):
    m.cyl(0.085, 0.005, (x, -z, h), "cast iron worn", sides=16)
    m.cyl(0.065, 0.002, (x, -z, h + 0.005), "spray blue" if words == "WATER" else "spray yellow", sides=16)


def asphalt(m):
    pick = random.Random(12)
    Z = 56
    # Three ages side by side, then what traffic did to them.
    for a, b, c in (
        (-Z, -33.5, "asphalt old"),
        (-33.5, -9.5, "asphalt mid"),
        (-9.5, 12.0, "asphalt old"),
        (12.0, 31.0, "asphalt mid"),
        (31.0, Z, "asphalt old"),
    ):
        f(m, -2.68, 2.68, a, b, 0.0100, c)
    for a in (-33.5, -9.5, 12.0, 31.0):
        ribbon(
            m,
            [(-2.68 + k * 0.4, a + pick.uniform(-0.02, 0.02)) for k in range(14)],
            0.05,
            0.0112,
            "sealant",
            pick,
        )
    ribbon(
        m, [(0.02 + 0.03 * math.sin(k * 0.7), -Z + k * 0.8) for k in range(141)], 0.022, 0.0108, "crack", pick
    )
    for x, w in ((-2.05, 0.42), (-0.72, 0.40), (0.72, 0.40), (2.05, 0.42)):  # where the wheels go
        z = -Z
        while z < Z:
            L = pick.uniform(1.4, 3.6)
            a, b = pick.uniform(-0.06, 0.06), pick.uniform(0.8, 1.15)
            poly(
                m,
                [
                    (x + a - w * b / 2, z),
                    (x + a + w * b / 2, z + 0.12),
                    (x + a + w * b / 2, z + L - 0.1),
                    (x + a - w * b / 2, z + L),
                ],
                0.0104,
                "asphalt track",
            )
            z += L + pick.uniform(0.0, 0.5)
        for k in range(-7, 7):
            f(m, x - w * 0.62, x + w * 0.62, k * 8 - 0.0, k * 8 + 8, 0.01265, "rubber")
    for s in (-1, 1):  # what drips between them
        for k in range(-7, 7):
            f(m, s * 1.38 - 0.24, s * 1.38 + 0.24, k * 8, k * 8 + 8, 0.0129, "rubber oil")
        for _ in range(26):
            z, L = pick.uniform(-Z, Z - 5), pick.uniform(1.4, 4.5)
            f(m, s * 2.66, s * (2.66 - pick.uniform(0.10, 0.26)), z, z + L, 0.0132, "moss")
    for k in range(120):
        z = pick.uniform(-Z, Z)
        s = pick.choice((-1, 1))
        blot(
            m,
            s * 1.38 + pick.gauss(0, 0.12),
            z,
            pick.uniform(0.05, 0.34),
            pick.uniform(0.05, 0.5),
            0.0106 + k * 0.000003,
            pick.choice(("oil spot", "asphalt track", "oil spot")),
            900 + k,
            0.3,
            10,
        )
    for k in range(260):
        x, z = pick.uniform(-2.6, 2.6), pick.uniform(-Z, Z)
        blot(
            m,
            x,
            z,
            pick.uniform(0.03, 0.12),
            pick.uniform(0.03, 0.10),
            0.01065,
            pick.choice(("asphalt pale", "asphalt new", "asphalt pale")),
            1200 + k,
            0.3,
            6,
        )
    for x, z, w, d, k in (
        (-1.9, -27, 1.4, 2.6, 1),
        (1.7, 6.5, 1.6, 3.4, 2),
        (-1.6, 35.5, 1.8, 2.4, 3),
        (1.9, -43.5, 1.3, 2.2, 4),
    ):  # the skin of a crocodile
        step = 0.19
        near = {}

        def node(i, j):
            return near.setdefault(
                (i, j),
                (
                    x + (i + (j % 2) * 0.5) * step + pick.uniform(-0.06, 0.06),
                    z + j * step * 0.86 + pick.uniform(-0.06, 0.06),
                ),
            )

        n, r = int(w / step / 2) + 1, int(d / step / 1.7) + 1
        blot(m, x, z, w * 1.1, d * 1.1, 0.0110, "asphalt track", 40 + k, 0.15)
        for j in range(-r, r):
            for i in range(-n, n):
                a = node(i, j)
                for q in (node(i + 1, j), node(i + (j % 2), j + 1)):
                    if ((a[0] - x) / w * 2) ** 2 + ((a[1] - z) / d * 2) ** 2 < 1 and abs(q[0]) < 2.66:
                        ribbon(m, [a, q], 0.013, 0.0113, "crack")
    # What was dug and closed: sawn rectangles from the kerb to the main, a long trench, a plate over a hole that waits.
    cuts = (
        (-2.68, 0.55, -37.2, -36.2, "asphalt patch"),
        (0.3, 2.68, -20.6, -19.3, "asphalt new"),
        (-2.68, -0.4, -8.1, -6.9, "asphalt patch"),
        (-0.6, 2.68, 1.2, 2.1, "asphalt pale"),
        (-2.68, 0.7, 9.4, 10.9, "asphalt new"),
        (0.9, 2.68, 25.2, 26.6, "asphalt patch"),
        (-2.68, -0.2, 39.0, 40.3, "asphalt patch"),
        (1.25, 1.95, -17.0, 1.2, "asphalt patch"),
        (-1.55, -0.75, 11.4, 29.5, "asphalt new"),
        (0.2, 2.5, 44.2, 47.5, "asphalt mid"),
    )
    for i, (a, b, c, d, p) in enumerate(cuts):
        f(m, a, b, c, d, 0.0120 + i * 0.00004, p)
        e = 0.035
        for q in ((a, b, c - e, c + e), (a, b, d - e, d + e), (a - e, a + e, c, d), (b - e, b + e, c, d)):
            abs(q[0] + e) > 2.6 and abs(q[1] - e) > 2.6 or worn_line(
                m, max(q[0], -2.68), min(q[1], 2.68), q[2], q[3], 0.0126, "sealant", pick, 0.9, 0.5
            )
    a, b, c, d = -2.45, -0.55, -33.0, -31.0
    blot(m, -1.5, -32.0, 2.7, 2.9, 0.0128, "asphalt new", 77, 0.12)
    m.box((1.9, 2.0, 0.022), (-1.5, 32.0, 0.013), "plate steel")
    for x in (a + 0.15, b - 0.15):
        for z in (c + 0.15, d - 0.15):
            m.cyl(0.05, 0.003, (x, -z, 0.035), "crack", sides=12)
    for k in range(5):
        blot(
            m,
            -1.5 + pick.uniform(-0.7, 0.7),
            -32 + pick.uniform(-0.7, 0.7),
            0.4,
            0.3,
            0.0353 + k * 0.00005,
            "cast iron worn",
            50 + k,
        )
    for k in range(17):  # cracks, most of them sealed with tar
        z = -52 + k * 6.3 + pick.uniform(-1.5, 1.5)
        x = pick.choice((-2.6, 0, 0.4))
        pts = [q for q in wander(pick, x, z, 0, pick.randrange(7, 17), 0.3, 0.5) if abs(q[0]) < 2.66]
        if len(pts) > 2:
            ribbon(m, pts, 0.05 if k % 3 else 0.014, 0.0131, "sealant" if k % 3 else "crack", pick)
    for k in range(9):
        z = pick.uniform(-50, 44)
        x = pick.choice((-2.35, -1.3, 0.35, 1.15, 2.4))
        pts = [
            (min(2.6, max(-2.6, a)), b)
            for a, b in wander(pick, x, z, math.pi / 2, pick.randrange(12, 30), 0.32, 0.35)
        ]
        ribbon(m, pts, 0.045, 0.0132, "sealant", pick)
    for x, z, w, s in ((2.25, -28.0, 0.62, 5), (-2.2, 17.4, 0.5, 9), (0.95, 40.8, 0.7, 12)):
        blot(m, x, z, w * 1.5, w * 1.35, 0.0133, "asphalt pale", s, 0.22)
        blot(m, x, z, w, w * 0.85, 0.0137, "grit", s + 1, 0.28)
        blot(m, x + 0.04, z + 0.02, w * 0.6, w * 0.45, 0.0140, "wet", s + 2, 0.2)
    for x, z, r, w, p in (
        (-1.4, -13, 0.33, "NEW SLIME\nSEWER", "asphalt new"),
        (1.3, 9, 0.33, "NEW SLIME\nSEWER", None),
        (-0.6, 32.4, 0.33, "STORM\nDRAIN", "asphalt patch"),
        (1.5, -34, 0.33, "NEW SLIME\nSEWER", "asphalt patch"),
        (-1.15, 20.0, 0.40, "TELEPHONE", "asphalt new"),
    ):
        cover(m, x, z, r, w, p)
    for x, z, w in (
        (-1.95, -36.6, "WATER"),
        (2.2, -19.8, "WATER"),
        (-1.0, -7.4, "GAS"),
        (1.9, 1.6, "WATER"),
        (0.2, 10.2, "GAS"),
        (-1.15, 15.0, "WATER"),
        (1.6, -8, "GAS"),
        (2.1, 25.8, "WATER"),
    ):
        valve(m, x, z, w)
    # The paint.
    for q in (-0.10, 0.10):
        for a, b, c in ((-51.6, 19.0, "road yellow"), (23.2, 50, "yellow worn")):
            worn_line(m, q - 0.05, q + 0.05, a, b, 0.0145, c, pick, 0.93)
    for i in range(9):
        x = -2.6 + i * 0.6
        worn_line(
            m,
            x,
            x + 0.34,
            19.4,
            22.6,
            0.0146,
            "white worn" if i in (1, 3, 6) else "road white",
            pick,
            0.80 if i in (1, 3, 5, 7) else 0.95,
            0.26,
        )
    for a, b, z in ((0.2, 2.6, 23.6), (-2.6, -0.2, 18.4), (0.2, 2.6, -51.2)):
        worn_line(m, a, b, z - 0.2, z + 0.2, 0.0146, "white worn", pick, 0.86, 0.22)
    for z in range(-11, 15, 6):
        worn_line(m, -2.62, -1.3, z - 0.05, z + 0.05, 0.0146, "road white", pick, 0.85, 0.2)
        worn_line(m, -1.35, -1.25, z - 0.5, z + 0.5, 0.0146, "road white", pick, 0.85, 0.2)
    for s in (-1, 1):  # the X and its two R's, before the rails
        ribbon(m, [(1.4 - s * 0.85, -43.5), (1.4 + s * 0.85, -39.4)], 0.30, 0.0147, "white worn")
    write(m, "R", 0.72, -40.9, 1.0, 0.0147, "road white", 0, "plain")
    write(m, "R", 2.08, -40.9, 1.0, 0.0147, "road white", 0, "plain")
    for x, z, n, bend in ((-1.9, -22, 26, 0.02), (0.7, 14, 34, -0.025)):  # someone braked
        for s in (0, 1.35):
            a = math.pi / 2
            X, Y = x + s, z
            pts = []
            for k in range(n):
                pts.append((X, Y))
                a += bend
                X += math.cos(a) * 0.3
                Y += math.sin(a) * 0.3
            pts = [p for p in pts if abs(p[0]) < 2.6]
            ribbon(m, pts, 0.15, 0.0149, "asphalt new", pick)

    # What the crews sprayed to say what lies below.
    def dashes(x, z0, z1, c, words, every=1.1):
        for k in range(int((z1 - z0) / every)):
            ribbon(
                m,
                [
                    (x + pick.uniform(-0.03, 0.03), z0 + k * every),
                    (x + pick.uniform(-0.03, 0.03), z0 + k * every + 0.42),
                ],
                0.045,
                0.0152,
                c,
                pick,
            )
        write(m, words, x + 0.02, (z0 + z1) / 2 + 0.1, 0.24, 0.0153, c, 0, "brush")

    dashes(2.32, 27.0, 38.0, "spray blue", 'W 6"')
    dashes(-2.42, 23.6, 31.0, "spray yellow", 'G 2" PL')
    dashes(0.62, 27.4, 34.0, "spray orange", "FO")
    dashes(-2.3, -30.5, -24.0, "spray red", "E")
    dashes(2.4, -18.2, -13.4, "spray blue", 'W 8"')
    for a, b in (
        ((0.9, 27.6), (2.5, 27.6)),
        ((2.5, 27.6), (2.5, 29.4)),
        ((2.5, 29.4), (0.9, 29.4)),
        ((0.9, 29.4), (0.9, 27.6)),
    ):
        ribbon(m, [a, ((a[0] + b[0]) / 2 + 0.02, (a[1] + b[1]) / 2), b], 0.045, 0.0154, "spray white", pick)
    write(m, "OK", 1.6, 28.8, 0.3, 0.0155, "spray green", 8)
    # The gutters: grit, a little of the red earth.
    for s in (-1, 1):
        f(m, s * 2.68, s * 3.0, -Z, Z, 0.0110, "gutter")
        for z in range(-54, 56, 3):
            f(m, s * 2.68, s * 3.0, z - 0.006, z + 0.006, 0.0112, "crack")
        for k in range(34):
            blot(
                m,
                s * pick.uniform(2.62, 2.9),
                pick.uniform(-52, 52),
                pick.uniform(0.12, 0.4),
                pick.uniform(0.6, 3.2),
                0.0114 + k * 0.00001,
                pick.choice(("grit", "clay thin", "grit", "asphalt pale")),
                1700 + k + 100 * s,
                0.25,
                12,
            )


def hexes(m, x0, x1, z0, z1, h, pick, roots=(), r=0.112):
    """Pavers of six sides; those near a trunk lean and stand out."""
    f(m, x0, x1, z0, z1, h - 0.006, "grit")
    w = r * math.sqrt(3)
    row = 0
    z = z0 + r * 0.5
    while z < z1 - r * 0.3:
        x = x0 + (w / 2 if row % 2 else 0) + w * 0.25
        while x < x1 - w * 0.2:
            lift = max([0] + [1 - math.hypot(x - a, z - b) / 1.5 for a, b in roots])
            gone = pick.random() < 0.006 + 0.05 * lift
            up = lift * lift * 0.055 + (pick.uniform(0, 0.006) if pick.random() < 0.12 else 0)
            lean = [pick.gauss(0, 0.003 + 0.028 * lift) for _ in (0, 1)]
            k = r * 0.955
            if not gone:
                v = [
                    (
                        min(x1, max(x0, x + math.sin(math.tau * i / 6) * k)),
                        -min(z1, max(z0, z + math.cos(math.tau * i / 6) * k)),
                        h + up + lean[0] * math.sin(math.tau * i / 6) + lean[1] * math.cos(math.tau * i / 6),
                    )
                    for i in range(6)
                ]
                m.add(
                    v,
                    [(5, 4, 3, 2, 1, 0)][::1],
                    pick.choice(("hex a", "hex a", "hex a", "hex b", "hex c", "hex d")),
                )
            x += w
        z += r * 1.5
        row += 1


def slabs(m, x0, x1, z0, z1, h, pick, size=1.5, tone=None):
    """Poured squares: joints, a few cracks, one that was done again."""
    f(m, x0, x1, z0, z1, h - 0.005, "crack")
    n, k = max(1, round((z1 - z0) / size)), max(1, round((x1 - x0) / size))
    d, w = (z1 - z0) / n, (x1 - x0) / k
    for i in range(n):
        new = pick.random() < 0.10
        c0 = "walk new" if new else tone or pick.choice(("walk a", "walk a", "walk b", "walk c"))
        for j in range(k):
            a, b, c, e = (
                x0 + j * w + 0.006,
                x0 + (j + 1) * w - 0.006,
                z0 + i * d + 0.006,
                z0 + (i + 1) * d - 0.006,
            )
            q = pick.uniform(0, 0.003)
            f(m, a, b, c, e, h + q, c0 if pick.random() < 0.8 else pick.choice(("walk a", "walk b")))
            if pick.random() < 0.30 and not new:
                pts = [
                    (min(b, max(a, u)), min(e, max(c, v)))
                    for u, v in wander(
                        pick, a, pick.uniform(c, e), pick.uniform(-0.5, 0.5), int(w / 0.16), 0.17, 0.6
                    )
                ]
                ribbon(m, pts, 0.010, h + 0.0036, "crack", pick)
            for _ in range(3):
                if pick.random() < 0.5:
                    blot(
                        m,
                        pick.uniform(a + 0.2, b - 0.2),
                        pick.uniform(c + 0.2, e - 0.2),
                        pick.uniform(0.1, 0.5),
                        pick.uniform(0.1, 0.4),
                        h + 0.0034,
                        pick.choice(("walk b", "walk a", "hex b")),
                        pick.randrange(9999),
                        0.3,
                        10,
                    )


def bricks_flat(m, x0, x1, z0, z1, h, pick):
    f(m, x0, x1, z0, z1, h - 0.004, "crack")
    r = 0
    z = z0
    while z < z1 - 0.01:
        x = x0 - (0.1 if r % 2 else 0)
        while x < x1 - 0.01:
            a, b = max(x0, x) + 0.003, min(x1, x + 0.2) - 0.003
            if b - a > 0.02:
                f(
                    m,
                    a,
                    b,
                    z + 0.003,
                    min(z1, z + 0.1) - 0.003,
                    h + (pick.uniform(0, 0.004) if pick.random() < 0.2 else 0),
                    pick.choice(("brick walk a", "brick walk a", "brick walk b", "brick walk c")),
                )
            x += 0.2
        z += 0.1
        r += 1


def tuft(m, x, z, pick, n=7, high=0.10):
    if 18.2 < x < 30.6 and 9.4 < z < 18.6 or 15.8 < x < 30.4 and -39 < z < -7:
        return  # inside the shop, the garage
    for _ in range(n):
        a = pick.uniform(0, math.tau)
        L = pick.uniform(0.4, 1) * high
        o = (math.cos(a) * L * 0.6, math.sin(a) * L * 0.6)
        m.add(
            [
                (x - 0.004 * math.sin(a), -z + 0.004 * math.cos(a), 0.014),
                (x + 0.004 * math.sin(a), -z - 0.004 * math.cos(a), 0.014),
                (x + o[0], -z + o[1], 0.014 + L),
            ],
            [(0, 1, 2), (2, 1, 0)],
            pick.choice(("weed", "leaf light", "leaf")) if "weed" in MATERIALS else "leaf light",
        )


def walks(m, trees=(), doors=()):
    """The two walks: pavers of the old town, squares of concrete, some brick; and their kerbs of granite."""
    pick = random.Random(23)
    top = 0.016
    drives = {-1: [], 1: [(-4, 3), (22, 29), (-20, -13), (-29, -22)]}
    layout = {
        -1: [
            (-56, -45, "slab"),
            (-45, -26.2, "hex"),
            (-26.2, -19.8, "slab"),
            (-19.8, -5.6, "hex"),
            (-5.6, 3.0, "brick"),
            (3.0, 18.8, "slab"),
            (18.8, 27.0, "hex"),
            (27.0, 56, "slab"),
        ],
        1: [
            (-56, -29, "slab"),
            (-22, -20, "slab"),
            (-13, -4, "hex"),
            (3, 14.6, "slab"),
            (14.6, 22, "hex"),
            (29, 40, "slab"),
            (40, 56, "hex"),
        ],
    }
    for s in (-1, 1):
        x0, x1 = sorted((s * 3.18, s * 6.02))
        for a, b, kind in layout[s]:
            if kind == "hex":
                e = s * 3.62
                x2, x3 = sorted((e, s * 6.02))
                bricks_flat(m, *sorted((s * 3.18, e)), a, b, top, pick)
                hexes(m, x2, x3, a, b, top, pick, [t for t in trees if t[0] * s > 0])
            elif kind == "brick":
                bricks_flat(m, x0, x1, a, b, top, pick)
            else:
                slabs(m, x0, x1, a, b, top, pick)
        for a, b in drives[s]:
            slabs(m, *sorted((s * 3.0, s * 6.02)), a, b, 0.014, pick, 2.3, "walk b")
            for k in range(7):
                blot(
                    m,
                    s * pick.uniform(3.4, 5.8),
                    pick.uniform(a + 0.6, b - 0.6),
                    pick.uniform(0.3, 1.2),
                    pick.uniform(0.3, 1.6),
                    0.0182 + k * 0.00002,
                    pick.choice(("asphalt pale", "hex d", "oil spot")),
                    2500 + k + int(a),
                    0.3,
                    12,
                )
        z = -56.0  # granite: blocks split by hand, of any length, with open joints
        while z < 56:
            L = pick.uniform(0.9, 2.1)
            if not any(a - 0.3 < z + L / 2 < b + 0.3 for a, b in drives[s]):
                t = pick.gauss(0, 1.2) if pick.random() < 0.22 else 0
                c = pick.choice(("granite a", "granite a", "granite b", "granite c"))
                m.turned
                put_block(m, s * 3.09, z + L / 2, L - pick.uniform(0.012, 0.04), t, c, pick)
            else:
                f(m, *sorted((s * 3.0, s * 3.18)), z, z + L, 0.013, "granite b")
            z += L
    for s, z in ((-1, 21), (1, 21)):  # the plates that a stick can feel
        a, b = sorted((s * 3.22, s * 3.86))
        f(m, a, b, z - 0.75, z + 0.75, 0.0195, "tactile")
        for i in range(10):
            for k in range(24):
                m.cyl(
                    0.012,
                    0.006,
                    (a + 0.05 + i * 0.06, -(z - 0.70 + k * 0.06), 0.0195),
                    "tactile",
                    0.008,
                    sides=6,
                )
    for k in range(420):  # gum, blackened
        x, z = (
            random.Random(k).choice(doors)
            if doors and k % 3
            else (pick.choice((-1, 1)) * 4.6, pick.uniform(-50, 50))
        )
        x += pick.gauss(0, 0.7)
        z += pick.gauss(0, 1.1)
        if 3.3 < abs(x) < 5.95:
            m.cyl(pick.uniform(0.010, 0.022), 0.0006, (x, -z, 0.0205), "gum", sides=7)
    for k in range(150):
        s = pick.choice((-1, 1))
        x = s * pick.choice((3.19, 3.19, 5.98, 5.98, 5.98, pick.uniform(3.3, 5.8)))
        tuft(m, x, pick.uniform(-52, 52), pick, pick.randrange(4, 11), pick.uniform(0.05, 0.17))
    for x, z, c in (
        (-3.5, -33.4, 0),
        (-3.5, -9.2, 0),
        (-3.5, 4.6, 0),
        (-3.55, 13.0, 0),
        (3.55, 16.4, 0),
        (3.6, 31.8, 0),
        (-3.5, 26.2, 0),
        (3.55, -10.6, 0),
    ):
        m.box((0.30, 0.44, 0.004), (x, -z, 0.0195), "cast iron worn")
        m.box((0.26, 0.40, 0.002), (x, -z, 0.0233), "cast iron")
        write(m, "WATER\nMETER", x, z + 0.08, 0.16, 0.0256, "cast iron worn", 90, "plain", 0.3)
    # Before the corner's door, the name of the shop that was there a hundred years ago.
    a, b, c, d = -5.98, -5.0, -31.2, -28.8
    f(m, a, b, c, d, 0.0205, "ceramic")
    for q in (
        (a + 0.06, b - 0.06, c + 0.06, c + 0.1),
        (a + 0.06, b - 0.06, d - 0.1, d - 0.06),
        (a + 0.06, a + 0.1, c + 0.06, d - 0.06),
        (b - 0.1, b - 0.06, c + 0.06, d - 0.06),
    ):
        f(m, *q, 0.0209, "tile blue")
    write(m, "BELLSCAR DRUGS", -5.35, -30, 0.3, 0.0211, "tile blue", 90, "deco", 2.0)
    for i in range(1, 40):
        f(m, a, b, c + i * 0.06, c + i * 0.06 + 0.003, 0.0212, "hex b")
    for i in range(1, 16):
        f(m, a + i * 0.06, a + i * 0.06 + 0.003, c, d, 0.0212, "hex b")
    blot(m, -5.7, -29.2, 0.35, 0.5, 0.0214, "walk new", 5)


def put_block(m, x, z, L, tilt, paint, pick):
    def j(q=0.008):
        return pick.uniform(-q, q)

    with m.turned((0, tilt, 0), (x, -z, -0.022)):
        w, h = 0.17, 0.052
        lo = [(-w / 2, -L / 2, 0), (w / 2, -L / 2, 0), (w / 2, L / 2, 0), (-w / 2, L / 2, 0)]
        hi = [(a + j(), b + j(0.014), h + j(0.004)) for a, b, _ in lo]
        m.add(lo + hi, [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7)], paint)
        for _ in range(3):
            m.box(
                (0.012, 0.02, 0.006),
                (pick.uniform(-0.06, 0.06), pick.uniform(-L / 2 + 0.1, L / 2 - 0.1), h),
                "granite b",
            )


def lots(m):
    """The station's slabs, the asphalt around, the garage's yard: joints, oil, paint for the cars, tar in the cracks."""
    pick = random.Random(77)
    f(m, 6.02, 32.6, -52, 52, 0.0045, "asphalt old")
    f(m, 6.02, 32.6, -36.5, -2.0, 0.0049, "asphalt mid")
    f(m, 6.02, 32.6, 30.0, 52, 0.0049, "asphalt pale")
    # Under and around the canopy: concrete, 4 m by 3.6, blackened where cars stop.
    x0, x1, z0, z1 = 6.05, 18.4, 1.0, 23.5
    f(m, x0, x1, z0, z1, 0.0052, "crack")
    nx, nz = 3, 6
    w, d = (x1 - x0) / nx, (z1 - z0) / nz
    for i in range(nx):
        for k in range(nz):
            a, c = x0 + i * w, z0 + k * d
            f(
                m,
                a + 0.012,
                a + w - 0.012,
                c + 0.012,
                c + d - 0.012,
                0.0058,
                pick.choice(("walk a", "walk b", "walk b", "walk new" if (i, k) == (2, 4) else "walk a")),
            )
            if pick.random() < 0.55:
                pts = [
                    (min(a + w - 0.02, max(a + 0.02, u)), min(c + d - 0.02, max(c + 0.02, v)))
                    for u, v in wander(
                        pick, a, pick.uniform(c + 0.4, c + d - 0.4), pick.uniform(-0.4, 0.4), 16, 0.28, 0.5
                    )
                ]
                ribbon(
                    m,
                    pts,
                    0.03 if pick.random() < 0.5 else 0.012,
                    0.0068,
                    "sealant" if pick.random() < 0.5 else "crack",
                    pick,
                )
    for x in (9.9, 14.1):
        for z in (7.4, 16.6):
            for k in range(16):
                blot(
                    m,
                    x + pick.gauss(0, 0.55),
                    z + pick.gauss(0, 1.3),
                    pick.uniform(0.08, 0.7),
                    pick.uniform(0.08, 0.8),
                    0.0070 + k * 0.00003,
                    pick.choice(("hex d", "hex d", "oil spot", "asphalt pale")),
                    pick.randrange(9999),
                    0.3,
                    12,
                )
            for s in (-0.75, 0.75):
                blot(m, x + s, z, 0.26, 5.0, 0.0069, "hex b", int(x * 10 + z), 0.06)
    for x, a, b in (
        (9.0, -36, 1),
        (10.4, -36, 1),
        (9.2, 1, 24),
        (10.6, 1, 24),
        (13.4, 1, 24),
        (14.8, 1, 24),
        (9.0, 24, 50),
        (10.4, 24, 50),
        (21.4, 24, 44),
        (22.8, 24, 44),
    ):
        for z in range(a, b, 6):
            f(m, x - 0.24, x + 0.24, z, min(b, z + 6), 0.0076, "rubber pale" if 1 <= z < 24 else "rubber")
    write(m, "NO SMOKING", 12, 1.75, 0.28, 0.0072, "white worn", 0, "plain")
    # The yard: seams, mended squares, wandering cracks, weeds in them.
    for x in (12.5, 19.0, 25.5):
        ribbon(m, [(x + 0.02 * math.sin(k), -50 + k * 1.0) for k in range(100)], 0.016, 0.0062, "crack", pick)
    for k, (x, z, w, d, c) in enumerate(
        (
            (8.2, -34, 3.4, 5.2, "asphalt new"),
            (22.5, -10.4, 5.0, 3.2, "asphalt patch"),
            (13.2, -5.6, 2.4, 6.0, "asphalt pale"),
            (24.5, 25.6, 6.2, 4.2, "asphalt patch"),
            (10.0, 33.0, 4.2, 3.0, "asphalt new"),
            (18.0, 45.0, 5.0, 4.0, "asphalt mid"),
            (27.5, 8.0, 3.0, 7.0, "asphalt patch"),
            (29.0, -24.0, 3.0, 5.0, "asphalt pale"),
        )
    ):
        f(m, x, x + w, z, z + d, 0.0060 + k * 0.00004, c)
        for q in (
            (x, x + w, z - 0.03, z + 0.03),
            (x, x + w, z + d - 0.03, z + d + 0.03),
            (x - 0.03, x + 0.03, z, z + d),
            (x + w - 0.03, x + w + 0.03, z, z + d),
        ):
            worn_line(m, *q, 0.0066, "sealant", pick, 0.85, 0.5)
    for k in range(46):
        z = pick.uniform(-50, 50)
        x = pick.uniform(7, 31)
        if 1 < z < 23.5 and x < 18.6:
            continue
        pts = [
            (min(32, max(6.1, a)), b)
            for a, b in wander(
                pick, x, z, pick.choice((0, math.pi / 2, 1, 2)), pick.randrange(8, 26), 0.36, 0.5
            )
        ]
        seal = pick.random() < 0.4
        ribbon(m, pts, 0.05 if seal else 0.018, 0.0068, "sealant" if seal else "crack", pick)
        seal or [tuft(m, *pick.choice(pts), pick, 6, 0.14) for _ in range(3)]
    for k in range(90):
        blot(
            m,
            pick.uniform(6.6, 31.6),
            pick.uniform(-50, 50),
            pick.uniform(0.15, 1.6),
            pick.uniform(0.15, 1.3),
            0.0070 + k * 0.000012,
            pick.choice(("asphalt track", "oil spot", "asphalt pale", "grit", "asphalt new")),
            3000 + k,
            0.3,
            12,
        )
    for z in (22.6, 25.4, 28.2, 31.0):
        worn_line(m, 24.6, 29.6, z - 0.05, z + 0.05, 0.0080, "white worn", pick, 0.86)
    for z in (4.0, 7.0):
        worn_line(m, 14.9, 18.2, z - 0.05, z + 0.05, 0.0080, "road yellow", pick, 0.9)
    for z in (24.0, 26.8, 29.6):
        stop(m, 29.9, z)
    for x, z, t in ((7.2, -0.4, 90), (7.2, 25.6, -90)):  # in, out
        with m.turned((0, 0, t), (x, -z, 0.0081)):
            m.add(
                [
                    (-0.09, -0.9, 0),
                    (0.09, -0.9, 0),
                    (0.09, 0.2, 0),
                    (-0.09, 0.2, 0),
                    (-0.3, 0.2, 0),
                    (0.3, 0.2, 0),
                    (0, 0.95, 0),
                ],
                [(0, 1, 2, 3), (4, 5, 6)],
                "white worn",
            )
    for x, z, w, d, k in (
        (27.0, -30.0, 6.0, 3.0, 1),
        (30.2, 12.0, 2.2, 7.0, 2),
        (13.0, 39.8, 5.0, 2.6, 3),
        (8.0, -47, 3.0, 4.6, 4),
    ):
        blot(m, x, z, w * 1.25, d * 1.25, 0.0083, "clay thin", 60 + k, 0.3, 26)
        blot(m, x, z, w * 0.75, d * 0.7, 0.0086, "clay", 64 + k, 0.35, 26)


def stop(m, x, z):
    m.box((0.16, 1.75, 0.12), (x, -z, 0.005), "walk c")
    m.box((0.12, 1.75, 0.012), (x, -z, 0.125), "walk new")


TREES_AT = [
    (-3.9, -26.4),
    (-3.9, -6.2),
    (-3.9, 10.6),
    (-3.9, 19.6),
    (4.3, -8.6),
    (4.3, 33.6),
    (4.3, 41.0),
    (4.3, -24.6),
]
DOORS_AT = [
    (-5.0, -42),
    (-5.0, -30),
    (-5.2, -12.6),
    (-5.0, -1),
    (-5.0, 7),
    (-5.0, 15),
    (-5.0, 24.4),
    (4.6, 38.6),
    (-4.6, 21),
]


def add_to(T):
    T.update(st_street=(asphalt, (), {}), st_wear=(walks, (TREES_AT, DOORS_AT), {}), st_yard=(lots, (), {}))
