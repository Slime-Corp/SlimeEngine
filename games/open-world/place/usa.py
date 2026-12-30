"""What tells the country: its signs, its fences, its flags, what stands on its walks and on its roofs; and what a big storm leaves the day after."""

from core import *
from props import papers

MATERIALS.update(
    {
        "plastic orange": P(0.80, 0.17, 0.01, r=0.55),
        "chain": P(0.40, 0.41, 0.42, r=0.45, m=0.8),
        "flag red": P(0.44, 0.016, 0.030, r=0.9),
        "flag white": P(0.70, 0.69, 0.66, r=0.9),
        "flag blue": P(0.014, 0.026, 0.115, r=0.9),
        "faded red": P(0.30, 0.11, 0.08, r=0.95),
        "faded cream": P(0.44, 0.37, 0.27, r=0.95),
        "spray a": P(0.70, 0.10, 0.32, r=0.7),
        "spray b": P(0.08, 0.42, 0.60, r=0.7),
        "spray c": P(0.72, 0.55, 0.05, r=0.7),
        "steam steel": P(0.64, 0.17, 0.03, r=0.6),
    }
)


def post(m, h, r=0.03):
    m.cyl(r, h, (0, 0.035, 0), "steel", sides=8)


def disc(m, z, r, paint, n=28, y=0, edge="white a"):
    m.cyl(r, 0.012, (0, y - 0.012, z), edge, axis="y", sides=n)
    m.cyl(r * 0.93, 0.006, (0, y - 0.018, z), paint, axis="y", sides=n)


def octagon(m, z, r, paint):
    for k, c, y in ((1, "white a", 0), (0.92, paint, -0.006)):
        m.prism(
            [
                (
                    r * k * math.cos(math.radians(22.5 + 45 * i)),
                    z + r * k * math.sin(math.radians(22.5 + 45 * i)),
                )
                for i in range(8)
            ],
            y - 0.012,
            y,
            c,
        )


def plate(m, z, w, h, words, tone="white a", ink="sign red", font="plain", frame=None, high=None):
    m.box((w, 0.012, h), (0, -0.006, z), tone)
    if frame:
        for q in (z + 0.02, z + h - 0.032):
            m.box((w - 0.04, 0.004, 0.012), (0, -0.014, q), frame)
    m.text(words, (0, -0.015, z + h * 0.12), high or h * 0.76, ink, font, 0.003, wide=w * 0.84)


def sign_stop(m):
    post(m, 2.9)
    octagon(m, 2.45, 0.39, "sign red")
    m.text("STOP", (0, -0.022, 2.33), 0.24, "white a", "plain", 0.003, wide=0.62)
    m.box((0.10, 0.004, 0.10), (0.18, -0.022, 2.16), "yellow")


def sign_tow(m):
    post(m, 2.7)
    plate(m, 1.95, 0.46, 0.62, "NO\nPARKING\nANY TIME", "white a", "sign red")
    plate(m, 1.52, 0.46, 0.38, "TOW-AWAY\nZONE", "white a", "sign red")


def sign_hour(m):
    post(m, 2.6)
    plate(m, 1.95, 0.32, 0.48, "2 HOUR\nPARKING\n8AM-6PM", "white a", "sign green", frame="sign green")
    plate(m, 1.62, 0.32, 0.28, "EXCEPT SUN", "white a", "sign green")


def sign_speed(m):
    post(m, 2.9)
    plate(m, 2.05, 0.60, 0.76, "SPEED\nLIMIT\n25", "white a", "black", frame="black")


def sign_route(m):
    post(m, 3.4)
    disc(m, 2.95, 0.36, "sign blue")
    for a in (0, math.pi):
        m.tube(
            [
                (math.cos(a + q) * r * 0.24, -0.026, 2.95 + math.sin(a + q) * r * 0.24)
                for q, r in ((0, 0.28), (0.5, 0.8), (0.9, 1.12), (1.15, 1.2))
            ],
            0.024,
            "white a",
            5,
        )
    m.cyl(0.062, 0.012, (0, -0.03, 2.95), "white a", axis="y", sides=16)
    plate(m, 2.14, 0.74, 0.36, "EVACUATION\nROUTE", "sign blue", "white a")
    plate(m, 1.86, 0.54, 0.22, "<", "sign blue", "white a")
    m.prism(
        [(-0.22, 1.58), (0, 1.38), (0.22, 1.58), (0.24, 1.78), (0, 1.82), (-0.24, 1.78)], -0.012, 0, "white a"
    )
    m.text("9", (0, -0.016, 1.46), 0.27, "black", "plain", 0.003)


def sign_oneway(m):
    post(m, 2.7)
    m.box((0.92, 0.012, 0.32), (0, -0.006, 2.2), "black")
    m.prism(
        [(-0.42, 2.27), (0.2, 2.27), (0.2, 2.22), (0.43, 2.36), (0.2, 2.50), (0.2, 2.45), (-0.42, 2.45)],
        -0.018,
        -0.012,
        "white a",
    )
    m.text("ONE WAY", (-0.08, -0.022, 2.305), 0.11, "black", "poster", 0.002)


