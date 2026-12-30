"""The things that rooms are furnished with, each a piece of its own, and the small things that lie about.

A piece stands on z = 0 around the origin, its front towards -y; `m.solid` says what one cannot walk through."""

from core import *

PROPS = {}


def prop(name, build, *a, **k):
    PROPS[name] = (build, a, k)


def C(seed):
    return random.Random(seed)


COVERS = (
    "poster b",
    "poster c",
    "navy",
    "orange",
    "cream",
    "olive",
    "turquoise",
    "maroon",
    "mustard",
    "dark",
    "sky blue",
    "burgundy",
    "paper",
    "teal",
)
GOODS = (
    "red",
    "yellow",
    "navy",
    "cream",
    "pistachio",
    "orange",
    "sky blue",
    "white a",
    "strawberry",
    "lemon",
    "leaf dark",
    "chocolate",
    "turquoise",
)


# ------------------------------------------------ small things, drawn where they lie
def books(m, x0, x1, y, z, seed=1, deep=0.16, high=0.23, fill=0.86):
    pick = C(seed)
    x = x0
    while x < x1 - 0.05:
        w, h = pick.uniform(0.018, 0.045), high * pick.uniform(0.72, 1)
        if x > x0 + (x1 - x0) * fill:
            with m.turned((0, 24, 0), (x + 0.03, y, z)):
                m.box((w, deep, h), (0, 0, 0), pick.choice(COVERS))
            return
        m.box((w - 0.002, deep, h), (x + w / 2, y, z), pick.choice(COVERS))
        x += w


def pile(m, x, y, z, n, seed=1, w=0.2, d=0.27, thick=(0.008, 0.03), paints=COVERS):
    pick = C(seed)
    for i in range(n):
        t = pick.uniform(*thick)
        with m.turned(
            (0, 0, pick.uniform(-16, 16)),
            (x + pick.uniform(-0.015, 0.015), y + pick.uniform(-0.015, 0.015), z),
        ):
            m.box((w, d, t), (0, 0, 0), pick.choice(paints))
        z += t
    return z


def papers(m, x, y, z, n=4, seed=1, spread=0.2, paints=("paper", "paper", "newsprint", "yellow")):
    pick = C(seed)
    for i in range(n):
        with m.turned(
            (0, 0, pick.uniform(-60, 60)),
            (x + pick.uniform(-spread, spread), y + pick.uniform(-spread, spread), z + 0.001 + i * 0.0012),
        ):
            m.flat(-0.105, 0.105, -0.148, 0.148, 0, pick.choice(paints))
            for k in range(5):
                m.flat(
                    -0.08,
                    0.08 - pick.uniform(0, 0.08),
                    -0.1 + k * 0.04,
                    -0.094 + k * 0.04,
                    0.0006,
                    "grey cloth",
                )


def bottle(m, x, y, z, paint="bottle green", h=0.28, r=0.036, label="paper", cap="dark"):
    m.lathe(
        [(r, 0), (r, h * 0.55), (r * 0.38, h * 0.72), (r * 0.36, h * 0.95), (0.001, h * 0.95)],
        (x, y, z),
        paint,
        10,
    )
    m.cyl(r * 0.42, h * 0.06, (x, y, z + h * 0.94), cap, sides=8)
    if label:
        m.cyl(r * 1.03, h * 0.24, (x, y, z + h * 0.16), label, sides=10)


def can(m, x, y, z, paint, h=0.12, r=0.033):
    m.cyl(r, h, (x, y, z), paint, sides=10)
    m.cyl(r * 0.9, 0.004, (x, y, z + h), "chrome", sides=10)


def mug(m, x, y, z, paint="white c", turn=0):
    m.cyl(0.04, 0.09, (x, y, z), paint, sides=12)
    m.cyl(0.034, 0.002, (x, y, z + 0.0895), "chocolate", sides=12)
    with m.turned((0, 0, turn), (x, y, z)):
        m.tube([(0.038, 0, 0.07), (0.07, 0, 0.06), (0.07, 0, 0.03), (0.038, 0, 0.02)], 0.006, paint, 5)


def cup(m, x, y, z, paint="red", lid=True):
    m.cyl(0.032, 0.13, (x, y, z), paint, 0.043, sides=12)
    if lid:
        m.cyl(0.045, 0.008, (x, y, z + 0.13), "white a", sides=12)
    if lid:
        m.cyl(0.004, 0.08, (x + 0.01, y, z + 0.13), "red", sides=5)


def plate(m, x, y, z, food=None, r=0.125):
    m.cyl(r * 0.7, 0.015, (x, y, z), "white c", r, sides=18)
    if food == "pie":
        m.add(
            [
                (x - 0.05, y - 0.06, z + 0.016),
                (x + 0.06, y - 0.05, z + 0.016),
                (x, y + 0.07, z + 0.016),
                (x - 0.05, y - 0.06, z + 0.055),
                (x + 0.06, y - 0.05, z + 0.055),
                (x, y + 0.07, z + 0.055),
            ],
            [(3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)],
            "waffle",
        )
    if food == "fries":
        pick = C(int(x * 99))
        for i in range(16):
            m.tube(
                [
                    (x + pick.uniform(-0.05, 0.05), y + pick.uniform(-0.05, 0.05), z + 0.02 + i * 0.002),
                    (x + pick.uniform(-0.07, 0.07), y + pick.uniform(-0.07, 0.07), z + 0.03 + i * 0.002),
                ],
                0.005,
                "lemon",
                4,
            )


def picture(m, side, at, t, z, w, h, frame="wood dark", mat="paper", scene=0):
    """A framed picture on a wall: `side` and `at` as for a pane, `t` along it."""
    pick = C(scene * 13 + int(t * 7))
    turn, to = {"n": (0, (t, at, z)), "s": (180, (t, at, z)), "w": (90, (at, t, z)), "e": (-90, (at, t, z))}[
        side
    ]
    with m.turned((0, pick.uniform(-1.6, 1.6), turn), to):
        m.box((w, 0.022, h), (0, -0.011, -h / 2), frame)
        i = 0.025
        m.quad(-w / 2 + i, w / 2 - i, -h / 2 + i, h / 2 - i, -0.0225, mat)
        i = 0.06 if min(w, h) > 0.3 else 0.035
        a, b, c, d = -w / 2 + i, w / 2 - i, -h / 2 + i, h / 2 - i
        if scene % 4 == 0:  # a shore
            m.quad(a, b, c, d, -0.0235, "sky blue")
            m.quad(a, b, c, c + (d - c) * 0.42, -0.0240, "teal")
            m.quad(a, b, c, c + (d - c) * 0.18, -0.0245, "tan c")
            m.cyl(0.035, 0.001, (a + (b - a) * 0.7, -0.0245, c + (d - c) * 0.72), "lemon", axis="y", sides=12)
        elif scene % 4 == 1:  # people
            m.quad(a, b, c, d, -0.0235, pick.choice(("tan a", "sage", "peach")))
            n = pick.choice((1, 2, 3))
            for k in range(n):
                x = a + (b - a) * (k + 0.5) / n
                s = (d - c) * pick.uniform(0.55, 0.75)
                m.quad(x - s * 0.2, x + s * 0.2, c, c + s * 0.55, -0.0240, pick.choice(COVERS))
                m.cyl(
                    s * 0.13,
                    0.001,
                    (x, -0.0245, c + s * 0.72),
                    pick.choice(("skin", "chocolate", "bark", "waffle")),
                    axis="y",
                    sides=12,
                )
        elif scene % 4 == 2:  # shapes
            m.quad(a, b, c, d, -0.0235, pick.choice(("cream", "poster a")))
            for k in range(4):
                m.cyl(
                    (d - c) * pick.uniform(0.1, 0.28),
                    0.001,
                    (pick.uniform(a * 0.5, b * 0.5), -0.0238 - k * 0.0003, pick.uniform(c * 0.4, d * 0.4)),
                    pick.choice(("orange", "teal", "navy", "strawberry", "mustard")),
                    axis="y",
                    sides=18,
                )
        else:  # hills
            m.quad(a, b, c, d, -0.0235, "peach")
            m.add(
                [
                    (a, -0.024, c),
                    (b, -0.024, c),
                    (b, -0.024, c + (d - c) * 0.4),
                    (a + (b - a) * 0.6, -0.024, c + (d - c) * 0.7),
                    (a + (b - a) * 0.3, -0.024, c + (d - c) * 0.35),
                    (a, -0.024, c + (d - c) * 0.55),
                ],
                [(0, 1, 2, 3, 4, 5)],
                "teal",
            )


def bill(m, side, at, t, z, w, h, ground, words, ink="cream", font="poster", tilt=0, art=None):
    """A poster with words."""
    turn, to = {"n": (0, (t, at, z)), "s": (180, (t, at, z)), "w": (90, (at, t, z)), "e": (-90, (at, t, z))}[
        side
    ]
    with m.turned((0, tilt, turn), to), m.turned((0, 0, 0), (0, -0.012, 0)):
        m.quad(-w / 2, w / 2, 0, h, -0.004, ground)
        if art == "sun":
            m.cyl(w * 0.3, 0.002, (0, -0.007, h * 0.66), ink, axis="y", sides=20)
            for k in range(4):
                m.quad(-w * 0.4, w * 0.4, h * (0.5 + k * 0.055), h * (0.52 + k * 0.055), -0.0095, ground)
        if art == "record":
            m.cyl(w * 0.34, 0.002, (0, -0.007, h * 0.64), "black", axis="y", sides=24)
            m.cyl(w * 0.12, 0.003, (0, -0.007, h * 0.64), ink, axis="y", sides=16)
        if art == "bolt":
            m.add(
                [
                    (x * w, -0.007, z_ * h)
                    for x, z_ in (
                        (0.1, 0.95),
                        (-0.2, 0.62),
                        (-0.02, 0.62),
                        (-0.12, 0.4),
                        (0.22, 0.72),
                        (0.03, 0.72),
                    )
                ],
                [(0, 1, 2, 3, 4, 5)],
                ink,
            )
        if art == "burger":
            for r, a, b, c in (
                (0.34, 0.74, 0.86, "waffle"),
                (0.38, 0.70, 0.74, "leaf light"),
                (0.36, 0.64, 0.70, "chocolate"),
                (0.34, 0.56, 0.64, "waffle"),
            ):
                m.quad(-w * r, w * r, h * a, h * b, -0.007, c)
        m.text(words, (0, -0.008, h * 0.08), h * (0.36 if art else 0.8), ink, font, 0, wide=w * 0.84)


def clothes(
    m,
    x,
    y,
    z=0,
    seed=1,
    n=4,
    spread=0.22,
    paints=("denim", "grey cloth", "maroon", "cream", "dark cloth", "mustard", "sky blue"),
):
    """Clothes dropped in a heap: flattened, folded lumps."""
    pick = C(seed)
    for i in range(n):
        c = pick.choice(paints)
        a, b = x + pick.uniform(-spread, spread), y + pick.uniform(-spread, spread)
        q = [
            (a + math.cos(t) * pick.uniform(0.12, 0.24), b + math.sin(t) * pick.uniform(0.1, 0.2))
            for t in (math.tau * k / 9 for k in range(9))
        ]
        top = (
            a + pick.uniform(-0.05, 0.05),
            b + pick.uniform(-0.05, 0.05),
            z + pick.uniform(0.05, 0.1) + i * 0.02,
        )
        ring = [
            (a + (p - a) * 0.55, b + (r - b) * 0.55, z + pick.uniform(0.03, 0.075) + i * 0.018) for p, r in q
        ]
        v = [(p, r, z + 0.003) for p, r in q] + ring + [top]
        m.add(
            v,
            [(k, (k + 1) % 9, 9 + (k + 1) % 9, 9 + k) for k in range(9)]
            + [(9 + k, 9 + (k + 1) % 9, 18) for k in range(9)],
            c,
        )


def shoes(m, x, y, z=0, paint="dark", turn=0, apart=0.12, kind="shoe"):
    with m.turned((0, 0, turn), (x, y, z)):
        for s, a in ((-1, 0), (1, 14)):
            with m.turned((0, 0, a), (s * apart / 2, 0, 0)):
                m.box((0.085, 0.27, 0.025), (0, 0, 0), "white a" if kind == "shoe" else "dark")
                m.soft((0.08, 0.15, 0.055), (0, -0.055, 0.024), paint, 0.02)
                m.soft((0.082, 0.12, 0.26 if kind == "boot" else 0.085), (0, 0.07, 0.024), paint, 0.02)


def carton(m, x, y, z, w, d, h, turn=0, seed=0, open_=False, mark=None):
    with m.turned((0, 0, turn), (x, y, z)):
        c = ("card", "card dark")[seed % 2]
        if open_:
            for s in (-1, 1):
                m.box((0.006, d, h), (s * w / 2, 0, 0), c)
                m.box((w, 0.006, h), (0, s * d / 2, 0), c)
            m.box((w, d, 0.006), (0, 0, 0.003), "card dark")
            for s in (-1, 1):
                with m.turned((0, s * 38, 0), (s * w / 2, 0, h)):
                    m.box((0.006, d, w * 0.42), (0, 0, 0), c)
        else:
            m.box((w, d, h), (0, 0, 0), c)
            m.box((0.05, d + 0.003, 0.002), (0, 0, h), "tan c")
            m.box((0.05, 0.002, 0.08), (0, -d / 2 - 0.001, h - 0.08), "tan c")
        if mark:
            m.text(
                mark, (0, -d / 2 - 0.004, h * 0.3), min(0.09, h * 0.3), "dark", "stencil", 0.001, wide=w * 0.8
            )


def jug(m, x, y, z=0, paint="sky blue"):
    m.lathe(
        [(0.075, 0), (0.08, 0.02), (0.08, 0.19), (0.03, 0.25), (0.025, 0.27)], (x, y, z), "bottle clear", 12
    )
    m.cyl(0.028, 0.02, (x, y, z + 0.265), paint, sides=10)


def candle(m, x, y, z, h=0.12):
    m.cyl(0.05, 0.008, (x, y, z), "white c", sides=12)
    m.cyl(0.018, h, (x, y, z), "cream", sides=8)
    m.cyl(0.002, 0.015, (x, y, z + h), "dark", sides=4)


def torch(m, x, y, z, turn=0):
    with m.turned((0, 0, turn), (x, y, z)):
        m.cyl(0.018, 0.17, (0, 0, 0.024), "yellow", axis="x", sides=10)
        m.cyl(0.026, 0.05, (0.17, 0, 0.024), "dark", 0.03, axis="x", sides=10)
        m.cyl(0.025, 0.003, (0.219, 0, 0.024), "white c", axis="x", sides=10)


def cat(m, x, y, z, turn=0, coat="fur", other="fur white"):
    """A cat asleep, curled up."""
    with m.turned((0, 0, turn), (x, y, z)):
        m.ball(0.15, (0, 0, 0.085), coat, 0.56, 16)
        m.ball(0.10, (-0.07, 0.03, 0.095), coat, 0.7, 12)
        m.ball(0.062, (0.11, -0.09, 0.10), coat, 0.92, 12)
        m.ball(0.03, (0.145, -0.125, 0.088), other, 0.8, 8)
        for s in (-0.03, 0.03):
            m.lathe([(0.02, 0), (0.001, 0.045)], (0.10 + s, -0.085 + s * 0.5, 0.145), coat, 4)
        m.tube(
            [(-0.13, 0.05, 0.05), (-0.10, -0.11, 0.04), (0.02, -0.17, 0.035), (0.10, -0.165, 0.035)],
            0.022,
            coat,
            7,
        )
        m.ball(0.024, (0.11, -0.163, 0.035), other, 1, 8)
        m.ball(0.03, (0.05, -0.13, 0.04), other, 0.7, 8)


def plug(m, points, r=0.006, paint="dark"):
    m.tube(points, r, paint, 5)


