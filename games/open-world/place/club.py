"""Club Velour's great room, as such rooms are in an American town: a stage that runs out among the seats, its brass poles, a rail to lean on, low swivel chairs, booths on a step, a long bar, a black ceiling full of lamps. Closed, tonight."""

from core import *
from props import bottle, candle

MATERIALS.update(
    {
        "vinyl red": P(0.21, 0.008, 0.022, r=0.34),
        "vinyl black": P(0.022, 0.018, 0.024, r=0.36),
        "stage black": P(0.012, 0.010, 0.014, r=0.10),
        "club carpet": P(0.030, 0.012, 0.038, r=1),
        "swirl a": P(0.36, 0.025, 0.16, r=1),
        "swirl b": P(0.025, 0.17, 0.22, r=1),
        "swirl c": P(0.40, 0.22, 0.035, r=1),
        "drape": P(0.17, 0.006, 0.030, r=0.9),
        "drape deep": P(0.085, 0.003, 0.018, r=0.95),
        "tinsel": P(0.70, 0.24, 0.46, r=0.25, m=1),
        "tinsel b": P(0.55, 0.52, 0.60, r=0.22, m=1),
        "ceiling black": P(0.013, 0.012, 0.015, r=0.95),
        "led pink": P(1, 0.05, 0.34, r=0.4, e=14),
        "led violet": P(0.30, 0.06, 1, r=0.4, e=15),
        "led amber": P(1, 0.42, 0.08, r=0.4, e=8),
        "par glow": P(1, 0.16, 0.50, r=0.4, e=18),
        "par glow b": P(0.36, 0.20, 1, r=0.4, e=18),
        "bar glow": P(1, 0.50, 0.16, r=0.5, e=2.4),
        "led off": P(0.36, 0.33, 0.36, r=0.4),
    }
)


def lit(name):
    import core

    return name if core.LIT else "led off"


E = 0.75  # the stage's height
R, Y0, Y1 = 1.2, 7.2, 10.7  # the runway: half its width, the middle of its round end, where the stage begins


def edge(out, n=16):
    """The line of the stage's edge, `out` metres away from it: down one side of the runway, around its end, up the other."""
    r = R + out
    return (
        [(-r, Y1 - max(0, out) * 0)]
        + [
            (r * math.cos(math.pi + math.pi * k / n), Y0 + r * math.sin(math.pi + math.pi * k / n))
            for k in range(n + 1)
        ]
        + [(r, Y1)]
    )


def ring(m, a, b, z0, z1, side, top=None):
    """What stands between two lines, from z0 to z1."""
    n = len(a)
    v = [(x, y, z) for z in (z0, z1) for line in (a, b) for x, y in line]

    def I(z, l, k):
        return z * 2 * n + l * n + k

    m.add(
        v, [(I(1, 0, k), I(1, 1, k), I(1, 1, k + 1), I(1, 0, k + 1))[::-1] for k in range(n - 1)], top or side
    )
    m.add(
        v,
        [
            f
            for k in range(n - 1)
            for f in (
                (I(0, 1, k), I(0, 1, k + 1), I(1, 1, k + 1), I(1, 1, k)),
                (I(0, 0, k + 1), I(0, 0, k), I(1, 0, k), I(1, 0, k + 1)),
            )
        ],
        side,
    )