def sign_deadend(m):
    post(m, 2.9)
    for r, c, y in ((0.42, "black", -0.012), (0.40, "yellow", -0.016)):
        m.prism([(0, 2.4 - r), (r, 2.4), (0, 2.4 + r), (-r, 2.4)], y, 0, c)
    m.text("DEAD\nEND", (0, -0.02, 2.26), 0.27, "black", "plain", 0.002)


def closed_road(m):
    """A barricade: three boards striped in orange and white, and what it says."""
    for s in (-1, 1):
        m.box((0.06, 0.06, 1.6), (s * 0.9, 0, 0), "steel")
        m.box((0.07, 1.1, 0.06), (s * 0.9, 0, 0), "steel")
        m.soft((0.4, 0.28, 0.16), (s * 0.9, 0.3, 0.06), "tan b", 0.06)
    for z in (0.45, 0.9, 1.35):
        m.box((2.4, 0.03, 0.2), (0, -0.045, z), "white a")
        for k in range(8):
            x = -1.2 + k * 0.32
            m.add(
                [
                    (max(-1.2, x), -0.062, z),
                    (min(1.2, x + 0.15), -0.062, z),
                    (min(1.2, x + 0.29), -0.062, z + 0.2),
                    (min(1.2, x + 0.14), -0.062, z + 0.2),
                ],
                [(0, 1, 2, 3)],
                "plastic orange",
            )
    m.box((1.2, 0.02, 0.62), (0, -0.07, 0.72), "white a")
    m.text("ROAD\nCLOSED", (0, -0.085, 0.78), 0.5, "black", "plain", 0.003)
    for s in (-1, 1):
        m.soft((0.13, 0.07, 0.13), (s * 0.9, -0.02, 1.6), "yellow", 0.03)
    m.solid(-1.2, 1.2, -0.12, 0.12, 0, 1.6)


def barrel(m):
    m.lathe(
        [(0.29, 0), (0.29, 0.10), (0.25, 0.11), (0.24, 0.95), (0.20, 1.0), (0.001, 1.0)],
        (0, 0, 0),
        "plastic orange",
        18,
    )
    m.cyl(0.33, 0.05, (0, 0, 0), "black", sides=18)
    for z in (0.28, 0.58):
        m.lathe(
            [
                (0.2505 - 0.0118 * (z - 0.11) / 0.84 + 0.004, z),
                (0.2505 - 0.0118 * (z + 0.1) / 0.84 + 0.004, z + 0.12),
            ],
            (0, 0, 0),
            "white a",
            18,
        )
    m.box((0.18, 0.03, 0.12), (0, 0, 1.0), "black")
    m.solid(-0.28, 0.28, -0.28, 0.28, 0, 1)


def hung_signal(m):
    """The light over the crossing, on its wire: seen from both ways."""
    m.tube([(-7.2, 0, 7.6), (-3.5, 0, 6.95), (0, 0, 6.75), (3.5, 0, 6.95), (7.2, 0, 7.6)], 0.018, "black", 4)
    for s in (0, 180):
        with m.turned((0, 0, s), (0, 0, 0)):
            m.soft((0.36, 0.22, 1.08), (0, -0.10, 5.45), "mustard", 0.03)
            for k, c in enumerate(("sign green", "yellow", "sign red")):
                z = 5.63 + k * 0.34
                m.cyl(
                    0.13,
                    0.02,
                    (0, -0.225, z),
                    ("green tube", "yellow tube", "red tube")[k]
                    if LIT_ON() and k == 2
                    else {"sign green": "leaf dark", "yellow": "mustard", "sign red": "maroon"}[c],
                    axis="y",
                    sides=14,
                )
                m.add(
                    [
                        (0.15 * math.cos(a), y, z + 0.15 * math.sin(a))
                        for a in (math.radians(q) for q in range(-10, 191, 20))
                        for y in (-0.21, -0.40)
                    ],
                    [
                        f
                        for i in range(10)
                        for f in (
                            (2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2),
                            (2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1),
                        )
                    ],
                    "black",
                )
    m.tube([(0, 0, 6.5), (0, 0, 6.76)], 0.02, "black", 4)
    m.box((0.8, 0.02, 0.24), (1.1, 0, 6.42), "sign green")
    for _ in ():
        m.turned((0, 0, 0))
    for s in (0, 180):
        with m.turned((0, 0, s), (1.1, 0, 0)):
            m.text("LEDGER ST", (0, -0.014, 6.47), 0.13, "white a", "plain", 0.002, wide=0.7)


def LIT_ON():
    import core

    return core.LIT


