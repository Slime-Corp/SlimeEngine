"""Behind the west row: the lane, the backs of the shops, then the yards, the bungalows and their street."""

from core import *
import city, usa
from trees import far_tree

MATERIALS.update(
    {
        "clap white": P(0.56, 0.55, 0.51, r=0.8),
        "clap yellow": P(0.55, 0.45, 0.22, r=0.8),
        "clap sage": P(0.29, 0.34, 0.24, r=0.8),
        "clap blue": P(0.24, 0.31, 0.37, r=0.8),
        "clap grey": P(0.33, 0.33, 0.32, r=0.8),
        "clap tan": P(0.42, 0.34, 0.24, r=0.8),
        "clap red": P(0.24, 0.062, 0.045, r=0.8),
        "trim": P(0.60, 0.59, 0.55, r=0.7),
        "shingle a": P(0.115, 0.108, 0.10, r=0.95),
        "shingle b": P(0.092, 0.087, 0.082, r=0.95),
        "shingle c": P(0.15, 0.125, 0.10, r=0.95),
        "shingle d": P(0.125, 0.10, 0.082, r=0.95),
        "fence a": P(0.255, 0.215, 0.17, r=0.95),
        "fence b": P(0.21, 0.175, 0.14, r=0.95),
        "fence c": P(0.30, 0.24, 0.175, r=0.95),
        "cinder": P(0.36, 0.35, 0.325, r=0.9),
        "cinder b": P(0.33, 0.32, 0.30, r=0.9),
        "cart green": P(0.022, 0.085, 0.045, r=0.5),
        "cart blue": P(0.020, 0.065, 0.17, r=0.5),
        "roof tin": P(0.40, 0.41, 0.42, r=0.45, m=0.5),
        "door grey": P(0.22, 0.225, 0.23, r=0.6),
        "stain": P(0.060, 0.055, 0.050, r=0.95),
    }
)


def courses(m, x0, x1, z0, z1, paint, rise=0.17, y=0):
    """Clapboards: each leans out at its foot, and so throws a line of shade."""
    n = max(1, round((z1 - z0) / rise))
    h = (z1 - z0) / n
    for i in range(n):
        a = z0 + i * h
        m.add(
            [(x0, y - 0.028, a), (x1, y - 0.028, a), (x1, y, a + h), (x0, y, a + h), (x0, y, a), (x1, y, a)],
            [(0, 1, 2, 3), (4, 5, 1, 0)],
            paint,
        )


def sash(m, x, z, w=0.92, h=1.5, trim="trim", lit=False, y=0, bars=False, ac=False, curtain=0):
    """A window that hangs in two halves, on a wall's face."""
    m.quad(x - w / 2, x + w / 2, z, z + h, y - 0.035, "window glow" if lit else "glass")
    if curtain and not lit:
        m.quad(x - w / 2 + 0.03, x + w / 2 - 0.03, z + h * (1 - curtain), z + h, y - 0.038, "sheet")
    for s in (-1, 1):
        m.box((0.11, 0.07, h + 0.1), (x + s * (w / 2 + 0.05), y - 0.04, z - 0.02), trim)
    m.box((w + 0.34, 0.09, 0.13), (x, y - 0.045, z + h), trim)
    m.box((w + 0.30, 0.12, 0.06), (x, y - 0.06, z - 0.06), trim)
    m.box((w, 0.05, 0.05), (x, y - 0.05, z + h / 2 - 0.02), trim)
    if bars:
        for k in range(7):
            m.box((0.018, 0.02, h - 0.04), (x - w / 2 + (k + 0.5) * w / 7, y - 0.10, z + 0.02), "black")
        for q in (0.12, h - 0.15):
            m.box((w + 0.1, 0.02, 0.03), (x, y - 0.10, z + q), "black")
    if ac:
        m.soft((0.6, 0.5, 0.4), (x, y - 0.25, z + 0.02), "white b", 0.02)
        for k in range(6):
            m.box((0.5, 0.006, 0.02), (x, y - 0.503, z + 0.08 + k * 0.05), "dark")


def on_faces(w, d):
    return ((w, 0, (0, -d / 2)), (d, 90, (w / 2, 0)), (w, 180, (0, d / 2)), (d, -90, (-w / 2, 0)))


