"""Where the street ends in the north: a railway on the level, its gates down, a goods train that the storm stopped across the road. Beyond it, and along the east side, the backs of a district of mills and warehouses."""

from core import *
import city

MATERIALS.update(
    {
        "ballast a": P(0.23, 0.22, 0.205, r=1),
        "ballast b": P(0.17, 0.162, 0.15, r=1),
        "ballast c": P(0.31, 0.295, 0.27, r=1),
        "tie": P(0.085, 0.068, 0.055, r=0.95),
        "tie old": P(0.17, 0.145, 0.12, r=0.95),
        "rail side": P(0.16, 0.075, 0.042, r=0.9),
        "rail top": P(0.50, 0.49, 0.47, r=0.25, m=1),
        "box brown": P(0.23, 0.066, 0.036, r=0.75),
        "box brown b": P(0.19, 0.058, 0.034, r=0.8),
        "box yellow": P(0.52, 0.33, 0.050, r=0.7),
        "box blue": P(0.050, 0.105, 0.19, r=0.7),
        "hopper grey": P(0.36, 0.36, 0.34, r=0.75),
        "hopper grey b": P(0.31, 0.305, 0.285, r=0.8),
        "tank black": P(0.022, 0.021, 0.021, r=0.5),
        "tank white": P(0.56, 0.55, 0.51, r=0.6),
        "box green": P(0.050, 0.115, 0.070, r=0.75),
        "rust streak": P(0.20, 0.075, 0.032, r=0.95),
        "rust dark": P(0.095, 0.042, 0.025, r=0.95),
        "gravel": P(0.29, 0.27, 0.235, r=1),
        "gravel b": P(0.24, 0.222, 0.195, r=1),
        "red clay": P(0.33, 0.125, 0.060, r=1),
        "weed": P(0.14, 0.17, 0.055, r=1),
        "steel mast": P(0.44, 0.45, 0.46, r=0.5, m=0.6),
        "flash red": P(1, 0.03, 0.015, r=0.4, e=26),
        "box teal": P(0.05, 0.20, 0.20, r=0.6),
        "box orange": P(0.50, 0.15, 0.025, r=0.6),
        "box maroon": P(0.17, 0.030, 0.032, r=0.6),
    }
)
TOP = 0.24  # the head of the rails above the ground


def spots(m, side, x, z, w, h, seed, paint, d=0.0):
    """An irregular stain on a flat side: `side` -1 is the front."""
    o = old_outline(seed, w, h, 14, 0.3)
    m.add(
        [(x + a, side * d, z + b) for a, b in o],
        [tuple(range(14)) if side < 0 else tuple(reversed(range(14)))],
        paint,
    )


from street import outline as old_outline


def along_x(m, outline, x0, x1, paint, side=None):
    """`outline` in y and z, pushed along x."""
    with m.turned((0, 0, 90)):
        m.prism([(y, z) for y, z in outline], -x1, -x0, paint, side)


def track(m, long=230):
    """Ballast, ties, rails, along x."""
    pick = random.Random(5)
    a, b = -long / 2, long / 2
    v = [(x, y, z) for x in (a, b) for y, z in ((-2.9, -0.02), (-1.75, 0.13), (1.75, 0.13), (2.9, -0.02))]
    m.add(v, [(0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3)], "ballast b")
    n = int(long / 0.53)
    for i in range(n):
        x = a + (i + 0.5) * long / n
        if abs(x) < 4.6:
            continue
        with m.turned((0, 0, pick.uniform(-1.5, 1.5)), (x, pick.uniform(-0.05, 0.05), 0.02)):
            m.box((0.22, 2.6, 0.13), (0, 0, 0), pick.choice(("tie", "tie", "tie old")))
    for _ in range(5200):  # loose stones, where one looks
        x = pick.gauss(0, 34)
        y = pick.uniform(-2.7, 2.7)
        s = pick.uniform(0.03, 0.065)
        h = 0.13 if abs(y) < 1.75 else 0.13 - (abs(y) - 1.75) * 0.12
        if abs(x) < 4.6 or abs(x) > long / 2:
            continue
        t = pick.uniform(0, 2)
        m.add(
            [
                (x + s * math.cos(t), y + s * math.sin(t), h),
                (x + s * math.cos(t + 2.1), y + s * math.sin(t + 2.1), h),
                (x + s * math.cos(t + 4.2), y + s * math.sin(t + 4.2), h),
                (x, y, h + s),
            ],
            [(0, 1, 3), (1, 2, 3), (2, 0, 3)],
            pick.choice(("ballast a", "ballast a", "ballast c", "ballast b")),
        )
    for s in (-1, 1):
        m.box((long, 0.14, 0.02), (0, s * 0.7525, 0.13), "rail side")
        m.box((long, 0.018, 0.12), (0, s * 0.7525, 0.13), "rail side")
        m.box((long, 0.07, 0.02), (0, s * 0.7525, TOP - 0.024), "rail side")
        m.box((long, 0.05, 0.004), (0, s * 0.7525, TOP - 0.004), "rail top")


def crossing(m):
    """The road over the rails: it rises to them, on slabs of concrete; the marks before it."""
    w = 4.35
    for s in (-1, 1):  # the ramps
        v = [(-w, s * 6.0, 0.012), (w, s * 6.0, 0.012), (w, s * 1.72, TOP - 0.01), (-w, s * 1.72, TOP - 0.01)]
        m.add(v, [(3, 2, 1, 0) if s > 0 else (0, 1, 2, 3)], "worn street")
        for q in (-1, 1):
            m.add(
                [(q * w, s * 6, 0.012), (q * w, s * 1.72, TOP - 0.01), (q * w, s * 1.72, 0)],
                [(0, 1, 2), (2, 1, 0)],
                "earth",
            )
        for q in (-0.10, 0.10):
            m.add(
                [
                    (q - 0.05, s * 6, 0.016),
                    (q + 0.05, s * 6, 0.016),
                    (q + 0.05, s * 1.72, TOP - 0.006),
                    (q - 0.05, s * 1.72, TOP - 0.006),
                ],
                [(3, 2, 1, 0) if s > 0 else (0, 1, 2, 3)],
                "road yellow",
            )
    for y0, y1 in ((-1.72, -0.83), (-0.62, 0.62), (0.83, 1.72)):
        for k in range(4):
            x = -w + (k + 0.5) * w / 2
            m.soft(
                (w / 2 - 0.02, y1 - y0 - 0.01, 0.2),
                (x, (y0 + y1) / 2, TOP - 0.205),
                ("paving b", "paving a")[k % 2],
                0.015,
            )
            for a in (-1, 1):
                for b in (-1, 1):
                    m.cyl(
                        0.03,
                        0.003,
                        (x + a * 0.95, (y0 + y1) / 2 + b * (y1 - y0) * 0.36, TOP - 0.006),
                        "rust dark",
                        sides=8,
                    )
    m.box((2 * w, 0.4, 0.05), (0, 0, 0), "dark")