def chain_link(m, w=3.0, h=1.8, wire=True, seed=0, torn=False):
    """A length of fence: its wires cross in lozenges, three barbed ones on top."""
    for x in (-w / 2, w / 2):
        m.cyl(0.03, h + 0.06, (x, 0, 0), "steel", sides=8)
        m.ball(0.036, (x, 0, h + 0.06), "steel", sides=8)
    m.tube([(-w / 2, 0, h), (w / 2, 0, h)], 0.02, "steel", 6)
    pitch = 0.11
    n = int((w + h) / pitch)
    t = 0.0035
    for i in range(n):
        for s in (-1, 1):
            a = -w / 2 + i * pitch
            p = [(a, 0.04), (a - h + 0.04, h)] if s < 0 else [(-a, 0.04), (-a + h - 0.04, h)]
            (x0, z0), (x1, z1) = p
            lo, hi = 0, 1
            for q, r in ((x0, x1),):
                for lim, sg in ((-w / 2, 1), (w / 2, -1)):
                    f0, f1 = (q - lim) * sg, (r - lim) * sg
                    if f0 < 0 and f1 < 0:
                        lo, hi = 1, 0
                    elif f0 < 0:
                        lo = max(lo, f0 / (f0 - f1))
                    elif f1 < 0:
                        hi = min(hi, f0 / (f0 - f1))
            if hi - lo < 0.02:
                continue
            A, B = (x0 + (x1 - x0) * lo, z0 + (z1 - z0) * lo), (x0 + (x1 - x0) * hi, z0 + (z1 - z0) * hi)
            m.add(
                [
                    (A[0] - t, 0, A[1] - t),
                    (A[0] + t, 0, A[1] + t),
                    (B[0] + t, 0, B[1] + t),
                    (B[0] - t, 0, B[1] - t),
                ],
                [(0, 1, 2, 3)],
                "chain",
            )
    if wire:
        for x in (-w / 2, w / 2):
            m.tube([(x, 0, h), (x, -0.24, h + 0.28)], 0.015, "steel", 5)
        for k in (1, 2, 3):
            m.tube(
                [
                    (-w / 2, -0.08 * k, h + 0.09 * k),
                    (0, -0.08 * k, h + 0.09 * k - 0.02),
                    (w / 2, -0.08 * k, h + 0.09 * k),
                ],
                0.005,
                "steel",
                3,
            )
    m.solid(-w / 2, w / 2, -0.04, 0.04, 0, h)


def flag(m, h=8.0, w=2.4):
    """The flag, on its pole: wet, it hangs more than it flies."""
    m.cyl(0.055, h, (0, 0, 0), "steel bright", 0.035, sides=10)
    m.ball(0.08, (0, 0, h + 0.05), "gold" if "gold" in MATERIALS else "brass", sides=10)
    H = w / 1.9
    n = 14

    def at(u, v):
        x = w * u * (0.86 - 0.10 * u)
        fold = 0.10 * math.sin(u * 7 + v * 1.4) * u**0.5
        return (0.05 + x, fold, h - 0.15 - H * v - 0.42 * u**1.4 - 0.10 * u * v)

    for r in range(13):
        for i in range(n):
            if r < 7 and i < 6:
                continue
            m.add(
                [
                    at(i / n, r / 13),
                    at((i + 1) / n, r / 13),
                    at((i + 1) / n, (r + 1) / 13),
                    at(i / n, (r + 1) / 13),
                ],
                [(3, 2, 1, 0)],
                "flag white" if r % 2 else "flag red",
            )
    for r in range(7):
        for i in range(6):
            m.add(
                [
                    at(i / n, r / 13),
                    at((i + 1) / n, r / 13),
                    at((i + 1) / n, (r + 1) / 13),
                    at(i / n, (r + 1) / 13),
                ],
                [(3, 2, 1, 0)],
                "flag blue",
            )
    for r in range(9):
        for c in range(6 if r % 2 == 0 else 5):
            u, v = (c + (0.5 if r % 2 == 0 else 1.0)) / 6 * 6 / n, (r + 0.8) / 9.6 * 7 / 13
            x, y, z = at(u, v)
            s = 0.028
            for side in (-0.008, 0.008):
                m.add(
                    [
                        (
                            x + s * math.cos(math.radians(90 + 72 * k * 2)),
                            y + side,
                            z + s * math.sin(math.radians(90 + 72 * k * 2)),
                        )
                        for k in range(5)
                    ],
                    [(0, 1, 2, 3, 4)],
                    "flag white",
                )
    m.box((0.5, 0.5, 0.25), (0, 0, 0), "paving a")
    m.solid(-0.1, 0.1, -0.1, 0.1, 0, 3)