def bungalow(m, seed, fine=True, porch=True):
    """A wooden house of the 1920s: clapboards, a gable to the street, a porch on brick piers. Its front is at -y."""
    pick = random.Random(seed)
    night = getattr(m, "time", "day") == "night"
    w, d = pick.uniform(7.4, 9.2), pick.uniform(10.5, 13.5)
    h, f = 3.0, 0.65
    body = pick.choice(
        (
            "clap white",
            "clap white",
            "clap yellow",
            "clap sage",
            "clap blue",
            "clap grey",
            "clap tan",
            "clap red",
        )
    )
    trim = "trim" if body != "clap white" or pick.random() < 0.6 else "forest"
    roof = pick.choice((("shingle a", "shingle b"), ("shingle c", "shingle d")))
    e = 0.55
    r = (w / 2 + e) * pick.uniform(0.55, 0.72)
    m.box((w - 0.1, d - 0.1, f), (0, 0, 0), pick.choice(("city brick", "cinder", "city brick")))
    m.box((w - 0.02, d - 0.02, h), (0, 0, f), body)

    def lit(p):
        return night and pick.random() < p

    for i, (L, turn, at) in enumerate(on_faces(w, d)):
        with m.turned((0, 0, turn), (*at, 0)):
            courses(m, -L / 2, L / 2, f, f + h, body, 0.17 if fine else 0.34)
            for s in (-1, 1):
                m.box((0.12, 0.03, h), (s * (L / 2 - 0.05), -0.02, f), trim)
            xs = {0: (-0.30, 0.30), 2: (-0.28, 0.25)}.get(i, (-0.36, -0.12, 0.14, 0.36))
            for x in xs:
                q = pick.random()
                sash(
                    m,
                    x * L,
                    f + 0.95,
                    pick.choice((0.92, 0.92, 1.5)) if i == 0 else 0.92,
                    1.45,
                    trim,
                    lit(0.4),
                    ac=fine and q < 0.10 and i,
                    curtain=pick.choice((0, 0.3, 0.5, 0.95)),
                )
            if i in (0, 2):
                m.box((0.94, 0.05, 2.05), (0.0, -0.03, f), pick.choice(("maroon", "forest", "trim", "navy")))
                for s in (-1, 1):
                    m.box((0.1, 0.06, 2.15), (s * 0.53, -0.03, f), trim)
                m.box((1.2, 0.07, 0.13), (0, -0.04, f + 2.07), trim)
                if lit(0.6):
                    m.box((0.12, 0.12, 0.2), (0.8, -0.10, f + 1.9), "bulb lit")
    H = f + h
    m.prism([(-w / 2, H), (w / 2, H), (0, H + r * (w / 2) / (w / 2 + e))], -d / 2 + 0.02, d / 2 - 0.02, body)
    for s in (-1, 1):  # the slopes, in courses of shingles
        n = 12 if fine else 5
        m.add(
            [
                (s * (w / 2 + e), -d / 2 - e, H - 0.22),
                (0, -d / 2 - e, H + r - 0.0),
                (0, d / 2 + e, H + r - 0.0),
                (s * (w / 2 + e), d / 2 + e, H - 0.22),
            ],
            [(0, 1, 2, 3)[:: (-1 if s > 0 else 1)]],
            trim,
        )
        for k in range(n):
            a, b = k / n, (k + 1) / n

            def P_(t):
                return (s * (w / 2 + e) * (1 - t), H - 0.10 + (r + 0.1) * t)

            (xa, za), (xb, zb) = P_(a), P_(b)
            m.add(
                [
                    (xa, -d / 2 - e, za + 0.02),
                    (xb, -d / 2 - e, zb),
                    (xb, d / 2 + e, zb),
                    (xa, d / 2 + e, za + 0.02),
                ],
                [(0, 1, 2, 3)[:: (-1 if s < 0 else 1)]],
                roof[k % 2],
            )
        for y in (-d / 2 - e, d / 2 + e):
            q = 1 if y > 0 else -1
            m.add(
                [
                    (s * (w / 2 + e), y, H - 0.24),
                    (s * (w / 2 + e), y, H - 0.06),
                    (0, y, H + r + 0.02),
                    (0, y, H + r - 0.2),
                ],
                [(0, 1, 2, 3)[:: (-1 if s * q > 0 else 1)]],
                trim,
            )
        if fine:
            m.tube(
                [
                    (s * (w / 2 + e + 0.04), -d / 2 - e, H - 0.14),
                    (s * (w / 2 + e + 0.04), d / 2 + e, H - 0.17),
                ],
                0.055,
                trim,
                6,
            )
        if fine:
            m.tube(
                [
                    (s * (w / 2 + e), d / 2 + 0.1, H - 0.2),
                    (s * (w / 2 + 0.06), d / 2 + 0.06, H - 0.6),
                    (s * (w / 2 + 0.06), d / 2 + 0.06, 0.2),
                ],
                0.04,
                trim,
                6,
            )
    for y, q in ((-d / 2, 1), (d / 2, -1)):
        m.box((0.8, 0.06, 0.6), (0, y - 0.03 * q, H + r * 0.35), trim)
        for k in range(6):
            m.box((0.66, 0.08, 0.04), (0, y - 0.04 * q, H + r * 0.35 + 0.06 + k * 0.09), "dark")
    X, Y = w * pick.choice((-0.22, 0.24)), d * 0.12
    m.box((0.75, 0.6, r + 1.0), (X, Y, H), "city brick")
    m.box((0.85, 0.7, 0.1), (X, Y, H + r + 1.0), "city stone")
    if porch:
        p = 2.3
        y = -d / 2 - p
        m.box((w, p, 0.14), (0, y + p / 2, f - 0.16), "clap grey")
        m.box((w - 0.2, 0.1, f - 0.2), (0, y + 0.12, 0), "city brick")
        zf = H - 0.35
        m.add(
            [
                (-w / 2 - 0.4, y - 0.4, zf),
                (w / 2 + 0.4, y - 0.4, zf),
                (w / 2 + 0.4, -d / 2 - 0.02, H + 0.42),
                (-w / 2 - 0.4, -d / 2 - 0.02, H + 0.42),
            ],
            [(0, 1, 2, 3)],
            roof[0],
        )
        m.add(
            [
                (-w / 2 - 0.4, y - 0.4, zf - 0.16),
                (w / 2 + 0.4, y - 0.4, zf - 0.16),
                (w / 2 + 0.4, -d / 2, zf - 0.16),
                (-w / 2 - 0.4, -d / 2, zf - 0.16),
            ],
            [(3, 2, 1, 0)],
            trim,
        )
        m.box((w + 0.8, 0.06, 0.2), (0, y - 0.4, zf - 0.18), trim)
        m.box((w - 0.1, 0.2, 0.24), (0, y + 0.15, zf - 0.4), trim)
        for s in (-1, 1):
            m.add(
                [
                    (s * (w / 2 + 0.38), y - 0.38, zf - 0.1),
                    (s * (w / 2 + 0.38), -d / 2, zf - 0.1),
                    (s * (w / 2 + 0.38), -d / 2, H + 0.38),
                ],
                [(0, 1, 2), (2, 1, 0)],
                trim,
            )
        for x in (-w / 2 + 0.3, -w * 0.17, w * 0.17, w / 2 - 0.3):
            m.box((0.5, 0.5, 1.0), (x, y + 0.27, 0 if fine else 0), "city brick")
            m.box((0.56, 0.56, 0.06), (x, y + 0.27, 1.0), "city stone")
            m.add(
                [
                    (x + a * q, y + 0.27 + b * q, z)
                    for z, q in ((1.06, 0.17), (zf - 0.4, 0.11))
                    for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))
                ],
                [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)],
                trim,
            )
        for k in range(3):
            m.box((1.5, 0.3, f - 0.16 - k * 0.16), (0, y - 0.15 - k * 0.3, 0), "city concrete")
        if fine:
            for a, b in ((-w / 2 + 0.3, -w * 0.17), (w * 0.17, w / 2 - 0.3)):
                for z in (f + 0.12, f + 0.8):
                    m.box((abs(b - a), 0.05, 0.05), ((a + b) / 2, y + 0.27, z), trim)
            for a, b in ((-w / 2 + 0.6, -w * 0.17 - 0.25), (w * 0.17 + 0.25, w / 2 - 0.55)):
                for x in (a + (b - a) * k / 11 for k in range(12)):
                    m.box((0.035, 0.035, 0.68), (x, y + 0.27, f + 0.14), trim)
    # Behind: three steps, a machine that cools, the meter, a dish.
    for k in range(3):
        m.box((1.3, 0.3, f - k * 0.2), (0, d / 2 + 0.15 + k * 0.3, 0), "city concrete")
    if fine:
        m.soft(
            (0.8, 0.8, 0.8),
            (w * 0.33, d / 2 + 0.8, 0.08),
            "hopper grey" if "hopper grey" in MATERIALS else "white b",
            0.04,
        )
        m.cyl(0.3, 0.02, (w * 0.33, d / 2 + 0.8, 0.88), "dark", sides=16)
        m.soft((0.24, 0.14, 0.36), (w / 2 + 0.1, d * 0.3, 1.5), "plastic grey", 0.02)
        m.tube([(w / 2 + 0.06, d * 0.3, 1.86), (w / 2 + 0.06, d * 0.3, H + 0.9)], 0.025, "steel", 5)
        with m.turned((55, 0, pick.uniform(-30, 30)), (w * 0.3, d / 2 + 0.2, H + 0.5)):
            m.cyl(0.32, 0.03, (0, 0, 0), "plastic grey", 0.34, sides=18)
            m.tube([(0, -0.3, 0), (0, -0.05, 0.34)], 0.012, "steel", 4)