def crossbuck(m, arm=5.4, down=True):
    """The crossing's mast: the two boards, the two lamps, the gate and its weights. Its front is at -y; the arm goes towards -x."""
    m.box((0.75, 0.75, 0.16), (0, 0, 0), "paving b")
    m.box((0.4, 0.4, 0.14), (0, 0, 0.16), "steel mast")
    m.cyl(0.062, 3.55, (0, 0, 0.2), "steel mast", sides=14)
    m.cyl(0.075, 0.08, (0, 0, 3.74), "steel mast", 0.02, sides=12)
    for t, word in ((-45, "RAIL    ROAD"), (45, "CROSSING")):
        with m.turned((0, t, 0), (0, -0.09 - (0.02 if t > 0 else 0), 3.15)):
            m.box((1.22, 0.012, 0.23), (0, 0, -0.115), "white a")
            m.text(word, (0, -0.009, -0.075), 0.15, "black", "plain", 0.003, wide=1.08)
            m.box((1.22, 0.004, 0.05), (0, 0.010, -0.025), "white a")
    m.box((1.0, 0.05, 0.05), (0, -0.03, 2.28), "steel mast")
    for s in (-1, 1):
        m.cyl(0.30, 0.02, (s * 0.38, -0.10, 2.30), "black", axis="y", sides=24)
        m.cyl(0.155, 0.12, (s * 0.38, -0.21, 2.30), "black", axis="y", sides=18)
        m.cyl(0.145, 0.01, (s * 0.38, -0.215, 2.30), "flash red" if s < 0 else "maroon", axis="y", sides=18)
        m.box((0.34, 0.26, 0.012), (s * 0.38, -0.24, 2.46), "black")
    m.cyl(0.13, 0.10, (0, 0, 3.86), "steel mast", 0.11, sides=16)  # the bell
    m.soft((0.42, 0.46, 0.62), (0, 0.12, 0.95), "steel mast", 0.03)
    m.box((0.3, 0.02, 0.4), (0, -0.115, 1.05), "steel")  # what moves the arm
    with m.turned((0, 0 if down else 80, 0), (0, -0.30, 1.22)):
        n = int(arm / 0.41)
        for i in range(n):
            m.box(
                (arm / n, 0.025, 0.10),
                (-0.35 - (i + 0.5) * arm / n, 0, -0.05),
                ("sign red", "white a")[i % 2],
            )
        for y in (0, 0.36):
            m.box((1.0, 0.06, 0.06), (0.45, y, -0.03), "steel mast")
        for y in (0, 0.36):
            m.box((0.10, 0.10 if y else 0.10, 0.42), (0.95, y, -0.21), "steel")
        m.box((0.07, 0.4, 0.07), (0.25, 0.18, -0.035), "steel mast")
        for k in (0.42, 0.72, 0.99):
            m.box((0.08, 0.05, 0.09), (-0.35 - arm * k + 0.04, 0, 0.05), "black")
            m.box((0.06, 0.01, 0.06), (-0.35 - arm * k + 0.04, -0.028, 0.065), "flash red")
    m.box((0.40, 0.01, 0.30), (0, -0.085, 1.86), "sign blue")
    m.text(
        "REPORT EMERGENCY\nOR PROBLEM\n1-800-555-0142\nX-ING 714 082K",
        (0, -0.093, 1.885),
        0.235,
        "white a",
        "plain",
        0.002,
        wide=0.36,
    )
    m.solid(-arm - 0.3, 0.3, -0.4, 0.4, 0, 1.5)


def signal_house(m):
    """The metal hut that holds the crossing's relays and its batteries."""
    m.box((2.2, 1.9, 0.2), (0, 0, 0), "paving b")
    m.box((1.9, 1.6, 2.35), (0, 0, 0.2), "steel mast")
    m.prism([(-1.08, 2.55), (1.08, 2.55), (1.08, 2.6), (0, 2.78), (-1.08, 2.6)], -0.92, 0.92, "steel mast")
    m.box((0.8, 0.02, 1.95), (0, -0.81, 0.3), "steel")
    m.box((0.05, 0.05, 0.14), (0.3, -0.84, 1.25), "black")
    m.box((0.34, 0.01, 0.22), (-0.65, -0.81, 1.6), "white a")
    m.text("BATTERY POWERED\nEQUIPMENT", (-0.65, -0.82, 1.64), 0.13, "black", "plain", 0.002, wide=0.3)
    m.cyl(0.05, 1.3, (0.8, 0.5, 2.5), "steel", sides=8)
    m.solid(-0.95, 0.95, -0.8, 0.8, 0, 2.6)
    m.cyl(0.045, 3, (1.45, 0, 0), "steel", sides=8)
    m.soft((0.3, 0.16, 0.45), (1.45, -0.1, 1.4), "plastic grey", 0.02)