# ------------------------------------------------ to sleep and to sit
def bed(m, w=1.4, cover="teal", second="sheet", made=True, head="wood red", seed=1, pillows=2):
    L = 2.0
    pick = C(seed)
    m.solid(-w / 2, w / 2, -L / 2, L / 2, 0, 0.52)
    m.box((w + 0.06, 0.05, 1.0), (0, L / 2 + 0.02, 0), head)
    m.box((w - 0.1, 0.03, 0.3), (0, L / 2 - 0.01, 0.58), "wood dark")
    m.box((w - 0.08, L - 0.1, 0.2), (0, 0, 0.06), "dark cloth")
    m.soft((w, L, 0.24), (0, 0, 0.27), "sheet", 0.05)
    for i in range(pillows):
        x = (i - (pillows - 1) / 2) * (w / max(2, pillows))
        a = 0 if made else pick.uniform(-28, 28)
        with m.turned((14, 0, a), (x + (0 if made else pick.uniform(-0.06, 0.06)), L / 2 - 0.24, 0.52)):
            m.soft((min(0.62, w / max(1, pillows) - 0.06), 0.4, 0.14), (0, 0, 0), "sheet", 0.06)
    if made:
        m.soft((w + 0.06, L * 0.68, 0.09), (0, -0.31, 0.45), cover, 0.04)
        m.box((w + 0.07, 0.22, 0.1), (0, L * 0.36 - 0.33, 0.45), second)
        for s in (-1, 1):
            m.box((0.012, L * 0.66, 0.3), (s * (w / 2 + 0.03), -0.31, 0.2), cover)
        m.box((w + 0.06, 0.012, 0.3), (0, -L / 2 - 0.03 + 0.02, 0.2), cover)
        m.soft((w + 0.02, 0.42, 0.03), (0, -0.72, 0.535), second, 0.015)
        return
    # Thrown back: the cover makes folds, a corner hangs to the floor.
    grid = []
    k = 11
    for i in range(k):
        for j in range(k):
            x = -w / 2 - 0.12 + (w + 0.2) * i / (k - 1)
            y = -L / 2 - 0.06 + (1.15 + 0.5 * i / (k - 1) * pick.uniform(0.8, 1)) * j / (k - 1)
            on = abs(x) < w / 2 + 0.01 and y > -L / 2
            z = (
                (
                    0.535
                    + 0.05 * math.sin(i * 1.7 + j * 0.9 + seed)
                    + 0.035 * math.sin(j * 2.3 - i)
                    + pick.uniform(0, 0.025)
                )
                if on
                else pick.uniform(0.12, 0.32)
            )
            grid.append((x, y, z))
    quads = [
        (i * k + j, (i + 1) * k + j, (i + 1) * k + j + 1, i * k + j + 1)
        for i in range(k - 1)
        for j in range(k - 1)
    ]
    m.add(grid, quads, cover)
    m.add([(x, y, z - 0.012) for x, y, z in grid], [q[::-1] for q in quads], second)


def cot(m, cover="olive"):
    m.solid(-0.4, 0.4, -1, 1, 0, 0.4)
    m.soft((0.76, 1.92, 0.05), (0, 0, 0.34), cover, 0.02)
    for s in (-1, 1):
        m.box((0.03, 1.95, 0.03), (s * 0.38, 0, 0.34), "steel")
    for y in (-0.8, 0, 0.8):
        for s in (-1, 1):
            m.tube([(s * 0.38, y, 0.34), (-s * 0.33, y, 0)], 0.012, "steel", 5)
    m.soft((0.5, 0.32, 0.1), (0, 0.76, 0.39), "sheet", 0.04)
    m.soft((0.8, 0.9, 0.05), (0.02, -0.4, 0.39), "grey cloth", 0.02)
    m.soft((0.5, 0.3, 0.07), (0.05, -0.72, 0.43), "maroon", 0.02)


def mattress(m):
    m.solid(-0.45, 0.45, -0.95, 0.95, 0, 0.25)
    m.soft((0.9, 1.9, 0.2), (0, 0, 0), "sky blue", 0.05)
    for y in (-0.6, -0.2, 0.2, 0.6):
        m.box((0.905, 0.02, 0.012), (0, y, 0.19), "sheet")
    m.soft((0.55, 0.35, 0.12), (0, 0.72, 0.19), "sheet", 0.05)
    clothes(m, 0, -0.3, 0.2, 5, 3)


def sofa(m, paint="rust cloth", w=2.0, seed=1):
    m.solid(-w / 2, w / 2, -0.44, 0.44, 0, 0.8)
    n = max(2, round((w - 0.4) / 0.75))
    s = (w - 0.4) / n
    m.box((w - 0.1, 0.8, 0.16), (0, 0.02, 0.08), paint)
    for x in (-w / 2 + 0.1, w / 2 - 0.1):
        for y in (-0.34, 0.36):
            m.cyl(0.025, 0.08, (x, y, 0), "wood dark", sides=8)
    for i in range(n):
        x = -w / 2 + 0.2 + s * (i + 0.5)
        m.soft((s - 0.015, 0.62, 0.2), (x, -0.1, 0.24), paint, 0.05)
    for i in range(n):
        x = -w / 2 + 0.2 + s * (i + 0.5)
        with m.turned((-12, 0, 0), (x, 0.22, 0.42)):
            m.soft((s - 0.015, 0.18, 0.42), (0, 0, 0), paint, 0.06)
    for q in (-1, 1):
        m.soft((0.2, 0.86, 0.56), (q * (w / 2 - 0.1), 0, 0.08), paint, 0.06)
    m.soft((w - 0.3, 0.14, 0.72), (0, 0.37, 0.08), paint, 0.05)


def armchair(m, paint="olive"):
    m.solid(-0.42, 0.42, -0.42, 0.42, 0, 0.85)
    m.soft((0.8, 0.8, 0.18), (0, 0, 0.1), paint, 0.05)
    m.soft((0.52, 0.6, 0.18), (0, -0.08, 0.27), paint, 0.06)
    for s in (-1, 1):
        m.soft((0.15, 0.78, 0.52), (s * 0.35, 0, 0.1), paint, 0.05)
    m.soft((0.8, 0.18, 0.85), (0, 0.32, 0.1), paint, 0.07)
    for x in (-0.34, 0.34):
        for y in (-0.33, 0.33):
            m.cyl(0.02, 0.1, (x, y, 0), "wood dark", sides=6)


def chair(m, seat="wood red", frame="wood dark", back=True):
    m.solid(-0.2, 0.2, -0.2, 0.2, 0, 0.46)
    m.soft((0.42, 0.42, 0.045), (0, 0, 0.43), seat, 0.015)
    for x in (-0.18, 0.18):
        m.tube([(x, -0.18, 0), (x * 0.95, -0.17, 0.43)], 0.016, frame, 6)
        m.tube([(x, 0.2, 0), (x * 0.95, 0.18, 0.43), (x * 0.95, 0.23, 0.9)], 0.016, frame, 6)
    for z in (0.2,):
        for x in (-0.18, 0.18):
            m.tube([(x, -0.18, z), (x, 0.19, z)], 0.01, frame, 5)
        m.tube([(-0.18, 0, z), (0.18, 0, z)], 0.01, frame, 5)
    if back:
        m.soft((0.37, 0.025, 0.1), (0, 0.222, 0.78), seat, 0.01)
        m.soft((0.36, 0.025, 0.06), (0, 0.21, 0.62), seat, 0.01)


def plastic_chair(m, paint="orange"):
    m.solid(-0.22, 0.22, -0.22, 0.22, 0, 0.45)
    m.soft((0.44, 0.42, 0.03), (0, -0.01, 0.43), paint, 0.012)
    with m.turned((-13, 0, 0), (0, 0.19, 0.44)):
        m.soft((0.44, 0.025, 0.42), (0, 0, 0.02), paint, 0.012)
    for x in (-0.17, 0.17):
        m.tube([(x * 1.2, -0.2, 0), (x, -0.14, 0.43)], 0.011, "chrome", 5)
        m.tube([(x * 1.2, 0.22, 0), (x, 0.14, 0.43)], 0.011, "chrome", 5)


def folding_chair(m):
    m.solid(-0.22, 0.22, -0.22, 0.22, 0, 0.45)
    m.box((0.4, 0.38, 0.02), (0, 0, 0.44), "steel")
    m.box((0.4, 0.015, 0.2), (0, 0.22, 0.66), "steel")
    for x in (-0.2, 0.2):
        m.tube([(x, -0.22, 0), (x, 0.22, 0.86)], 0.012, "steel", 5)
    for x in (-0.2, 0.2):
        m.tube([(x, 0.22, 0), (x, -0.16, 0.45)], 0.012, "steel", 5)


def office_chair(m, paint="dark cloth"):
    m.solid(-0.22, 0.22, -0.22, 0.22, 0, 0.5)
    for k in range(5):
        a = math.tau * k / 5 + 0.3
        m.tube([(0, 0, 0.1), (math.cos(a) * 0.28, math.sin(a) * 0.28, 0.06)], 0.018, "plastic grey", 5)
        m.ball(0.028, (math.cos(a) * 0.28, math.sin(a) * 0.28, 0.028), "dark", 1, 8)
    m.cyl(0.025, 0.36, (0, 0, 0.08), "chrome", sides=8)
    m.soft((0.48, 0.46, 0.09), (0, 0, 0.43), paint, 0.035)
    m.box((0.05, 0.03, 0.3), (0, 0.25, 0.5), "plastic grey")
    with m.turned((-8, 0, 0), (0, 0.25, 0.66)):
        m.soft((0.44, 0.07, 0.46), (0, 0, 0), paint, 0.03)


def stool(m, seat="red", h=0.62):
    m.solid(-0.17, 0.17, -0.17, 0.17, 0, h)
    m.cyl(0.19, 0.025, (0, 0, 0), "chrome", 0.17, sides=18)
    m.cyl(0.03, h, (0, 0, 0), "chrome", sides=10)
    m.cyl(0.19, 0.09, (0, 0, h), seat, sides=20)
    m.cyl(0.195, 0.03, (0, 0, h + 0.02), "chrome", sides=20)


def bar_stool(m, seat="burgundy"):
    m.solid(-0.18, 0.18, -0.18, 0.18, 0, 0.75)
    for x in (-0.13, 0.13):
        for y in (-0.13, 0.13):
            m.tube([(x * 1.25, y * 1.25, 0), (x, y, 0.72)], 0.014, "iron", 6)
    for z, k in ((0.25, 1.16),):
        p = 0.13 * k
        for a, b, c, d in ((-1, -1, 1, -1), (1, -1, 1, 1), (1, 1, -1, 1), (-1, 1, -1, -1)):
            m.tube([(a * p, b * p, z), (c * p, d * p, z)], 0.009, "iron", 5)
    m.cyl(0.185, 0.07, (0, 0, 0.72), seat, sides=20)
    m.cyl(0.19, 0.015, (0, 0, 0.72), "brass", sides=20)


def rug(m, w=2.0, d=1.4, a="maroon", b="cream", c="navy", round_=False):
    if round_:
        for i, (k, q) in enumerate(((1, a), (0.84, b), (0.72, a), (0.4, c), (0.3, b))):
            m.cyl(w / 2 * k, 0.004 + i * 0.0015, (0, 0, 0), q, sides=32)
        return
    m.flat(-w / 2, w / 2, -d / 2, d / 2, 0.006, a)
    m.flat(-w / 2 + 0.08, w / 2 - 0.08, -d / 2 + 0.08, d / 2 - 0.08, 0.0075, b)
    m.flat(-w / 2 + 0.13, w / 2 - 0.13, -d / 2 + 0.13, d / 2 - 0.13, 0.009, a)
    n = max(2, int(w / 0.4))
    for i in range(n):
        x = -w / 2 + 0.13 + (w - 0.26) * (i + 0.5) / n
        r = min(0.14, d * 0.2)
        m.add(
            [(x - r, 0, 0.0105), (x, -r * 1.6, 0.0105), (x + r, 0, 0.0105), (x, r * 1.6, 0.0105)],
            [(0, 1, 2, 3)],
            c,
        )
        m.add(
            [(x - r * 0.5, 0, 0.012), (x, -r * 0.8, 0.012), (x + r * 0.5, 0, 0.012), (x, r * 0.8, 0.012)],
            [(0, 1, 2, 3)],
            b,
        )
    for s in (-1, 1):
        for y in (-d / 2 + 0.02 + i * 0.04 for i in range(int(d / 0.04))):
            m.flat(*sorted((s * w / 2, s * (w / 2 + 0.05))), y, y + 0.008, 0.005, b)


# ------------------------------------------------ tables, storage
def table(m, w=1.2, d=0.75, h=0.74, top="wood pale", leg="wood dark", metal=False):
    m.solid(-w / 2, w / 2, -d / 2, d / 2, 0, h)
    m.soft((w, d, 0.035), (0, 0, h - 0.035), top, 0.01)
    for x in (-w / 2 + 0.06, w / 2 - 0.06):
        for y in (-d / 2 + 0.06, d / 2 - 0.06):
            m.box((0.05, 0.05, h - 0.035), (x, y, 0), leg)
    if metal:
        m.box((w - 0.1, d - 0.1, 0.02), (0, 0, 0.2), top)
    else:
        for s in (-1, 1):
            m.box((w - 0.14, 0.02, 0.08), (0, s * (d / 2 - 0.06), h - 0.115), leg)


def round_table(m, r=0.4, h=0.74, top="wood pale"):
    m.solid(-r * 0.7, r * 0.7, -r * 0.7, r * 0.7, 0, h)
    m.cyl(r, 0.03, (0, 0, h - 0.03), top, sides=26)
    m.cyl(0.035, h - 0.03, (0, 0, 0), "iron", sides=10)
    m.cyl(0.24, 0.025, (0, 0, 0), "iron", 0.2, sides=16)


def coffee_table(m, w=1.0):
    m.solid(-w / 2, w / 2, -0.28, 0.28, 0, 0.42)
    m.soft((w, 0.56, 0.035), (0, 0, 0.385), "wood red", 0.01)
    m.box((w - 0.14, 0.44, 0.02), (0, 0, 0.14), "wood red")
    for x in (-w / 2 + 0.05, w / 2 - 0.05):
        for y in (-0.23, 0.23):
            m.box((0.045, 0.045, 0.385), (x, y, 0), "wood dark")


def nightstand(m, paint="wood red"):
    m.solid(-0.24, 0.24, -0.2, 0.2, 0, 0.55)
    m.box((0.46, 0.38, 0.44), (0, 0.005, 0.1), paint)
    m.soft((0.5, 0.42, 0.03), (0, 0, 0.54), paint, 0.008)
    m.box((0.4, 0.012, 0.17), (0, -0.19, 0.34), "wood dark")
    m.ball(0.013, (0, -0.205, 0.425), "brass", 1, 8)
    m.box((0.4, 0.01, 0.19), (0, -0.186, 0.12), "dark")
    for x in (-0.2, 0.2):
        for y in (-0.16, 0.17):
            m.box((0.04, 0.04, 0.1), (x, y, 0), "wood dark")


def dresser(m, paint="wood red", w=1.3, ajar=None):
    m.solid(-w / 2, w / 2, -0.23, 0.23, 0, 0.78)
    m.box((w, 0.42, 0.68), (0, 0.01, 0.08), paint)
    m.soft((w + 0.04, 0.48, 0.03), (0, 0, 0.76), paint, 0.008)
    n = 2
    for i in range(n):
        for j in range(3):
            x = -w / 2 + w * (i + 0.5) / n
            out = 0.16 if ajar == (i, j) else 0
            m.box(
                (w / n - 0.04, 0.018 + out, 0.2),
                (x, -0.205 - out / 2, 0.11 + j * 0.22),
                "wood dark" if not out else paint,
            )
            for q in (-0.12, 0.12):
                m.ball(0.013, (x + q, -0.222 - out, 0.21 + j * 0.22), "brass", 1, 8)


def rack(m, w=1.2, seed=1, shiny=False):
    """Clothes on hangers, on a rail with wheels."""
    pick = C(seed)
    m.solid(-w / 2, w / 2, -0.2, 0.2, 0, 1.6)
    for x in (-w / 2, w / 2):
        m.tube([(x, 0, 0.06), (x, 0, 1.65)], 0.013, "chrome", 6)
        m.tube([(x, -0.22, 0.06), (x, 0.22, 0.06)], 0.013, "chrome", 6)
        for y in (-0.22, 0.22):
            m.ball(0.03, (x, y, 0.03), "dark", 1, 8)
    m.tube([(-w / 2, 0, 1.65), (w / 2, 0, 1.65)], 0.013, "chrome", 6)
    x = -w / 2 + 0.1
    tones = (
        ("strawberry", "brass", "turquoise", "velvet", "lilac", "chrome", "lemon", "black")
        if shiny
        else ("denim", "grey cloth", "maroon", "cream", "dark cloth", "mustard", "olive", "sky blue")
    )
    while x < w / 2 - 0.08:
        h = pick.uniform(0.6, 1.15)
        c = pick.choice(tones)
        t = pick.uniform(-9, 9)
        with m.turned((0, 0, t), (x, 0, 1.6 - h)):
            m.add(
                [
                    (-0.02, -0.2, h - 0.1),
                    (0.02, -0.2, h - 0.1),
                    (0.02, 0.2, h - 0.1),
                    (-0.02, 0.2, h - 0.1),
                    (-0.028, -0.21, 0),
                    (0.028, -0.21, 0),
                    (0.028, 0.21, 0),
                    (-0.028, 0.21, 0),
                    (-0.012, -0.05, h),
                    (0.012, -0.05, h),
                    (0.012, 0.05, h),
                    (-0.012, 0.05, h),
                ],
                [
                    (4, 5, 1, 0),
                    (5, 6, 2, 1),
                    (6, 7, 3, 2),
                    (7, 4, 0, 3),
                    (0, 1, 9, 8),
                    (1, 2, 10, 9),
                    (2, 3, 11, 10),
                    (3, 0, 8, 11),
                    (8, 9, 10, 11),
                ],
                c,
            )
        x += pick.uniform(0.055, 0.1)