def board_fence(m, long, h=1.8, seed=0, gate=False):
    """A fence of boards along x, its rails towards +y; some have gone, some lean."""
    pick = random.Random(seed)
    n = int(long / 0.148)
    tone = pick.choice((("fence a", "fence b"), ("fence c", "fence a"), ("fence b", "fence a")))
    for i in range(n):
        if pick.random() < 0.015:
            continue
        x = -long / 2 + (i + 0.5) * long / n
        H = h + pick.uniform(-0.03, 0.03)
        with m.turned((0, pick.gauss(0, 0.5), 0), (x, pick.uniform(-0.006, 0.006), pick.uniform(0, 0.05))):
            m.prism(
                [(-0.07, 0), (0.07, 0), (0.07, H - 0.04), (0.04, H), (-0.04, H), (-0.07, H - 0.04)],
                -0.011,
                0.011,
                pick.choice(tone),
            )
    for z in (0.35, h - 0.3):
        m.box((long, 0.04, 0.09), (0, 0.035, z), tone[1])
    for k in range(int(long / 2.4) + 1):
        m.box((0.09, 0.09, h + 0.05), (-long / 2 + min(long, k * 2.4), 0.10, 0), tone[1])


def roll_door(m, x, w, h, paint, seed=0, y=0, dented=False):
    n = int(h / 0.5)
    for k in range(n):
        m.soft((w - 0.04, 0.05, h / n - 0.015), (x, y - 0.03, k * h / n), paint, 0.012)
    for s in (-1, 1):
        m.box((0.12, 0.09, h + 0.1), (x + s * (w / 2 + 0.05), y - 0.03, 0), "trim")
    m.box((w + 0.24, 0.09, 0.14), (x, y - 0.03, h), "trim")
    m.box((0.22, 0.03, 0.05), (x, y - 0.07, h * 0.30), "black")