def porch_flag(m):
    """The small one, on a front, at a slant."""
    with m.turned((52, 0, 0), (0, 0, 0)):
        m.cyl(0.014, 1.5, (0, 0, 0), "wood", sides=6)
    for r in range(13):
        a, b = r / 13 * 0.72 - 0.36, (r + 1) / 13 * 0.72 - 0.36
        for y0, y1 in ((0.0, 0.4), (0.4, 1.0)):
            if r < 7 and y0 == 0:
                c = "flag blue"
            else:
                c = "flag white" if r % 2 else "flag red"

            def q(x, t):
                return (
                    x * 0.8 + 0.05 * math.sin(t * 6 + x * 5),
                    -1.12 + 0.30 * abs(x) * 0.3,
                    0.88 - t * 1.05,
                )

            m.add([q(a, y0), q(b, y0), q(b, y1), q(a, y1)], [(3, 2, 1, 0)], c)


def pennant_line(m, w=9.0):
    pick = random.Random(4)
    m.tube(
        [(-w / 2 + w * t / 12, 0, -0.9 * math.sin(math.pi * t / 12)) for t in range(13)], 0.006, "black", 3
    )
    for k in range(int(w / 0.32)):
        t = (k + 0.5) / int(w / 0.32)
        x, z = -w / 2 + w * t, -0.9 * math.sin(math.pi * t)
        s = pick.uniform(-0.09, 0.05)
        if pick.random() < 0.9:
            m.add(
                [(x - 0.1, 0, z), (x + 0.1, 0, z), (x + s, 0.05, z - 0.3)],
                [(2, 1, 0)],
                ("sign red", "white a", "sign blue")[k % 3],
            )


def bench_ad(m, words, tone, small):
    """The bench of a bus stop, whose back sells a lawyer."""
    m.box((1.9, 0.06, 0.78), (0, 0.22, 0.42), tone)
    m.text(words, (0, 0.185, 0.72), 0.40, "white a", "poster", 0.004, wide=1.75)
    m.text(small, (0, 0.185, 0.50), 0.12, "yellow", "plain", 0.004, wide=1.7)
    for s in (-1, 1):
        m.box((0.09, 0.62, 0.42), (s * 0.8, 0.0, 0), "paving b")
    for k in range(3):
        m.box((1.9, 0.11, 0.04), (0, -0.22 + k * 0.13, 0.42), "wood")
    m.solid(-0.95, 0.95, -0.3, 0.28, 0, 1.2)


def wire_bin(m, tipped=False):
    with m.turned((0, 88, 24) if tipped else (0, 0, 0), (0, 0, 0.29) if tipped else (0, 0, 0)):
        for k in range(26):
            a = math.tau * k / 26
            m.tube(
                [(0.24 * math.cos(a), 0.24 * math.sin(a), 0), (0.29 * math.cos(a), 0.29 * math.sin(a), 0.82)],
                0.006,
                "forest",
                3,
            )
        for z in (0.02, 0.3, 0.56, 0.82):
            m.tube(
                [
                    (
                        (0.24 + 0.05 * z / 0.82) * math.cos(math.tau * k / 22),
                        (0.24 + 0.05 * z / 0.82) * math.sin(math.tau * k / 22),
                        z,
                    )
                    for k in range(23)
                ],
                0.012,
                "forest",
                5,
            )
        m.cyl(0.23, 0.5, (0, 0, 0.03), "black", 0.26, sides=14)
        papers(m, 0, 0, 0.55, 3, 5, 0.13)
    if tipped:
        papers(m, 0.9, 0.1, 0.012, 5, 9, 0.5)
        for k in range(4):
            m.cyl(
                0.035,
                0.12,
                (1.0 + k * 0.2, -0.2 + 0.15 * k, 0.035),
                ("sign red", "yellow", "steel")[k % 3],
                axis="x",
                sides=10,
            )
    m.solid(-0.28, 0.28, -0.28, 0.28, 0, 0.8)


def ice_chest(m):
    m.soft((1.7, 0.8, 1.85), (0, 0, 0.08), "white a", 0.05)
    m.box((1.7, 0.8, 0.08), (0, 0, 0), "black")
    for s in (-1, 1):
        m.box((0.80, 0.04, 1.2), (s * 0.42, -0.41, 0.18), "white b")
    for s in (-1, 1):
        m.box((0.03, 0.06, 0.4), (s * 0.08, -0.45, 0.6), "chrome")
    m.box((1.6, 0.02, 0.4), (0, -0.405, 1.46), "sign blue")
    m.text("ICE", (0, -0.42, 1.5), 0.32, "white a", "poster", 0.02)
    m.text("8 LB   $2.99", (0.0, -0.435, 1.30), 0.06, "sign blue", "plain", 0.002)
    m.solid(-0.85, 0.85, -0.4, 0.4, 0, 1.9)