# ---- the cars. Their length along x, the rails' head at z = 0.
def bogie(m, x):
    for d in (-0.89, 0.89):
        m.cyl(0.07, 1.9, (x + d, -0.95, 0.46), "rust dark", axis="y", sides=10)
        for s in (-1, 1):
            m.cyl(
                0.46,
                0.13,
                (x + d, s * 0.7525 - 0.065, 0.46),
                "rail side",
                axis="y",
                sides=24,
            )
            m.cyl(
                0.43,
                0.008,
                (x + d, s * 0.83 - 0.004, 0.46),
                "rust dark",
                axis="y",
                sides=24,
            )
            m.cyl(0.13, 0.12, (x + d, s * 0.98 - 0.06, 0.46), "gunmetal", axis="y", sides=12)
    for s in (-1, 1):
        m.prism(
            [
                (x - 1.15, 0.36),
                (x - 0.75, 0.30),
                (x - 0.3, 0.18),
                (x + 0.3, 0.18),
                (x + 0.75, 0.30),
                (x + 1.15, 0.36),
                (x + 1.15, 0.60),
                (x + 0.4, 0.74),
                (x - 0.4, 0.74),
                (x - 1.15, 0.60),
            ],
            s * 0.95 - 0.06,
            s * 0.95 + 0.06,
            "rust dark",
        )
        for q in (-0.2, 0, 0.2):
            m.cyl(0.055, 0.3, (x + q, s * 1.0, 0.24), "rail side", sides=8)
    m.box((0.5, 2.2, 0.3), (x, 0, 0.5), "rust dark")


def frame(m, L, reach=1.9, sill=1.02):
    for s in (-1, 1):
        bogie(m, s * (L / 2 - reach))
    m.box((L, 0.5, 0.3), (0, 0, sill - 0.32), "rust dark")
    for s in (-1, 1):
        m.box((0.9, 0.28, 0.26), (s * (L / 2 + 0.3), 0, 0.72), "rust dark")
    for s in (-1, 1):
        m.tube(
            [
                (s * (L / 2 + 0.1), 0.35, 0.62),
                (s * (L / 2 + 0.45), 0.3, 0.30),
                (s * (L / 2 + 0.72), 0.1, 0.42),
            ],
            0.035,
            "black",
            6,
        )
    m.soft((1.6, 0.7, 0.5), (1.6, 0.3, 0.42), "rust dark", 0.05)
    m.cyl(0.25, 1.1, (-1.8, -0.3, 0.66), "rust dark", axis="x", sides=12)


def marks(m, x, z, y, name, seed, ink="white a"):
    """What is painted on every car's side: its owner, its number, its weights."""
    for s in (-1, 1):
        with m.turned((0, 0, 0 if s < 0 else 180), (0, 0, 0)):
            m.text(name, (x, -y, z), 0.62, ink, "stencil", 0.004, wide=1.9)
            m.text(
                "LD LMT   186200 LB\nLT WT     76800 LB\nCU FT       6085",
                (x + 0.1, -y, z - 0.55),
                0.40,
                ink,
                "stencil",
                0.004,
                wide=1.5,
            )


def yellow_strips(m, L, y, z):
    for s in (-1, 1):
        n = int(L / 2.9)
        for i in range(n):
            m.box(
                (0.46, 0.012, 0.10),
                (-L / 2 + (i + 0.5) * L / n, s * (y + 0.003), z),
                "yellow" if i % 2 else "yellow",
            )


def ladder(m, x, y, z0, z1, w=0.42, s=-1, paint="rust dark"):
    for a in (-1, 1):
        m.tube([(x + a * w / 2, s * (y + 0.06), z0), (x + a * w / 2, s * (y + 0.06), z1)], 0.014, paint, 5)
    for k in range(int((z1 - z0 - 0.1) / 0.34) + 1):
        m.tube(
            [
                (x - w / 2, s * (y + 0.06), z0 + 0.1 + k * 0.34),
                (x + w / 2, s * (y + 0.06), z0 + 0.1 + k * 0.34),
            ],
            0.012,
            paint,
            5,
        )


def painted(m, words, x, z, high, y, tones, font="groove", slant=0.12, side=-1):
    """A name that someone painted at night: a shadow, a body, an edge."""
    with m.turned((0, 0, 0 if side < 0 else 180)):
        for dx, dz, dy, tone, k in (
            (0.10, -0.09, 0.006, tones[0], 1.0),
            (0, 0, 0.012, tones[1], 1.0),
            (-0.02, 0.05, 0.018, tones[2], 0.94),
        ):
            m.text(words, (x + dx, -y - dy, z + dz), high * k, tone, font, 0.004, slant=slant, spacing=0.9)


def boxcar(m, paint="box brown", name="CNX  50318", seed=1, art=None, ribs=True):
    L, w, z0, z1 = 15.4, 1.48, 1.05, 4.45
    pick = random.Random(seed)
    frame(m, L)
    m.box((L, 2 * w, z1 - z0), (0, 0, z0), paint)
    m.box((L, 2 * w + 0.1, 0.16), (0, 0, z0 - 0.06), "rust dark")
    m.box((L, 2 * w + 0.08, 0.12), (0, 0, z1 - 0.06), paint)
    along_x(
        m,
        [(-w - 0.05, z1), (w + 0.05, z1), (w * 0.6, z1 + 0.20), (0, z1 + 0.27), (-w * 0.6, z1 + 0.20)],
        -L / 2,
        L / 2,
        "hopper grey b",
    )
    for s in (-1, 1):
        for i in range(int(L / 0.62)):
            x = -L / 2 + 0.35 + i * 0.62
            if abs(x) > 1.72 and x < L / 2 - 0.2 and ribs:
                m.box((0.09, 0.07, z1 - z0 - 0.2), (x, s * (w + 0.03), z0 + 0.1), paint)
        m.box((3.1, 0.06, z1 - z0 - 0.16), (0, s * (w + 0.045), z0 + 0.08), paint)
        for q in (-1.1, -0.55, 0.55, 1.1):
            m.box((0.05, 0.05, z1 - z0 - 0.3), (q, s * (w + 0.10), z0 + 0.14), "rust dark")
        for k in range(4):
            m.box((3.0, 0.03, 0.05), (0, s * (w + 0.085), z0 + 0.5 + k * 0.75), paint)
        m.box((9.2, 0.10, 0.07), (1.5 * s * -1, s * (w + 0.06), z0 - 0.02), "rust dark")
        m.box((0.5, 0.06, 0.06), (0.9, s * (w + 0.13), z0 + 1.1), "rust dark")
        ladder(m, s * -(L / 2 - 0.32) * -1, w + 0.04, z0 - 0.4, z0 + 1.4, s=s)
        ladder(m, -(L / 2 - 0.32), w + 0.04, z0 - 0.4, z1 - 0.1, s=s)
        for k in range(22):
            spots(
                m,
                s,
                pick.uniform(-L / 2 + 0.6, L / 2 - 0.6),
                pick.choice((pick.uniform(z0 + 0.05, z0 + 0.5), pick.uniform(z0 + 0.2, z1 - 0.3))),
                pick.uniform(0.05, 0.28),
                pick.uniform(0.15, 0.7),
                seed * 50 + k,
                pick.choice(("rust streak", "rust dark", "rust streak")),
                w + 0.008,
            )
    marks(m, -5.4, 3.1, w + 0.08, name, seed)
    yellow_strips(m, L, w + 0.08, z0 + 0.10)
    if art:
        for a in art:
            painted(m, *a)