def lane_garage(m, w, d, h, body, doors, seed, gable=False, tag=None, lit=False):
    pick = random.Random(seed)
    m.box((w, d, h), (0, d / 2, 0), body)
    if body.startswith("cinder"):
        for r in range(int(h / 0.2)):
            x = -w / 2 - (0.2 if r % 2 else 0)
            while x < w / 2 - 0.01:
                a, b = max(x, -w / 2) + 0.006, min(x + 0.4, w / 2) - 0.006
                if b - a > 0.05:
                    m.quad(
                        a,
                        b,
                        r * 0.2 + 0.006,
                        (r + 1) * 0.2 - 0.006,
                        -0.006,
                        pick.choice(("cinder", "cinder", "cinder b")),
                    )
                x += 0.4
    else:
        courses(m, -w / 2, w / 2, 0, h, body)
    if gable:
        m.prism(
            [(-w / 2 - 0.3, h - 0.05), (w / 2 + 0.3, h - 0.05), (0, h + w * 0.26)],
            -0.35,
            d + 0.3,
            body,
            "shingle c",
        )
    else:
        m.box((w + 0.3, d + 0.3, 0.16), (0, d / 2, h), "city roof")
        m.box((w + 0.34, 0.05, 0.22), (0, -0.16, h - 0.04), "trim")
    q = w / doors
    for i in range(doors):
        roll_door(
            m,
            -w / 2 + (i + 0.5) * q,
            min(2.7, q - 0.5),
            2.15,
            pick.choice(("clap white", "door grey", "clap tan")),
            i,
        )
    if tag:
        painted_tag(m, *tag)
    m.box((0.2, 0.16, 0.26), (0, -0.10, h - 0.35), "black")
    if lit:
        m.box((0.16, 0.1, 0.1), (0, -0.12, h - 0.38), "street glow")


def painted_tag(m, words, x, z, high, paint, font="brush"):
    with m.turned((0, 0, 0), (x, -0.085, z)):
        usa.tag(m, words, paint, high, font)


def cart(m, paint, x, y, turn=0, tipped=False):
    """The bin on two wheels that the city gives to each house."""
    with m.turned((0, 0, turn), (x, y, 0)):
        with m.turned((82 if tipped else 0, 0, 0), (0, 0, 0.32 if tipped else 0)):
            m.add(
                [
                    (a * p, b * q + o, z)
                    for z, p, q, o in ((0.06, 0.22, 0.24, 0.02), (0.98, 0.29, 0.35, 0))
                    for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))
                ],
                [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (3, 2, 1, 0), (4, 5, 6, 7)],
                paint,
            )
            m.soft((0.62, 0.76, 0.06), (0, 0, 0.98), paint, 0.025)
            m.tube([(-0.25, 0.40, 0.95), (0.25, 0.40, 0.95)], 0.016, paint, 6)
            for s in (-1, 1):
                m.cyl(0.13, 0.05, (s * 0.25 - 0.025, 0.27, 0.13), "black", axis="x", sides=14)
            m.box((0.2, 0.008, 0.14), (0, -0.30, 0.62), "white a")