def propane(m):
    """Bottles of gas in their cage: bring yours empty, take one full."""
    W, H = 1.8, 1.7
    for x in (-W / 2, 0, W / 2):
        for y in (-0.35, 0.35):
            m.box((0.05, 0.05, H), (x, y, 0), "steel")
    for z in (0.06, 0.86):
        m.box((W, 0.74, 0.03), (0, 0, z - 0.03), "steel")
        for k in range(5):
            x = -0.72 + k * 0.36
            if (k, z) != (3, 0.86):
                m.lathe(
                    [(0.11, 0), (0.155, 0.06), (0.155, 0.30), (0.10, 0.38), (0.03, 0.39), (0.03, 0.44)],
                    (x, 0, z),
                    "white b",
                    14,
                )
            if (k, z) != (3, 0.86):
                m.lathe([(0.1, 0.38), (0.1, 0.47)], (x, 0, z), "steel", 12)
    for k in range(17):
        m.tube(
            [(-W / 2 + 0.1 + k * 0.1, -0.36, 0.05), (-W / 2 + 0.1 + k * 0.1, -0.36, H - 0.25)],
            0.006,
            "steel",
            3,
        )
    m.box((W, 0.78, 0.28), (0, 0, H - 0.1), "sign blue")
    m.text("PROPANE  $19.99", (0, -0.40, H - 0.04), 0.16, "white a", "poster", 0.006)
    m.solid(-W / 2, W / 2, -0.38, 0.38, 0, H)


def cash_machine(m):
    m.soft((0.6, 0.5, 1.5), (0, 0, 0), "plastic grey", 0.04)
    m.box((0.44, 0.02, 0.3), (0, -0.255, 1.05), "screen")
    m.box((0.62, 0.3, 0.3), (0, -0.12, 1.5), "sign green")
    m.text("CASH", (0, -0.275, 1.54), 0.2, "white a", "poster", 0.006)
    m.box((0.34, 0.08, 0.12), (0, -0.27, 0.84), "steel")
    m.text("ATM", (0, -0.258, 0.6), 0.09, "white a", "plain", 0.002)
    m.solid(-0.3, 0.3, -0.25, 0.25, 0, 1.8)


def shopping_cart(m, tipped=False):
    with m.turned((0, 90, 0) if tipped else (0, 0, 0), (0, 0, 0.28) if tipped else (0, 0, 0)):

        def f(x, y, z):
            return (x * (1 - 0.18 * (y < 0)), y, z)

        W = 0.27
        for z in (0.45, 0.60, 0.75, 0.92):
            m.tube(
                [
                    f(-W, -0.42, z),
                    f(W, -0.42, z),
                    f(W, 0.42, z + 0.08),
                    f(-W, 0.42, z + 0.08),
                    f(-W, -0.42, z),
                ],
                0.008,
                "chrome",
                4,
            )
        for k in range(11):
            t = -0.42 + k * 0.084
            for s in (-1, 1):
                m.tube([f(s * W, t, 0.45), f(s * W, t, 0.92 + 0.08 * (t + 0.42) / 0.84)], 0.004, "chrome", 3)
            if k < 8:
                m.tube([(-W + k * 0.075, -0.42, 0.45), (-W + k * 0.075, 0.42, 0.5)], 0.004, "chrome", 3)
        for s in (-1, 1):
            m.tube(
                [
                    (s * 0.24, 0.42, 0.5),
                    (s * 0.24, 0.45, 0.16),
                    (s * 0.22, -0.36, 0.14),
                    (s * 0.22, -0.36, 0.45),
                ],
                0.012,
                "chrome",
                5,
            )
            for y in (-0.36, 0.44):
                m.cyl(0.06, 0.03, (s * 0.23 - 0.015, y, 0.06), "black", axis="x", sides=10)
        m.tube([(-0.26, 0.5, 1.03), (0.26, 0.5, 1.03)], 0.018, "sign red", 6)
        for s in (-1, 1):
            m.tube([(s * 0.26, 0.42, 0.98), (s * 0.26, 0.5, 1.03)], 0.01, "chrome", 4)


def steam_stack(m):
    """The striped chimney of the city's steam, over a manhole."""
    m.cyl(0.62, 0.03, (0, 0, 0), "steel", sides=20)
    for k in range(6):
        m.cyl(0.26, 0.42, (0, 0, k * 0.42 + 0.03), ("steam steel", "white a")[k % 2], sides=20)
    m.cyl(0.28, 0.05, (0, 0, 2.55), "steel", sides=20)
    m.cyl(0.2, 0.02, (0, 0, 2.60), "black", sides=16)
    for a in (0.6, 2.7, 4.8):
        m.tube([(0.0, 0, 1.9), (1.0 * math.cos(a), 1.0 * math.sin(a), 0)], 0.008, "steel", 3)
    m.solid(-0.3, 0.3, -0.3, 0.3, 0, 2.6)


def roof_unit(m):
    m.soft((1.7, 1.2, 1.1), (0, 0, 0.15), "white b", 0.04)
    for s in (-1, 1):
        m.box((1.7, 0.1, 0.15), (0, s * 0.5, 0), "iron")
    m.cyl(0.42, 0.06, (0.3, 0, 1.25), "iron", sides=18)
    for k in range(7):
        m.quad(-0.75 + k * 0.1, -0.70 + k * 0.1, 0.35, 1.1, -0.605, "iron")
    m.tube([(-0.85, 0.2, 0.5), (-1.4, 0.2, 0.5), (-1.4, 0.2, 0)], 0.04, "steel", 5)