def bookcase(m, w=0.9, h=1.9, seed=1, paint="wood pale"):
    m.solid(-w / 2, w / 2, -0.15, 0.15, 0, h)
    for s in (-1, 1):
        m.box((0.025, 0.3, h), (s * (w / 2 - 0.0125), 0, 0), paint)
    m.box((w, 0.012, h), (0, 0.145, 0), paint)
    n = int(h / 0.36)
    pick = C(seed)
    for i in range(n + 1):
        m.box((w - 0.04, 0.29, 0.022), (0, 0, 0.05 + i * (h - 0.08) / n), paint)
    for i in range(n):
        z = 0.075 + i * (h - 0.08) / n
        e = pick.uniform(-0.1, 0.35)
        books(m, -w / 2 + 0.04, e, 0.02, z, seed + i * 7)
        k = pick.randrange(4)
        x = e + 0.2
        if x < w / 2 - 0.15:
            [
                lambda: m.ball(0.06, (x, 0, z + 0.06), "teal", 1, 10),
                lambda: pile(m, x, 0, z, 5, seed + i, 0.15, 0.21),
                lambda: picture(m, "n", 0.06, x, z + 0.1, 0.13, 0.18, scene=1),
                lambda: (
                    m.cyl(0.05, 0.09, (x, 0, z), "rust", sides=10),
                    [
                        m.tube(
                            [(x, 0, z + 0.08), (x + 0.07 * math.cos(q), 0.06 * math.sin(q), z + 0.2)],
                            0.006,
                            "leaf",
                            4,
                        )
                        for q in range(6)
                    ],
                ),
            ][k]()


def metal_shelf(m, w=1.0, seed=1, what="cartons", h=1.9, d=0.42):
    m.solid(-w / 2, w / 2, -d / 2, d / 2, 0, h)
    pick = C(seed)
    for x in (-w / 2 + 0.02, w / 2 - 0.02):
        for y in (-d / 2 + 0.02, d / 2 - 0.02):
            m.box((0.035, 0.035, h), (x, y, 0), "steel")
    for i in range(5):
        z = 0.1 + i * (h - 0.16) / 4
        m.box((w, d, 0.025), (0, 0, z), "steel")
        x = -w / 2 + 0.05
        if i == 4 and what != "cartons":
            continue
        while x < w / 2 - 0.08:
            kind = what if what != "mixed" else pick.choice(("cartons", "tins", "bottles", "linen"))
            if kind == "cartons":
                s = pick.uniform(0.18, 0.38)
                s = min(s, w / 2 - 0.04 - x)
                if s > 0.1 and pick.random() < 0.88:
                    carton(
                        m,
                        x + s / 2,
                        0,
                        z + 0.025,
                        s - 0.01,
                        d * pick.uniform(0.7, 0.9),
                        pick.uniform(0.15, 0.33),
                        pick.uniform(-4, 4),
                        pick.randrange(2),
                        mark=pick.choice((None, None, "FRAGILE", "CUPS", "THIS WAY", "OLD", "XMAS")),
                    )
                x += s + 0.015
            elif kind == "tins":
                c = pick.choice(GOODS)
                for y in (-0.1, 0.02):
                    for k in range(pick.choice((1, 2))):
                        m.cyl(0.045, 0.11, (x + 0.045, y, z + 0.025 + k * 0.112), c, sides=10)
                x += 0.1
            elif kind == "bottles":
                bottle(
                    m,
                    x + 0.04,
                    -0.05,
                    z + 0.025,
                    pick.choice(("bottle green", "white a", "sky blue", "lemon", "orange")),
                    pick.uniform(0.2, 0.28),
                    0.04,
                )
                x += 0.09
            else:
                c = pick.choice(("sheet", "sheet", "turquoise", "tile pink"))
                for k in range(pick.randrange(2, 5)):
                    m.soft((0.3, 0.3, 0.05), (x + 0.16, 0, z + 0.025 + k * 0.052), c, 0.015)
                x += 0.34


def crate(m, paint="wood pale", filled=None, seed=1):
    m.solid(-0.25, 0.25, -0.18, 0.18, 0, 0.3)
    for s in (-1, 1):
        for z in (0.01, 0.11, 0.21):
            m.box((0.5, 0.015, 0.08), (0, s * 0.175, z), paint)
    for s in (-1, 1):
        for z in (0.01, 0.11, 0.21):
            m.box((0.015, 0.34, 0.08), (s * 0.243, 0, z), paint)
    m.box((0.48, 0.33, 0.015), (0, 0, 0), paint)
    if filled:
        if filled == "records":
            books(m, -0.22, 0.22, 0, 0.02, seed, 0.3, 0.3, 0.95)
        else:
            for k in range(24):
                m.ball(
                    0.045,
                    (
                        C(seed + k).uniform(-0.19, 0.19),
                        C(seed + k + 50).uniform(-0.12, 0.12),
                        0.2 + 0.03 * (k % 3),
                    ),
                    filled,
                    1,
                    8,
                )


def cartons(m, seed=1, n=4):
    pick = C(seed)
    m.solid(-0.4, 0.4, -0.3, 0.3, 0, 0.75)
    for i, (x, y, w, d, h) in enumerate(
        (
            (-0.17, 0, 0.45, 0.4, 0.34),
            (0.27, 0.03, 0.38, 0.34, 0.4),
            (-0.12, 0.02, 0.4, 0.36, 0.3),
            (0.24, 0, 0.3, 0.3, 0.24),
        )[:n]
    ):
        carton(
            m,
            x,
            y,
            0 if i < 2 else (0.34 if i == 2 else 0.4),
            w,
            d,
            h,
            pick.uniform(-9, 9),
            i + seed,
            open_=i == 2 and seed % 2,
            mark=pick.choice(("FRAGILE", "THIS WAY UP", "HANDLE WITH CARE", None, "KEEP DRY")),
        )


def office_desk(m, w=1.4, paint="wood red"):
    m.solid(-w / 2, w / 2, -0.35, 0.35, 0, 0.75)
    m.soft((w, 0.7, 0.035), (0, 0, 0.715), paint, 0.01)
    for s in (1,) if w < 1.3 else (-1, 1):
        m.box((0.4, 0.62, 0.65), (s * (w / 2 - 0.23), 0, 0.06), paint)
    m.box((w - 0.1, 0.02, 0.45), (0, 0.3, 0.26), paint)
    for k in range(3):
        m.box((0.34, 0.015, 0.18), (w / 2 - 0.23, -0.315, 0.1 + k * 0.2), "wood dark")
    for k in range(3):
        m.box((0.1, 0.02, 0.015), (w / 2 - 0.23, -0.33, 0.2 + k * 0.2), "brass")
    if w < 1.3:
        m.box((0.03, 0.62, 0.7), (-w / 2 + 0.03, 0, 0.01), paint)


def filing_cabinet(m, paint="sage", open_=1):
    m.solid(-0.23, 0.23, -0.3, 0.3, 0, 1.32)
    m.box((0.46, 0.58, 1.3), (0, 0.01, 0), paint)
    for k in range(4):
        m.box(
            (0.43, 0.02 + (0.3 if k == open_ else 0), 0.29),
            (0, -0.29 - (0.15 if k == open_ else 0), 0.03 + k * 0.32),
            paint,
        )
    for k in range(4):
        m.box((0.12, 0.02, 0.02), (0, -0.31 - (0.3 if k == open_ else 0), 0.22 + k * 0.32), "chrome")
    if open_ is not None:
        for k in range(8):
            m.box(
                (0.4, 0.008, 0.02),
                (0, -0.33 - k * 0.03, 0.31 + open_ * 0.32),
                ("card", "paper", "yellow")[k % 3],
            )


def safe(m):
    m.solid(-0.3, 0.3, -0.3, 0.3, 0, 0.85)
    m.soft((0.6, 0.58, 0.82), (0, 0.01, 0.03), "gunmetal", 0.03)
    m.box((0.5, 0.02, 0.7), (0, -0.29, 0.09), "iron")
    m.cyl(0.06, 0.03, (0.05, -0.33, 0.5), "chrome", axis="y", sides=18)
    for a in (0.5, 2.6, 4.7):
        m.tube(
            [(-0.14, -0.33, 0.4), (-0.14 + 0.09 * math.cos(a), -0.35, 0.4 + 0.09 * math.sin(a))],
            0.01,
            "chrome",
            5,
        )
    pile(m, 0.05, 0, 0.85, 4, 4, 0.22, 0.3)


def curtain(m, w=1.6, h=2.0, paint="teal", open_=0.35, rod=True):
    """Two curtains on a rod, `open_` of the width clear in the middle."""
    n = int(w * (1 - open_) / 2 / 0.035)
    for s in (-1, 1):
        q = []
        a, b = s * w / 2, s * w * open_ / 2
        for i in range(n + 1):
            x = a + (b - a) * i / n
            y = 0.03 * math.sin(i * 1.9)
            q += [(x, y, 0), (x + s * 0.01, y * 0.8, h)]
        f = [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(n)]
        m.add(q, f if s < 0 else [t[::-1] for t in f], paint)
        m.add([(x, y + 0.006, z) for x, y, z in q], [t[::-1] for t in f] if s < 0 else f, paint)
    if rod:
        m.tube([(-w / 2 - 0.12, 0, h + 0.01), (w / 2 + 0.12, 0, h + 0.01)], 0.012, "brass", 6)
        for s in (-1, 1):
            m.ball(0.024, (s * (w / 2 + 0.13), 0, h + 0.01), "brass", 1, 8)


# ------------------------------------------------ wet rooms, kitchens
def toilet(m, up=False):
    m.solid(-0.22, 0.22, -0.35, 0.35, 0, 0.75)
    m.lathe([(0.10, 0), (0.11, 0.1), (0.17, 0.3), (0.19, 0.38)], (0, -0.08, 0), "ceramic", 18)
    m.box((0.2, 0.35, 0.3), (0, 0.1, 0.06), "ceramic")
    m.soft((0.42, 0.18, 0.36), (0, 0.24, 0.38), "ceramic", 0.03)
    m.soft((0.44, 0.2, 0.03), (0, 0.24, 0.74), "ceramic", 0.01)
    m.cyl(0.2, 0.02, (0, -0.09, 0.38), "plastic white", sides=20)
    if up:
        m.cyl(0.19, 0.02, (0, 0.10, 0.59), "plastic white", axis="y", sides=20)
    else:
        m.cyl(0.2, 0.02, (0, -0.09, 0.402), "plastic white", sides=20)
    m.box((0.05, 0.02, 0.02), (-0.13, 0.14, 0.68), "chrome")


def basin(m, mirror=True, cab=True):
    m.solid(-0.3, 0.3, -0.24, 0.24, 0, 0.85)
    if cab:
        m.box((0.56, 0.42, 0.74), (0, 0.03, 0.04), "white b")
        for s in (-1, 1):
            m.box((0.26, 0.015, 0.6), (s * 0.14, -0.187, 0.1), "white a")
    else:
        m.cyl(0.07, 0.75, (0, 0.06, 0), "ceramic", 0.09, sides=12)
    m.soft((0.6, 0.48, 0.1), (0, 0, 0.76), "ceramic", 0.03)
    m.cyl(0.17, 0.002, (0, -0.02, 0.861), "plastic grey", sides=20)
    m.tube([(0, 0.17, 0.86), (0, 0.17, 1.0), (0, 0.05, 1.0), (0, 0.05, 0.96)], 0.012, "chrome", 6)
    for s in (-1, 1):
        m.cyl(0.022, 0.03, (s * 0.1, 0.17, 0.86), "chrome", sides=6)
    if mirror:
        m.box((0.56, 0.02, 0.7), (0, 0.228, 1.2), "chrome")
        m.quad(-0.26, 0.26, 1.22, 1.88, 0.216, "mirror")


def bathtub(m, curtain_="turquoise"):
    w, d, h = 1.55, 0.72, 0.5
    m.solid(-w / 2, w / 2, -d / 2, d / 2, 0, h)
    m.box((w, 0.06, h), (0, -d / 2 + 0.03, 0), "ceramic")
    m.box((w, 0.06, h), (0, d / 2 - 0.03, 0), "ceramic")
    for s in (-1, 1):
        m.box((0.08, d, h), (s * (w / 2 - 0.04), 0, 0), "ceramic")
    m.box((w - 0.1, d - 0.1, 0.1), (0, 0, 0.02), "ceramic")
    m.tube([(-w / 2 + 0.1, 0, 0.62), (-w / 2 + 0.22, 0, 0.6)], 0.02, "chrome")
    m.tube([(-w / 2 + 0.02, 0, 1.95), (-w / 2 + 0.16, 0, 2.0), (-w / 2 + 0.2, 0, 1.94)], 0.012, "chrome")
    m.cyl(0.05, 0.03, (-w / 2 + 0.21, 0, 1.9), "chrome", 0.02, sides=12)
    m.tube([(-w / 2, -d / 2, 1.98), (w / 2, -d / 2, 1.98)], 0.012, "chrome")
    if curtain_:
        n = 26
        a, b = w / 2 - 0.02, w * 0.02
        q = []
        for i in range(n + 1):
            x = a + (b - a) * i / n
            y = -d / 2 - 0.02 + 0.035 * math.sin(i * 1.8)
            q += [(x, y, 0.22), (x, y * 0.98, 1.95)]
        f = [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(n)]
        m.add(q, f, curtain_)
        m.add(q, [t[::-1] for t in f], curtain_)


def counter_run(m, w=1.8, paint="sage", top="lino", sink=False, uppers=True, seed=1, mess=True):
    """A kitchen's counter with its cupboards, and what stands on it."""
    m.solid(-w / 2, w / 2, -0.31, 0.31, 0, 0.92)
    n = max(1, round(w / 0.5))
    pick = C(seed)
    m.box((w, 0.56, 0.78), (0, 0.03, 0.1), paint)
    m.box((w, 0.5, 0.1), (0, 0.05, 0), "dark")
    m.soft((w, 0.62, 0.04), (0, 0, 0.88), top, 0.01)
    m.box((w, 0.02, 0.5), (0, 0.3, 0.92), "tile white")
    for i in range(n):
        x = -w / 2 + w * (i + 0.5) / n
        m.box((w / n - 0.02, 0.015, 0.52), (x, -0.255, 0.13), paint)
        m.box((w / n - 0.02, 0.015, 0.16), (x, -0.255, 0.68), paint)
        m.box((0.08, 0.015, 0.012), (x, -0.268, 0.76), "chrome")
        m.box((0.012, 0.015, 0.08), (x + w / n / 2 - 0.05, -0.268, 0.55), "chrome")
    if uppers:
        for i in range(n):
            x = -w / 2 + w * (i + 0.5) / n
            ajar = i == seed % (n + 2)
            m.box((w / n - 0.006, 0.3, 0.66), (x, 0.16, 1.45), paint)
            if ajar:
                m.box((w / n - 0.04, 0.29, 0.6), (x, 0.15, 1.48), "dark")
                for k in range(3):
                    can(m, x - 0.1 + k * 0.08, 0.06, 1.48, pick.choice(GOODS))
                m.box((0.015, 0.3, 0.62), (x - w / n / 2, -0.13, 1.47), paint)
            else:
                m.box((w / n - 0.02, 0.015, 0.62), (x, 0.0, 1.47), paint)
                m.box((0.012, 0.015, 0.08), (x + w / n / 2 - 0.05, -0.012, 1.5), "chrome")
    if sink:
        m.box((0.5, 0.4, 0.006), (0, -0.01, 0.919), "steel bright")
        m.box((0.42, 0.32, 0.004), (0, -0.02, 0.924), "plastic grey")
        m.tube([(0, 0.2, 0.92), (0, 0.2, 1.16), (0, 0.02, 1.16), (0, 0.02, 1.1)], 0.013, "chrome")
        if mess:
            for k in range(3):
                plate(m, -0.08 + k * 0.01, -0.03, 0.93 + k * 0.018)
        if mess:
            mug(m, 0.12, -0.06, 0.93, "strawberry", 40)
        if w > 1.6:
            m.box((0.3, 0.3, 0.01), (0.45, 0, 0.92), "chrome")
        if w > 1.6:
            for k in range(5):
                m.cyl(0.1, 0.008, (0.36 + k * 0.04, 0.02, 0.99), "white c", axis="x", sides=16)
    if mess:
        for x in [-w / 2 + 0.2, w / 2 - 0.25] if sink else [-w / 2 + 0.2, -w / 2 + 0.55, w / 2 - 0.3]:
            k = pick.randrange(5)
            if k == 0:
                m.soft((0.28, 0.2, 0.2), (x, 0.12, 0.92), "chrome", 0.03)
                # a toaster
                for j in range(2):
                    m.box((0.1, 0.11, 0.02), (x, 0.06 + j * 0.1, 1.115), "waffle")
            elif k == 1:
                for _ in range(6):
                    m.box(
                        (0.02, 0.02, pick.uniform(0.18, 0.3)),
                        (x + pick.uniform(-0.04, 0.04), 0.14 + pick.uniform(-0.04, 0.04), 0.96),
                        pick.choice(("wood", "chrome", "wood pale")),
                    )
                m.cyl(0.07, 0.15, (x, 0.14, 0.92), "turquoise", sides=14)
            elif k == 2:
                for j, (c, h) in enumerate((("whisky", 0.27), ("bottle green", 0.3), ("red", 0.19))):
                    bottle(m, x + j * 0.085, 0.16, 0.92, c, h)
            elif k == 3:
                m.soft((0.2, 0.24, 0.28), (x, 0.1, 0.92), "dark", 0.02)
                m.cyl(0.06, 0.13, (x, 0.02, 0.945), "chocolate", 0.055, sides=12)  # a coffee machine
            else:
                m.soft((0.3, 0.1, 0.16), (x, 0.1, 0.92), "waffle", 0.04)
                m.box((0.36, 0.24, 0.015), (x, 0.02, 0.92), "wood pale")