def hopper(m, paint="hopper grey", name="CNX  46207", seed=2, art=None):
    """A covered hopper: round sides, three hatches below, a walk on top."""
    L = 17.6
    pick = random.Random(seed)
    frame(m, L, 1.9, 1.2)
    prof = [
        (-1.05, 1.55),
        (1.05, 1.55),
        (1.42, 2.0),
        (1.58, 2.8),
        (1.52, 3.6),
        (1.22, 4.25),
        (0.75, 4.52),
        (-0.75, 4.52),
        (-1.22, 4.25),
        (-1.52, 3.6),
        (-1.58, 2.8),
        (-1.42, 2.0),
    ]
    along_x(m, prof, -6.9, 6.9, paint)
    for s in (-1, 1):
        m.add(
            [(s * 6.9, y, z) for y, z in prof] + [(s * 6.0, -0.8, 1.0), (s * 6.0, 0.8, 1.0)],
            [tuple(range(12)) if s > 0 else tuple(reversed(range(12)))],
            paint,
        )
        m.box((1.9, 2.9, 0.10), (s * 7.8, 0, 1.12), "rust dark")
        for q in (-1.35, 1.35):
            m.box((0.10, 0.10, 2.6), (s * 8.6, q, 1.2), paint)
        m.box((1.75, 0.10, 0.10), (s * 7.75, 0, 3.6), paint)
        for q in (-1.3, 1.3):
            m.tube([(s * 8.6, q, 3.75), (s * 6.8, q, 1.5)], 0.05, paint, 6)
    for x in (-4.6, -1.5, 1.5, 4.6):
        m.add(
            [
                (x + a * p, b * q, z)
                for z, p, q in ((1.56, 1.45, 1.05), (0.55, 0.35, 0.45))
                for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))
            ],
            [(0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0), (4, 7, 6, 5)][:]
            and [(4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3), (7, 6, 5, 4)],
            paint,
        )
        m.box((0.9, 1.1, 0.12), (x, 0, 0.45), "rust dark")
    m.box((14.4, 2.9, 0.12), (0, 0, 1.45), paint)
    for x in (-6.8, -3.05, 0, 3.05, 6.8):
        for s in (-1, 1):
            m.box((0.07, 0.05, 2.2), (x, s * 1.545, 1.75), paint)
    m.box((17.0, 0.9, 0.05), (0, 0.0, 4.62), "rust dark")
    for x in (-5, -1.7, 1.7, 5):
        m.box((3.0, 0.55, 0.10), (x, 0, 4.67), paint)
    for s in (-1, 1):
        ladder(m, -8.45, 1.42, 0.9, 4.6, s=s, paint=paint)
        ladder(m, 8.45, 1.42, 0.9, 4.6, s=s, paint=paint)
        for k in range(8):
            spots(
                m,
                s,
                pick.uniform(-6, 6),
                pick.uniform(2.55, 3.1),
                pick.uniform(0.2, 0.8),
                pick.uniform(0.2, 0.6),
                seed * 60 + k,
                "rust streak",
                1.60,
            )
    marks(m, -5.0, 2.95, 1.62, name, seed, "black")
    yellow_strips(m, 14, 1.46, 1.46)
    if art:
        for a in art:
            painted(m, *a)


def tank_car(m, paint="tank black", name="CTLX 21870", seed=3, ink="white a"):
    L = 16.4
    frame(m, L)
    r = 1.50
    z = 2.75
    n = 28
    prof = [
        (0.001, -7.75),
        (0.55, -7.68),
        (1.05, -7.45),
        (1.36, -7.05),
        (r, -6.6),
        (r, 6.6),
        (1.36, 7.05),
        (1.05, 7.45),
        (0.55, 7.68),
        (0.001, 7.75),
    ]
    m.add(
        [
            (x, q * math.cos(math.tau * i / n), z + q * math.sin(math.tau * i / n))
            for q, x in prof
            for i in range(n)
        ],
        [
            (n * k + i, n * k + n + i, n * k + n + (i + 1) % n, n * k + (i + 1) % n)[::-1]
            for k in range(len(prof) - 1)
            for i in range(n)
        ],
        paint,
    )
    for x in (-5.2, -2.6, 0, 2.6, 5.2):
        m.cyl(r + 0.012, 0.10, (x, 0, z), paint, axis="x", sides=n)
    m.cyl(0.62, 0.5, (0, 0, z + r - 0.1), paint, sides=20)
    m.box((2.4, 2.0, 0.05), (0, 0, z + r + 0.02), "rust dark")
    for s in (-1, 1):
        m.tube(
            [
                (-1.2, s * 1.0, z + r + 0.05),
                (-1.2, s * 1.0, z + r + 1.0),
                (1.2, s * 1.0, z + r + 1.0),
                (1.2, s * 1.0, z + r + 0.05),
            ],
            0.025,
            paint,
            6,
        )
    for s in (-1, 1):
        ladder(m, 0.0, 1.45, 1.0, z + r + 0.9, s=s, paint=paint)
    for s in (-1, 1):
        m.box((2.2, 2.7, 0.4), (s * 6.1, 0, 0.98), "rust dark")
    for s in (-1, 1):
        m.tube([(-7.9, s * 1.4, 1.15), (7.9, s * 1.4, 1.15)], 0.03, paint, 6)
    marks(m, -4.0, 2.75, r + 0.015, name, seed, ink)
    for s in (-1, 1):
        m.box((0.27, 0.01, 0.27), (6.9, s * 1.42, 1.25), "sign red")
    yellow_strips(m, 14, 1.42, 1.15)
    for s in (-1, 1):
        spots(m, s, 1.2, 2.6, 0.5, 1.5, 9, "rust streak" if paint != "tank black" else "gunmetal", r + 0.01)