def roof_bits(m):
    m.box((0.7, 0.7, 1.5), (-2.2, 0.5, 0), "brick b")
    m.box((0.86, 0.86, 0.1), (-2.2, 0.5, 1.5), "stone")
    for x, y in ((-0.6, 0.3), (0.4, -0.7), (2.0, 0.8)):
        m.cyl(0.09, 0.7, (x, y, 0), "steel", sides=8)
    m.box((1.5, 1.9, 2.1), (0.9, 0.6, 0), "white mortar")
    m.box((1.7, 2.1, 0.1), (0.9, 0.6, 2.1), "tar")
    m.box((0.75, 0.03, 1.8), (0.9, -0.36, 0.05), "maroon")
    m.lathe([(0.001, 0), (0.2, 0.05), (0.34, 0.16)], (2.4, -0.3, 1.0), "white b", 14)
    m.cyl(0.02, 1.0, (2.4, -0.3, 0), "steel", sides=5)


def tarp_roof(m, w=5.0, d=3.4):
    """A blue sheet over what a branch went through, held by planks: after a storm, half of a Southern town wears one."""
    pick = random.Random(12)
    nx, ny = 14, 10

    def z(i, j):
        return 0.05 + 0.05 * pick.random() + 0.05 * math.sin(i * 1.1) * math.sin(j * 0.9)

    v = [(-w / 2 + w * i / nx, -d / 2 + d * j / ny, z(i, j)) for j in range(ny + 1) for i in range(nx + 1)]
    m.add(
        v,
        [
            (j * (nx + 1) + i, j * (nx + 1) + i + 1, (j + 1) * (nx + 1) + i + 1, (j + 1) * (nx + 1) + i)
            for j in range(ny)
            for i in range(nx)
        ],
        "tarp",
    )
    m.add(
        [
            (-w / 2 + w * i / nx, -d / 2 - 0.02 * (k > 0), 0.06 - k * (0.62 + 0.1 * math.sin(i * 1.7)))
            for k in (0, 1)
            for i in range(nx + 1)
        ],
        [(nx + 1 + i, nx + 2 + i, i + 1, i) for i in range(nx)],
        "tarp",
    )
    for y in (-d / 2 + 0.3, 0, d / 2 - 0.3):
        m.box((w, 0.12, 0.05), (0, y, 0.12), "wood pale")
    for x in (-2, 0, 2):
        m.soft((0.4, 0.2, 0.14), (x, d / 2 - 0.1, 0.1), "tan b", 0.05)


def ghost_sign(m, w=9.0):
    """An advertisement that sixty years of sun have nearly taken back."""
    pick = random.Random(9)
    m.painted(-w / 2, w / 2, 0, 4.4, -0.004, "faded red")
    m.painted(-w / 2 + 0.15, w / 2 - 0.15, 0.15, 4.25, -0.006, "faded cream")
    m.painted(-w / 2 + 0.25, w / 2 - 0.25, 0.25, 4.15, -0.008, "faded red")
    m.text("DRINK", (-w * 0.27, -0.012, 3.1), 0.62, "faded cream", "slab", 0.002)
    m.text("Zuzu Cola", (0, -0.012, 1.45), 1.75, "faded cream", "brush", 0.002, wide=w * 0.86)
    m.text(
        "DELICIOUS   5 CENTS   AT FOUNTAINS",
        (0, -0.012, 0.5),
        0.42,
        "faded cream",
        "poster",
        0.002,
        wide=w * 0.84,
    )
    for _ in range(260):
        x, z = pick.uniform(-w / 2, w / 2), pick.uniform(0, 4.35)
        m.quad(x, x + pick.uniform(0.1, 0.42), z, z + pick.uniform(0.03, 0.11), -0.016, "wall brick")


def tag(m, words, paint, high, font="comic", slant=0.2):
    m.text(words, (0, -0.004, 0), high, "black", font, 0.002, slant=slant)
    m.text(words, (-0.03, -0.010, 0.035), high, paint, font, 0.002, slant=slant)
    pick = random.Random(len(words))
    for x in (pick.uniform(-high, high) * 0.8 for _ in range(5)):
        m.quad(x, x + 0.014, -pick.uniform(0.05, 0.28), 0.06, -0.012, paint)


def street_banner(m, words):
    m.box((0.03, 0.7, 1.7), (0, -0.42, 0), "teal")
    m.box((0.04, 0.75, 0.03), (0, -0.4, 1.7), "black")
    m.box((0.04, 0.75, 0.03), (0, -0.4, -0.03), "black")
    for s in (90, -90):
        with m.turned((0, 0, s), (0, -0.42, 0)):
            m.text(words, (0, -0.02, 0.35), 0.95, "cream", "deco", 0.003, wide=0.6)