def stove(m, white=True):
    c = "plastic white" if white else "steel bright"
    m.solid(-0.3, 0.3, -0.31, 0.31, 0, 0.93)
    m.box((0.6, 0.6, 0.88), (0, 0.01, 0.03), c)
    m.box((0.58, 0.02, 0.5), (0, -0.3, 0.22), c)
    m.quad(-0.2, 0.2, 0.34, 0.6, -0.312, "screen")
    m.tube([(-0.22, -0.34, 0.69), (0.22, -0.34, 0.69)], 0.012, "chrome", 6)
    m.box((0.6, 0.05, 0.16), (0, 0.28, 0.92), c)
    m.quad(-0.07, 0.07, 0.98, 1.04, 0.254, "screen")
    for x in (-0.15, 0.15):
        for y in (-0.13, 0.14):
            m.cyl(0.1, 0.008, (x, y, 0.912), "dark", sides=16)
            m.cyl(0.06, 0.012, (x, y, 0.912), "iron", sides=12)
    for k in range(5):
        m.cyl(0.02, 0.02, (-0.22 + k * 0.11, -0.315, 0.8), "dark", axis="y", sides=10)
    m.cyl(0.11, 0.1, (0.15, 0.14, 0.925), "steel bright", sides=18)
    m.tube([(0.26, 0.14, 1.0), (0.42, 0.1, 1.01)], 0.01, "dark")
    m.cyl(0.105, 0.012, (0.15, 0.14, 1.025), "chrome", 0.02, sides=18)
    m.lathe([(0.08, 0), (0.1, 0.05), (0.07, 0.13), (0.02, 0.16)], (-0.15, -0.13, 0.925), "red", 14)
    m.tube([(-0.21, -0.13, 1.03), (-0.15, -0.13, 1.15), (-0.09, -0.13, 1.03)], 0.008, "dark")


def fridge(m, paint="plastic white", notes=True, seed=1):
    pick = C(seed)
    m.solid(-0.35, 0.35, -0.34, 0.34, 0, 1.72)
    m.soft((0.68, 0.6, 1.7), (0, 0.03, 0.02), paint, 0.03)
    m.soft((0.67, 0.06, 1.1), (0, -0.3, 0.05), paint, 0.02)
    m.soft((0.67, 0.06, 0.5), (0, -0.3, 1.18), paint, 0.02)
    for a, b in ((0.6, 1.08), (1.24, 1.5)):
        m.tube(
            [(-0.28, -0.33, a), (-0.28, -0.36, a + 0.03), (-0.28, -0.36, b - 0.03), (-0.28, -0.33, b)],
            0.011,
            "chrome",
            6,
        )
    if notes:
        for k in range(7):
            x, z = pick.uniform(-0.18, 0.24), pick.uniform(0.62, 1.58)
            z = z + 0.12 if 1.08 < z < 1.24 else z
            w, h = pick.uniform(0.06, 0.13), pick.uniform(0.08, 0.16)
            with m.turned((0, pick.uniform(-9, 9), 0), (x, -0.334, z)):
                m.quad(
                    -w / 2,
                    w / 2,
                    -h / 2,
                    h / 2,
                    0,
                    pick.choice(("paper", "yellow", "strawberry", "sky blue", "newsprint")),
                )
                m.ball(0.011, (0, -0.004, h / 2 - 0.01), pick.choice(("red", "navy", "leaf")), 1, 6)
    carton(m, 0.1, 0.05, 1.72, 0.32, 0.24, 0.2, 8, 1)