def rear(m, w, h, kind, d, seed, floors=2, vent=False, words=None, meters=3, tag_=None):
    """The back of a shop: bricks that nobody painted, windows behind bars or walled up, a steel door, pipes. Laid on the building's own wall."""
    pick = random.Random(seed)
    with m.turned((0, 0, 180), (0, d + 0.035, 0)):
        m.wall(-w / 2, w / 2, 0, h - 0.05, [], kind, seed, thick=0.03, solid_=False)
        SHELL.get(kind, ("cinder",) * 4)
        for k in range(3):  # mended patches
            x, z = pick.uniform(-w * 0.4, w * 0.4), pick.uniform(0.6, h - 1.4)
            o = pick.uniform(0.5, 1.1)
            for r in range(int(o / 0.068)):
                for j in range(int(o / 0.21)):
                    m.quad(
                        x - o / 2 + j * 0.21,
                        x - o / 2 + j * 0.21 + 0.2,
                        z + r * 0.068,
                        z + r * 0.068 + 0.06,
                        -0.008,
                        pick.choice(("brick c", "tan b", "brick a")),
                    )
        for f in range(1, floors + 1):
            for x in (-w * 0.32, 0, w * 0.32):
                z = 3.5 + (f - 1) * 3.05
                if z + 1.6 > h - 0.5:
                    continue
                q = pick.random()
                if q < 0.22:
                    for r in range(21):
                        for j in range(5):
                            m.quad(
                                x - 0.5 + j * 0.21,
                                x - 0.5 + j * 0.21 + 0.2,
                                z + r * 0.068,
                                z + r * 0.068 + 0.06,
                                -0.012,
                                pick.choice(("cinder", "cinder b", "tan c")),
                            )
                    m.box((1.3, 0.1, 0.1), (x, -0.05, z - 0.1), "stone")
                else:
                    sash(
                        m,
                        x,
                        z,
                        0.95,
                        1.45,
                        "cream",
                        bars=q < 0.5 and f == 1,
                        ac=q > 0.82,
                        curtain=pick.choice((0, 0.4, 0.9)),
                        y=-0.01,
                    )
        X = w * pick.choice((-0.18, 0.14))
        m.box((1.02, 0.06, 2.12), (X, -0.03, 0.12), pick.choice(("door grey", "maroon", "forest")))
        for s in (-1, 1):
            m.box((0.07, 0.09, 2.2), (X + s * 0.54, -0.04, 0.1), "iron")
        m.box((1.16, 0.09, 0.08), (X, -0.04, 2.26), "iron")
        m.box((0.12, 0.05, 0.16), (X + 0.38, -0.08, 1.05), "steel bright")
        m.box((0.3, 0.02, 0.02), (X, -0.07, 1.62), "black")
        m.box((1.5, 0.8, 0.12), (X, -0.42, 0), "city concrete")
        m.solid(X - 0.75, X + 0.75, -0.82, -0.02, 0, 0.12)
        m.box((0.26, 0.2, 0.2), (X, -0.12, 2.55), "black")
        m.add(
            [
                (X - 0.13, -0.22, 2.60),
                (X + 0.13, -0.22, 2.60),
                (X + 0.13, -0.10, 2.52),
                (X - 0.13, -0.10, 2.52),
            ],
            [(3, 2, 1, 0)],
            "tube off",
        )
        if words:
            m.text(words, (X, -0.068, 1.78), 0.20, "white a", "plain", 0.003, wide=0.86)
        for x in (-w / 2 + 0.35, w / 2 - 0.3):
            m.box((0.34, 0.24, 0.3), (x, -0.13, h - 0.75), "steel")
            m.tube([(x, -0.09, h - 0.75), (x, -0.09, 0.3), (x, -0.28, 0.10)], 0.05, "steel", 8)
            for q in (1.4, 3.6, h - 1.6):
                m.box((0.16, 0.06, 0.04), (x, -0.04, q), "steel")
            m.quad(x - 0.22, x + 0.22, 0.0, pick.uniform(0.5, 1.2), -0.006, "stain")
        Y = -X
        for k in range(meters):
            m.soft((0.26, 0.16, 0.38), (Y + k * 0.36, -0.10, 1.35), "plastic grey", 0.02)
            m.cyl(0.09, 0.09, (Y + k * 0.36, -0.17, 1.56), "bottle clear", 0.08, axis="y", sides=14)
            m.tube([(Y + k * 0.36, -0.06, 1.73), (Y + k * 0.36, -0.06, 2.5)], 0.022, "steel", 6)
        m.box((meters * 0.36 + 0.1, 0.1, 0.2), (Y + (meters - 1) * 0.18, -0.07, 2.45), "plastic grey")
        m.tube(
            [(Y, -0.07, 2.6), (Y, -0.07, h - 0.2), (Y, -0.02, h + 0.5), (Y + 0.12, -0.2, h + 0.6)],
            0.035,
            "steel",
            7,
        )
        gx = Y + meters * 0.36 + 0.4
        m.soft((0.36, 0.24, 0.3), (gx, -0.2, 0.55), "plastic grey", 0.05)
        m.tube([(gx - 0.1, -0.2, 0.0), (gx - 0.1, -0.2, 0.6)], 0.02, "yellow", 6)
        m.tube([(gx + 0.1, -0.2, 0.6), (gx + 0.1, -0.2, 1.0), (gx + 0.1, 0, 1.0)], 0.02, "yellow", 6)
        for s in (-1, 1):
            m.cyl(0.06, 1.0, (gx + s * 0.4, -0.6, 0), "yellow", sides=12)
        for s in (-1, 1):
            m.solid(gx + s * 0.4 - 0.06, gx + s * 0.4 + 0.06, -0.66, -0.54, 0, 1.0)
        if vent:
            m.box((0.7, 0.6, h - 2.4), (X + 1.6, -0.34, 2.6), "steel bright")
            m.box((0.9, 0.8, 0.5), (X + 1.6, -0.42, 2.3), "steel bright")
            m.quad(X + 1.2, X + 2.0, 0.2, 2.3, -0.007, "stain")
            m.cyl(0.34, 0.5, (X + 1.6, -0.34, h + 0.2), "steel bright", 0.42, sides=18)
        for k in range(pick.choice((1, 2))):
            x = pick.choice((-w * 0.38, w * 0.36))
            m.soft((0.95, 0.85, 0.8), (x, -0.75, 0.1), "white b", 0.04)
            for j in range(7):
                m.box((0.8, 0.01, 0.03), (x, -1.18, 0.2 + j * 0.09), "dark")
            m.cyl(0.32, 0.02, (x, -0.75, 0.9), "dark", sides=18)
            m.box((1.1, 1.0, 0.1), (x, -0.75, 0), "city concrete")
            m.solid(x - 0.5, x + 0.5, -1.2, -0.3, 0, 0.9)
            break
        for k in range(2):
            m.tube([(-w / 2, -0.03, 3.05 + k * 0.06), (w / 2, -0.03, 3.1 + k * 0.06)], 0.012, "black", 4)
        if tag_:
            with m.turned((0, 0, 0), (tag_[1], -0.02, tag_[2])):
                usa.tag(m, tag_[0], tag_[3], tag_[4], tag_[5])