def gondola(m, paint="box green", name="CNX  71455", seed=4):
    """An open car, heaped with ballast."""
    L = 15.9
    frame(m, L)
    w = 1.5
    z0, z1 = 1.05, 2.75
    for s in (-1, 1):
        m.box((L, 0.08, z1 - z0), (0, s * w, z0), paint)
    for s in (-1, 1):
        m.box((0.08, 2 * w, z1 - z0), (s * L / 2, 0, z0), paint)
    m.box((L, 2 * w, 0.1), (0, 0, z0), paint)
    for i in range(16):
        for s in (-1, 1):
            m.box((0.14, 0.10, z1 - z0), (-L / 2 + 0.3 + i * 1.02, s * (w + 0.06), z0), paint)
    for s in (-1, 1):
        m.box((L + 0.1, 0.16, 0.10), (0, s * (w + 0.02), z1), paint)
    pick = random.Random(seed)
    N, K = 34, 7
    v = [
        (
            -L / 2 + 0.1 + (L - 0.2) * i / N,
            -w + 0.06 + (2 * w - 0.12) * k / K,
            z1
            - 0.35
            + 0.75 * math.sin(math.pi * k / K) ** 0.8 * (0.65 + 0.35 * math.sin(i * 0.9))
            + pick.uniform(-0.05, 0.05),
        )
        for i in range(N + 1)
        for k in range(K + 1)
    ]
    for i in range(N):
        for k in range(K):
            m.add(
                v,
                [(i * (K + 1) + k, (i + 1) * (K + 1) + k, (i + 1) * (K + 1) + k + 1, i * (K + 1) + k + 1)],
                pick.choice(("ballast a", "ballast b", "ballast c")),
            )
    marks(m, -5, 2.0, w + 0.13, name, seed)
    yellow_strips(m, L, w + 0.13, z0 + 0.02)
    for s in (-1, 1):
        for k in range(14):
            spots(
                m,
                s,
                pick.uniform(-7, 7),
                pick.uniform(1.3, 2.4),
                pick.uniform(0.3, 1),
                pick.uniform(0.2, 0.5),
                seed * 70 + k,
                "rust streak",
                w + 0.045,
            )


def container_box(m, x, z, paint, words, ink="white a", L=12.19):
    w, h = 1.22, 2.9
    m.box((L, 2 * w - 0.06, h), (x, 0, z), paint)
    for q in (-1, 1):
        m.box((0.16, 2 * w, h), (x + q * (L / 2 - 0.08), 0, z), paint)
    for q in (0, h - 0.14):
        m.box((L, 2 * w, 0.14), (x, 0, z + q), paint)
    n = int(L / 0.28)
    for i in range(n + 1):
        for s in (-1, 1):
            m.box(
                (0.14, 0.035, h - 0.3), (x - L / 2 + 0.3 + i * (L - 0.6) / n, s * (w - 0.02), z + 0.15), paint
            )
    for s in (-1, 1):
        with m.turned((0, 0, 0 if s < 0 else 180), (x, 0, 0)):
            m.text(words, (-1.0, -w - 0.012, z + 1.15), 0.95, ink, "poster", 0.004, wide=6)


def well_car(m, a=("box teal", "OCEANA"), b=("box orange", "HARLO")):
    """A low car with two containers, one on the other."""
    L = 17.5
    for s in (-1, 1):
        bogie(m, s * (L / 2 - 1.5))
    for s in (-1, 1):
        m.box((4.0 - 1.3, 2.4, 0.3), (s * (L / 2 - 1.3), 0, 0.95), "box yellow")
    for s in (-1, 1):
        m.box((12.9, 0.16, 1.0), (0, s * 1.38, 0.30), "box yellow")
    for i in range(11):
        for s in (-1, 1):
            m.box((0.12, 0.06, 1.0), (-6 + i * 1.2, s * 1.48, 0.30), "box yellow")
    container_box(m, 0, 0.34, *a)
    container_box(m, 0, 3.27, *b)
    yellow_strips(m, 12.6, 1.47, 0.5)


CARS = {
    "st_rail_box_a": (
        boxcar,
        ("box brown", "CNX  50318", 1, (("KOVE", 4.6, 1.35, 2.1, 1.55, ("black", "sky blue", "white a")),)),
    ),
    "st_rail_box_b": (
        boxcar,
        (
            "box yellow",
            "PLRX 11042",
            5,
            (("ATLAS", 4.7, 1.25, 1.7, 1.55, ("navy", "strawberry", "cream"), "comic"),),
        ),
    ),
    "st_rail_box_c": (
        boxcar,
        (
            "box blue",
            "CNX  52770",
            8,
            (
                ("rue", -1.6, 1.2, 0.8, 1.62, ("black", "white a", "white b"), "brush"),
                ("DUSK", 4.8, 1.3, 1.9, 1.55, ("maroon", "orange", "yellow"), "round"),
            ),
        ),
    ),
    "st_rail_hopper": (hopper, ("hopper grey", "CNX  46207", 2)),
    "st_rail_hopper_b": (
        hopper,
        (
            "hopper grey b",
            "PLRX 38816",
            6,
            (("OSIRE", 3.0, 2.0, 1.5, 1.62, ("black", "violet paint", "white a"), "groove"),),
        ),
    ),
    "st_rail_tank": (tank_car, ()),
    "st_rail_tank_b": (tank_car, ("tank white", "CTLX 20415", 7, "black")),
    "st_rail_gondola": (gondola, ()),
    "st_rail_well": (well_car, ()),
    "st_rail_well_b": (well_car, (("box maroon", "NORSTAR"), ("box blue", "TIDE LINE"))),
}
MATERIALS["violet paint"] = P(0.26, 0.10, 0.42, r=0.7)