def ads(m):
    """The window of a corner shop, as they all are."""
    for x, z, w, h, t, c, i in (
        (-1.15, 0.2, 0.9, 0.5, "LOTTO", "sign green", "yellow"),
        (-0.1, 0.2, 0.95, 0.5, "ATM INSIDE", "sign blue", "white a"),
        (0.95, 0.2, 0.9, 0.5, "WE ACCEPT\nEBT", "yellow", "black"),
        (-1.15, 0.8, 0.9, 0.42, "2 FOR $5", "sign red", "white a"),
        (-0.1, 0.8, 0.95, 0.42, "COLD BEER", "navy", "white a"),
        (0.95, 0.8, 0.9, 0.42, "CHECKS CASHED", "mustard", "black"),
    ):
        m.box((w, 0.008, h), (x, 0, z), c)
        m.text(t, (x, -0.008, z + h * 0.16), h * 0.66, i, "poster", 0.002, wide=w * 0.88)


def lawyer_board(m):
    """The other advertisement of every American town."""
    for x in (-2.4, 2.4):
        m.cyl(0.13, 5.2, (x, 0.3, 0), "steel", sides=10)
    m.box((7.2, 0.22, 3.0), (0, 0.1, 5.0), "black")
    m.quad(-3.5, 3.5, 5.1, 7.9, -0.02, "sign blue")
    m.text("STORM\nDAMAGE?", (0.85, -0.03, 6.35), 1.25, "white a", "poster", 0.01, wide=4.6)
    m.text("SAL VERDE, ATTORNEY", (0.85, -0.03, 5.78), 0.34, "yellow", "poster", 0.01, wide=4.6)
    m.text("555-0199", (0.85, -0.03, 5.22), 0.42, "white a", "poster", 0.01)
    m.quad(-3.4, -1.7, 5.1, 6.0, -0.03, "gunmetal")
    m.add(
        [(-2.75, -0.034, 6.0), (-2.35, -0.034, 6.0), (-2.5, -0.034, 5.5), (-2.6, -0.034, 5.5)],
        [(3, 2, 1, 0)],
        "white a",
    )
    m.quad(-2.59, -2.51, 5.4, 5.95, -0.038, "sign red")
    m.cyl(0.42, 0.01, (-2.55, -0.04, 6.55), "peach", axis="y", sides=24)
    m.quad(-2.98, -2.12, 6.7, 7.0, -0.045, "wood dark")
    m.quad(-2.88, -2.60, 6.52, 6.66, -0.055, "black")
    m.quad(-2.50, -2.22, 6.52, 6.66, -0.055, "black")
    m.quad(-2.75, -2.35, 6.27, 6.36, -0.055, "white a")
    m.box((7.2, 0.7, 0.05), (0, -0.3, 4.9), "steel")
    m.solid(-2.6, -2.2, 0.1, 0.5, 0, 5)
    m.solid(2.2, 2.6, 0.1, 0.5, 0, 5)


def loose_wire(m):
    """A wire that came down: it hangs from its pole and curls on the walk, inside four cones."""
    m.tube(
        [
            (0, 0, 8.2),
            (0.25, -0.2, 6),
            (0.35, -0.35, 3),
            (0.4, -0.5, 0.8),
            (0.6, -0.8, 0.02),
            (1.1, -1.1, 0.02),
            (1.5, -0.8, 0.02),
            (1.3, -0.4, 0.02),
            (0.9, -0.5, 0.02),
        ],
        0.014,
        "black",
        5,
    )


def spilt_mud(m, seed, w, d):
    """The thin silt that running water leaves when it goes."""
    from street import outline

    a = outline(seed, w, d, 34, 0.30)
    b = outline(seed + 1, w * 0.7, d * 0.6, 26, 0.35)
    m.add([(x, y, 0.0032) for x, y in a], [tuple(range(len(a)))], "mud dry")
    m.add([(x, y, 0.0044) for x, y in b], [tuple(range(len(b)))], "mud")


def drift(m, seed):
    """What the water carried to a drain: twigs, leaves, a cup, a slipper."""
    pick = random.Random(seed)
    for x, y in ((pick.gauss(0, 0.4), pick.gauss(0, 0.08)) for _ in range(26)):
        m.tube(
            [
                (x, y, 0.03),
                (x + pick.uniform(-0.3, 0.3), y + pick.uniform(-0.1, 0.1), pick.uniform(0.02, 0.1)),
            ],
            0.008,
            "bark",
            4,
        )
    for x, y, s, z in (
        (pick.gauss(0, 0.5), pick.gauss(0, 0.1), pick.uniform(0.04, 0.08), pick.uniform(0.01, 0.07))
        for _ in range(90)
    ):
        m.add(
            [(x, y - s * 0.5, z), (x + s, y, z + 0.01), (x, y + s * 0.5, z), (x - s, y, z)],
            [(0, 1, 2, 3)],
            pick.choice(("dry leaves", "plane b", "palm dead", "oak b")),
        )
    m.cyl(0.04, 0.11, (0.2, 0.0, 0.06), "white a", 0.03, axis="x", sides=12)