def lane(m, time):
    """The other side of the lane: garages, fences, yards, two rows of bungalows and their street."""
    city.layer(m, time, 0.99)
    pick = random.Random(8)

    def flat(x0, x1, z0, z1, y, c):
        return m.flat(x0, x1, -z1, -z0, y, c)

    night = time == "night"
    flat(-122, -33.0, -66, 82, 0.0, "lawn")
    flat(-74, -66, -66, 82, 0.012, "asphalt far")
    for a, b in ((-64.6, -63.2), (-76.8, -75.4)):
        flat(a, b, -66, 82, 0.02, "paving b")
    for a in (-66, -74.2):
        flat(a, a + 0.2, -66, 82, 0.03, "city stone")
    flat(-66, -33, 20, 26, 0.010, "asphalt far")

    def east(z, x=-33.1):
        return m.turned((0, 0, 90), (x, -z, 0))  # what looks at the lane

    for z, L, s in ((-46.5, 11, 1), (-24, 12, 2), (8.5, 12, 3), (46, 11, 5)):
        with east(z):
            board_fence(m, L, 1.85, s)
    for z, w, body, n, g_, tag_, s in (
        (-35.5, 9.5, "cinder", 3, False, ("REEK", -2.3, 0.9, 0.7, "strawberry"), 1),
        (-3.0, 9.0, "clap grey", 2, True, None, 2),
        (17, 4.6, "cinder", 1, False, ("nome", 0, 0.8, 0.5, "sky blue"), 3),
        (34.5, 10.5, "clap tan", 3, False, None, 4),
    ):
        with east(z, -33.4):
            lane_garage(m, w, 6, 2.7, body, n, s, g_, tag_, night)
    for i, z in enumerate(range(-58, 76, 13)):
        if 16 < z < 30:
            continue
        with m.turned((0, 0, -90), (-55, -z, 0)):
            bungalow(m, 60 + i)
        with m.turned((0, 0, 90), (-86, -z, 0)):
            bungalow(m, 90 + i, i % 2 == 0)
        x = -44 + pick.uniform(-2, 2)
        pine = pick.random() < 0.22
        far_tree(
            m,
            x,
            z + pick.uniform(3, 8),
            4 if pine else pick.uniform(3.4, 5.4),
            pick.uniform(17, 23) if pine else pick.uniform(9, 14),
            40 + i,
            "pine" if pine else "broad",
            420,
        )
        far_tree(m, -78.5, z + 5, pick.uniform(4, 6), pick.uniform(10, 15), 70 + i, "broad", 260)
        if pick.random() < 0.7:
            far_tree(m, -61.8, z + 6, pick.uniform(3, 4.6), pick.uniform(8, 12), 100 + i, "broad", 260)
        far_tree(
            m,
            -101 + pick.uniform(-3, 3),
            z,
            pick.uniform(4, 6.5),
            pick.uniform(11, 18),
            130 + i,
            "broad",
            200,
        )
        if pick.random() < 0.8:
            city.small_car(
                m, -67.2 if i % 2 else -72.8, z + pick.uniform(-3, 3), 0 if i % 2 else 180, 700 + i
            )
        q = pick.random()
        if q < 0.35:  # a shed; or a table and its grill; or a clothes line
            with m.turned((0, 0, pick.choice((0, 90))), (-39.5, -z - 3, 0)):
                m.box((2.4, 2.0, 1.9), (0, 0, 0), "clap grey")
                courses(m, -1.2, 1.2, 0, 1.9, "clap grey", y=-1.0)
                m.prism([(-1.4, 1.88), (1.4, 1.88), (0, 2.6)], -1.2, 1.2, "clap grey", "shingle a")
                m.box((0.8, 0.04, 1.7), (0, -1.05, 0), "trim")
        elif q < 0.7:
            m.box((1.7, 0.8, 0.05), (-40, -z - 2, 0.72), "fence a")
            for s in (-1, 1):
                m.box((1.7, 0.26, 0.04), (-40, -z - 2 + s * 0.65, 0.43), "fence a")
            for s in (-1, 1):
                m.box((0.08, 1.5, 0.06), (-40 + s * 0.6, -z - 2, 0.38), "fence b")
            for s in (-1, 1):
                for t in (-1, 1):
                    m.box((0.08, 0.08, 0.72), (-40 + s * 0.6, -z - 2 + t * 0.3, 0), "fence b")
            m.lathe(
                [(0.05, 0.55), (0.24, 0.68), (0.27, 0.82), (0.20, 0.95), (0.001, 1.0)],
                (-42.3, -z - 1, 0),
                "black",
                14,
            )
            for a, b in ((-1, -1), (1, -1), (0, 1)):
                m.tube(
                    [(-42.3 + 0.1 * a, -z - 1 + 0.1 * b, 0.6), (-42.3 + 0.24 * a, -z - 1 + 0.24 * b, 0)],
                    0.012,
                    "steel",
                    4,
                )
        else:
            for s in (-1, 1):
                m.tube([(-40, -z - 4 + s * 3, 0), (-40, -z - 4 + s * 3, 1.9)], 0.035, "steel", 6)
            for s in (-1, 1):
                m.box((0.9, 0.05, 0.05), (-40, -z - 4 + s * 3, 1.85), "steel")
            for o in (-0.35, 0.35):
                m.tube(
                    [(-40 + o, -z - 7, 1.88), (-40 + o, -z - 4, 1.78), (-40 + o, -z - 1, 1.88)],
                    0.006,
                    "white a",
                    3,
                )
            for k in range(4):
                m.add(
                    [
                        (-40.35, -z - 6 + k * 0.9, 1.80),
                        (-40.35, -z - 5.3 + k * 0.9, 1.80),
                        (-40.33, -z - 5.32 + k * 0.9, 1.0),
                        (-40.33, -z - 5.98 + k * 0.9, 1.0),
                    ],
                    [(0, 1, 2, 3), (3, 2, 1, 0)],
                    pick.choice(("sheet", "sky blue", "maroon", "white b")),
                )
    for z in range(-58, 80, 32):
        m.cyl(0.15, 10, (-62.6, -z, 0), "wood", 0.10, sides=8)
        m.box((0.1, 2.2, 0.12), (-62.6, -z, 9.2), "wood")
        for q in (-0.9, 0, 0.9):
            m.tube(
                [(-62.6, -z + q, 9.4), (-62.6, -z - 16 + q, 8.7), (-62.6, -z - 32 + q, 9.4)],
                0.013,
                "black",
                3,
            )
        m.tube([(-62.6, -z, 7.2), (-62.6, -z - 16, 6.7), (-62.6, -z - 32, 7.2)], 0.03, "black", 4)
        m.tube([(-62.6, -z, 7.6), (-64.6, -z, 7.8)], 0.03, "steel", 5)
        m.box((0.6, 0.24, 0.12), (-64.8, -z, 7.74), "city dark")
        if night:
            m.box((0.5, 0.2, 0.03), (-64.8, -z, 7.72), "street glow")
    for z, c in (
        (-41.5, "cart green"),
        (-41.0 + 0.3, "cart blue"),
        (-29.6, "cart green"),
        (3.2 - 0.6, "cart green"),
        (28, "cart blue"),
        (40.2, "cart green"),
    ):
        cart(m, c, -32.75, -z, 90 + pick.uniform(-20, 20))
    for i in range(46):
        z = pick.uniform(-52, 52)
        (14 < z < 27) or far_tree(
            m,
            -33.9 - pick.uniform(0, 1.6),
            z,
            pick.uniform(0.6, 1.3),
            pick.uniform(1.4, 3.0),
            300 + i,
            "broad",
            60,
        )