# ---- what stands behind: drawn once for the day, once for the night, in the city's own air
def tall_window(m, x, z, w, h, lit, frame="city stone"):
    """A mill's window: many panes under a flat arch."""
    m.quad(x - w / 2, x + w / 2, z, z + h, -0.02, "city warm" if lit else "city dark")
    m.add(
        [
            (x - w / 2, -0.02, z + h),
            (x + w / 2, -0.02, z + h),
            (x + w * 0.3, -0.02, z + h + 0.24),
            (x, -0.02, z + h + 0.32),
            (x - w * 0.3, -0.02, z + h + 0.24),
        ],
        [(0, 1, 2, 3, 4)],
        "city dark",
    )
    for k in range(5):
        m.box((0.06, 0.04, h), (x - w / 2 + k * w / 4, -0.04, z), "city white")
    for k in range(6):
        m.box((w, 0.04, 0.05), (x, -0.04, z + k * h / 5), "city white")
    m.box((w + 0.3, 0.16, 0.14), (x, -0.08, z - 0.14), frame)


def mill(
    m,
    x,
    z,
    turn,
    w,
    d,
    floors,
    seed,
    words=None,
    rise=4.2,
    bay=3.6,
    body="city brick",
    low="sign faded",
    stair=True,
    tank=False,
):
    """A cotton mill: brick piers, tall windows, a flat cornice, a stair tower."""
    pick = random.Random(seed)
    h = floors * rise + 1.2
    with m.turned((0, 0, turn), (x, -z, 0)):
        m.box((w, d, h), (0, d / 2, 0), body)
        m.box((w + 0.5, d + 0.5, 0.35), (0, d / 2, h - 0.3), "city stone")
        m.box((w + 0.2, d + 0.2, 0.9), (0, d / 2, 0), "city brown")
        m.box((w - 1, d - 1, 0.1), (0, d / 2, h + 0.06), "city roof")
        for face, L, at_, deg in (
            (0, w, (0, 0), 0),
            (1, d, (w / 2, d / 2), 90),
            (2, d, (-w / 2, d / 2), -90),
            (3, w, (0, d), 180),
        ):
            with m.turned((0, 0, deg), (*at_, 0)):
                n = max(1, int(L / bay))
                q = L / n
                for i in range(n + 1):
                    m.box((0.55, 0.24, h - 0.5), (-L / 2 + i * q, -0.10, 0), body)
                for i in range(n):
                    X = -L / 2 + (i + 0.5) * q
                    for f in range(floors):
                        if words and f == floors - 1 and face == 0:
                            continue
                        bricked = pick.random() < 0.12
                        if bricked:
                            m.box((1.9, 0.06, 2.4), (X, -0.02, f * rise + 1.4), "city brown")
                        bricked or tall_window(
                            m, X, f * rise + 1.4, 1.9, 2.3, city.NIGHT(m) and pick.random() < 0.10
                        )
                    if pick.random() < 0.35:
                        m.quad(
                            X - pick.uniform(0.2, 0.8),
                            X + pick.uniform(0.2, 0.8),
                            0,
                            pick.uniform(0.5, 1.4),
                            -0.03,
                            "city brown",
                        )
        if words:
            m.quad(-w * 0.42, w * 0.42, (floors - 1) * rise + 1.3, h - 0.7, -0.25, "white b")
            m.text(
                words, (0, -0.28, (floors - 1) * rise + 1.75), 1.9, "city dark", "slab", 0.02, wide=w * 0.78
            )
        if stair:
            m.box((5, 5, h + 4.5), (w * 0.22, -1.2, 0), body)
            m.box((5.4, 5.4, 0.4), (w * 0.22, -1.2, h + 4.4), "city stone")
            for k in ():
                tall_window(m, w * 0.22, k * rise + 2.6, 1.6, 2.3, False)
            for k in range(floors):
                m.box((1.5, 0.1, 2.3), (w * 0.22, -3.72, k * rise + 2.4), "city dark")
        for k in range(4):
            m.soft((2.2, 1.8, 1.5), (-w * 0.4 + k * w * 0.22, d * 0.5, h + 0.1), "city white", 0.05)
        if tank:
            for p in (-1.6, 1.6):
                for t in (-1.6, 1.6):
                    m.box((0.25, 0.25, 5), (-w * 0.3 + p, d * 0.4 + t, h), "city dark")
            m.cyl(2.4, 4.2, (-w * 0.3, d * 0.4, h + 5), "city white", sides=20)
            m.cyl(2.6, 1.6, (-w * 0.3, d * 0.4, h + 9.2), "city white", 0.1, sides=20)