def club_chair(m):
    """A low tub on a swivel, whose back goes round to its arms."""
    m.cyl(0.27, 0.03, (0, 0, 0), "chrome", sides=22)
    m.cyl(0.04, 0.24, (0, 0, 0.03), "chrome", sides=12)
    m.lathe(
        [(0.001, 0), (0.27, 0), (0.31, 0.05), (0.31, 0.15), (0.27, 0.19), (0.001, 0.20)],
        (0, -0.02, 0.26),
        "vinyl red",
        22,
    )
    n = 16
    for i in range(n):
        a0, a1 = (math.radians(-28 + 236 * (i + k) / n) for k in (0, 1))
        h0, h1 = (0.52 + 0.27 * max(0, math.sin(a)) ** 0.8 for a in (a0, a1))

        def q(a, r, z):
            return (r * math.cos(a), r * math.sin(a), z)

        v = [
            q(a0, 0.30, 0.28),
            q(a1, 0.30, 0.28),
            q(a1, 0.31, h1),
            q(a0, 0.31, h0),
            q(a0, 0.40, 0.28),
            q(a1, 0.40, 0.28),
            q(a1, 0.42, h1),
            q(a0, 0.42, h0),
        ]
        m.add(
            v, [(1, 0, 3, 2), (4, 5, 6, 7), (3, 7, 6, 2), (0, 1, 5, 4)], "vinyl red" if i % 2 else "vinyl red"
        )
        if i in (0, n - 1):
            m.add(v, [(0, 4, 7, 3), (5, 1, 2, 6)], "vinyl red")
        m.tube([q(a0, 0.365, h0 + 0.012), q(a1, 0.365, h1 + 0.012)], 0.022, "vinyl black", 6)
    m.solid(-0.38, 0.38, -0.38, 0.38, 0, 0.75)


def club_booth(m):
    """A horseshoe of tufted seats around its table, open towards -y."""
    n = 26
    RR = 1.05
    a = [math.radians(-32 + 244 * k / n) for k in range(n + 1)]

    def q(t, r, z):
        return (r * math.cos(t), r * math.sin(t), z)

    def lane(r0, r1, z0, z1, paint, top=None):
        ring(m, [q(t, r0, 0)[:2] for t in a][::-1], [q(t, r1, 0)[:2] for t in a][::-1], z0, z1, paint, top)

    lane(RR - 0.42, RR + 0.02, 0, 0.30, "vinyl black")
    lane(RR - 0.48, RR + 0.02, 0.30, 0.46, "vinyl red")
    lane(RR + 0.0, RR + 0.2, 0, 1.12, "vinyl red")
    lane(RR - 0.02, RR + 0.22, 1.12, 1.16, "brass")
    for t in a[1:-1:2]:
        m.tube([q(t, RR - 0.012, 0.5), q(t, RR - 0.012, 1.1)], 0.012, "vinyl black", 4)
        for k in range(4):
            m.ball(0.016, q(t + (0.047 if k % 2 else 0), RR - 0.012, 0.60 + k * 0.15), "brass", 0.8, 8)
    m.cyl(0.34, 0.03, (0, -0.05, 0.70), "stage black", sides=26)
    m.tube(
        [
            (0.345 * math.cos(math.tau * k / 26), -0.05 + 0.345 * math.sin(math.tau * k / 26), 0.715)
            for k in range(27)
        ],
        0.014,
        "brass",
        5,
    )
    m.cyl(0.035, 0.7, (0, -0.05, 0), "brass", sides=12)
    m.cyl(0.22, 0.025, (0, -0.05, 0), "brass", sides=20)
    m.cyl(0.035, 0.06, (0.1, 0.05, 0.73), "bottle clear", 0.045, sides=12)
    m.cyl(0.06, 0.02, (-0.12, -0.1, 0.73), "black", sides=14)
    for i in range(0, n, 3):
        t0, t1 = a[i], a[min(n, i + 3)]
        mx, my = (RR + 0.1) * math.cos((t0 + t1) / 2), (RR + 0.1) * math.sin((t0 + t1) / 2)
        m.solid(mx - 0.22, mx + 0.22, my - 0.22, my + 0.22, 0, 1.15)
    m.solid(-0.3, 0.3, -0.35, 0.25, 0, 0.72)


def par(m, x, y, z, tilt, turn, glow):
    """A stage lamp under its bar."""
    with m.turned((tilt, 0, turn), (x, y, z)):
        m.cyl(0.10, 0.24, (0, 0, -0.30), "black", 0.085, sides=14)
        m.cyl(0.085, 0.008, (0, 0, -0.305), lit(glow), sides=14)
        m.box((0.24, 0.015, 0.02), (0, 0, -0.02), "black")
        for s in (-1, 1):
            m.box((0.012, 0.015, 0.2), (s * 0.115, 0, -0.2), "black")