def hoop(m):
    """A basket on its pole, whose net has gone."""
    m.cyl(0.06, 3.1, (0, 0, 0), "steel", sides=12)
    m.tube([(0, 0, 3.0), (0, -0.55, 3.25)], 0.045, "steel", 8)
    m.box((1.2, 0.04, 0.82), (0, -0.6, 2.95), "white b")
    m.box((0.62, 0.01, 0.03), (0, -0.625, 3.12), "candy red")
    for s in (-1, 1):
        m.box((0.03, 0.01, 0.45), (s * 0.3, -0.625, 3.12), "candy red")
    m.box((0.62, 0.01, 0.03), (0, -0.625, 3.55), "candy red")
    m.tube(
        [
            (0.23 * math.cos(a), -0.86 + 0.23 * math.sin(a), 3.05)
            for a in (math.tau * k / 20 for k in range(21))
        ],
        0.012,
        "orange",
        5,
    )
    for a in (0.4, 1.0, 1.7, 3.2, 3.8):
        m.tube(
            [
                (0.22 * math.cos(a), -0.86 + 0.22 * math.sin(a), 3.04),
                (0.13 * math.cos(a + 0.3), -0.86 + 0.13 * math.sin(a + 0.3), 2.66),
            ],
            0.005,
            "white a",
            3,
        )
    m.solid(-0.08, 0.08, -0.08, 0.08, 0, 3)