def warehouse(
    m, x, z, turn, w, d, h, seed, body="city buff", docks=5, words=None, tone="sign blue", saw=False
):
    """A shed with its loading docks towards us: doors, buffers, lamps, a canopy, trailers left against it."""
    pick = random.Random(seed)
    with m.turned((0, 0, turn), (x, -z, 0)):
        m.box((w, d, h), (0, d / 2, 0), body)
        m.box((w + 0.2, d + 0.2, 0.4), (0, d / 2, h - 0.1), "city stone")
        n = int(w / 6)
        for i in range(n + 1):
            m.box((0.5, 0.16, h - 0.3), (-w / 2 + 0.25 + i * (w - 0.5) / n, -0.06, 0), body)
        m.box((w, 0.06, 0.5), (0, -0.02, 0), "city brown")
        if saw:
            for y in range(2, int(d) - 5, 6):
                m.add(
                    [
                        (-w / 2 + 0.5 + a, y + b, c)
                        for a in (0, w - 1)
                        for b, c in ((0, h), (0, h + 2.4), (5, h))
                    ],
                    [(0, 3, 4, 1), (1, 4, 5, 2), (0, 1, 2), (3, 5, 4)],
                    "city glass b",
                )
        for i in range(docks):
            X = -w * 0.42 + (i + 0.5) * w * 0.7 / docks
            m.box((3.3, 0.5, 1.2), (X, -0.25, 0), "city concrete")
            m.box(
                (2.6, 0.06, 2.9), (X, -0.05, 1.2), pick.choice(("city white", "city white", "city concrete"))
            )
            for k in range(1, 6):
                m.box((2.6, 0.03, 0.03), (X, -0.09, 1.2 + k * 0.48), "city concrete")
            for s in (-1, 1):
                m.box((0.25, 0.16, 0.5), (X + s * 1.0, -0.56, 0.7), "black")
            m.box((0.3, 0.04, 0.3), (X, -0.10, 4.35), "white a")
            m.text(str(i + 1), (X, -0.13, 4.4), 0.2, "black", "poster", 0.01)
            m.box((0.3, 0.5, 0.12), (X + 1.75, -0.3, 4.5), "city dark")
            if city.NIGHT(m) and i % 2 == 0:
                m.box((0.26, 0.4, 0.03), (X + 1.75, -0.3, 4.46), "street glow")
            if pick.random() < 0.5:
                trailer(m, X, -0.65, pick.choice(("white b", "white b", "hopper grey", "box teal")), i + seed)
        m.box((w * 0.72, 2.0, 0.16), (-w * 0.07, -1.0, 4.75), "city concrete")
        m.box((1.0, 0.05, 2.1), (w * 0.40, -0.03, 1.2), "city dark")
        for k in range(5):
            m.box((1.5, 0.32, 0.2), (w * 0.40, -0.2 - k * 0.32, 1.0 - k * 0.2), "city concrete")
        for k in range(int(w / 5)):
            X = -w / 2 + 2.5 + k * 5
            m.quad(X - 1.3, X + 1.3, h - 1.9, h - 0.9, -0.03, "city dark")
            for q in range(6):
                m.box((0.05, 0.03, 1.0), (X - 1.3 + q * 0.52, -0.05, h - 1.9), "city white")
        if words:
            m.box((w * 0.4, 0.08, 1.3), (w * 0.2, -0.08, h - 3.5), tone)
            m.text(words, (w * 0.2, -0.14, h - 3.25), 0.8, "white a", "poster", 0.02, wide=w * 0.36)
        for k in range(5):
            m.soft((2.0, 1.6, 1.3), (-w * 0.4 + k * w * 0.2, d * 0.4, h + 0.2), "city white", 0.05)


def trailer(m, x, y, paint, seed=0):
    """A lorry's trailer, its back to the dock, its front towards -y."""
    m.box((2.55, 14.2, 2.75), (x, y - 7.1, 1.25), paint)
    m.box((1.0, 13.6, 0.14), (x, y - 7.1, 1.1), "city dark")
    for s in (-1, 1):
        for q in (1.6, 2.9):
            m.cyl(0.5, 0.5, (x + s * 0.95 - 0.25, y - q, 0.5), "black", axis="x", sides=16)
    for s in (-1, 1):
        m.box((0.12, 0.12, 1.1), (x + s * 0.8, y - 11, 0), "city dark")
    for s in (-1, 1):
        for k in range(12):
            m.box((0.03, 0.03, 2.7), (x + s * 1.28, y - 0.4 - k * 1.2, 1.27), paint)


def silos(m, x, z, turn=0):
    """The gravel company's tower: bins on legs over a lane, a belt that climbs to them, bays of concrete blocks."""
    with m.turned((0, 0, turn), (x, -z, 0)):
        for k in range(3):
            X = (k - 1) * 5.6
            m.cyl(2.6, 11, (X, 0, 5.5), "city concrete", sides=24)
            for r in range(6):
                m.cyl(2.64, 0.12, (X, 0, 6.6 + r * 1.8), "city stone", sides=24)
            m.lathe([(0.5, 2.9), (2.6, 5.5)], (X, 0, 0), "city concrete", 24)
            m.cyl(2.7, 1.2, (X, 0, 16.5), "hopper grey b", 0.5, sides=24)
            for a in (-1, 1):
                for b in (-1, 1):
                    m.box((0.35, 0.35, 5.6), (X + a * 2.1, b * 2.1, 0), "city dark")
        m.box((17.5, 1.2, 0.12), (0, 0, 17.9), "city dark")
        for s in (-1, 1):
            m.tube(
                [(-8.6, s * 0.6, 18), (-8.6, s * 0.6, 19), (8.6, s * 0.6, 19), (8.6, s * 0.6, 18)],
                0.04,
                "yellow",
                5,
            )
        a, b = Vector((38, -5, 1.6)), Vector((8.6, 0, 18.4))
        d = b - a
        for s in (-1, 1):
            for o in (0, 1.0):
                m.tube(
                    [a + Vector((0, s * 0.55, o)), b + Vector((0, s * 0.55, o))],
                    0.07,
                    "hopper grey b",
                    5,
                )
        n = 16
        for i in range(n):
            for s in (-1, 1):
                m.tube(
                    [
                        a + d * (i / n) + Vector((0, s * 0.55, 0)),
                        a + d * ((i + 1) / n) + Vector((0, s * 0.55, 1.0)),
                    ],
                    0.035,
                    "hopper grey b",
                    4,
                )
        m.add(
            [
                tuple(a + Vector((0, -0.5, 0.5))),
                tuple(a + Vector((0, 0.5, 0.5))),
                tuple(b + Vector((0, 0.5, 0.5))),
                tuple(b + Vector((0, -0.5, 0.5))),
            ],
            [(0, 1, 2, 3), (3, 2, 1, 0)],
            "black",
        )
        for t in (0.3, 0.55, 0.8):
            m.box((0.2, 1.2, a.z + d.z * t), (a.x + d.x * t, a.y + d.y * t, 0), "city dark")
        m.box((3.4, 4, 5), (12.8, 3, 0), "city white")
        m.quad(11.4, 14.2, 2.8, 4.2, 0.98, "city dark")
        m.box((8, 0.1, 1.6), (0, -2.75, 13.6), "city white")
        m.text("BELLSCAR GRANITE CO.", (0, -2.82, 13.95), 0.95, "sign green", "poster", 0.02, wide=7.4)
        for k in range(4):
            X = 18 + k * 7
            m.box((0.6, 9, 2.4), (X, 6, 0), "city concrete")
            m.cyl(
                3.1,
                2.6,
                (X + 3.5, 7.5, 0),
                ("ballast a", "gravel", "red clay", "ballast b")[k],
                0.2,
                sides=14,
            )
            m.box((7.6, 0.6, 2.4), (X + 3.5, 10.8, 0), "city concrete")