def neon(m):
    """All that glows: the edge of the stage, the name, a glass, a shoe, the coves, the lamps of the truss."""
    for z, c in ((E - 0.06, "led pink"), (0.05, "led violet")):
        m.tube([(x, y, z) for x, y in edge(0.022)], 0.014, lit(c), 5)
    for s in (-1, 1):
        m.tube(
            [(s * (R + 0.02), Y1 - 0.01, E - 0.06), (s * 3.4, Y1 - 0.02, E - 0.06)], 0.014, lit("led pink"), 5
        )
    m.text("Club Velour", (0, 12.10, 2.72), 0.85, lit("led pink"), "script", 0, neon=0.02)
    m.tube([(-1.7, 12.10, 2.58), (1.7, 12.10, 2.58)], 0.014, lit("led violet"), 5)
    with m.turned((0, 0, -90), (7.62, 7.9, 2.0)):  # a glass and its cherry; a shoe
        m.tube(
            [(-0.95, 0, 0.95), (-0.55, 0, 0.42), (-0.15, 0, 0.95), (-0.95, 0, 0.95)],
            0.014,
            lit("led violet"),
            5,
        )
        m.tube([(-0.55, 0, 0.42), (-0.55, 0, 0)], 0.014, lit("led violet"), 5)
        m.tube([(-0.75, 0, 0), (-0.35, 0, 0)], 0.014, lit("led violet"), 5)
        m.ball(0.05, (-0.38, 0, 0.98), lit("led pink"), 1, 10)
        m.tube(
            [
                (0.35, 0, 0.62),
                (0.42, 0, 0.72),
                (0.62, 0, 0.55),
                (0.95, 0, 0.22),
                (1.25, 0, 0.10),
                (1.28, 0, 0.03),
                (0.92, 0, 0.05),
                (0.62, 0, 0.32),
                (0.44, 0, 0.42),
                (0.40, 0, 0.0),
                (0.35, 0, 0.62),
            ],
            0.014,
            lit("led pink"),
            5,
        )
    H = 4.3
    for x0, y0, x1, y1 in ((-7.6, 3.2, -7.6, 12.5), (7.6, 3.2, 7.6, 12.5), (-7.6, 3.2, 7.6, 3.2)):
        m.tube([(x0, y0, H - 0.42), (x1, y1, H - 0.42)], 0.016, lit("led violet"), 5)
    m.tube([(-6.66, 4.42, 1.03), (-6.66, 10.0, 1.03)], 0.012, lit("led amber"), 4)
    for z in (1.32, 1.72, 2.12):
        m.box((0.02, 5.3, 0.05), (-7.60, 7.2, z), lit("bar glow"))
    for i, x in enumerate((-2.2, -1.1, 0, 1.1, 2.2)):
        par(m, x, 9.9, 3.72, -26, 0, ("par glow", "par glow b")[i % 2])
        par(m, x, 6.3, 3.72, 24, 0, ("par glow b", "par glow")[i % 2])
    for y in (7.4, 8.8):
        par(m, -2.35, y, 3.72, 0, 0, "par glow")
        par(m, 2.35, y, 3.72, 0, 0, "par glow b")
    for x, y in ((5.25, 5.0), (5.25, 7.35), (5.25, 9.6)):
        m.cyl(0.05, 0.05, (x + 0.9, y, 2.72), lit("led amber"), sides=12)