def microwave(m):
    m.soft((0.48, 0.35, 0.28), (0, 0, 0), "plastic white", 0.015)
    m.quad(-0.22, 0.1, 0.05, 0.24, -0.177, "screen")
    m.quad(0.13, 0.22, 0.04, 0.25, -0.177, "plastic grey")
    m.quad(0.14, 0.21, 0.2, 0.235, -0.1785, "led green")
    for k in range(12):
        m.box((0.012, 0.004, 0.012), (0.145 + (k % 3) * 0.028, -0.179, 0.06 + (k // 3) * 0.03), "paper")


def tv(m, flat=False, on=False, w=0.62):
    if flat:
        m.soft((w * 1.5, 0.05, w * 0.86), (0, 0, 0.08), "dark", 0.01)
        m.quad(-w * 0.73, w * 0.73, 0.1, 0.06 + w * 0.85, -0.027, "screen")
        m.box((0.3, 0.2, 0.012), (0, 0, 0), "dark")
        m.box((0.05, 0.04, 0.08), (0, 0.01, 0.01), "dark")
        return
    m.soft((w, 0.28, w * 0.78), (0, -0.04, 0.02), "plastic beige", 0.03)
    m.soft((w * 0.7, 0.24, w * 0.55), (0, 0.18, 0.06), "plastic beige", 0.05)
    m.soft((w * 0.74, 0.02, w * 0.56), (-w * 0.09, -0.18, w * 0.13), "dark", 0.01)
    m.quad(-w * 0.43, w * 0.25, w * 0.16, w * 0.66, -0.192, "screen")
    for k in range(3):
        m.cyl(0.018, 0.015, (w * 0.38, -0.195, w * 0.3 + k * 0.07), "dark", axis="y", sides=10)
    for s in (-1, 1):
        m.tube([(0, 0.05, w * 0.8), (s * 0.2, 0.1, w * 0.8 + 0.32)], 0.003, "chrome", 4)


def washer(m, open_=False, top=False):
    m.solid(-0.34, 0.34, -0.36, 0.36, 0, 1.0 if not top else 1.9)
    m.soft((0.68, 0.7, 1.0), (0, 0.01, 0), "plastic white", 0.02)
    m.quad(-0.31, 0.31, 0.83, 0.96, -0.342, "turquoise")
    m.box((0.12, 0.02, 0.08), (-0.2, -0.35, 0.855), "chrome")
    for k in range(3):
        m.cyl(0.022, 0.02, (0.05 + k * 0.09, -0.36, 0.895), "chrome", axis="y", sides=10)
    m.cyl(0.25, 0.03, (0, -0.365, 0.45), "chrome", axis="y", sides=26)
    m.cyl(0.2, 0.012, (0, -0.372, 0.45), "dark", axis="y", sides=24)
    if open_:
        with m.turned((0, 0, -105), (-0.25, -0.36, 0.45)):
            m.cyl(0.25, 0.05, (0.25, -0.02, 0), "chrome", axis="y", sides=26)
            m.cyl(0.19, 0.06, (0.25, -0.025, 0), "glass", axis="y", sides=20)
        clothes(m, 0.02, -0.36, 0.3, 8, 2, 0.05)
    else:
        m.cyl(0.19, 0.02, (0, -0.385, 0.45), "glass", axis="y", sides=24)


def dryers(m, open_=False):
    """Two dryers, one on the other."""
    m.solid(-0.38, 0.38, -0.4, 0.4, 0, 1.95)
    m.soft((0.76, 0.78, 1.95), (0, 0.01, 0), "plastic white", 0.02)
    for z in (0.12, 1.06):
        m.box((0.7, 0.012, 0.06), (0, -0.385, z + 0.74), "turquoise")
        m.box((0.1, 0.02, 0.05), (0.25, -0.39, z + 0.745), "chrome")
        if z < 1 or not open_:
            m.cyl(0.29, 0.025, (0, -0.41, z + 0.36), "chrome", axis="y", sides=28)
            m.cyl(0.24, 0.015, (0, -0.42, z + 0.36), "glass", axis="y", sides=26)
    if open_:
        m.cyl(0.27, 0.01, (0, -0.392, 1.42), "dark", axis="y", sides=26)
        clothes(m, 0, -0.35, 1.2, 4, 3, 0.08)


def water_heater(m):
    m.solid(-0.28, 0.28, -0.28, 0.28, 0, 1.6)
    m.cyl(0.27, 1.45, (0, 0, 0.1), "plastic beige", sides=22)
    m.lathe([(0.27, 0), (0.1, 0.06), (0.05, 0.08)], (0, 0, 1.55), "plastic beige", 22)
    m.cyl(0.05, 1.2, (0, 0, 1.6), "steel", sides=10)
    for s in (-1, 1):
        m.tube(
            [(s * 0.15, 0, 1.6), (s * 0.15, 0, 1.85), (s * 0.15, 0.26, 1.85)],
            0.014,
            "brass" if s > 0 else "steel",
        )
    m.box((0.14, 0.03, 0.2), (0, -0.27, 0.3), "dark")
    m.quad(-0.1, 0.1, 0.8, 1.0, -0.274, "yellow")


def mop(m):
    m.solid(-0.18, 0.18, -0.25, 0.25, 0, 0.6)
    m.prism([(-0.17, 0.08), (0.17, 0.08), (0.19, 0.4), (-0.19, 0.4)], -0.2, 0.16, "yellow")
    m.box((0.3, 0.2, 0.16), (0, -0.08, 0.4), "yellow")
    m.tube([(0, 0.02, 0.25), (0.05, 0.28, 1.45)], 0.012, "wood pale", 6)
    for q in range(8):
        m.tube(
            [(0, 0.02, 0.42), (0.09 * math.cos(q), 0.02 + 0.09 * math.sin(q), 0.24)], 0.012, "grey cloth", 4
        )
    for x in (-0.14, 0.14):
        for y in (-0.17, 0.13):
            m.ball(0.03, (x, y, 0.04), "dark", 1, 6)


def bin_(m, paint="plastic grey", bag=True, h=0.6):
    m.solid(-0.17, 0.17, -0.17, 0.17, 0, h)
    m.cyl(0.15, h, (0, 0, 0), paint, 0.18, sides=16)
    m.cyl(0.155, 0.004, (0, 0, h - 0.06), "dark", sides=16)
    if bag:
        m.lathe(
            [(0.187, h - 0.05), (0.19, h + 0.015), (0.165, h + 0.01), (0.15, h - 0.07)],
            (0, 0, 0),
            "white a",
            16,
        )
    for k in range(4):
        m.ball(
            0.045,
            (C(k).uniform(-0.08, 0.08), C(k + 9).uniform(-0.08, 0.08), h - 0.04),
            ("paper", "red", "card")[k % 3],
            0.9,
            6,
        )


def bag(m, paint="black", h=0.55):
    m.solid(-0.2, 0.2, -0.2, 0.2, 0, h * 0.7)
    m.lathe(
        [
            (0.05, 0),
            (0.22, 0.04),
            (0.27, h * 0.3),
            (0.2, h * 0.66),
            (0.05, h * 0.84),
            (0.03, h * 0.88),
            (0.07, h),
        ],
        (0, 0, 0),
        paint,
        9,
    )


def plant(m, seed=1, h=1.2, pot="rust", dead=False):
    pick = C(seed)
    m.solid(-0.15, 0.15, -0.15, 0.15, 0, 0.4)
    m.cyl(0.13, 0.28, (0, 0, 0), pot, 0.17, sides=16)
    m.cyl(0.155, 0.004, (0, 0, 0.262), "earth", sides=14)
    for k in range(13):
        a = k * 2.4
        r = pick.uniform(0.18, 0.42) * h
        z = pick.uniform(0.55, 1) * h
        tip = Vector((math.cos(a) * r, math.sin(a) * r, z))
        s = Vector((-math.sin(a), math.cos(a), 0)) * 0.055 * h
        mid = Vector((math.cos(a) * r * 0.55, math.sin(a) * r * 0.55, z * 0.96))
        base = Vector((math.cos(a) * 0.03, math.sin(a) * 0.03, 0.26))
        m.tube([base, mid * 0.8 + base * 0.2, mid], 0.006, "leaf dark", 4)
        droop = tip - Vector((0, 0, 0.18 * h if dead else 0.05 * h))
        q = [tuple(mid), tuple((mid + droop) / 2 + s), tuple(droop), tuple((mid + droop) / 2 - s)]
        m.add(
            q,
            [(0, 1, 2, 3), (3, 2, 1, 0)],
            "dry leaves" if dead else pick.choice(("leaf", "leaf light", "leaf dark")),
        )


# ------------------------------------------------ on tables and walls
def table_lamp(m, shade="cream", base="turquoise", lit=None):
    m.lathe(
        [(0.07, 0), (0.075, 0.02), (0.03, 0.05), (0.06, 0.14), (0.05, 0.22), (0.015, 0.28), (0.01, 0.34)],
        (0, 0, 0),
        base,
        14,
    )
    s = shade if not lit else lit
    q = [(0.15, 0.3), (0.1, 0.5)]
    m.lathe(q, (0, 0, 0), s, 18)
    m.lathe([(r - 0.004, z) for r, z in q[::-1]], (0, 0, 0), "white a" if not lit else lit, 18)


def lamp_piece(m, kind, lit):
    glow = {"tube": "bulb cool"}.get(kind, "bulb lit") if lit else "tube off"
    if kind == "tube":
        m.box((1.24, 0.16, 0.05), (0, 0, -0.05), "white a")
        for y in (-0.045, 0.045):
            m.cyl(0.018, 1.18, (-0.59, y, -0.065), glow, axis="x", sides=8)
    elif kind == "tray":
        m.box((1.2, 0.6, 0.02), (0, 0, -0.02), "white a")
        m.add(
            [(-0.57, 0.27, -0.022), (0.57, 0.27, -0.022), (0.57, -0.27, -0.022), (-0.57, -0.27, -0.022)],
            [(0, 1, 2, 3)],
            glow,
        )
        m.box((0.015, 0.56, 0.012), (0, 0, -0.034), "white a")
    elif kind == "globe":
        m.cyl(0.07, 0.03, (0, 0, -0.03), "brass", sides=14)
        m.ball(0.13, (0, 0, -0.13), glow, 0.8, 18)
    elif kind == "pendant":
        m.tube([(0, 0, 0), (0, 0, -0.7)], 0.005, "dark", 4)
        m.lathe(
            [(0.22, -0.95), (0.18, -0.82), (0.05, -0.72), (0.02, -0.68)],
            (0, 0, 0),
            "teal",
            20,
        )
        m.lathe([(0.05, -0.725), (0.175, -0.825), (0.215, -0.95)], (0, 0, 0), "white a", 20)
        m.ball(0.05, (0, 0, -0.88), glow, 1, 12)
    elif kind == "industrial":
        m.tube([(0, 0, 0), (0, 0, -0.5)], 0.008, "steel", 5)
        m.lathe([(0.28, -0.72), (0.24, -0.62), (0.08, -0.52), (0.03, -0.48)], (0, 0, 0), "iron", 20)
        m.lathe([(0.075, -0.525), (0.235, -0.625), (0.275, -0.72)], (0, 0, 0), "white a", 20)
        m.ball(0.07, (0, 0, -0.66), glow, 1, 12)
    elif kind == "bulb":
        m.tube([(0, 0, 0), (0, 0, -0.35)], 0.005, "dark", 4)
        m.cyl(0.02, 0.05, (0, 0, -0.39), "dark", sides=8)
        m.ball(0.035, (0, 0, -0.42), glow, 1.2, 10)
    elif kind == "bedside":
        table_lamp(m, lit="bulb lit" if lit else None)
    elif kind == "sconce":
        m.box((0.1, 0.05, 0.16), (0, -0.025, -0.05), "brass")
        m.lathe([(0.06, 0), (0.085, 0.16)], (0, -0.09, -0.06), glow, 14)


def fan(m):
    m.cyl(0.05, 0.28, (0, 0, -0.28), "brass", sides=10)
    m.cyl(0.11, 0.1, (0, 0, -0.36), "wood dark", sides=16)
    for k in range(5):
        m.add(
            [
                tuple(Matrix.Rotation(math.tau * k / 5, 3, "Z") @ Vector(p))
                for p in ((0.1, -0.05, -0.32), (0.68, -0.08, -0.33), (0.68, 0.08, -0.31), (0.1, 0.05, -0.31))
            ],
            [(0, 1, 2, 3), (3, 2, 1, 0)],
            "wood red",
        )


def register(m):
    m.soft((0.4, 0.4, 0.12), (0, 0, 0), "plastic grey", 0.015)
    m.box((0.38, 0.02, 0.08), (0, -0.205, 0.02), "plastic beige")
    m.soft((0.34, 0.24, 0.1), (0, 0.04, 0.12), "plastic beige", 0.02)
    for k in range(24):
        m.box(
            (0.022, 0.022, 0.012),
            (-0.12 + (k % 6) * 0.035, -0.04 + (k // 6) * 0.035, 0.215),
            ("paper", "red", "paper", "yellow")[k % 4],
        )
    m.soft((0.2, 0.05, 0.11), (0.05, 0.13, 0.22), "dark", 0.01)
    m.quad(-0.03, 0.13, 0.24, 0.31, 0.1035, "led green")
    m.quad(-0.14, -0.08, 0.22, 0.34, 0.09, "paper")


def phone(m, paint="red"):
    m.soft((0.19, 0.2, 0.06), (0, 0, 0), paint, 0.02)
    m.cyl(0.055, 0.01, (0, -0.02, 0.06), "paper", sides=16)
    m.tube([(-0.1, 0.05, 0.085), (0, 0.05, 0.095), (0.1, 0.05, 0.085)], 0.02, paint, 8)
    m.ball(0.035, (-0.1, 0.05, 0.08), paint, 0.8, 8)
    m.ball(0.035, (0.1, 0.05, 0.08), paint, 0.8, 8)


def computer(m):
    m.soft((0.4, 0.3, 0.3), (0, 0.06, 0.06), "plastic beige", 0.03)
    m.quad(-0.15, 0.15, 0.11, 0.32, -0.092, "screen")
    m.box((0.44, 0.3, 0.06), (0, 0.06, 0), "plastic beige")
    m.soft((0.42, 0.15, 0.025), (0, -0.22, 0), "plastic beige", 0.008)
    for k in range(4):
        m.box((0.36, 0.02, 0.006), (0, -0.27 + k * 0.028, 0.025), "paper")
    m.quad(-0.12, -0.04, 0.27, 0.33, -0.095, "yellow")


def clock(m):
    m.cyl(0.16, 0.03, (0, 0, 0), "dark", axis="y", sides=28)
    m.cyl(0.145, 0.034, (0, -0.005, 0), "paper", axis="y", sides=28)
    for k in range(12):
        m.box(
            (0.008, 0.003, 0.025),
            (0.12 * math.sin(math.tau * k / 12), -0.007, 0.12 * math.cos(math.tau * k / 12) - 0.012),
            "dark",
        )
    m.tube([(0, -0.009, 0), (0.055, -0.009, 0.05)], 0.005, "dark", 4)
    m.tube([(0, -0.009, 0), (-0.02, -0.009, 0.11)], 0.0035, "dark", 4)


def notice_board(m, w=1.0, h=0.7, seed=1):
    pick = C(seed)
    m.box((w, 0.02, h), (0, 0, 0), "wood pale")
    m.quad(-w / 2 + 0.03, w / 2 - 0.03, 0.03, h - 0.03, -0.012, "skin paper")
    for k in range(int(w * h * 22)):
        a, b = pick.uniform(0.07, 0.16), pick.uniform(0.09, 0.2)
        with m.turned(
            (0, pick.uniform(-10, 10), 0),
            (pick.uniform(-w / 2 + 0.1, w / 2 - 0.1), -0.0135 - k * 0.0004, pick.uniform(0.12, h - 0.12)),
        ):
            m.quad(
                -a / 2,
                a / 2,
                -b / 2,
                b / 2,
                0,
                pick.choice(("paper", "yellow", "sky blue", "strawberry", "newsprint", "pistachio", "paper")),
            )
            m.quad(-a * 0.35, a * 0.35, b * 0.18, b * 0.3, -0.0005, "dark")
            m.quad(-a * 0.35, a * 0.2, -b * 0.05, b * 0.02, -0.0005, "grey cloth")
            m.ball(0.007, (0, -0.003, b / 2 - 0.012), pick.choice(("red", "navy", "yellow")), 1, 6)


def extinguisher(m):
    m.cyl(0.06, 0.38, (0, -0.07, 0), "red", sides=14)
    m.ball(0.06, (0, -0.07, 0.38), "red", 0.6, 12)
    m.cyl(0.018, 0.06, (0, -0.07, 0.41), "dark", sides=8)
    m.tube([(0, -0.07, 0.45), (0.08, -0.09, 0.4), (0.08, -0.09, 0.1)], 0.01, "dark", 5)
    m.box((0.05, 0.02, 0.16), (0, -0.005, 0.15), "steel")
    m.quad(-0.03, 0.03, 0.16, 0.28, -0.1315, "paper")


def pipes(m, h=2.9):
    m.cyl(0.04, h, (0, -0.05, 0), "steel", sides=12)
    m.cyl(0.025, h, (0.1, -0.04, 0), "brass", sides=10)
    for z in (0.4, 1.6, 2.5):
        m.box((0.2, 0.05, 0.03), (0.04, -0.025, z), "iron")


def electric_box(m):
    m.box((0.34, 0.1, 0.5), (0, -0.05, 0), "steel")
    m.box((0.3, 0.01, 0.44), (0, -0.105, 0.03), "gunmetal")
    m.quad(-0.08, 0.08, 0.3, 0.4, -0.111, "yellow")
    m.cyl(0.02, 1.2, (0.1, -0.05, 0.5), "steel", sides=8)


def suitcase(m, paint="maroon", open_=False):
    if open_:
        m.solid(-0.35, 0.35, -0.25, 0.25, 0, 0.2)
        m.box((0.66, 0.42, 0.02), (0, 0, 0), paint)
        for s in (-1, 1):
            m.box((0.66, 0.015, 0.14), (0, s * 0.21, 0), paint)
        for s in (-1, 1):
            m.box((0.015, 0.42, 0.14), (s * 0.33, 0, 0), paint)
        clothes(m, -0.12, 0, 0.08, 5, 3, 0.1)
        clothes(m, 0.14, 0.02, 0.08, 9, 3, 0.1)
        m.soft((0.13, 0.2, 0.05), (0.2, -0.08, 0.17), "sky blue", 0.02)
        with m.turned((102, 0, 0), (0, 0.22, 0.13)):
            m.box((0.66, 0.13, 0.42), (0, 0, 0), paint)
    else:
        m.solid(-0.3, 0.3, -0.1, 0.1, 0, 0.5)
        m.soft((0.62, 0.2, 0.46), (0, 0, 0.02), paint, 0.03)
        m.tube([(-0.08, 0, 0.48), (-0.07, 0, 0.53), (0.07, 0, 0.53), (0.08, 0, 0.48)], 0.012, "dark")
        for x in (-0.2, 0.2):
            m.box((0.04, 0.21, 0.465), (x, 0, 0.02), "dark")
        m.quad(0.02, 0.12, 0.2, 0.3, -0.103, "yellow")


def cooler_box(m, open_=True):
    m.solid(-0.28, 0.28, -0.18, 0.18, 0, 0.4)
    m.soft((0.56, 0.36, 0.34), (0, 0, 0), "red", 0.02)
    m.box((0.56, 0.36, 0.02), (0, 0, 0.34), "white a")
    if open_:
        m.soft((0.56, 0.36, 0.06), (0.06, 0.32, 0), "white a", 0.02)
    else:
        m.soft((0.57, 0.37, 0.06), (0, 0, 0.35), "white a", 0.02)
    if open_:
        for k in range(9):
            can(m, -0.18 + (k % 5) * 0.09, -0.07 + (k // 5) * 0.13, 0.29, ("red", "lemon", "chrome")[k % 3])


def guitar(m, paint="sunset", stand=True, electric=False):
    with m.turned((-10, 0, 0), (0, 0, 0.08)):
        for z, r in ((0.17, 0.175 if not electric else 0.15), (0.42, 0.125 if not electric else 0.11)):
            m.cyl(r, 0.09 if not electric else 0.045, (0, -0.05, z), paint, axis="y", sides=22)
        m.box(
            (0.16, 0.088 if not electric else 0.044, 0.24),
            (0, -0.006 if not electric else -0.028, 0.18),
            paint,
        )
        if not electric:
            m.cyl(0.045, 0.002, (0, -0.052, 0.38), "dark", axis="y", sides=16)
        m.box((0.045, 0.025, 0.52), (0, -0.045, 0.5), "wood dark")
        m.box((0.065, 0.02, 0.16), (0, -0.04, 1.02), "wood dark")
        m.box((0.09, 0.012, 0.02), (0, -0.056, 0.15), "dark")
        for s in (-1, 1):
            for k in range(3):
                m.cyl(0.008, 0.03, (s * 0.035, -0.03, 1.05 + k * 0.045), "chrome", axis="y", sides=6)
        for k in range(6):
            m.tube(
                [(-0.014 + k * 0.0056, -0.06, 0.16), (-0.014 + k * 0.0056, -0.06, 1.05)], 0.0008, "chrome", 3
            )
    if stand:
        for s in (-1, 1):
            m.tube([(0, 0.02, 0.35), (s * 0.16, -0.14, 0)], 0.008, "iron", 5)
        m.tube([(0, 0.02, 0.35), (0, 0.22, 0)], 0.008, "iron", 5)


def amp(m):
    m.solid(-0.28, 0.28, -0.14, 0.14, 0, 0.5)
    m.soft((0.56, 0.27, 0.5), (0, 0, 0), "black", 0.02)
    m.quad(-0.25, 0.25, 0.04, 0.36, -0.137, "grey cloth")
    m.quad(-0.25, 0.25, 0.39, 0.47, -0.137, "brass")
    for k in range(7):
        m.cyl(0.013, 0.02, (-0.2 + k * 0.06, -0.15, 0.43), "dark", axis="y", sides=8)
    m.quad(0.17, 0.24, 0.05, 0.09, -0.139, "cream")


def speaker(m, h=0.9, w=0.45):
    m.solid(-w / 2, w / 2, -0.2, 0.2, 0, h)
    m.box((w, 0.4, h), (0, 0, 0), "black")
    for r, z in ((w * 0.38, 0.3), (w * 0.2, 0.7)):
        m.cyl(r + 0.015, 0.012, (0, -0.21, z * h), "iron", axis="y", sides=24)
        m.cyl(r, 0.014, (0, -0.212, z * h), "plastic grey", axis="y", sides=24)
        m.cyl(r * 0.35, 0.02, (0, -0.214, z * h), "dark", axis="y", sides=14)


def bicycle(m, paint="turquoise"):
    m.solid(-0.8, 0.8, -0.15, 0.15, 0, 0.9)
    pts = {"r": (-0.52, 0.33), "b": (-0.05, 0.3), "s": (-0.2, 0.78), "h": (0.36, 0.8), "f": (0.55, 0.33)}

    def v(k, y=0):
        return (pts[k][0], y, pts[k][1])

    for a, b in (("r", "b"), ("r", "s"), ("b", "s"), ("b", "h"), ("s", "h"), ("h", "f")):
        m.tube([v(a), v(b)], 0.014, paint, 7)
    for k in "rf":
        x, z = pts[k]
        m.tube(
            [
                (x + 0.32 * math.cos(math.tau * i / 24), 0, z + 0.32 * math.sin(math.tau * i / 24))
                for i in range(25)
            ],
            0.017,
            "dark",
            5,
        )
        for q in (math.tau * i / 12 for i in range(12)):
            m.tube([(x, 0, z), (x + 0.31 * math.cos(q), 0, z + 0.31 * math.sin(q))], 0.002, "chrome", 3)
    m.tube([v("s"), (-0.22, 0, 0.92)], 0.012, "chrome")
    m.soft((0.24, 0.13, 0.05), (-0.24, 0, 0.92), "dark", 0.02)
    m.tube([v("h"), (0.33, 0, 0.95)], 0.012, "chrome")
    m.tube([(0.38, -0.26, 0.97), (0.33, 0, 0.96), (0.38, 0.26, 0.97)], 0.012, "dark")
    m.cyl(0.09, 0.01, (-0.05, -0.03, 0.3), "chrome", axis="y", sides=18)
    m.tube([(-0.05, -0.06, 0.3), (0.02, -0.06, 0.14)], 0.01, "chrome")


# ------------------------------------------------ stores
def gondola(m, seed=1, kind="snacks", w=1.8, h=1.45):
    """Shelves of a store, filled on both sides, with their prices."""
    pick = C(seed)
    m.solid(-w / 2, w / 2, -0.36, 0.36, 0, h)
    m.box((w, 0.7, 0.12), (0, 0, 0), "white b")
    m.box((w, 0.04, h), (0, 0, 0), "white b")
    m.box((w, 0.06, 0.05), (0, 0, h), "red" if seed % 2 else "leaf dark")
    for s in (-1, 1):
        for r in range(4):
            z = 0.13 + r * (h - 0.1) / 4
            d = 0.33 - r * 0.03
            m.box((w, d, 0.02), (0, s * (d / 2 + 0.01), z), "white a")
            if s < 0:
                m.quad(-w / 2, w / 2, z - 0.012, z + 0.028, -(d + 0.015), "yellow")
            else:
                m.add(
                    [
                        (w / 2, d + 0.015, z - 0.012),
                        (-w / 2, d + 0.015, z - 0.012),
                        (-w / 2, d + 0.015, z + 0.028),
                        (w / 2, d + 0.015, z + 0.028),
                    ],
                    [(0, 1, 2, 3)],
                    "yellow",
                )
            x = -w / 2 + 0.03
            room_ = (h - 0.1) / 4 - 0.05
            while x < w / 2 - 0.07:
                c = pick.choice(GOODS)
                n = pick.randrange(1, 4)
                gone = pick.random() < 0.16
                a = pick.choice(
                    {
                        "snacks": ("bag", "bag", "box"),
                        "tins": ("tin", "tin", "jar"),
                        "home": ("box", "bottle", "roll"),
                        "sweets": ("tray", "box"),
                    }[kind]
                )
                u = {
                    "bag": 0.17,
                    "box": 0.14,
                    "tin": 0.085,
                    "jar": 0.09,
                    "bottle": 0.1,
                    "roll": 0.13,
                    "tray": 0.2,
                }[a]
                for i in range(n):
                    if x + u > w / 2 - 0.02:
                        break
                    if not gone:
                        y = s * (d - 0.1)
                        if a == "bag":
                            hh = min(room_, 0.23)
                            m.lathe(
                                [(0.001, 0), (0.07, 0.02), (0.078, hh * 0.5), (0.066, hh - 0.03), (0.07, hh)],
                                (x + u / 2, y, z + 0.02),
                                c,
                                6,
                            )
                        elif a == "box":
                            m.box((u - 0.008, 0.07, min(room_, 0.26)), (x + u / 2, y, z + 0.02), c)
                            if s < 0:
                                m.quad(x + 0.02, x + u - 0.03, z + 0.1, z + 0.17, y - 0.036, "paper")
                        elif a == "tin":
                            for q in range(2 if room_ > 0.21 else 1):
                                m.cyl(0.038, 0.1, (x + u / 2, y, z + 0.02 + q * 0.102), c, sides=10)
                        elif a == "jar":
                            m.cyl(0.04, 0.13, (x + u / 2, y, z + 0.02), c, sides=10)
                            m.cyl(0.042, 0.02, (x + u / 2, y, z + 0.15), "white a", sides=10)
                        elif a == "bottle":
                            bottle(m, x + u / 2, y, z + 0.02, c, min(room_, 0.26), 0.04)
                        elif a == "roll":
                            for q in range(2 if room_ > 0.23 else 1):
                                m.cyl(0.055, 0.11, (x + u / 2, y, z + 0.02 + q * 0.112), "white a", sides=12)
                        else:
                            m.box((u - 0.01, 0.16, 0.05), (x + u / 2, y, z + 0.02), c)
                            for q in range(4):
                                m.box(
                                    (0.03, 0.1, 0.02),
                                    (x + 0.035 + q * 0.035, y, z + 0.06),
                                    pick.choice(GOODS),
                                )
                    x += u
                x += 0.012


def drinks_cooler(m, doors=2, seed=1, on=True):
    """Tall glass-fronted fridges; the glass is not drawn, the frames are."""
    w = doors * 0.72
    pick = C(seed)
    m.solid(-w / 2, w / 2, -0.36, 0.36, 0, 2.05)
    m.box((w, 0.05, 2.05), (0, 0.33, 0), "plastic grey")
    for s in (-1, 1):
        m.box((0.05, 0.7, 2.05), (s * (w / 2 - 0.025), 0, 0), "plastic grey")
    m.box((w, 0.7, 0.16), (0, 0, 0), "dark")
    m.box((w, 0.7, 0.28), (0, 0, 1.8), "sign blue")
    m.quad(-w / 2 + 0.1, w / 2 - 0.1, 1.86, 2.02, -0.353, "sky blue")
    m.text("COLD DRINKS", (0, -0.36, 1.88), 0.12, "white a", "poster", 0.004)
    for i in range(doors):
        a, b = -w / 2 + i * 0.72 + 0.02, -w / 2 + (i + 1) * 0.72 - 0.02
        for x in (a + 0.02, b - 0.02):
            m.box((0.045, 0.04, 1.62), (x, -0.34, 0.17), "dark")
        for z in (0.17, 1.75):
            m.box((b - a, 0.04, 0.045), ((a + b) / 2, -0.34, z), "dark")
        m.tube([(b - 0.06, -0.38, 0.8), (b - 0.06, -0.38, 1.2)], 0.012, "chrome")
        for r in range(5):
            z = 0.2 + r * 0.31
            m.box((b - a, 0.55, 0.012), ((a + b) / 2, 0, z), "chrome")
            x = a + 0.07
            while x < b - 0.06:
                c, h = pick.choice(
                    (
                        ("red", 0.2),
                        ("lemon", 0.2),
                        ("bottle clear", 0.23),
                        ("pistachio", 0.2),
                        ("orange", 0.2),
                        ("sky blue", 0.23),
                        ("bottle brown", 0.22),
                        ("white a", 0.22),
                    )
                )
                for _ in range(pick.randrange(1, 4)):
                    if x > b - 0.06:
                        break
                    if pick.random() > 0.22:
                        for y in (-0.24, -0.12):
                            bottle(
                                m, x, y, z + 0.012, c, h, 0.032, label="paper" if c != "white a" else "red"
                            )
                    x += 0.072


def till_counter(m, w=2.2, front="wood red", seed=1, things=True):
    m.solid(-w / 2, w / 2, -0.32, 0.32, 0, 1.0)
    m.box((w, 0.56, 0.94), (0, 0.02, 0), front)
    m.box((w + 0.02, 0.62, 0.05), (0, 0, 0.95), "lino")
    m.box((w, 0.02, 0.12), (0, -0.27, 0), "dark")
    n = int(w / 0.5)
    for i in range(n):
        m.box((w / n - 0.05, 0.012, 0.66), (-w / 2 + w * (i + 0.5) / n, -0.265, 0.2), "wood dark")
    if not things:
        return
    pick = C(seed)
    X = -w / 2 + 0.32
    for r in range(3):  # sweets on steps
        m.box((0.5, 0.1, 0.06 + r * 0.06), (X, -0.2 + r * 0.1, 1.0), "chrome")
        for k in range(8):
            m.box(
                (0.045, 0.08, 0.03),
                (X - 0.2 + k * 0.058, -0.2 + r * 0.1, 1.06 + r * 0.06),
                pick.choice(GOODS),
            )
    m.lathe([(0.07, 0), (0.075, 0.1), (0.06, 0.16)], (X + 0.5, -0.12, 1.0), "bottle clear", 12)
    for k in range(12):
        m.ball(
            0.018,
            (X + 0.5 + pick.uniform(-0.04, 0.04), -0.12 + pick.uniform(-0.04, 0.04), 1.03 + k * 0.008),
            pick.choice(("red", "lemon", "pistachio")),
            1,
            6,
        )
    m.box((0.12, 0.08, 0.13), (w / 2 - 0.2, -0.18, 1.0), "yellow")
    m.quad(w / 2 - 0.25, w / 2 - 0.15, 1.05, 1.1, -0.222, "dark")


def cigarette_wall(m, w=1.8, seed=4):
    pick = C(seed)
    m.box((w, 0.16, 1.0), (0, 0, 0), "white b")
    m.box((w, 0.2, 0.2), (0, -0.02, 1.0), "red")
    m.text("PLEASE PAY FIRST", (0, -0.125, 1.05), 0.11, "cream", "poster", 0.003)
    for r in range(7):
        for k in range(int((w - 0.08) / 0.058)):
            if pick.random() > 0.1:
                m.box(
                    (0.053, 0.03, 0.09),
                    (-w / 2 + 0.05 + k * 0.058, -0.085, 0.04 + r * 0.135),
                    pick.choice(("red", "white a", "navy", "leaf dark", "brass", "white a")),
                )


def atm(m):
    m.solid(-0.24, 0.24, -0.28, 0.28, 0, 1.4)
    m.soft((0.48, 0.5, 0.95), (0, 0.03, 0), "navy", 0.02)
    m.soft((0.48, 0.42, 0.5), (0, 0.07, 0.92), "navy", 0.03)
    m.quad(-0.15, 0.15, 1.12, 1.34, -0.142, "screen")
    m.box((0.4, 0.2, 0.03), (0, -0.18, 0.95), "steel")
    for k in range(12):
        m.box((0.03, 0.02, 0.008), (-0.05 + (k % 3) * 0.045, -0.22 + (k // 3) * 0.035, 0.98), "paper")
    m.box((0.5, 0.3, 0.25), (0, 0.1, 1.42), "yellow")
    m.text("ATM", (0, -0.055, 1.46), 0.16, "navy", "poster", 0.004)
    m.quad(-0.16, 0.0, 0.62, 0.84, -0.222, "paper")


def vending(m, name="Zuzu", tone="red", seed=1, on=False):
    m.solid(-0.45, 0.45, -0.4, 0.4, 0, 1.85)
    m.soft((0.9, 0.78, 1.85), (0, 0.01, 0), tone, 0.03)
    m.box((0.62, 0.02, 1.5), (-0.1, -0.385, 0.28), "screen")
    pick = C(seed)
    for r in range(6):
        for k in range(4):
            m.quad(
                -0.38 + k * 0.14,
                -0.27 + k * 0.14,
                0.45 + r * 0.22,
                0.6 + r * 0.22,
                -0.398,
                pick.choice(GOODS),
            )
    m.box((0.16, 0.02, 0.4), (0.33, -0.385, 0.95), "steel")
    m.quad(0.28, 0.38, 1.24, 1.31, -0.397, "led green")
    m.box((0.5, 0.02, 0.16), (-0.1, -0.39, 0.08), "dark")
    m.text(name, (0, -0.4, 1.66), 0.13, "cream", "script", 0.004)


def change_machine(m):
    m.box((0.4, 0.22, 0.7), (0, -0.11, 0), "steel bright")
    m.quad(-0.17, 0.17, 0.48, 0.66, -0.222, "yellow")
    m.text("CHANGE", (0, -0.225, 0.52), 0.09, "dark", "poster", 0.002)
    m.box((0.14, 0.02, 0.03), (0, -0.23, 0.36), "dark")
    m.box((0.2, 0.05, 0.1), (0, -0.24, 0.08), "dark")
    m.quad(-0.17, 0.1, 0.15, 0.3, -0.223, "paper")


def record_bin(m, seed=1, w=1.5):
    """Records on edge, sorted by dividers."""
    pick = C(seed)
    d = 0.72
    m.solid(-w / 2, w / 2, -d / 2, d / 2, 0, 0.85)
    for x in (-w / 2 + 0.05, w / 2 - 0.05):
        for y in (-d / 2 + 0.05, d / 2 - 0.05):
            m.box((0.05, 0.05, 0.5), (x, y, 0), "wood dark")
    m.box((w, d, 0.03), (0, 0, 0.5), "wood pale")
    m.box((w, 0.02, 0.24), (0, -d / 2, 0.5), "wood pale")
    m.box((w, 0.02, 0.4), (0, d / 2, 0.5), "wood pale")
    n = int(w / 0.37)
    for i in range(n + 1):
        m.box((0.018, d, 0.3), (-w / 2 + w * i / n, 0, 0.5), "wood pale")
    for i in range(n):
        x = -w / 2 + w * (i + 0.5) / n
        y = -d / 2 + 0.06
        lean = pick.uniform(-22, -14)
        while y < d / 2 - 0.1:
            with m.turned((lean, 0, 0), (x, y, 0.53)):
                if pick.random() < 0.05:
                    m.box((0.30, 0.004, 0.37), (0, 0, 0), "white a")
                    m.quad(-0.1, 0.1, 0.33, 0.36, -0.003, "dark")
                else:
                    m.box((0.31, 0.006, 0.31), (0, 0, 0), pick.choice(COVERS))
            y += pick.uniform(0.011, 0.024)
        with m.turned((lean - 3, 0, 0), (x, -d / 2 + 0.045, 0.53)):
            c = pick.choice(COVERS)
            m.box((0.31, 0.004, 0.31), (0, 0, 0), c)
            m.cyl(
                0.09,
                0.002,
                (pick.uniform(-0.04, 0.04), -0.004, 0.15),
                pick.choice(("cream", "orange", "dark", "strawberry")),
                axis="y",
                sides=14,
            )
    for k in range(n):
        m.box((0.3, 0.3, 0.05), (-w / 2 + 0.2 + k * 0.36, 0, 0.1), pick.choice(("card", "card dark")))


def turntable(m):
    m.soft((0.44, 0.35, 0.09), (0, 0, 0), "wood dark", 0.015)
    m.cyl(0.15, 0.015, (-0.05, 0, 0.09), "black", sides=30)
    m.cyl(0.05, 0.017, (-0.05, 0, 0.09), "orange", sides=16)
    m.tube([(0.16, 0.12, 0.13), (0.15, -0.04, 0.125), (0.07, -0.09, 0.115)], 0.006, "chrome", 5)
    m.cyl(0.03, 0.04, (0.16, 0.12, 0.09), "chrome", sides=12)


def headphones(m, x, y, z):
    m.tube(
        [
            (x + 0.08 * math.cos(math.radians(a)), y, z + 0.1 + 0.09 * math.sin(math.radians(a)))
            for a in range(0, 181, 20)
        ],
        0.008,
        "dark",
        5,
    )
    for s in (-1, 1):
        m.cyl(0.04, 0.03, (x + s * 0.08 - 0.015, y, z + 0.09), "dark", axis="x", sides=12)


def glass_case(m, w=1.6, seed=1, kind="pawn"):
    """A counter one looks into: frames, shelves, what is for sale."""
    pick = C(seed)
    m.solid(-w / 2, w / 2, -0.28, 0.28, 0, 1.0)
    m.box((w, 0.54, 0.42), (0, 0, 0), "wood dark")
    for x in (-w / 2 + 0.015, w / 2 - 0.015):
        for y in (-0.255, 0.255):
            m.box((0.03, 0.03, 0.55), (x, y, 0.42), "brass")
    for y in (-0.255, 0.255):
        m.box((w, 0.03, 0.03), (0, y, 0.96), "brass")
    m.box((w, 0.02, 0.54), (0, 0.26, 0.42), "wood dark")
    m.box((w - 0.04, 0.5, 0.012), (0, 0, 0.43), "velvet" if kind == "pawn" else "white a")
    m.box((w - 0.04, 0.36, 0.012), (0, 0.06, 0.7), "bottle clear")
    for z in (0.445, 0.715):
        x = -w / 2 + 0.1
        while x < w / 2 - 0.08:
            k = pick.randrange(5)
            if k == 0:
                m.cyl(0.024, 0.012, (x, 0, z), "brass", sides=14)
                m.cyl(0.02, 0.014, (x, 0, z), "paper", sides=14)
                m.box((0.016, 0.18, 0.004), (x, 0, z), "wood dark")  # a watch
            elif k == 1:
                m.box((0.08, 0.08, 0.03), (x, 0.02, z), "navy")
                m.tube(
                    [
                        (x + 0.018 * math.cos(q * 0.7), 0.02, z + 0.05 + 0.018 * math.sin(q * 0.7))
                        for q in range(10)
                    ],
                    0.003,
                    "brass",
                    4,
                )  # a ring
            elif k == 2:
                m.soft((0.12, 0.07, 0.06), (x, 0, z), "dark", 0.01)
                m.cyl(0.025, 0.05, (x, -0.08, z + 0.03), "dark", axis="y", sides=12)  # a camera
            elif k == 3:
                m.tube(
                    [(x + 0.05 * math.cos(q * 0.5), 0.05 * math.sin(q * 0.5), z + 0.005) for q in range(13)],
                    0.004,
                    "brass",
                    4,
                )
            else:
                m.box((0.16, 0.02, 0.004), (x, 0.03, z), "chrome")
                m.box((0.08, 0.03, 0.016), (x + 0.09, 0.03, z), "wood red")  # a knife
            m.box((0.03, 0.02, 0.02), (x + 0.03, -0.16, z), "paper")
            x += pick.uniform(0.15, 0.24)


def gelato_case(m, w=2.6):
    """The counter of the ices: twelve tubs, each with its heap and its scoop."""
    m.solid(-w / 2, w / 2, -0.45, 0.45, 0, 1.25)
    m.soft((w, 0.9, 0.82), (0, 0, 0), "strawberry", 0.05)
    m.box((w + 0.01, 0.02, 0.08), (0, -0.45, 0.1), "vanilla")
    m.box((w + 0.01, 0.02, 0.08), (0, -0.45, 0.66), "pistachio")
    m.box((w - 0.06, 0.8, 0.03), (0, 0, 0.82), "chrome")
    tones = (
        "strawberry",
        "pistachio",
        "vanilla",
        "chocolate",
        "lemon",
        "peach",
        "sky blue",
        "maroon",
        "mint",
        "waffle",
        "white c",
        "orange",
    )
    names = (
        "BERRY",
        "PISTACHIO",
        "PLAIN",
        "CHOCOLATE",
        "LEMON",
        "PEACH",
        "BLUEBERRY",
        "CHERRY",
        "MINT",
        "CONE",
        "MILK",
        "ORANGE",
    )
    for i in range(12):
        x, y = -w / 2 + 0.24 + (i % 6) * (w - 0.48) / 5, -0.2 + (i // 6) * 0.36
        m.box((0.36, 0.3, 0.012), (x, y, 0.85), "steel bright")
        c = tones[i]
        pick = C(i)
        [
            m.ball(
                0.075 * pick.uniform(0.8, 1.2),
                (x + pick.uniform(-0.1, 0.1), y + pick.uniform(-0.07, 0.07), 0.89 + pick.uniform(0, 0.05)),
                c,
                0.75,
                10,
            )
            for _ in range(8)
        ]
        with m.turned((0, 35, 40), (x + 0.08, y, 0.93)):
            m.cyl(0.012, 0.16, (0, 0, 0), "chrome", sides=6)
        m.box((0.2, 0.006, 0.05), (x, y - 0.165, 0.87), "paper")
        m.text(names[i], (x, y - 0.17, 0.88), 0.028, "dark", "poster", 0.001)
    for s in (-1, 1):
        m.tube(
            [
                (s * (w / 2 - 0.02), 0.4, 0.82),
                (s * (w / 2 - 0.02), 0.38, 1.22),
                (s * (w / 2 - 0.02), -0.1, 1.3),
                (s * (w / 2 - 0.02), -0.44, 1.0),
                (s * (w / 2 - 0.02), -0.44, 0.82),
            ],
            0.012,
            "chrome",
            6,
        )
    m.tube([(-w / 2, -0.1, 1.3), (w / 2, -0.1, 1.3)], 0.012, "chrome", 6)
    m.tube([(-w / 2, -0.44, 1.0), (w / 2, -0.44, 1.0)], 0.012, "chrome", 6)
    for k in range(3):
        m.cyl(0.045, 0.3, (w / 2 - 0.3 + k * 0.1, 0.36, 0.85), "waffle", 0.05, sides=10)


def coffee_station(m, w=1.5):
    m.solid(-w / 2, w / 2, -0.3, 0.3, 0, 0.9)
    m.box((w, 0.58, 0.86), (0, 0.01, 0), "wood red")
    m.box((w + 0.02, 0.62, 0.04), (0, 0, 0.86), "tile black")
    for x in (-w / 2 + 0.2, -w / 2 + 0.5):
        m.soft((0.24, 0.34, 0.44), (x, 0.08, 0.9), "steel bright", 0.02)
        m.cyl(0.07, 0.16, (x, -0.03, 0.93), "chocolate", 0.06, sides=14)
        m.quad(x - 0.06, x + 0.06, 1.24, 1.3, -0.092, "led red")
    for k in range(12):
        m.cyl(0.042, 0.02, (w / 2 - 0.5, 0.05, 0.9 + k * 0.02), "white a", 0.046, sides=12)
    for k, c in enumerate(("cream", "red", "chocolate")):
        m.cyl(0.045, 0.3, (w / 2 - 0.35 + k * 0.11, 0.12, 0.9), c, sides=12)
    m.box((0.3, 0.2, 0.08), (w / 2 - 0.25, -0.15, 0.9), "chrome")
    for k in range(7):
        m.box(
            (0.035, 0.05, 0.06),
            (w / 2 - 0.37 + k * 0.04, -0.15, 0.95),
            ("white a", "strawberry", "yellow", "sky blue")[k % 4],
        )
    bill(m, "n", 0.3, 0, 1.45, w * 0.8, 0.4, "chocolate", "COFFEE  ANY SIZE  1.49", "cream")


def magazine_rack(m, w=1.0, seed=3):
    pick = C(seed)
    m.solid(-w / 2, w / 2, -0.15, 0.15, 0, 1.5)
    m.box((w, 0.02, 1.5), (0, 0.13, 0), "steel")
    for r in range(4):
        m.box((w, 0.015, 0.1), (0, -0.13 + r * 0.055, 0.15 + r * 0.32), "steel")
    for r in range(4):
        for k in range(int(w / 0.17)):
            if pick.random() > 0.1:
                m.add(
                    [
                        (-w / 2 + 0.03 + k * 0.165, -0.11 + r * 0.055, 0.17 + r * 0.32),
                        (-w / 2 + 0.18 + k * 0.165, -0.11 + r * 0.055, 0.17 + r * 0.32),
                        (-w / 2 + 0.18 + k * 0.165, -0.05 + r * 0.055, 0.43 + r * 0.32),
                        (-w / 2 + 0.03 + k * 0.165, -0.05 + r * 0.055, 0.43 + r * 0.32),
                    ],
                    [(0, 1, 2, 3)],
                    pick.choice(COVERS),
                )


# ------------------------------------------------ kitchens of trade, bars
def steel_table(m, w=1.5, d=0.7, shelf=True):
    m.solid(-w / 2, w / 2, -d / 2, d / 2, 0, 0.9)
    m.soft((w, d, 0.04), (0, 0, 0.86), "steel bright", 0.008)
    m.box((w - 0.06, d - 0.08, 0.025), (0, 0, 0.22), "steel bright")
    for x in (-w / 2 + 0.05, w / 2 - 0.05):
        for y in (-d / 2 + 0.05, d / 2 - 0.05):
            m.cyl(0.022, 0.86, (x, y, 0), "steel bright", sides=8)
    m.box((w, 0.02, 0.1), (0, d / 2 - 0.01, 0.9), "steel bright")


def fryer(m, seed=1):
    m.solid(-0.4, 0.4, -0.4, 0.4, 0, 1.1)
    m.soft((0.8, 0.78, 0.9), (0, 0.01, 0.05), "steel bright", 0.015)
    m.box((0.76, 0.1, 0.3), (0, 0.35, 0.95), "steel bright")
    for x in (-0.19, 0.19):
        m.box((0.32, 0.5, 0.01), (x, -0.04, 0.948), "whisky")
    for x in (-0.19, 0.19):
        m.box((0.24, 0.3, 0.12), (x, -0.02, 1.0), "chrome")
        m.tube([(x, -0.17, 1.1), (x, -0.5, 1.16)], 0.012, "dark")
    for x in (-0.19, 0.19):
        m.cyl(0.025, 0.02, (x, -0.39, 0.75), "red", axis="y", sides=10)
    for k in range(10):
        m.ball(
            0.035,
            (-0.19 + C(k).uniform(-0.09, 0.09), -0.02 + C(k + 5).uniform(-0.11, 0.11), 1.1),
            "orange",
            0.8,
            7,
        )


def grill(m, w=1.2):
    m.solid(-w / 2, w / 2, -0.4, 0.4, 0, 0.95)
    m.soft((w, 0.8, 0.8), (0, 0, 0.1), "steel bright", 0.015)
    m.box((w - 0.06, 0.62, 0.025), (0, 0.02, 0.9), "iron")
    m.box((w, 0.02, 0.18), (0, 0.39, 0.9), "steel bright")
    for k in range(int(w / 0.2) - 1):
        m.cyl(0.025, 0.02, (-w / 2 + 0.15 + k * 0.2, -0.42, 0.78), "dark", axis="y", sides=10)
    for k in range(5):
        m.cyl(0.055, 0.02, (-0.35 + (k % 3) * 0.16, -0.05 + (k // 3) * 0.17, 0.925), "chocolate", sides=12)
    m.box((0.1, 0.12, 0.004), (0.3, -0.1, 0.926), "steel bright")
    m.tube([(0.3, -0.16, 0.93), (0.36, -0.36, 0.98)], 0.009, "wood dark")


def hood(m, w=2.4):
    m.prism(
        [(-w / 2, 0), (w / 2, 0), (w / 2 - 0.25, 0.55), (-w / 2 + 0.25, 0.55)], -0.55, 0.4, "steel bright"
    )
    m.box((w - 0.1, 0.9, 0.02), (0, -0.07, -0.005), "iron")
    m.box((0.5, 0.5, 0.5), (0, 0.1, 0.5), "steel bright")


def deep_sink(m):
    m.solid(-0.6, 0.6, -0.32, 0.32, 0, 0.9)
    m.box((1.2, 0.64, 0.3), (0, 0, 0.58), "steel bright")
    for s in (-1, 1):
        m.box((0.5, 0.5, 0.004), (s * 0.28, -0.02, 0.882), "plastic grey")
    for x in (-0.55, 0.55):
        for y in (-0.27, 0.27):
            m.cyl(0.022, 0.6, (x, y, 0), "steel bright", sides=8)
    m.tube([(0, 0.28, 0.88), (0, 0.28, 1.35), (0, 0.05, 1.35), (0, -0.02, 1.15)], 0.014, "chrome")
    for k in range(6):
        m.cyl(0.13, 0.015, (-0.28 + k * 0.008, -0.02, 0.84 + k * 0.016), "white c", sides=16)
    bottle(m, 0.5, 0.26, 0.88, "pistachio", 0.22, 0.035)


def walk_in(m):
    m.solid(-0.65, 0.65, -0.1, 0.1, 0, 2.2)
    m.box((1.3, 0.16, 2.2), (0, 0.02, 0), "steel bright")
    m.soft((1.0, 0.08, 2.0), (0, -0.1, 0.06), "steel bright", 0.02)
    m.box((0.06, 0.08, 0.3), (0.4, -0.17, 0.95), "chrome")
    for z in (0.35, 1.65):
        m.box((0.12, 0.05, 0.1), (-0.5, -0.14, z), "chrome")
    m.box((0.16, 0.02, 0.1), (0.4, -0.08, 1.6), "dark")
    m.quad(0.34, 0.46, 1.62, 1.68, -0.1455, "led red")


def booth(m, paint="red", table_="cream", length=1.25):
    m.solid(-1.15, -0.5, -length / 2, length / 2, 0, 1.05)
    m.solid(0.5, 1.15, -length / 2, length / 2, 0, 1.05)
    m.solid(-0.36, 0.36, -0.6, 0.6, 0, 0.75)
    for s in (-1, 1):
        m.soft((0.55, length, 0.45), (s * 0.78, 0, 0), paint, 0.04)
        m.soft((0.14, length, 1.1), (s * 1.08, 0, 0), paint, 0.04)
        m.box((0.16, length + 0.02, 0.05), (s * 1.08, 0, 1.08), "chrome")
        for k in range(1, 5):
            m.box((0.006, 0.012, 0.5), (s * 1.005, -length / 2 + length * k / 5, 0.5), "burgundy")
    m.soft((0.72, 1.2, 0.05), (0, 0.02, 0.7), table_, 0.02)
    m.box((0.73, 1.21, 0.02), (0, 0.02, 0.71), "chrome")
    m.cyl(0.04, 0.7, (0, 0, 0), "chrome")
    m.cyl(0.25, 0.03, (0, 0, 0), "chrome", 0.2)
    for x, c in ((0.12, "red"), (0.04, "yellow")):
        m.cyl(0.03, 0.14, (x, 0.5, 0.75), c, 0.015)
    m.box((0.12, 0.07, 0.11), (-0.1, 0.5, 0.75), "chrome")
    m.box((0.09, 0.045, 0.1), (-0.1, 0.5, 0.77), "white a")
    for k, c in enumerate(("white a", "dark")):
        m.cyl(0.018, 0.07, (-0.22 + k * 0.045, 0.5, 0.75), c, sides=8)
    m.box((0.16, 0.012, 0.24), (0.24, 0.5, 0.75), "poster b")


def disco_ball(m):
    m.tube([(0, 0, 0), (0, 0, -0.5)], 0.008, "chrome", 5)
    r = 0.3
    n, k = 14, 24
    for i in range(n):
        for j in range(k):
            for p, p1, q, q1 in [
                (
                    math.pi * i / n + 0.01,
                    math.pi * (i + 1) / n - 0.008,
                    math.tau * j / k + 0.008,
                    math.tau * (j + 1) / k - 0.008,
                )
            ]:
                m.add(
                    [
                        (r * math.sin(a) * math.cos(b), r * math.sin(a) * math.sin(b), -0.8 + r * math.cos(a))
                        for a, b in ((p, q), (p1, q), (p1, q1), (p, q1))
                    ],
                    [(0, 1, 2, 3)],
                    ("mirror", "chrome")[(i + j) % 2],
                )


def dressing_table(m, lit=False, seed=1):
    pick = C(seed)
    w = 1.3
    m.solid(-w / 2, w / 2, -0.25, 0.25, 0, 0.78)
    m.soft((w, 0.5, 0.04), (0, 0, 0.74), "white b", 0.01)
    for s in (-1, 1):
        m.box((0.36, 0.44, 0.7), (s * (w / 2 - 0.2), 0.02, 0.02), "tile pink")
    m.box((w - 0.1, 0.03, 0.9), (0, 0.24, 0.85), "white b")
    m.quad(-w / 2 + 0.14, w / 2 - 0.14, 0.95, 1.67, 0.222, "mirror")
    g_ = "bulb lit" if lit else "tube off"
    for x in (-w / 2 + 0.09, w / 2 - 0.09):
        for z in (0.95, 1.12, 1.29, 1.46, 1.63):
            m.ball(0.028, (x, 0.215, z), g_, 1, 8)
    for k in range(1, 6):
        m.ball(0.028, (-w / 2 + 0.09 + k * (w - 0.18) / 6, 0.215, 1.7), g_, 1, 8)
    for k in range(13):
        x, y = pick.uniform(-w / 2 + 0.08, w / 2 - 0.08), pick.uniform(-0.16, 0.14)
        h = pick.uniform(0.04, 0.16)
        m.cyl(
            pick.uniform(0.012, 0.035),
            h,
            (x, y, 0.78),
            pick.choice(("strawberry", "brass", "white a", "black", "lilac", "velvet")),
            sides=9,
        )
    for k in range(3):
        m.quad(
            -0.4 + k * 0.11, -0.31 + k * 0.11, 1.48, 1.6, 0.219, pick.choice(("paper", "yellow", "sky blue"))
        )
    m.box((0.22, 0.12, 0.012), (-0.2, -0.12, 0.78), "paper")
    for k in range(4):
        m.box((0.01, 0.09, 0.008), (0.1 + k * 0.03, -0.12, 0.785), "wood pale")


def wig(m, tone="orange"):
    m.cyl(0.07, 0.02, (0, 0, 0), "wood pale", sides=12)
    m.cyl(0.02, 0.1, (0, 0, 0.02), "wood pale", sides=8)
    m.ball(0.09, (0, 0, 0.2), "tan c", 1.25, 12)
    pick = C(len(tone))
    for q in (k * 0.55 for k in range(12)):
        if math.sin(q) > -0.5:
            m.ball(
                0.07,
                (
                    0.09 * math.cos(q) * pick.uniform(0.8, 1.1),
                    0.03 + 0.08 * math.sin(q),
                    0.22 + 0.09 * pick.uniform(-1.1, 0.8),
                ),
                tone,
                1,
                8,
            )


# ------------------------------------------------ the garage
def tool_chest(m, paint="red"):
    m.solid(-0.4, 0.4, -0.25, 0.25, 0, 1.35)
    m.soft((0.8, 0.48, 0.8), (0, 0.01, 0.1), paint, 0.015)
    m.soft((0.78, 0.42, 0.42), (0, 0.03, 0.92), paint, 0.015)
    for k in range(5):
        m.box((0.74, 0.012, 0.1), (0, -0.235, 0.16 + k * 0.145), paint)
    for k in range(5):
        m.box((0.6, 0.02, 0.012), (0, -0.248, 0.24 + k * 0.145), "chrome")
    for k in range(4):
        m.box((0.72, 0.012, 0.07), (0, -0.185, 0.96 + k * 0.09), paint)
    for k in range(4):
        m.box((0.5, 0.02, 0.01), (0, -0.197, 1.01 + k * 0.09), "chrome")
    for x in (-0.36, 0.32):
        for y in (-0.18, 0.18):
            m.cyl(0.05, 0.04, (x, y, 0.05), "dark", axis="x", sides=12)
    m.box((0.22, 0.02, 0.02), (0.1, -0.1, 1.345), "chrome")
    m.quad(-0.3, -0.12, 1.2, 1.28, -0.1935, "yellow")


def workbench(m, w=2.2, seed=1):
    pick = C(seed)
    m.solid(-w / 2, w / 2, -0.35, 0.35, 0, 0.9)
    m.box((w, 0.7, 0.07), (0, 0, 0.84), "wood")
    for x in (-w / 2 + 0.08, w / 2 - 0.08):
        for y in (-0.28, 0.28):
            m.box((0.09, 0.09, 0.84), (x, y, 0), "wood dark")
    m.box((w - 0.1, 0.6, 0.03), (0, 0, 0.25), "wood dark")
    m.soft((0.16, 0.22, 0.14), (-w / 2 + 0.3, -0.2, 0.91), "navy", 0.02)
    m.box((0.2, 0.05, 0.06), (-w / 2 + 0.3, -0.33, 1.0), "steel")
    m.box((0.2, 0.05, 0.06), (-w / 2 + 0.3, -0.24, 1.0), "steel")
    m.tube([(-w / 2 + 0.2, -0.38, 0.98), (-w / 2 + 0.4, -0.38, 0.98)], 0.01, "steel")
    m.box((w, 0.02, 1.0), (0, 0.34, 1.05), "wood pale")
    for k in range(int(w / 0.13)):
        x, z = -w / 2 + 0.1 + k * 0.13, 1.35 + pick.uniform(-0.1, 0.35)
        t = pick.randrange(4)
        if t == 0:
            m.box((0.03, 0.02, 0.26), (x, 0.32, z), "steel bright")
            m.box((0.07, 0.02, 0.05), (x, 0.32, z + 0.25), "steel bright")
        elif t == 1:
            m.box((0.025, 0.025, 0.24), (x, 0.32, z), "wood red")
            m.box((0.13, 0.035, 0.045), (x, 0.32, z + 0.22), "iron")
        elif t == 2:
            m.cyl(0.014, 0.1, (x, 0.32, z), pick.choice(("red", "yellow")), sides=8)
            m.cyl(0.004, 0.15, (x, 0.32, z - 0.15), "chrome", sides=5)
        else:
            m.tube([(x - 0.03, 0.32, z), (x, 0.32, z + 0.12), (x - 0.02, 0.32, z + 0.2)], 0.01, "red", 5)
            m.tube([(x + 0.03, 0.32, z), (x, 0.32, z + 0.12), (x + 0.02, 0.32, z + 0.2)], 0.01, "red", 5)
    for k in range(12):
        x = pick.uniform(-w / 2 + 0.5, w / 2 - 0.1)
        [
            lambda: can(m, x, 0.1, 0.91, pick.choice(GOODS), 0.1),
            lambda: m.cyl(0.05, 0.03, (x, -0.1, 0.91), "iron", sides=8),
            lambda: m.box((0.18, 0.03, 0.02), (x, -0.15, 0.91), "steel bright"),
            lambda: m.box((0.14, 0.1, 0.06), (x, 0.08, 0.91), pick.choice(("card", "red", "navy"))),
        ][k % 4]()
    clothes(m, w / 2 - 0.4, -0.1, 0.91, 3, 2, 0.06, ("rust cloth", "grey cloth"))


def engine(m):
    m.solid(-0.4, 0.4, -0.4, 0.4, 0, 1.0)
    for x in (-0.3, 0.3):
        m.tube([(x, -0.4, 0.08), (x, 0.4, 0.08)], 0.025, "orange")
    m.tube([(-0.3, 0.3, 0.08), (0, 0.3, 0.75), (0.3, 0.3, 0.08)], 0.03, "orange")
    m.soft((0.42, 0.5, 0.3), (0, -0.05, 0.5), "iron", 0.04)
    for s in (-1, 1):
        m.soft((0.13, 0.46, 0.14), (s * 0.2, -0.05, 0.76), "red", 0.03)
    m.cyl(0.16, 0.1, (0, -0.08, 0.82), "chrome", sides=18)
    for s in (-1, 1):
        for k in range(4):
            m.cyl(0.022, 0.05, (s * 0.29, -0.2 + k * 0.11, 0.72), "steel", sides=6)
    m.cyl(0.1, 0.04, (0, -0.34, 0.62), "steel", axis="y", sides=16)
    m.cyl(0.07, 0.04, (0.16, -0.34, 0.75), "steel", axis="y", sides=14)


def tyre_wall(m, w=2.4, seed=1):
    m.solid(-w / 2, w / 2, -0.3, 0.3, 0, 2.1)
    for x in (-w / 2, 0, w / 2):
        m.box((0.05, 0.5, 2.1), (x, 0, 0), "steel")
    for y in (-0.2, 0.2):
        for z in (0.1, 0.85, 1.6):
            m.box((w, 0.04, 0.04), (0, y, z), "steel")
    for z in (0.12, 0.87):
        for x in (-w / 2 + 0.08 + k * 0.24 for k in range(int(w / 0.24) - 1)):
            (
                m.tube(
                    [
                        (x + 0.2, 0.0 + 0.27 * math.cos(q * 0.4488), z + 0.4 + 0.27 * math.sin(q * 0.4488))
                        for q in range(15)
                    ],
                    0.095,
                    "black",
                    7,
                )
            )


def calendar(m):
    m.quad(-0.17, 0.17, 0, 0.5, -0.004, "paper")
    m.quad(-0.15, 0.15, 0.24, 0.48, -0.006, "sky blue")
    m.quad(-0.15, 0.15, 0.24, 0.31, -0.0065, "olive")
    m.soft((0.13, 0.004, 0.05), (0, -0.007, 0.31), "candy red", 0.01)
    for k in range(35):
        m.quad(
            -0.14 + (k % 7) * 0.04,
            -0.112 + (k % 7) * 0.04,
            0.03 + (k // 7) * 0.036,
            0.055 + (k // 7) * 0.036,
            -0.006,
            "red" if k == 17 else "newsprint",
        )


# ------------------------------------------------ the motel's office
def key_rack(m):
    m.box((0.9, 0.025, 0.6), (0, 0, 0), "wood dark")
    for k in range(14):
        m.ball(0.008, (-0.36 + (k % 7) * 0.12, -0.02, 0.46 - (k // 7) * 0.26), "brass", 1, 6)
        if k not in (2, 5, 9, 11):
            m.box(
                (0.045, 0.012, 0.085),
                (-0.36 + (k % 7) * 0.12, -0.025, 0.35 - (k // 7) * 0.26),
                ("turquoise", "strawberry")[k // 7],
            )
            m.box((0.008, 0.004, 0.05), (-0.345 + (k % 7) * 0.12, -0.03, 0.3 - (k // 7) * 0.26), "brass")


def brochures(m):
    m.solid(-0.3, 0.3, -0.15, 0.15, 0, 1.4)
    m.box((0.62, 0.03, 1.4), (0, 0.12, 0), "wood pale")
    pick = C(8)
    for r in range(4):
        for k in range(4):
            m.box((0.13, 0.06, 0.05), (-0.225 + k * 0.15, 0.07, 0.2 + r * 0.27), "bottle clear")
            m.box(
                (0.1, 0.02 + 0.02 * (k % 2), 0.2),
                (-0.225 + k * 0.15, 0.07, 0.22 + r * 0.27),
                pick.choice(GOODS),
            )


def door_leaf(m, kind, w=0.9, h=2.08, paint="white a"):
    """A leaf around its foot's middle, its hinge at -x."""
    if kind == "flat":
        m.box((w, 0.04, h), (0, 0, 0), paint)
        for z, k in ((0.18, 0.32), (1.08, 0.4)):
            m.box((w * 0.66, 0.046, h * k), (0, 0, z), paint)
        for s in (-1, 1):
            m.ball(0.03, (w / 2 - 0.08, s * 0.06, 1.0), "brass", 1, 10)
        for s in (-1, 1):
            m.cyl(0.028, 0.005, (w / 2 - 0.08, s * 0.022 - 0.0025, 1.0), "brass", axis="y", sides=10)
    elif kind == "steel":
        m.box((w, 0.05, h), (0, 0, 0), paint)
        for s in (-1, 1):
            m.box((w * 0.75, 0.02, 0.06), (0, s * 0.045, 1.0), "chrome")
        m.box((w, 0.052, 0.22), (0, 0, 0.02), "steel bright")
        for _ in (0,):
            m.quad(-0.12, 0.12, 1.45, 1.7, -0.0265, "paper")
    elif kind == "shop":  # a frame whose glass is not drawn
        f = 0.09
        for x in (-w / 2 + f / 2, w / 2 - f / 2):
            m.box((f, 0.045, h), (x, 0, 0), paint)
        for z, q in ((0, 0.24), (h - f, f), (1.0, 0.05)):
            m.box((w - 2 * f, 0.045, q), (0, 0, z), paint)
        for s in (-1, 1):
            m.tube(
                [
                    (w / 2 - 0.14, s * 0.03, 0.95),
                    (w / 2 - 0.14, s * 0.07, 0.97),
                    (w / 2 - 0.14, s * 0.07, 1.3),
                    (w / 2 - 0.14, s * 0.03, 1.32),
                ],
                0.012,
                "chrome",
                6,
            )
        m.box((0.26, 0.006, 0.17), (-0.05, -0.03, 1.42), "red")
        m.text(
            "OPEN" if paint != "navy" else "CLOSED", (-0.05, -0.035, 1.47), 0.07, "white a", "poster", 0.001
        )
        m.tube([(-0.05, -0.03, 1.59), (-0.05, -0.02, h - 0.1)], 0.002, "dark", 3)
    elif kind == "swing":
        m.soft((w, 0.04, h - 0.1), (0, 0, 0.1), paint, 0.015)
        m.cyl(0.13, 0.046, (0, -0.023, 1.5), "chrome", axis="y", sides=20)
        m.cyl(0.105, 0.05, (0, -0.025, 1.5), "glass", axis="y", sides=20)
        m.box((w - 0.02, 0.046, 0.3), (0, 0, 0.12), "steel bright")


DOORS = {
    "door_shop_red": ("shop", 1.0, 2.36, "red"),
    "door_shop_teal": ("shop", 1.0, 2.36, "turquoise"),
    "door_shop_navy": ("shop", 1.0, 2.36, "navy"),
    "door_shop_orange": ("shop", 1.0, 2.36, "orange"),
    "door_shop_pink": ("shop", 1.0, 2.36, "strawberry"),
    "door_in": ("flat", 0.86, 2.05, "white b"),
    "door_wood": ("flat", 0.86, 2.05, "wood red"),
    "door_black": ("flat", 0.86, 2.05, "black"),
    "door_steel": ("steel", 0.96, 2.08, "plastic grey"),
    "door_swing": ("swing", 0.92, 2.08, "steel bright"),
    "door_velvet": ("swing", 1.1, 2.6, "velvet"),
    "door_motel": ("flat", 0.92, 2.12, "turquoise"),
    "door_motel_orange": ("flat", 0.92, 2.12, "orange"),
    "door_motel_yellow": ("flat", 0.92, 2.12, "yellow"),
}
WIDTH = {k: v[1] for k, v in DOORS.items()}

for name, a, k in (
    ("bed", (), dict()),
    ("bed_teal", (), dict(cover="carpet teal", second="peach")),
    ("bed_rust", (), dict(cover="rust cloth", second="cream")),
    ("bed_mustard", (), dict(cover="mustard", second="teal")),
    ("bed_slept", (), dict(cover="carpet teal", made=False, seed=3)),
    ("bed_slept_rust", (), dict(cover="rust cloth", made=False, seed=8)),
    ("bed_wide_slept", (1.6,), dict(cover="denim", second="cream", made=False, seed=5, head="wood pale")),
    ("bed_single_slept", (1.0,), dict(cover="lilac", second="sheet", pillows=1, made=False, seed=12)),
):
    prop(name, bed, *a, **k)
prop("cot", cot)
prop("mattress", mattress)
prop("sofa", sofa)
prop("sofa_teal", sofa, "teal", 1.8)
prop("sofa_leather", sofa, "chocolate", 1.9)
prop("armchair", armchair)
prop("armchair_mustard", armchair, "mustard")
prop("armchair_rust", armchair, "rust cloth")
prop("chair", chair)
prop("chair_teal", chair, "teal", "chrome")
prop("chair_pale", chair, "wood pale", "wood pale")
prop("plastic_chair", plastic_chair)
prop("plastic_chair_blue", plastic_chair, "sky blue")
prop("folding_chair", folding_chair)
prop("office_chair", office_chair)
prop("office_chair_red", office_chair, "maroon")
prop("stool", stool)
prop("bar_stool", bar_stool)
prop("rug", rug)
prop("rug_teal", rug, 2.4, 1.6, "teal", "mustard", "rust cloth")
prop("rug_round", rug, 1.7, 1.7, "rust cloth", "cream", "teal", True)
prop("mat", rug, 0.8, 0.5, "olive", "cream", "dark")
prop("mat_pink", rug, 0.7, 0.45, "tile pink", "white a", "tile pink")
prop("table", table)
prop("table_small", table, 0.8, 0.6)
prop("table_long", table, 2.2, 0.85, 0.8, "white b", "steel")
prop("table_steel", steel_table)
prop("round_table_black", round_table, 0.34, 0.74, "black")
prop("table_diner", round_table, 0.42, 0.74, "cream")
prop("coffee_table", coffee_table)
prop("nightstand", nightstand)
prop("nightstand_pale", nightstand, "wood pale")
prop("dresser", dresser)
prop("dresser_open", dresser, ajar=(1, 2))
prop("rack", rack)
prop("rack_shiny", rack, 1.7, 6, True)
prop("rack_shiny_b", rack, 1.3, 9, True)
prop("rack_coats", rack, 1.4, 4)
for i in (1, 2, 3):
    prop(f"bookcase_{i}", bookcase, 0.9, 1.9, i * 5)
prop("bookcase_low", bookcase, 1.1, 1.1, 31, "wood red")
for i, w in enumerate(("cartons", "cartons", "mixed", "tins", "linen", "bottles")):
    prop(f"metal_shelf_{'abcdef'[i]}", metal_shelf, 1.0, i + 3, w)
prop("crate", crate)
prop("crate_records", crate, "wood pale", "records", 4)
prop("crate_lemons", crate, "wood pale", "lemon")
prop("crate_oranges", crate, "wood pale", "orange", 3)
prop("crate_apples", crate, "wood pale", "red", 5)
prop("crate_limes", crate, "wood pale", "pistachio", 9)
for i in range(3):
    prop(f"cartons_{'abc'[i]}", cartons, i + 1, (4, 3, 2)[i])
prop("office_desk", office_desk)
prop("office_desk_small", office_desk, 1.15, "wood pale")
prop("filing_cabinet", filing_cabinet)
prop("filing_cabinet_shut", filing_cabinet, "plastic beige", None)
prop("safe", safe)
for n, w, h, c, o in (
    ("curtain_teal", 1.7, 1.5, "carpet teal b", 0.3),
    ("curtain_rust", 1.7, 1.5, "rust cloth", 0.45),
    ("curtain_shut", 1.7, 1.5, "mustard", 0.02),
    ("curtain_home", 1.4, 1.9, "sage", 0.55),
    ("curtain_door", 1.0, 2.1, "burgundy", 0.3),
):
    prop(n, curtain, w, h, c, o)
prop("toilet", toilet)
prop("toilet_up", toilet, True)
prop("basin", basin)
prop("basin_plain", basin, True, False)
prop("bathtub", bathtub)
prop("bathtub_pink", bathtub, "tile pink")
prop("bathtub_yellow", bathtub, "yellow")
prop("kitchen_sink", counter_run, 1.8, "sage", "lino", True)
prop("kitchen_small", counter_run, 1.0, "wood pale", "tile black", False, False, 7)
prop("stove", stove)
prop("fridge", fridge)
prop("fridge_mint", fridge, "tile mint", True, 6)
prop("fridge_steel", fridge, "steel bright", False)
prop("microwave", microwave)
prop("tv", tv)
prop("tv_big", tv, w=0.8)
prop("tv_flat", tv, True)
prop("washer", washer)
prop("washer_open", washer, True)
prop("dryers", dryers)
prop("dryers_open", dryers, True)
prop("water_heater", water_heater)
prop("mop", mop)
prop("bin_room", bin_)
prop("bin_small", bin_, "chrome", False, 0.32)
prop("bin_kitchen", bin_, "leaf dark", True, 0.85)
prop("trash_bag", bag)
prop("trash_bag_white", bag, "white a", 0.45)
prop("plant", plant)
prop("plant_small", plant, 5, 0.6, "turquoise")
prop("plant_tall", plant, 8, 1.7, "white b")
prop("plant_dead", plant, 3, 0.9, "rust", True)
for k in ("tube", "tray", "globe", "pendant", "industrial", "bulb", "bedside", "sconce"):
    prop(f"light_{k}_lit", lamp_piece, k, True)
    prop(f"light_{k}_out", lamp_piece, k, False)
for n, f in dict(
    fan=fan,
    register=register,
    phone=phone,
    computer=computer,
    clock=clock,
    extinguisher=extinguisher,
    pipes=pipes,
    electric_box=electric_box,
    suitcase=suitcase,
    cooler_box=cooler_box,
    guitar=guitar,
    amp=amp,
    bicycle=bicycle,
    magazine_rack=magazine_rack,
    atm=atm,
    change_machine=change_machine,
    turntable=turntable,
    gelato_case=gelato_case,
    coffee_station=coffee_station,
    cigarette_wall=cigarette_wall,
    fryer=fryer,
    grill=grill,
    hood=hood,
    deep_sink=deep_sink,
    walk_in=walk_in,
    disco_ball=disco_ball,
    tool_chest=tool_chest,
    workbench=workbench,
    engine=engine,
    tyre_wall=tyre_wall,
    calendar=calendar,
    key_rack=key_rack,
    brochures=brochures,
).items():
    prop(n if n != "cat" else "cat", f)
prop("phone_beige", phone, "plastic beige")
prop("suitcase_teal", suitcase, "teal")
prop("suitcase_open_red", suitcase, "candy red", True)
prop("cooler_shut", cooler_box, False)
prop("tool_chest_blue", tool_chest, "navy")
prop("bicycle_red", bicycle, "candy red")
prop("workbench_small", workbench, 1.5, 7)
prop("guitar_dark", guitar, "wood red")
prop("guitar_electric", guitar, "seafoam", True, True)
prop("guitar_electric_red", guitar, "candy red", True, True)
prop("guitar_hung", guitar, "whisky", False)
prop("guitar_hung_electric", guitar, "champagne", False, True)
prop("guitar_hung_white", guitar, "white c", False, True)
prop("speaker", speaker)
prop("speaker_tall", speaker, 1.7, 0.6)
prop("speaker_small", speaker, 0.32, 0.2)
prop("notice_board", notice_board)
prop("notice_board_small", notice_board, 0.6, 0.5, 7)
for i, k in enumerate(("snacks", "tins", "home", "sweets")):
    prop(f"gondola_{k}", gondola, i + 1, k)
prop("gondola_short", gondola, 11, "snacks", 1.2, 1.3)
prop("drinks_cooler", drinks_cooler)
prop("drinks_cooler_wide", drinks_cooler, 3, 5)
prop("drinks_cooler_one", drinks_cooler, 1, 9)
prop("till_counter", till_counter)
prop("till_counter_plain", till_counter, 1.8, "wood red", 1, False)
prop("till_counter_pink", till_counter, 1.6, "strawberry", 6)
prop("vending", vending)
prop("vending_soap", vending, "Suds", "turquoise", 8)
for i in range(4):
    prop(f"record_bin_{'abcd'[i]}", record_bin, 20 + i)
prop("glass_case", glass_case)
prop("glass_case_b", glass_case, 1.6, 8)
prop("booth", booth)
prop("wig_orange", wig)
prop("wig_blue", wig, "sky blue")
prop("wig_pink", wig, "strawberry")
prop("dressing_table_lit", dressing_table, True)
prop("dressing_table_out", dressing_table, False, 2)