from trees import far_tree


def rim(m, time):
    """The district beyond the rails and beyond the fence."""
    city.layer(m, time, 0.985)
    pick = random.Random(41)

    def flat(x0, x1, z0, z1, y, c):
        return m.flat(x0, x1, -z1, -z0, y, c)

    flat(-130, 130, -63.8, -52.2, -0.012, "gravel b")
    flat(-4.3, 4.3, -170, -61, 0.004, "street")
    for q in (-0.12, 0.12):
        flat(q - 0.06, q + 0.06, -170, -64, 0.012, "road yellow")
    for s in (-1, 1):
        flat(*sorted((s * 4.4, s * 6.4)), -170, -65, 0.010, "paving b")
    # North: a mill to the left, the gravel company to the right, the road between them.
    flat(-70, -6.5, -130, -64, 0.0, "gravel b")
    flat(6.5, 90, -130, -64, 0.0, "gravel")
    mill(m, -30, -75, 0 + 0, 46, 18, 4, 3, "BELLSCAR COTTON MILLS", tank=True)
    mill(m, -78, -78, 0, 34, 20, 3, 9, stair=False, body="city brown")
    m.cyl(1.7, 34, (-55, 90, 0), "city brick", 1.15, sides=18)
    m.cyl(1.5, 1.2, (-55, 90, 33), "city stone", sides=18)
    silos(m, 30, -84, 0)
    warehouse(m, 86, -82, 0, 40, 26, 8.5, 21, "siding b", 5, "NEW SLIME COLD STORAGE", "sign blue")
    city.shops(m, 6.6 + 0, -112 + 0, -90, 15, 7.4, 12, 77, "city buff", "WELDING", "navy")
    city.shops(m, -6.6, -112, 90, 20, 10.4, 12, 78, "city brick", "FEED & SEED", "sign green")
    # East: the backs of the warehouses, their docks, a yard of trailers and containers.
    flat(32.6, 47, -52, 62, 0.0, "worn street")
    warehouse(m, 47, -26, -90, 44, 24, 8.8, 31, "city brick", 6, "MERIDIAN SUPPLY", "sign green", saw=True)
    warehouse(m, 50, 24, -90, 40, 30, 7.4, 37, "city buff", 5, "TRI-COUNTY FREIGHT", "sign blue")
    mill(m, 86, -10, -90, 46, 18, 3, 13, stair=True, body="city brick")
    mill(m, 92, 48, -90, 36, 18, 4, 17, stair=False, body="city brown", tank=True)
    for i, (x, z, deg, c, w_) in enumerate(
        (
            (39, 0.5, 90, "box teal", "OCEANA"),
            (39, 0.5, 90, "box orange", "HARLO"),
            (42, 0.5, 90, "box maroon", "NORSTAR"),
            (40, 50, 0, "box blue", "TIDE LINE"),
        )
    ):
        with m.turned((0, 0, deg), (x, -z, 0)):
            container_box(m, 0, 2.92 if i == 1 else 0, c, w_)
    for i, (x, z, t) in enumerate(
        (
            (35, 44, 90),
            (35, 47, 90),
            (36, -38, 80),
            (13, -70, 10),
            (17, -70, 0),
            (-12, -69, 0),
            (-15, -69, 0),
            (-21, -69.4, 4),
        )
    ):
        city.small_car(m, x, z, t, 500 + i)
    for z in range(-150, -60, 24):
        m.cyl(0.16, 10.5, (-7.2, -z, 0), "wood", 0.11, sides=8)
        m.box((2.4, 0.1, 0.12), (-7.2, -z, 9.6), "wood")
        for q in (-1, 0, 1):
            m.tube(
                [(-7.2 + q, -z, 9.8), (-7.2 + q, -z - 12, 9.2), (-7.2 + q, -z - 24, 9.8)], 0.015, "black", 3
            )
        m.cyl(0.24, 0.8, (-6.8, -z, 8.2), "steel", sides=12)
    # What grows along a railway and behind sheds: nobody planted it.
    for i in range(86):
        zone = pick.random()
        if zone < 0.30:
            x, z = pick.choice((pick.uniform(-125, -9), pick.uniform(52, 125))), pick.uniform(-72, -65)
        elif zone < 0.55:
            x, z = pick.uniform(-120, 120), pick.uniform(-128, -108)
        elif zone < 0.78:
            x, z = pick.uniform(73, 82), pick.uniform(-60, 90)
        else:
            x, z = (
                pick.uniform(36, 70),
                pick.choice((pick.uniform(-2, 3), pick.uniform(46, 64), pick.uniform(-60, -50))),
            )
        if abs(x) < 9 or (36 < x < 44 and -4 < z < 5) or (8 < x < 72 and -112 < z < -64):
            continue
        pine = pick.random() < 0.38
        h = pick.uniform(15, 24) if pine else pick.uniform(6, 15)
        far_tree(m, x, z, h * (0.21 if pine else 0.36), h, 900 + i, "pine" if pine else "broad", 170)
    for i in range(70):
        x = pick.choice((pick.uniform(-120, -8), pick.uniform(9, 125)))
        far_tree(
            m,
            x,
            pick.uniform(-66.5, -64.2),
            pick.uniform(0.9, 1.9),
            pick.uniform(1.3, 2.8),
            1200 + i,
            "broad",
            45,
        )


def add_to(T):
    for time in ("day", "night"):
        T[f"st_city_rim_{time}"] = (rim, (time,), {"city": True})
    T.update(
        {
            "st_track": (track, (), {}),
            "st_level_crossing": (crossing, (), {}),
            "st_crossbuck": (crossbuck, (), {}),
            "st_signal_house": (signal_house, (), {}),
            **{n: (f, a, {}) for n, (f, a) in CARS.items()},
        }
    )