def club_bar(m, long=5.6):
    """The bar: padded front, a brass foot rail, a black top with a lip."""
    m.box((long, 0.56, 1.0), (0, 0, 0), "vinyl black")
    n = int(long / 0.4)
    for i in range(n):
        m.soft(
            (long / n - 0.02, 0.06, 0.72), (-long / 2 + (i + 0.5) * long / n, -0.30, 0.17), "vinyl red", 0.03
        )
        for z in (0.36, 0.53, 0.70):
            m.ball(0.013, (-long / 2 + (i + 0.5) * long / n, -0.335, z), "brass", 0.8, 6)
    m.soft((long + 0.1, 0.76, 0.06), (0, -0.05, 1.04), "stage black", 0.02)
    m.tube([(-long / 2, -0.42, 1.06), (long / 2, -0.42, 1.06)], 0.035, "vinyl black", 8)
    m.tube([(-long / 2, -0.46, 0.16), (long / 2, -0.46, 0.16)], 0.025, "brass", 8)
    for k in range(6):
        m.tube(
            [
                (-long / 2 + 0.3 + k * (long - 0.6) / 5, -0.46, 0.16),
                (-long / 2 + 0.3 + k * (long - 0.6) / 5, -0.3, 0.10),
            ],
            0.015,
            "brass",
            5,
        )
    for x in (-1.8, 0.4, 1.9):
        m.box((0.2, 0.12, 0.02), (x, -0.1, 1.10), "black")
    for k, c in enumerate(("sign red", "yellow", "forest", "white a")):
        m.cyl(0.03, 0.10, (0.9 + k * 0.12, 0.1, 1.10), "chrome", sides=10)
        m.tube([(0.9 + k * 0.12, 0.1, 1.2), (0.9 + k * 0.12, 0.1, 1.42)], 0.022, "chrome", 8)
        m.soft((0.05, 0.04, 0.2), (0.9 + k * 0.12, 0.06, 1.42), c, 0.012)
    m.solid(-long / 2, long / 2, -0.4, 0.3, 0, 1.1)