USA = dict(
    st_sign_stop=sign_stop,
    st_sign_tow=sign_tow,
    st_sign_hour=sign_hour,
    st_sign_speed=sign_speed,
    st_sign_route=sign_route,
    st_sign_oneway=sign_oneway,
    st_sign_deadend=sign_deadend,
    st_closed_road=closed_road,
    st_barrel=barrel,
    st_signal_lit=hung_signal,
    st_signal_out=hung_signal,
    st_chain_link=chain_link,
    st_flag=flag,
    st_porch_flag=porch_flag,
    st_pennants=pennant_line,
    st_wire_bin=wire_bin,
    st_ice=ice_chest,
    st_propane=propane,
    st_cash=cash_machine,
    st_cart=shopping_cart,
    st_steam_stack=steam_stack,
    st_roof_unit=roof_unit,
    st_roof_bits=roof_bits,
    st_tarp_roof=tarp_roof,
    st_ghost_sign=ghost_sign,
    st_ads=ads,
    st_lawyer=lawyer_board,
    st_loose_wire=loose_wire,
)


def add_to(T):
    import street

    for n_, f in USA.items():
        T[n_] = (f, (), {})
    T.update(
        st_bench_sal=(
            bench_ad,
            ("HURT IN A WRECK? CALL SAL", "sign red", "SAL VERDE LAW   555-0199   NO FEE UNLESS WE WIN"),
            {},
        ),
        st_bench_loan=(bench_ad, ("TITLE LOANS", "forest", "KEEP YOUR CAR   GET CASH TODAY   555-0128"), {}),
        st_wire_bin_tipped=(wire_bin, (True,), {}),
        st_cart_tipped=(shopping_cart, (True,), {}),
        st_mud_a=(spilt_mud, (5, 6.0, 1.6), {}),
        st_mud_b=(spilt_mud, (9, 3.0, 2.2), {}),
        st_drift=(drift, (3,), {}),
        st_tag_a=(tag, ("MOOP", "spray a", 0.8, "comic"), {}),
        st_tag_d=(tag, ("RIP RAY", "white a", 0.4, "comic"), {}),
        st_banner=(street_banner, ("LEDGER\nSTREET\nDISTRICT",), {}),
    )
    for n_, f in dict(
        st_records_sign=street.records_sign_back,
        st_laundry_sign=street.laundry_sign_back,
        st_fire_escape=street.fire_escape,
        st_blade=street.club_blade_back,
        st_rope=street.rope,
        st_motel_sign=street.motel_sign_back,
        st_cone=street.cone_sign,
        st_fuel=street.fuel_sign,
        st_canopy=street.canopy,
        st_street=street.street,
        st_wear=street.street_wear,
        st_yard=street.yard,
        st_grate=street.grate,
        st_lamp_post=street.lamp_post,
        st_tree_pit=street.tree_pit,
        st_hydrant=street.hydrant,
        st_meter=street.meter,
        st_mailbox=street.mailbox,
        st_news=street.news,
        st_shelter=street.shelter,
        st_name=street.street_name,
        st_billboard=street.billboard,
        st_scooter=street.scooter,
        st_gate=street.alley_gate,
        st_dumpster=street.dumpster,
        st_bollard=street.bollard,
        st_pole=street.pole,
        st_meters=street.meters_patch,
    ).items():
        T[n_] = (f, (), {})
    for n_, f in dict(
        st_records_tubes=street.records_sign,
        st_laundry_tubes=street.laundry_sign,
        st_wings_tubes=street.wings_tubes,
        st_club_tubes=street.club_bulbs,
        st_blade_tubes=street.club_blade,
        st_diner_tubes=street.diner_tubes,
        st_motel_tubes=street.motel_tubes,
        st_motel_strip=street.motel_strip,
        st_cone_tubes=street.cone_tubes,
        st_fuel_digits=street.fuel_digits,
        st_canopy_tubes=street.canopy_words,
        st_garage_words=street.garage_words,
    ).items():
        T[n_ + "_lit"] = T[n_ + "_out"] = (f, (), {})
    for i, (w, d) in enumerate(((2.6, 1.1), (1.2, 3.4), (3.6, 1.8), (0.7, 6))):
        T["st_wet_" + "abcd"[i]] = (street.wet, (120 + i, w, d), {})
    T.update(
        st_board_diner=(street.sandwich, ("BREAKFAST\nALL DAY\n6.95", "black"), {}),
        st_board_wings=(street.sandwich, ("10 PC\nLEMON\nPEPPER\n12.99", "red"), {}),
        st_sandbags=(street.sandbags, (5,), {}),
    )