def grease_bin(m):
    m.soft((1.3, 0.8, 1.0), (0, 0, 0.08), "rust dark" if "rust dark" in MATERIALS else "dark", 0.04)
    m.box((1.34, 0.84, 0.05), (0, 0, 1.08), "black")
    m.text("USED COOKING OIL ONLY", (0, -0.41, 0.62), 0.1, "white a", "plain", 0.003, wide=1.0)
    for x, y in ((-0.6, -1.1), (0.1, -0.9)):
        m.add(
            [(x + a, y + b, 0.012) for a, b in ((0, 0), (0.5, 0.1), (0.7, 0.5), (0.3, 0.8), (-0.2, 0.5))],
            [(0, 1, 2, 3, 4)],
            "stain",
        )
    m.solid(-0.65, 0.65, -0.4, 0.4, 0, 1.1)


def lane_ground(m):
    """The lane's old concrete: slabs of several ages, a gutter down its middle, gravel at its edges, tar in its joints."""
    pick = random.Random(19)
    Z = 52
    for k in range(18):
        z0 = -Z + k * 5.8
        for c in range(2):
            m.flat(
                -31.6 + c * 3.2 + 0.015,
                -31.6 + (c + 1) * 3.2 - 0.015,
                z0 + 0.015,
                z0 + 5.785,
                0.0052,
                pick.choice(("court", "court", "worn street", "cinder b", "gutter")),
            )
        m.flat(-31.6, -25.2, z0 - 0.02, z0 + 0.02, 0.0060, "tar")
        m.flat(-28.45, -28.35, z0, z0 + 5.8, 0.0060, "tar")
    m.flat(-33, -31.6, -Z, Z, 0.0050, "gravel b" if "gravel b" in MATERIALS else "earth")
    from street import outline

    for i in range(46):
        x, y = pick.uniform(-31.5, -16), pick.uniform(-Z + 2, Z - 2)
        w, d = pick.uniform(0.5, 3.2), pick.uniform(0.5, 2.4)
        m.add(
            [(x + a, y + b, 0.0068 + i * 0.00004) for a, b in outline(600 + i, w, d, 16, 0.25)],
            [tuple(range(16))],
            pick.choice(("court", "street", "tar", "stain", "worn street")),
        )
    for i in range(7):
        x, y = pick.uniform(-29, -20), pick.uniform(-45, 45)
        w, d = pick.uniform(0.8, 1.6), pick.uniform(2, 5)
        m.flat(x, x + w, y, y + d, 0.0092, "street")
        for a, b, c, e in (
            (x - 0.05, x + 0.03, y, y + d),
            (x + w - 0.03, x + w + 0.05, y, y + d),
            (x, x + w, y - 0.05, y + 0.03),
            (x, x + w, y + d - 0.03, y + d + 0.05),
        ):
            m.flat(a, b, c, e, 0.0096, "tar")


REARS = dict(
    st_rear_corner=(
        8,
        10,
        "brick",
        14,
        1,
        2,
        False,
        "LEDGER FOOD MART\nDELIVERIES",
        4,
        ("RELO", -2.4, 1.0, "sky blue", 0.8, "comic"),
    ),
    st_rear_records=(8, 10, "tan", 13, 2, 2, False, None, 3, None),
    st_rear_laundry=(8, 10.6, "brown", 13, 3, 2, False, None, 3, ("VEX", 2.6, 0.9, "yellow", 0.7, "groove")),
    st_rear_pawn=(8, 7, "brick", 13, 4, 1, False, "NO DELIVERIES\nAFTER 4 PM", 2, None),
    st_rear_wings=(7, 4.35, "white", 9, 5, 0, True, "LADDER ACCESS", 1, None),
    st_rear_club=(
        16,
        7,
        "plum",
        18,
        6,
        0,
        True,
        "EMPLOYEES ONLY",
        3,
        ("SOFA", 5.4, 0.8, "white a", 0.9, "round"),
    ),
)


def add_to(T):
    for time in ("day", "night"):
        T[f"st_city_lane_{time}"] = (lane, (time,), {"city": True})
    T.update({n: (rear, a, {}) for n, a in REARS.items()})
    T.update(
        st_hoop=(hoop, (), {}),
        st_grease_bin=(grease_bin, (), {}),
        st_lane_ground=(lane_ground, (), {}),
        st_cart_green=(
            lambda m: (cart(m, "cart green", 0, 0), m.solid(-0.3, 0.3, -0.38, 0.38, 0, 1.0)),
            (),
            {},
        ),
        st_cart_blue=(
            lambda m: (cart(m, "cart blue", 0, 0), m.solid(-0.3, 0.3, -0.38, 0.38, 0, 1.0)),
            (),
            {},
        ),
        st_cart_fallen=(
            lambda m: (cart(m, "cart green", 0, 0, 0, True), m.solid(-0.4, 0.4, -0.9, 0.3, 0, 0.6)),
            (),
            {},
        ),
    )