def club_shelves(m, long=5.4):
    """Bottles on three lit shelves before a dark glass, two screens above."""
    pick = random.Random(4)
    m.box((long, 0.34, 0.95), (0, -0.17, 0), "black")
    m.box((long, 0.38, 0.04), (0, -0.19, 0.95), "stage black")
    m.box((long, 0.02, 1.55), (0, -0.012, 1.0), "gunmetal")
    for z in (1.30, 1.70, 2.10):
        m.box((long, 0.2, 0.02), (0, -0.12, z), "stage black")
        x = -long / 2 + 0.1
        while x < long / 2 - 0.08:
            c = pick.choice(
                (
                    "whisky",
                    "whisky",
                    "bottle clear",
                    "bottle clear",
                    "bottle green",
                    "bottle brown",
                    "sky blue",
                    "candy red",
                )
            )
            bottle(m, x, -0.12, z + 0.02, c, pick.uniform(0.24, 0.31), pick.uniform(0.030, 0.040))
            x += pick.uniform(0.085, 0.13)
    for x in (-1.5, 1.5):
        m.soft((1.25, 0.07, 0.72), (x, -0.12, 2.62), "black", 0.015)
        m.quad(x - 0.58, x + 0.58, 2.67, 3.29, -0.158, "screen")
    for x in (-2.0, 1.2):
        m.box((0.5, 0.34, 0.8), (x, -0.2, 0.06), "steel bright")
    for k in range(14):
        m.cyl(
            0.035,
            0.1,
            (-0.6 + (k % 7) * 0.085, -0.26 + (k // 7) * 0.09, 0.99),
            "bottle clear",
            0.042,
            sides=10,
        )
    m.solid(-long / 2, long / 2, -0.36, 0, 0, 2.4)


def great_room(m):
    H = 4.3
    pick = random.Random(12)
    X = 7.7
    y0, y1 = 3.12, 12.6
    m.room(
        -X,
        X,
        y0,
        y1,
        0,
        H,
        "plum b",
        ("plain", "club carpet"),
        "ceiling black",
        None,
        "black",
        holes={
            "s": [(-7.03, -6.17, 0, 2.05), (-1.13, 1.13, 0, 2.6)],
            "n": [(-6.03, -5.17, 0, 2.05), (5.17, 6.03, 0, 2.05)],
        },
        sockets=False,
    )
    for k in range(420):  # the carpet: commas and dots thrown on black, which hides everything
        x, y = pick.uniform(-X + 0.2, X - 0.2), pick.uniform(y0 + 0.2, y1 - 0.2)
        c = pick.choice(("swirl a", "swirl a", "swirl b", "swirl c"))
        a = pick.uniform(0, 6.28)
        z = 0.0215 + 0.000004 * k
        if abs(x) < R + 0.1 and y > 6:
            continue
        if k % 3 == 0:
            m.add(
                [
                    (x + 0.05 * math.cos(t * math.tau / 8), y + 0.05 * math.sin(t * math.tau / 8), z)
                    for t in range(8)
                ],
                [tuple(range(8))],
                c,
            )
            continue
        r = pick.uniform(0.12, 0.24)
        pts = [
            (
                x + r * math.cos(a + t * 0.42),
                y + r * math.sin(a + t * 0.42),
                0.034 * math.sin(math.pi * (t + 0.6) / 6.6),
            )
            for t in range(7)
        ]
        v = [
            (px + s * w * math.cos(a + t * 0.42), py + s * w * math.sin(a + t * 0.42), z)
            for t, (px, py, w) in enumerate(pts)
            for s in (-1, 1)
        ]
        m.add(v, [(2 * t, 2 * t + 1, 2 * t + 3, 2 * t + 2) for t in range(6)], c)

    # The walls: padded to the elbow, then ribs of velvet.
    def padding(ax, at, a, b, gaps=()):
        n = max(1, round((b - a) / 0.62))
        w = (b - a) / n
        for i in range(n):
            c = a + (i + 0.5) * w
            if any(p - 0.1 < c + w / 2 and c - w / 2 < q + 0.1 for p, q in gaps):
                continue
            for r in range(2):
                z = 0.12 + r * 0.56
                if ax == "x":
                    m.soft((w - 0.015, 0.07, 0.54), (c, at, z), "vinyl red", 0.03)
                else:
                    m.soft((0.07, w - 0.015, 0.54), (at, c, z), "vinyl red", 0.03)
                d = 0.036 * (-1 if at > (y0 + 1 if ax == "x" else 0) else 1)
                m.ball(0.018, (c, at + d, z + 0.27) if ax == "x" else (at + d, c, z + 0.27), "brass", 0.8, 6)
            for k in range(3):
                u = c - w / 2 + (k + 0.5) * w / 3
                if ax == "x":
                    m.box((0.05, 0.03, H - 1.95), (u, at, 1.32), "plum c")
                else:
                    m.box((0.03, 0.05, H - 1.95), (at, u, 1.32), "plum c")

    padding("x", y0 + 0.04, -X, X, ((-7.1, -6.1), (-1.2, 1.2)))
    padding("y", X - 0.04, y0, y1)
    padding("y", -X + 0.04, 10.3, y1)
    padding("x", y1 - 0.04, -X, -3.5, ((-6.1, -5.1),))
    padding("x", y1 - 0.04, 3.5, X, ((5.1, 6.1),))
    # The stage: a platform before the drapes, a runway with a round end.
    a = edge(0)
    m.add([(x, y, E) for x, y in a], [tuple(range(len(a)))], "stage black")
    ring(m, edge(-0.02), a, 0, E, "black")
    m.box((6.8, y1 - Y1, E), (0, (Y1 + y1) / 2, 0), "stage black")
    ring(m, edge(-0.06), edge(0.012), E, E + 0.012, "brass")
    for s in (-1, 1):
        for k in (1, 2, 3):
            m.box((0.34, 1.0, E * k / 3), (s * (3.4 + 0.17 + (3 - k) * 0.32), 11.9, 0), "black")
    for s in (-1, 1):
        for k in (1, 2, 3):
            m.solid(
                *sorted((s * (3.4 + (3 - k) * 0.32), s * (3.74 + (3 - k) * 0.32))), 11.4, 12.4, 0, E * k / 3
            )
    # As far as the rail: one who came down between the two could not climb out.
    m.solid(-R - 0.62, R + 0.62, Y0, Y1, 0, E)
    for k in range(6):
        near, far = (R + 0.62) * k / 6, (R + 0.62) * (k + 1) / 6
        wide = math.sqrt((R + 0.62) ** 2 - far**2) if k < 5 else 0.6
        m.solid(-wide, wide, Y0 - far, Y0 - near, 0, E)
    m.solid(-3.4, 3.4, Y1, y1, 0, E)
    for x, y in ((0, 7.35), (0, 11.2)):
        m.cyl(0.024, H - E, (x, y, E), "chrome", sides=16)
        m.cyl(0.11, 0.02, (x, y, E), "chrome", sides=20)
        m.cyl(0.09, 0.05, (x, y, H - 0.05), "chrome", sides=18)
    # The rail around it, where one sits and leans; two gaps to get by.
    rail_ = edge(0.62)
    inner, outer = edge(0.50), edge(0.80)
    ring(m, inner, outer, 0.93, 0.98, "stage black")
    ring(m, edge(0.79), edge(0.85), 0.92, 1.0, "vinyl red")
    m.tube([(x, y, 0.22) for x, y in edge(0.72)], 0.022, "brass", 6)
    for i, (x, y) in enumerate(rail_):
        if i % 3 == 0:
            m.tube([(x, y, 0), (x, y, 0.93)], 0.03, "brass", 8)
    for s in (-1, 1):
        for y in (8.3, 9.5):
            m.tube([(s * (R + 0.62), y, 0), (s * (R + 0.62), y, 0.93)], 0.03, "brass", 8)
    for (xa, ya), (xb, yb) in zip(rail_, rail_[1:]):
        L = math.hypot(xb - xa, yb - ya)
        n = max(1, int(L / 0.5))
        for k in range(n):
            m.solid(
                (xa + (xb - xa) * (k + 0.5) / n) - 0.16,
                (xa + (xb - xa) * (k + 0.5) / n) + 0.16,
                (ya + (yb - ya) * (k + 0.5) / n) - 0.25,
                (ya + (yb - ya) * (k + 0.5) / n) + 0.25,
                0,
                1.0,
            )
    for i, (x, y) in enumerate(edge(0.72, 6)[2:-2]):
        t = math.degrees(math.atan2(y - Y0, x))
        X_, Y_ = (R + 1.32) * math.cos(math.radians(t)), Y0 + (R + 1.32) * math.sin(math.radians(t))
        if i != 2:
            m.put("club_chair", X_, Y_, t + 90 + 180 + pick.uniform(-14, 14))
    for s in (-1, 1):
        for y in (8.1, 9.05, 10.0):
            m.put("club_chair", s * (R + 1.34), y, s * -90 + pick.uniform(-25, 25))
    # Behind: tinsel and velvet.
    m.add(
        [(-3.4, y1 - 0.03, E), (3.4, y1 - 0.03, E), (3.4, y1 - 0.03, H), (-3.4, y1 - 0.03, H)],
        [(0, 1, 2, 3)],
        "drape deep",
    )
    for k in range(150):
        x = -1.75 + 3.5 * k / 149 + pick.uniform(-0.01, 0.01)
        y = y1 - 0.16 - 0.05 * pick.random()
        w = 0.010
        m.add(
            [
                (x - w, y, H - 0.1),
                (x + w, y, H - 0.1),
                (x + w + pick.uniform(-0.015, 0.015), y + pick.uniform(-0.02, 0.02), E + 0.05),
                (x - w, y, E + 0.05),
            ],
            [(3, 2, 1, 0)],
            ("tinsel", "tinsel", "tinsel b")[k % 3],
        )
    for s in (-1, 1):
        n = 44
        v = [
            (s * (1.7 + 1.75 * k / n), y1 - 0.24 + 0.07 * math.sin(k * 1.25), z)
            for z in (E + 0.02, H - 0.05)
            for k in range(n + 1)
        ]
        m.add(
            v,
            [
                (k, k + 1, n + 2 + k, n + 1 + k) if s > 0 else (k + 1, k, n + 1 + k, n + 2 + k)
                for k in range(n)
            ],
            "drape",
        )
    n = 60
    v = [(-3.45 + 6.9 * k / n, y1 - 0.34 + 0.03 * math.sin(k * 1.4), z) for z in (0, 1) for k in range(n + 1)]
    v = [
        (x, y, (H - 0.02) if z else H - 0.55 - 0.28 * abs(math.sin(math.pi * (x + 3.45) / 6.9 * 5)))
        for x, y, z in v
    ]
    m.add(v, [(k, k + 1, n + 2 + k, n + 1 + k) for k in range(n)], "drape")
    # The bar, down the west side.
    m.put("club_bar", -6.35, 7.2, 90)
    m.put("club_shelves", -7.66, 7.2, 90)
    for i in range(7):
        m.put("bar_stool", -5.45, 4.9 + i * 0.78, pick.uniform(0, 90))
    m.put("register", -6.45, 5.0, 90, 1.10)
    m.put("bin_room", -7.3, 4.2)
    m.put("cash_club", -7.2, 10.75, 90)
    m.box((0.5, 1.0, 0.02), (-6.95, 6.4, 0.021), "black")
    for k in ():
        m.tube([(-6.6, 4.8 + k * 2.4, H), (-6.35, 4.8 + k * 2.4, 2.55)], 0.008, "black", 3)
    for y in (5.2, 7.2, 9.2):
        m.tube([(-6.35, y, H), (-6.35, y, 2.35)], 0.006, "black", 3)
        m.lathe(
            [(0.03, 0.22), (0.05, 0.16), (0.13, 0.0), (0.12, 0.0), (0.04, 0.15)],
            (-6.35, y, 2.15),
            "brass",
            16,
        )
    # The booths, a step up, behind a brass rail.
    m.box((2.9, 7.4, 0.16), (6.25, 7.25, 0), "black")
    m.box((2.86, 7.36, 0.012), (6.25, 7.25, 0.16), "burgundy")
    m.solid(4.8, 7.7, 3.55, 10.95, 0, 0.165)
    m.box((0.04, 7.4, 0.03), (4.8, 7.25, 0.15), "brass")
    for y in (4.75, 7.2, 9.65):
        m.put("club_booth", 6.35, y, -90, 0.165)
    for y in (3.6, 5.97, 8.42, 10.9):
        m.box((1.9, 0.05, 1.35), (6.7, y, 0.165), "vinyl black")
        m.box((1.94, 0.08, 0.04), (6.7, y, 1.5), "brass")
        m.solid(5.75, 7.65, y - 0.03, y + 0.03, 0, 1.55)
    for y in (3.62, 6.0, 8.4, 10.88):
        for s in (-1, 1):  # sheers, drawn back
            v = [
                (
                    4.95 + 0.05 * math.sin(k * 1.7),
                    y + s * (0.03 + 0.30 * k / 14 * (1 - 0.5 * math.sin(math.pi * t))),
                    0.2 + (H - 0.3) * t,
                )
                for t in (0, 0.3, 0.6, 1)
                for k in range(15)
            ]
            if 3.3 < y + s * 0.3 < 11.1:
                m.add(
                    v,
                    [
                        f
                        for r in range(3)
                        for k in range(14)
                        for f in (
                            (15 * r + k, 15 * r + k + 1, 15 * r + 16 + k, 15 * r + 15 + k),
                            (15 * r + 15 + k, 15 * r + 16 + k, 15 * r + k + 1, 15 * r + k),
                        )
                    ],
                    "plum c",
                )
    m.tube([(4.95, 3.3, H - 0.12), (4.95, 11.1, H - 0.12)], 0.015, "brass", 6)
    # The house's booth for the music, in its corner, raised.
    m.box((2.2, 1.5, 0.3), (6.55, 11.85, 0), "black")
    m.put("speaker_tall", 4.6, 12.2, -20)
    m.put("speaker_tall", -4.6, 12.2, 20)
    # The ceiling: a truss over the stage, ducts, a ball.
    for x in (-2.4, 2.4):
        for p, q in ((-0.13, 0), (0.13, 0), (0, 0.22)):
            m.tube([(x + p, 6.2, 3.75 + q), (x + p, 10.0, 3.75 + q)], 0.022, "gunmetal", 6)
        for k in range(10):
            m.tube(
                [
                    (x - 0.13, 6.2 + k * 0.38, 3.75),
                    (x, 6.39 + k * 0.38, 3.97),
                    (x + 0.13, 6.58 + k * 0.38, 3.75),
                ],
                0.009,
                "gunmetal",
                4,
            )
    for y in (6.2, 10.0):
        for p, q in ((-0.13, 0), (0.13, 0), (0, 0.22)):
            m.tube([(-2.4, y + p, 3.75 + q), (2.4, y + p, 3.75 + q)], 0.022, "gunmetal", 6)
        for k in range(10):
            m.tube(
                [
                    (-2.4 + k * 0.48, y - 0.13, 3.75),
                    (-2.16 + k * 0.48, y, 3.97),
                    (-1.92 + k * 0.48, y + 0.13, 3.75),
                ],
                0.009,
                "gunmetal",
                4,
            )
    for x in (-2.4, 2.4):
        for y in (6.2, 10.0):
            m.tube([(x, y, 3.97), (x, y, H)], 0.012, "gunmetal", 4)
    m.cyl(0.24, 9.2, (-4.2, 3.2, 3.95), "ceiling black", axis="y", sides=16)
    for k in range(6):
        m.cyl(0.255, 0.05, (-4.2, 3.6 + k * 1.6, 3.95), "gunmetal", axis="y", sides=16)
    for k in range(3):
        m.box((0.5, 0.4, 0.06), (-4.2, 4.4 + k * 3, 3.68), "gunmetal")
    m.put("disco_ball", 0, 8.4, 0, H)
    for x in (-3.2, 3.6):
        for y in (4.2, 6.0, 7.8):
            m.cyl(0.10, 0.05, (x, y, H - 0.05), "black", sides=14)
    # What says the rules, as everywhere; what the evening left.
    with m.turned((0, 0, 0), (0, 0, 0)):
        for x, w, t in ((-5.0, 0.52, "NO PHOTOS\nNO VIDEO"), (-4.35, 0.52, "MUST BE 21\nID REQUIRED")):
            m.box((w, 0.02, 0.42), (x, y1 - 0.06, 1.55), "black")
            m.box((w + 0.03, 0.012, 0.45), (x, y1 - 0.045, 1.535), "brass")
            m.text(t, (x, y1 - 0.075, 1.65), 0.22, "brass", "poster", 0.002, wide=w * 0.84)
    m.put("round_table_black", -3.3, 4.6)
    m.put("club_chair", -3.95, 4.75, 100)
    m.put("club_chair", -2.75, 4.15, 330)
    m.put("round_table_black", 3.35, 4.7)
    m.put("club_chair", 2.75, 4.35, 30)
    m.put("club_chair", 3.7, 5.35, 200)
    candle(m, -3.3, 4.6, 0.74, 0.05)
    candle(m, 3.35, 4.7, 0.74, 0.05)
    m.put("mop", 4.3, 6.6, 30)
    bottle(m, 1.75, 6.05, 0.98, "bottle brown")
    m.cyl(0.035, 0.07, (-1.95, 8.6, 0.98), "bottle clear", 0.042, sides=10)
    m.put("club_neon_lit", 0, 0, when="LampsOn")
    m.put("club_neon_out", 0, 0, when="LampsOff")
    m.lamp(0, 7.4, 3.75, (1, 0.10, 0.45), 210, 7.5, spot=(0, -90, 0.35, 0.75, True))
    m.lamp(0, 11.0, 3.6, (0.62, 0.16, 1), 70, 6)
    m.lamp(-6.3, 7.2, 2.35, (1, 0.50, 0.20), 26, 5.5)
    m.lamp(6.2, 7.2, 2.7, (1, 0.10, 0.20), 34, 6.5)
    m.lamp(0, 4.6, 3.3, (0.70, 0.14, 0.9), 26, 6.5)


def cash_club(m):
    m.soft((0.55, 0.45, 1.45), (0, -0.24, 0), "gunmetal", 0.04)
    m.quad(-0.2, 0.2, 1.0, 1.28, -0.47, "screen")
    m.box((0.57, 0.2, 0.22), (0, -0.2, 1.45), "sign blue")
    m.text("ATM", (0, -0.305, 1.48), 0.15, "white a", "poster", 0.004)
    m.box((0.3, 0.06, 0.1), (0, -0.48, 0.8), "steel")
    m.solid(-0.28, 0.28, -0.47, 0, 0, 1.6)


def add_to(T):
    T.update(
        club_chair=(club_chair, (), {}),
        club_booth=(club_booth, (), {}),
        club_bar=(club_bar, (), {}),
        club_shelves=(club_shelves, (), {}),
        cash_club=(cash_club, (), {}),
        club_neon_lit=(neon, (), {}),
        club_neon_out=(neon, (), {}),
    )
