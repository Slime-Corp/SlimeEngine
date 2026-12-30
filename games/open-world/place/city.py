"""New Slime, beyond the street: the blocks that go on, the low city on its hills, the interstate in its cut, downtown. Written in the world's axes: x east, z south;
what is built at 0 stands on the ground of `relief`. The air is painted: what is far keeps a part of its own light and takes the horizon's for the rest, as the real air does. So each layer is made twice, for the day and for the night."""

import relief
from core import *

# What far things fade to: the horizon of the game's sky, `src/light.rs`. The storm has washed the air: half of a
# thing's own light is left at 6 km.
AIR = {"day": (8300, 8900, 9600), "night": (0.060, 0.075, 0.12)}
REACH = 9000


def clear_at(far):
    """How much of its own light a thing keeps through `far` metres of air."""
    return max(0.05, round(math.exp(-far / REACH), 2))


MATERIALS.update(
    {
        "city stone": P(0.44, 0.37, 0.28, r=0.9),
        "city buff": P(0.50, 0.42, 0.32, r=0.9),
        "city brick": P(0.24, 0.095, 0.062, r=0.9),
        "city brown": P(0.17, 0.10, 0.07, r=0.9),
        "city concrete": P(0.36, 0.35, 0.33, r=0.9),
        "city white": P(0.60, 0.58, 0.54, r=0.8),
        "city pink": P(0.40, 0.23, 0.19, r=0.8),
        "city dark": P(0.055, 0.060, 0.068, r=0.6),
        "city glass": P(0.035, 0.055, 0.070, r=0.18),
        "city glass b": P(0.045, 0.085, 0.095, r=0.18),
        "city glass c": P(0.075, 0.060, 0.040, r=0.2),
        "city roof": P(0.12, 0.115, 0.11, r=0.95),
        "roof red": P(0.20, 0.075, 0.05, r=0.9),
        "roof grey": P(0.16, 0.16, 0.165, r=0.9),
        "asphalt far": P(0.085, 0.083, 0.080, r=0.9),
        "lawn": P(0.085, 0.115, 0.040, r=0.95),
        "tree far": P(0.034, 0.060, 0.020, r=0.9),
        "tree far b": P(0.050, 0.080, 0.026, r=0.9),
        "copper green": P(0.17, 0.33, 0.26, r=0.8),
        "gold": P(0.62, 0.40, 0.10, r=0.35, m=1),
        "siding": P(0.52, 0.53, 0.48, r=0.8),
        "siding b": P(0.33, 0.42, 0.46, r=0.8),
        "siding c": P(0.55, 0.46, 0.28, r=0.8),
    }
)


class City(M):
    """A mesh whose paints take the air of its layer, and whose things stand on the ground of the town: what is placed or
    turned rises as one with the ground under its middle, what is laid flat follows the slopes."""

    def __init__(self):
        super().__init__()
        self.clear, self.time = 1.0, "day"
        self.held = 0  # within how many things that stand already

    @contextlib.contextmanager
    def turned(self, degrees, to=(0, 0, 0)):
        x, y, z = to
        lift = 0 if self.held else relief.height(x, -y)
        self.held += 1
        with super().turned(degrees, (x, y, z + lift)):
            yield
        self.held -= 1

    def standing(self, build, at, *more, **named):
        with self.turned((0, 0, 0), (at[0], at[1], 0)):
            build(*more[:1], (0, 0, at[2]), *more[1:], **named)

    def box(self, size, at, paint):
        self.standing(super().box, at, size, paint)

    def soft(self, size, at, paint, edge=0.03):
        self.standing(super().soft, at, size, paint, edge)

    def lathe(self, profile, at, paint, sides=20):
        self.standing(super().lathe, at, profile, paint, sides)

    def cyl(self, r, h, at, paint, top=None, axis="z", sides=16):
        with self.turned((0, 0, 0), (at[0], at[1], 0)):
            super().cyl(r, h, (0, 0, at[2]), paint, top, axis, sides)

    def flat(self, x0, x1, y0, y1, z, paint):
        if self.held:
            super().flat(x0, x1, y0, y1, z, paint)
            return
        nx, ny = max(1, math.ceil((x1 - x0) / 8)), max(1, math.ceil((y1 - y0) / 8))
        verts = [(x0 + (x1 - x0) * i / nx, y0 + (y1 - y0) * j / ny, z) for j in range(ny + 1) for i in range(nx + 1)]
        w = nx + 1
        self.add(verts, [(j * w + i, j * w + i + 1, (j + 1) * w + i + 1, (j + 1) * w + i) for j in range(ny) for i in range(nx)], paint)

    def air(self, paint):
        """The name of `paint` seen through the layer's air."""
        if self.clear >= 1:
            return paint
        name = f"{paint} {self.time} {self.clear:.2f}"
        if name not in MATERIALS:
            (r, h, b), rough, metal, glow = MATERIALS[paint]
            k = self.clear
            glow = glow or 0
            own = (r * glow, h * glow, b * glow) if not isinstance(glow, tuple) else glow
            MATERIALS[name] = (
                (r * k, h * k, b * k),
                1 - (1 - rough) * k,
                metal * k,
                tuple(o * k + (1 - k) * a for o, a in zip(own, AIR[self.time])),
            )
        return name

    def add(self, verts, faces, paint):
        if not self.held:
            verts = [(v[0], v[1], v[2] + relief.height(v[0], -v[1])) for v in verts]
        super().add(verts, faces, self.air(paint))

    def b(self, x, z, w, d, y0, y1, paint):
        self.box((w, d, y1 - y0), (x, -z, y0), paint)


def NIGHT(m):
    return m.time == "night"


def windows(
    m, w, d, y0, y1, bay, rise, style, glass, frame, lit=0.2, seed=0, warm=0.7, faces="snew", fill=0.62
):
    """The four faces of a shaft around the origin of `m.turned`; at night, some of its rooms are lit."""
    pick = random.Random(seed)
    out = 0.12
    for side in faces:
        L, D, turn = (w, d, {"s": 0, "n": 180}[side]) if side in "sn" else (d, w, {"e": 90, "w": -90}[side])
        with m.turned((0, 0, turn)):
            y = -D / 2 - out
            n = max(1, int(L / bay))
            q = L / n
            rows = max(1, int((y1 - y0) / rise))
            h = (y1 - y0) / rows
            if style == "ribbon":
                for r in range(rows):
                    m.quad(-L / 2 + 0.5, L / 2 - 0.5, y0 + (r + 0.28) * h, y0 + (r + 0.9) * h, y, glass)
            elif style == "piers":
                for i in range(n):
                    m.quad(
                        -L / 2 + (i + 0.5 - fill / 2) * q,
                        -L / 2 + (i + 0.5 + fill / 2) * q,
                        y0 + 0.5,
                        y1 - 1.5,
                        y,
                        glass,
                    )
                for r in range(1, rows // 6 + 1):
                    m.quad(-L / 2 + 0.3, L / 2 - 0.3, y0 + r * h * 6, y0 + r * h * 6 + 1.1, y - 0.05, frame)
            elif style == "curtain":
                m.quad(-L / 2 + 0.2, L / 2 - 0.2, y0, y1 - 0.6, y, glass)
                for i in range(max(2, n // 3) + 1):
                    m.box((0.35, 0.3, y1 - y0), (-L / 2 + i * L / max(2, n // 3), y - 0.1, y0), frame)
                for r in range(1, rows // 4 + 1):
                    m.quad(-L / 2, L / 2, y0 + r * h * 4, y0 + r * h * 4 + 0.5, y - 0.04, frame)
            else:
                for i in range(n):
                    for r in range(rows):
                        m.quad(
                            -L / 2 + (i + 0.5 - fill / 2) * q,
                            -L / 2 + (i + 0.5 + fill / 2) * q,
                            y0 + (r + 0.25) * h,
                            y0 + (r + 0.85) * h,
                            y,
                            glass,
                        )
            if NIGHT(m):
                cool = pick.random() > warm
                for r in range(rows):
                    share = lit * (
                        pick.choice((0, 0.3, 1, 1.4, 3.5))
                        if style in ("ribbon", "curtain")
                        else pick.uniform(0.5, 1.5)
                    )
                    i = 0
                    while i < n:
                        if pick.random() < share:
                            run = pick.choice((1, 1, 2, 4)) if style in ("ribbon", "curtain") else 1
                            e = min(n, i + run)
                            f = fill if style not in ("ribbon", "curtain") else 0.92
                            m.quad(
                                -L / 2 + (i + 0.5 - f / 2) * q,
                                -L / 2 + (e - 0.5 + f / 2) * q,
                                y0 + (r + 0.28) * h,
                                y0 + (r + 0.82) * h,
                                y - 0.1,
                                "city cool"
                                if cool
                                else pick.choice(("city warm", "city warm", "window glow")),
                            )
                            i = e
                        i += 1


def shaft(
    m,
    x,
    z,
    w,
    d,
    y0,
    y1,
    body,
    turn=0,
    bay=4,
    rise=3.9,
    style="grid",
    glass="city glass",
    lit=0.15,
    seed=0,
    frame=None,
    warm=0.5,
    **k,
):
    with m.turned((0, 0, turn), (x, -z, 0)):
        m.box((w, d, y1 - y0), (0, 0, y0), body)
        windows(m, w, d, y0, y1, bay, rise, style, glass, frame or body, lit, seed, warm, **k)


def beacon(m, x, z, y):
    if NIGHT(m):
        m.ball(1.3, (x, -z, y), "city red", sides=6)


def pyramid(m, x, z, w, d, y0, h, paint, turn=0, cut_=0):
    k = cut_
    with m.turned((0, 0, turn), (x, -z, y0)):
        m.add(
            [(-w / 2, -d / 2, 0), (w / 2, -d / 2, 0), (w / 2, d / 2, 0), (-w / 2, d / 2, 0)]
            + [(s * w / 2 * k, t * d / 2 * k, h) for s, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))],
            [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7)],
            paint,
        )


def crown_light(m, x, z, w, d, y0, y1, turn, paint="city warm"):
    if NIGHT(m):
        with m.turned((0, 0, turn), (x, -z, 0)):
            m.box((w + 0.5, d + 0.5, y1 - y0), (0, 0, y0), paint)


# ---- the towers, each of a kind that American cities have
def deco(m, x, z, h, w=34, body="city buff", turn=0, seed=0, spire=True):
    """1931: stone that steps back as it rises, a mast."""
    for a, b, k in (
        (0, 0.30, 1.0),
        (0.30, 0.55, 0.78),
        (0.55, 0.80, 0.60),
        (0.80, 0.92, 0.44),
        (0.92, 1.0, 0.28),
    ):
        shaft(
            m,
            x,
            z,
            w * k,
            w * 0.8 * k,
            h * a,
            h * b,
            body,
            turn,
            3.6,
            3.8,
            "piers",
            "city dark",
            0.16,
            seed + int(a * 100),
            fill=0.46,
        )
    for k in (0.30, 0.55, 0.80):
        pass
    crown_light(m, x, z, w * 0.28, w * 0.22, h * 0.93, h * 0.99, turn)
    if spire:
        m.tube([(x, -z, h), (x, -z, h * 1.06)], 1.6, body, 8)
        m.tube([(x, -z, h * 1.06), (x, -z, h * 1.2)], 0.5, "city dark", 5)
        beacon(m, x, z, h * 1.2)


def slab(m, x, z, h, w=44, d=26, glass="city glass", body="city dark", turn=0, seed=0, style="curtain"):
    """1968: a box of glass, its machines on its roof."""
    shaft(m, x, z, w, d, 0, h, body, turn, 3, 3.9, style, glass, 0.22, seed, warm=0.3)
    shaft(m, x, z, w * 0.6, d * 0.55, h, h + 7, "city dark", turn, 99, 99, "none", lit=0, faces="")
    for q in (-4, 3):
        m.tube([(x + q, -z, h + 7), (x + q, -z, h + 7 + 14)], 0.25, "city white", 4)


def pyramid_top(m, x, z, h, w=36, body="city pink", turn=45, seed=0, roof="copper green"):
    """1992: red granite, notched corners, a pyramid of open beams with a spire."""
    shaft(
        m, x, z, w, w * 0.72, 0, h * 0.97, body, turn, 3.4, 3.9, "piers", "city glass", 0.18, seed, fill=0.56
    )
    shaft(
        m,
        x,
        z,
        w * 0.72,
        w,
        0,
        h * 0.97,
        body,
        turn,
        3.4,
        3.9,
        "piers",
        "city glass",
        0.18,
        seed + 1,
        fill=0.56,
    )
    shaft(
        m, x, z, w * 0.72, w * 0.72, h * 0.97, h * 1.0, body, turn, 3.4, 3.9, "grid", "city glass", 0.1, seed
    )
    pyramid(m, x, z, w * 0.72, w * 0.72, h, h * 0.22, roof if not NIGHT(m) else "gold", turn, 0.04)
    m.tube([(x, -z, h * 1.2), (x, -z, h * 1.34)], 0.55, "gold", 5)
    beacon(m, x, z, h * 1.34)
    if NIGHT(m):
        for k in range(5):
            crown_light(
                m,
                x,
                z,
                w * 0.72 * (1 - k * 0.19) + 0.3,
                w * 0.72 * (1 - k * 0.19) + 0.3,
                h * (1 + 0.22 * k * 0.2),
                h * (1 + 0.22 * k * 0.2) + 1.0,
                turn,
            )


def drum(m, x, z, h, r=17, seed=0):
    """1976: a hotel in the shape of a drum, of mirror glass, its restaurant that turns at the top."""
    m.cyl(r, h, (x, -z, 0), "city glass", sides=28)
    for y in range(8, int(h), 12):
        m.cyl(r + 0.25, 0.7, (x, -z, y), "city dark", sides=28)
    m.cyl(r + 1.4, 6, (x, -z, h - 8), "city dark", sides=28)
    m.cyl(r * 0.6, 6, (x, -z, h), "city concrete", sides=20)
    beacon(m, x, z, h + 8)
    pick = random.Random(seed)
    if NIGHT(m):
        m.cyl(r + 1.6, 1.6, (x, -z, h - 6), "city warm", sides=28)
        for y in range(5, int(h) - 10, 4):
            for k in range(28):
                if pick.random() < 0.16:
                    a = math.tau * (k + 0.5) / 28
                    c, s = math.cos(a), math.sin(a)
                    R = r + 0.15
                    m.add(
                        [
                            (x + c * R + s * t, -z + s * R - c * t, y + u)
                            for t, u in ((-1.4, 0), (1.4, 0), (1.4, 2.2), (-1.4, 2.2))
                        ],
                        [(3, 2, 1, 0)],
                        "city warm",
                    )


def slant(m, x, z, h, w=36, d=32, turn=0, seed=0):
    """1978: white bands, a roof cut on the slant."""
    shaft(m, x, z, w, d, 0, h, "city white", turn, 3.2, 3.9, "ribbon", "city dark", 0.2, seed, warm=0.4)
    with m.turned((0, 0, turn), (x, -z, h)):
        m.add(
            [
                (-w / 2, -d / 2, 0),
                (w / 2, -d / 2, 0),
                (w / 2, d / 2, 0),
                (-w / 2, d / 2, 0),
                (-w / 2, d / 2, d * 0.8),
                (w / 2, d / 2, d * 0.8),
            ],
            [(0, 1, 5, 4), (1, 2, 5), (3, 0, 4), (2, 3, 4, 5)],
            "city white",
        )


def flats(m, x, z, h, w=30, d=20, turn=0, seed=0, body="city white"):
    """Homes of the 2010s: balconies on every floor, a frame of concrete."""
    shaft(m, x, z, w, d, 0, h, body, turn, 5, 3.3, "ribbon", "city glass b", 0, seed)
    pick = random.Random(seed)
    with m.turned((0, 0, turn), (x, -z, 0)):
        for r in range(1, int(h / 3.3)):
            for s in (-1, 1):
                m.box((w * 0.38, 1.6, 0.3), (s * w * 0.27, -d / 2 - 0.8, r * 3.3), body)
        if NIGHT(m):
            for r in range(int(h / 3.3)):
                for i in range(8):
                    if pick.random() < 0.28:
                        m.quad(
                            -w / 2 + i * w / 8 + 0.4,
                            -w / 2 + (i + 1) * w / 8 - 0.4,
                            r * 3.3 + 0.9,
                            r * 3.3 + 2.8,
                            -d / 2 - 0.3,
                            "city warm",
                        )
        m.box((w * 0.4, d * 0.5, 5), (0, 0, h), "city concrete")


def unfinished(m, x, z, h, w=30, d=26, turn=0):
    """A tower that stopped at its floors, and its crane, which the wind turned."""
    with m.turned((0, 0, turn), (x, -z, 0)):
        n = int(h / 4)
        for k in range(1, n + 1):
            m.box((w, d, 0.6), (0, 0, k * 4), "city concrete")
        for p in (-1, -0.33, 0.33, 1):
            for t in (-1, 0, 1):
                m.box((1.4, 1.4, h), (p * (w / 2 - 1), t * (d / 2 - 1), 0), "city concrete")
        m.box((9, 9, h + 8), (0, 0, 0), "city concrete")
        m.box((w - 1, d - 1, h * 0.45), (0, 0, 0), "city glass b")
        X, Y, H = w / 2 + 4, 0, h + 30
        m.box((2, 2, H), (X, Y, 0), "yellow")
        with m.turned((0, 0, 28), (X, Y, H)):
            m.box((62, 1.6, 1.8), (18, 0, 0), "yellow")
            m.box((5, 3, 4), (-12, 0, -2.5), "city concrete")
            m.tube([(0, 0, 9), (44, 0, 1.6)], 0.3, "city dark", 4)
            m.tube([(0, 0, 9), (-12, 0, 1.6)], 0.3, "city dark", 4)
            m.box((1.2, 1.2, 9), (0, 0, 0), "yellow")
    beacon(m, x + w / 2 + 4, z, h + 41)


def prewar(m, x, z, h, w=28, d=22, turn=0, seed=0, body="city brick", tank=True):
    """Twelve floors of brick, a cornice, a water tank on legs."""
    shaft(m, x, z, w, d, 0, h, body, turn, 3.4, 3.5, "grid", "city dark", 0.22, seed, warm=0.9, fill=0.42)
    with m.turned((0, 0, turn), (x, -z, h)):
        m.box((w + 1.4, d + 1.4, 1.2), (0, 0, -1), "city stone")
        m.box((w * 0.3, d * 0.3, 4), (-w * 0.2, 0, 0), body)
        if tank:
            for p in (-1.6, 1.6):
                for q in (-1.6, 1.6):
                    m.box((0.35, 0.35, 5), (w * 0.2 + p, q, 0), "city dark")
            m.cyl(2.5, 4.6, (w * 0.2, 0, 5), "wood", sides=14)
            m.cyl(2.8, 2, (w * 0.2, 0, 9.6), "city roof", 0.1, sides=14)


def gold_spire(m, x, z, h, w=44, seed=0):
    """1992: the tallest, square on its corner, a pyramid of open beams under a spire of gold leaf, lit amber at night."""
    shaft(
        m,
        x,
        z,
        w,
        w,
        0,
        h,
        "city brown",
        45,
        3.2,
        3.9,
        "piers",
        "city glass",
        0.17,
        seed,
        warm=0.6,
        fill=0.58,
    )
    for k in range(9):
        t = k / 9
        q = w * 0.9 * (1 - t)
        y = h + k * 5.2
        with m.turned((0, 0, 45), (x, -z, y)):
            for s in (-1, 1):
                m.box((q, 0.9, 1.3), (0, s * q / 2, 0), "gold")
            for s in (-1, 1):
                m.box((0.9, q, 1.3), (s * q / 2, 0, 0), "gold")
            if NIGHT(m):
                m.box((q * 0.86, q * 0.86, 1.6), (0, 0, 0.4), "amber lit")
    with m.turned((0, 0, 45), (x, -z, h)):
        for a in (-1, 1):
            for b in (-1, 1):
                m.tube([(a * w * 0.45, b * w * 0.45, 0), (a * 0.6, b * 0.6, 47)], 0.7, "gold", 4)
    m.tube([(x, -z, h + 44), (x, -z, h + 78)], 1.5, "amber lit" if NIGHT(m) else "gold", 6)
    beacon(m, x, z, h + 79)


def garden_flats(m, x, z, turn, seed):
    """Three floors of brick from 1968, outside stairs, a low roof: the homes behind every avenue."""
    pick = random.Random(seed)
    w, d, h = pick.uniform(26, 34), 11.5, 8.4
    body = pick.choice(("city brick", "city brick", "city brown", "clap tan"))
    roof = pick.choice(("shingle a", "shingle c", "shingle d"))
    with m.turned((0, 0, turn), (x, -z, 0)):
        m.box((w, d, h), (0, 0, 0), body)
        v = [
            (-w / 2 - 0.6, -d / 2 - 0.6, h),
            (w / 2 + 0.6, -d / 2 - 0.6, h),
            (w / 2 + 0.6, d / 2 + 0.6, h),
            (-w / 2 - 0.6, d / 2 + 0.6, h),
            (-w / 2 + 5, 0, h + 2.7),
            (w / 2 - 5, 0, h + 2.7),
        ]
        m.add(v, [(0, 1, 5, 4), (1, 2, 5), (2, 3, 4, 5), (3, 0, 4)], roof)
        n = int(w / 7)
        for i in range(n):
            q = -w / 2 + (i + 0.5) * w / n
            for f_ in range(3):
                b = 0.4 + f_ * 2.8
                for t in (0, 180):
                    with m.turned((0, 0, t)):
                        for e in (-2.2, 2.2):
                            m.quad(
                                q + e - 0.6,
                                q + e + 0.6,
                                b + 0.7,
                                b + 1.95,
                                -d / 2 - 0.04,
                                "city warm" if NIGHT(m) and pick.random() < 0.3 else "city dark",
                            )
                            m.quad(q + e - 0.72, q + e + 0.72, b + 0.58, b + 0.7, -d / 2 - 0.05, "trim")
                m.box((2.6, 1.5, 0.14), (q, -d / 2 - 0.75, b - 0.1), "trim")
                m.box((2.6, 0.06, 0.5), (q, -d / 2 - 1.5, b + 0.3), "trim")
                m.quad(q - 0.9, q + 0.9, b, b + 2.1, -d / 2 - 0.03, "city dark")
            for s in (-1, 1):
                m.box((0.16, 0.16, h - 0.4), (q + s * 1.25, -d / 2 - 1.42, 0), "trim")


def podium_flats(m, x, z, turn, seed, w=52, d=20):
    """Five floors of wood over one of concrete, its front cut into bays of three colours: what is built everywhere now."""
    pick = random.Random(seed)
    tones = pick.choice(
        (
            ("city white", "clap grey", "wood pale"),
            ("clap tan", "city brick", "city white"),
            ("clap blue", "city white", "city dark"),
        )
    )
    n = int(w / 6.5)
    h = 4.8 + 5 * 3.1
    with m.turned((0, 0, turn), (x, -z, 0)):
        m.box((w, d, 4.8), (0, 0, 0), "city concrete")
        for i in range(n):
            m.quad(
                -w / 2 + (i + 0.1) * w / n,
                -w / 2 + (i + 0.9) * w / n,
                0.5,
                4.0,
                -d / 2 - 0.05,
                "city warm" if NIGHT(m) and pick.random() < 0.5 else "city glass b",
            )
        for i in range(n):
            q, L = -w / 2 + (i + 0.5) * w / n, w / n
            out = (0, 0.9)[i % 2]
            top = h + (0.9 if i % 2 else 0)
            m.box((L, d + out * 2, top - 4.8), (q, 0, 4.8), tones[i % 3])
            for f_ in range(5):
                b = 4.8 + f_ * 3.1
                for t in (0, 180):
                    with m.turned((0, 0, t)):
                        m.quad(
                            q - 1.9,
                            q - 0.2,
                            b + 0.7,
                            b + 2.5,
                            -d / 2 - out - 0.05,
                            "city warm" if NIGHT(m) and pick.random() < 0.35 else "city dark",
                        )
                        m.quad(
                            q + 0.4,
                            q + 1.9,
                            b + 0.1,
                            b + 2.5,
                            -d / 2 - out - 0.05,
                            "city warm" if NIGHT(m) and pick.random() < 0.3 else "city dark",
                        )
                i % 2 or m.box((2.1, 1.2, 1.0), (q + 1.1, -d / 2 - 0.6, b - 0.05), "city dark")
        for e in (-w / 2 - 0.06, w / 2 + 0.06):
            for f_ in range(5):
                for y in (-d / 4, d / 4):
                    m.add(
                        [
                            (e, y - 0.8, 5.6 + f_ * 3.1),
                            (e, y + 0.8, 5.6 + f_ * 3.1),
                            (e, y + 0.8, 7.2 + f_ * 3.1),
                            (e, y - 0.8, 7.2 + f_ * 3.1),
                        ],
                        [(0, 1, 2, 3) if e > 0 else (3, 2, 1, 0)],
                        "city dark",
                    )
        for k in range(int(w / 6.5)):
            m.box((1.6, 1.6, 1.1), (-w / 2 + 4 + k * 6, pick.uniform(-4, 4), h), "city white")


def by_interstate(z, x, far):
    """Whether the interstate passes within `far` metres: nothing grows there."""
    return abs(z - relief.interstate(x)) < far


def woods(m, x0, x1, z0, z1, count, seed, h=(15, 26), wide=(5, 10)):
    """Crowns that touch: from afar the town is a forest with towers in it. Each is a dome of a few faces."""
    pick = random.Random(seed)
    for _ in range(count):
        x, z = pick.uniform(x0, x1), pick.uniform(z0, z1)
        if by_interstate(z, x, 42) or abs(x) < 9:
            continue
        r, k = pick.uniform(*wide), pick.uniform(*h)
        m.clear = clear_at(math.hypot(x, z))
        n = 7
        o = pick.uniform(0, 6)
        paint = pick.choice(("oak a", "oak b", "oak c", "plane b", "needle b"))
        v = []
        for q, y in ((0.8, 0.22), (1.0, 0.5), (0.62, 0.84)):
            v += [
                (
                    x + math.cos(o + math.tau * i / n) * r * q * pick.uniform(0.8, 1.2),
                    -z + math.sin(o + math.tau * i / n) * r * q * pick.uniform(0.8, 1.2),
                    k * y * pick.uniform(0.9, 1.1),
                )
                for i in range(n)
            ]
        v.append((x, -z, k))
        m.add(
            v,
            [
                (j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i)
                for j in range(2)
                for i in range(n)
            ]
            + [(2 * n + i, 2 * n + (i + 1) % n, 3 * n) for i in range(n)],
            paint,
        )


MATERIALS["amber lit"] = P(1, 0.55, 0.14, r=0.5, e=4.5)


# ---- the low city
def house(m, x, z, turn, seed):
    """A bungalow; past 200 m, only what still shows of it: walls, a roof of two slopes, a porch, dark windows."""
    if math.hypot(x, z) < 190:
        import lane

        with m.turned((0, 0, turn), (x, -z, 0)):
            lane.bungalow(m, seed, False, seed % 3 != 0)
        return
    pick = random.Random(seed)
    w, d = pick.uniform(7.4, 9.2), pick.uniform(10.5, 13.5)
    two = pick.random() < 0.18
    h = 6.4 if two else 3.6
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
            "city brick",
            "city brick",
        )
    )
    roof = pick.choice(("shingle a", "shingle c", "shingle d"))
    e = 0.55
    r = (w / 2 + e) * pick.uniform(0.5, 0.7)
    with m.turned((0, 0, turn), (x, -z, 0)):
        m.box((w, d, h), (0, 0, 0), body)
        m.prism(
            [(-w / 2 - e, h - 0.15), (w / 2 + e, h - 0.15), (0, h + r)], -d / 2 - e, d / 2 + e, "trim", roof
        )
        m.prism([(-w / 2, h), (w / 2, h), (0, h + r * 0.86)], -d / 2 - e - 0.02, -d / 2 - e, body)
        m.box((w * 0.8, 2.2, 0.2), (0, -d / 2 - 1.1, 2.9), roof)
        for q in (-1, 1):
            m.box((0.25, 0.25, 2.9), (q * w * 0.36, -d / 2 - 2.0, 0), "trim")
        m.box((0.7, 0.6, r + 1.3), (w * 0.22, d * 0.12, h), "city brick")
        for turn_, L, D in ((0, w, d), (90, d, w), (-90, d, w), (180, w, d)):
            with m.turned((0, 0, turn_)):
                for q in (-0.28, 0.28) if L == w else (-0.3, 0, 0.3):
                    for f in range(2 if two else 1):
                        m.quad(q * L - 0.6, q * L + 0.6, 1.5 + f * 2.9, 3.0 + f * 2.9, -D / 2 - 0.03, "trim")
                        m.quad(
                            q * L - 0.46,
                            q * L + 0.46,
                            1.6 + f * 2.9,
                            2.95 + f * 2.9,
                            -D / 2 - 0.05,
                            "city warm" if NIGHT(m) and pick.random() < 0.35 else "city dark",
                        )


def clump(m, x, z, r, h, seed):
    """A tree of the low city; one in four is a pine."""
    import trees

    pine = seed % 4 == 0
    far = math.hypot(x, z)
    trees.far_tree(
        m,
        x,
        z,
        r * (1.2 if pine else 1.75),
        h * (2.5 if pine else 1.9),
        seed,
        "pine" if pine else "broad",
        230 if far < 130 else 96 if far < 230 else 40 if far < 380 else 27,
    )


def shops(m, x, z, turn, w, h, d, seed, body=None, sign=None, tone="sign red", lit=0.3):
    """A building of the street that goes on: a shop below, homes above, a cornice."""
    pick = random.Random(seed)
    body = body or pick.choice(("city brick", "city brown", "city buff", "city stone", "city brick"))
    with m.turned((0, 0, turn), (x, -z, 0)):
        m.box((w, d, h), (0, d / 2, 0), body)
        m.box((w + 0.3, 0.7, 0.5), (0, -0.05, h - 0.5), "city stone")
        m.box((w, 0.35, 0.25), (0, -0.05, 3.5), "city stone")
        m.box((w - 0.6, 0.1, 2.6), (0, -0.02, 0.5), "city dark")
        on = NIGHT(m) and pick.random() < 0.55
        if on:
            m.quad(-w / 2 + 0.6, w / 2 - 0.6, 0.7, 2.9, -0.10, pick.choice(("city warm", "city cool")))
        for k in range(5):
            m.box((0.14, 0.2, 3), (-w / 2 + 0.3 + k * (w - 0.6) / 4, -0.05, 0.3), "city stone")
        if pick.random() < 0.6:
            c = pick.choice(("sign green", "maroon", "navy", "mustard"))
            m.add(
                [
                    (-w / 2 + 0.5, 0, 3.3),
                    (w / 2 - 0.5, 0, 3.3),
                    (w / 2 - 0.5, -1.3, 2.7),
                    (-w / 2 + 0.5, -1.3, 2.7),
                ],
                [(3, 2, 1, 0), (0, 1, 2, 3)],
                c,
            )
            m.quad(-w / 2 + 0.5, w / 2 - 0.5, 2.45, 2.7, -1.3, c)
        n = max(2, int(w / 2.1))
        for f in range(int((h - 4) / 3.1)):
            for i in range(n):
                X = -w / 2 + (i + 0.5) * w / n
                y = 4.4 + f * 3.1
                on = NIGHT(m) and pick.random() < lit
                m.quad(
                    X - 0.5,
                    X + 0.5,
                    y,
                    y + 1.75,
                    -0.02,
                    pick.choice(("city warm", "window glow")) if on else "city dark",
                )
                m.box((1.3, 0.16, 0.14), (X, -0.04, y - 0.14), "city stone")
                m.box((1.3, 0.16, 0.18), (X, -0.04, y + 1.75), "city stone")
                m.quad(X - 0.5, X + 0.5, y + 0.85, y + 0.92, -0.05, "city white")
                if pick.random() < 0.2:
                    m.box((0.6, 0.5, 0.4), (X, -0.25, y), "city white")
        if sign:
            m.box((w * 0.8, 0.15, 0.7), (0, -0.12, 3.55), tone)
            m.text(sign, (0, -0.21, 3.68), 0.42, "white a", "poster", 0.02, wide=w * 0.72)
        if pick.random() < 0.5:
            m.box((2, 2, 2.2), (w * 0.2, d * 0.5, h), "city concrete")
        for s in (-1, 1):
            X = s * (w / 2 + 0.02)
            for y in (d * 0.3, d * 0.6):
                for u0 in range(int((h - 4) / 3.1)):
                    for u in ():
                        m.add(
                            [
                                (X, y + s * t, u)
                                for t, u in ((-0.45, 0), (0.45, 0), (0.45, 1.6), (-0.45, 1.6))
                            ],
                            [(0, 1, 2, 3)],
                            "city dark",
                        )


def tank_tower(m, x, z, h=34, word="NEW SLIME"):
    """The water of a mill, on six legs, with its name."""
    for a in (math.tau * k / 6 for k in range(6)):
        m.tube(
            [
                (x + math.cos(a) * 6.4, -z + math.sin(a) * 6.4, 0),
                (x + math.cos(a) * 4.6, -z + math.sin(a) * 4.6, h),
            ],
            0.35,
            "hopper grey",
            5,
        )
    m.cyl(0.8, h, (x, -z, 0), "hopper grey", sides=8)
    m.lathe(
        [(0.8, -4), (4.4, -2), (6.2, 1.5), (6.2, 6.5), (4.6, 9), (0.4, 10.6)], (x, -z, h), "hopper grey", 22
    )
    m.tube(
        [
            (x + math.cos(a) * 6.9, -z + math.sin(a) * 6.9, h + 1.6)
            for a in (math.tau * k / 22 for k in range(23))
        ],
        0.16,
        "hopper grey",
        4,
    )
    a = math.atan2(z, x)
    math.degrees(math.atan2(-z, x)) - 90 + 180  # its name looks at us
    with m.turned(
        (
            0,
            0,
            math.degrees(math.atan2(-x, -(-z))) + (180 if z < 0 else 0),
        ),
        (x, -z, 0),
    ):
        m.text(word, (0, -6.35, h + 3), 2.2, "sign blue", "poster", 0.1, wide=9)
    beacon(m, x, z, h + 11.6)


def church(m, x, z, turn=0):
    """A church of a quarter: brick, a short square tower, a spire of shingles."""
    with m.turned((0, 0, turn), (x, -z, 0)):
        m.box((10, 20, 6.4), (0, 6, 0), "city brick")
        m.prism([(-5.6, 6.3), (5.6, 6.3), (0, 11)], -4.4, 16.4, "city brick", "shingle c")
        m.box((3.6, 3.6, 9.4), (0, -5, 0), "city brick")
        m.box((3.9, 3.9, 0.3), (0, -5, 9.3), "city stone")
        m.cyl(2.3, 6, (0, -5, 9.6), "shingle c", 0.05, sides=4)
        m.box((0.14, 0.14, 1.4), (0, -5, 15.3), "city white")
        m.box((0.8, 0.14, 0.14), (0, -5, 16.0), "city white")
        for s in (-1, 1):
            for k in range(4):
                m.box((0.08, 1.0, 2.8), (s * 5.02, k * 4.2, 2), "city glass c")


def parking_deck(m, x, z, turn, w=42, d=30, n=5):
    with m.turned((0, 0, turn), (x, -z, 0)):
        for k in range(n):
            m.box((w, d, 0.5), (0, 0, k * 3.2), "city concrete")
            m.box((w, 0.3, 1.0), (0, -d / 2, k * 3.2 + 0.3), "city concrete")
            m.box((w - 2, d - 2, 2.6), (0, 0, k * 3.2 + 0.5), "city dark")
            if NIGHT(m):
                for i in range(7):
                    m.box((1.4, 0.2, 0.16), (-w / 2 + 4 + i * 6, -d / 2 + 0.4, k * 3.2 + 2.9), "city cool")


def tall_sign(m, x, z, h, words, tone, ink="white a", turn=0):
    """A sign on a mast, made to be read from the highway."""
    m.cyl(0.45, h, (x, -z, 0), "steel", sides=8)
    with m.turned((0, 0, turn), (x, -z, h)):
        m.box((8, 0.8, 4), (0, 0, 0), tone if not NIGHT(m) else tone)
        m.text(words, (0, -0.45, 0.5), 3, ink if not NIGHT(m) else "city warm", "poster", 0.05, wide=7)


# ---- the layers
def layer(m, time, clear):
    m.time, m.clear = time, clear


BLOCK = [
    ("LIQUOR", "sign red"),
    ("TAX & TITLE", "navy"),
    ("NAILS", "maroon"),
    ("BAIL BONDS 24H", "sign blue"),
    ("WIGS", "plum b"),
    ("DOLLAR & UP", "sign green"),
    ("PIZZA BY THE SLICE", "sign red"),
    ("BARBER", "navy"),
    ("CHECKS CASHED", "mustard"),
    ("LAW OFFICES", "black"),
    ("TACOS", "sign red"),
    ("FURNITURE", "sign blue"),
    ("SHOES", "maroon"),
    ("PHARMACY", "sign green"),
]


def signal(m, x, z, span=14):
    """Lights that hang from a wire across the crossing, as they do there."""
    for s in (-1, 1):
        m.cyl(0.14, 8, (x + s * span / 2, -z, 0), "wood", sides=8)
    m.tube([(x - span / 2, -z, 7.4), (x, -z, 6.7), (x + span / 2, -z, 7.4)], 0.02, "black", 4)
    for q in (-1.9, 1.9):
        m.box((0.36, 0.36, 1.05), (x + q, -z, 5.6), "mustard")
        m.tube([(x + q, -z, 6.6), (x + q, -z, 6.8)], 0.02, "black", 4)
        for k in range(3):
            m.cyl(
                0.12,
                0.06,
                (x + q, -z + 0.2 - 0.4 * 0, 5.75 + k * 0.32),
                ("green tube", "yellow", "red tube")[k]
                if NIGHT(m) and k == 1 or False
                else ("sign green", "yellow", "sign red")[k],
                axis="y",
                sides=10,
            )
        for k in range(3):
            m.cyl(
                0.12,
                0.06,
                (x + q, -z - 0.24, 5.75 + k * 0.32),
                "yellow tube" if NIGHT(m) and k == 1 else ("sign green", "yellow", "sign red")[k],
                axis="y",
                sides=10,
            )


def lamp_row(m, pts, h=8, paint="city warm"):
    for x, z, s in pts:
        m.cyl(0.1, h, (x, -z, 0), "city dark", 0.07, sides=6)
        m.tube([(x, -z, h), (x + s * 1.8, -z, h + 0.3)], 0.06, "city dark", 4)
        m.box((0.7, 0.3, 0.14), (x + s * 1.8, -z, h + 0.16), "city dark")
        if NIGHT(m):
            m.box((0.6, 0.26, 0.06), (x + s * 1.8, -z, h + 0.1), "street glow")


MATERIALS["street glow"] = P(1, 0.52, 0.18, r=0.4, e=26)
MATERIALS["head light"] = P(1, 0.90, 0.72, r=0.4, e=20)
MATERIALS["tail light"] = P(1, 0.03, 0.02, r=0.4, e=6)


def small_car(m, x, z, turn, seed, y=0, on=False):
    pick = random.Random(seed)
    paint = pick.choice(
        ("work white", "gunmetal", "candy red", "navy", "champagne", "black", "city concrete", "forest")
    )
    tall = pick.random() < 0.4
    with m.turned((0, 0, turn), (x, -z, y)):
        h = 1.05 if tall else 0.85
        m.soft((1.85, 4.7, h - 0.3), (0, 0, 0.3), paint, 0.12)
        m.prism([(-0.8, h), (0.8, h), (0.66, h + 0.62), (-0.66, h + 0.62)], -1.0, 1.5, "city glass")
        m.box((1.3, 1.9, 0.04), (0, 0.25, h + 0.61), paint)
        for s in (-1, 1):
            for q in (-1.45, 1.45):
                m.cyl(0.33, 0.22, (s * 0.82 - 0.11, q, 0.33), "black", axis="x", sides=10)
        if on and NIGHT(m):
            for s in (-1, 1):
                m.box((0.34, 0.04, 0.16), (s * 0.66, -2.37, 0.62), "head light")
            for s in (-1, 1):
                m.box((0.34, 0.04, 0.16), (s * 0.66, 2.37, 0.68), "tail light")


MATERIALS["red clay lawn"] = P(0.26, 0.115, 0.055, r=0.95)


def flank_plain(m, x0, x1, z, h, seed):
    """The side of a building that lost its neighbour: a ghost of its roof, bricked windows, pipes, meters."""
    pick = random.Random(seed)
    w = x1 - x0
    NIGHT(m)
    with m.turned((0, 0, 0), (x0, -z + 0.06, 0)):
        with m.turned((0, 0, 180), (w, 0, 0)):
            m.quad(0.4, w - 0.4, 0, 0.9, -0.02, "city concrete")
            m.add(
                [(1, -0.03, 5.6), (w * 0.7, -0.03, 5.6), (w * 0.7, -0.03, 5.9), (1, -0.03, 5.9)],
                [(0, 1, 2, 3)],
                "city stone",
            )
            m.quad(1, w * 0.7, 0.9, 5.6, -0.015, "city brown")
            for x, y in ((2.2, 2.0), (5.4, 2.0), (2.2, 6.6), (5.4, 6.6), (9.0, 6.6)):
                if y + 1.8 < h:
                    m.quad(
                        x, x + 1.05, y, y + 1.7, -0.03, "city brick" if pick.random() < 0.6 else "city dark"
                    )
                    m.box((1.3, 0.14, 0.14), (x + 0.52, -0.05, y - 0.14), "city stone")
                    m.box((1.3, 0.1, 0.2), (x + 0.52, -0.05, y + 1.7), "city stone")
            for x in (0.5, w - 0.6):
                m.tube([(x, -0.1, h), (x, -0.1, 0.2), (x, -0.4, 0.05)], 0.06, "city dark", 6)
            for k in range(3):
                m.box((0.3, 0.2, 0.45), (w - 2.0 - k * 0.45, -0.12, 1.3), "steel")
                m.tube([(w - 2.0 - k * 0.45, -0.1, 1.7), (w - 2.0 - k * 0.45, -0.1, 4.2)], 0.025, "steel", 5)
            m.box((0.8, 0.6, 0.55), (9.5, -0.3, 6.6), "city white")
            m.quad(0, w, h - 0.5, h - 0.1, -0.03, "city stone")


def near(m, time):
    """What Ledger Street becomes past the fallen tree: a crossing, two blocks of low shops, trees; and the crossing street, over the ravine to the mills and up into the west."""
    layer(m, time, 0.99)
    m.flat(-5.6, 5.6, -322, -54, 0.004, "street")
    for s in (-1, 1):
        for a, b in ((52, 62), (74, 122), (134, 322)):
            m.flat(*sorted((s * 3.2, s * 6.2)), -b, -a, 0.016, "paving b")
    m.flat(-260, 230, -73, -63, 0.006, "street")
    for a, b in ((-250, -7), (7, 48), (76, 225)):
        for z in (62.4, 74.6):
            m.flat(a, b, -z - 0.8, -z + 0.8, 0.016, "paving b")
    m.flat(-90, 60, -133, -123, 0.006, "street")
    for q in (-0.12, 0.12):
        m.flat(q - 0.06, q + 0.06, -322, -54, 0.018, "road yellow")
        m.flat(8, 230, -68 + q - 0.06, -68 + q + 0.06, 0.018, "road yellow")
        m.flat(-260, -8, -68 + q - 0.06, -68 + q + 0.06, 0.018, "road yellow")
    for i in range(9):
        for a in (59.4, 74.4, 119.4, 134.4):
            m.flat(-2.6 + i * 0.6, -2.25 + i * 0.6, -a - 2.4, -a, 0.018, "road white")
    signal(m, 0, 68, 13.6)
    signal(m, 0, 128, 13.6)
    n = 0
    for side in (-1, 1):
        for z0, widths in ((75, (9, 7.5, 11, 8, 10)), (135, (12, 9, 11))):
            z = z0
            for w in widths:
                sign, tone = BLOCK[n % len(BLOCK)]
                n += 1
                pick = random.Random(n * 31)
                if n not in (4, 8, 12):
                    shops(
                        m,
                        side * 6.2,
                        z + w / 2,
                        -90 * side,
                        w - 0.1,
                        pick.choice((4.9, 5.4, 7.4, 8.2)),
                        14,
                        n,
                        sign=sign,
                        tone=tone,
                    )
                z += w
    if m.time == time:
        lamp_row(
            m, [(s * 3.7, z, -s) for z in range(60, 172, 22) for s in ((-1,) if (z // 22) % 2 else (1,))]
        )
    for i, (x, z, t) in enumerate(
        (
            (-2.1, 80, 0),
            (-2.1, 92, 0),
            (2.1, 86, 180),
            (2.1, 104, 180),
            (-2.1, 110, 0),
            (2.1, 142, 180),
            (-2.1, 150, 0),
            (-30, 66.4, 90),
            (-42, 66.4, 90),
            (24, 69.8, -90),
        )
    ):
        small_car(m, x, z, t, i)
    for i, (x, z) in enumerate(
        ((-4.8, 84), (4.8, 96), (-4.8, 106), (4.8, 140), (-4.8, 158), (-24, 60), (-36, 61), (-14, 61))
    ):
        clump(m, x, z, 2.6, 7, i)
    pick = random.Random(5)
    for _ in range(150):  # the trees behind the shops, above their roofs
        x, z = pick.choice((-1, 1)) * pick.uniform(24, 100), pick.uniform(94, 235)
        if x > 30 and z < 142:
            continue
        clump(m, x, z, pick.uniform(3.4, 5.4), pick.uniform(8.5, 13), pick.randrange(9999))
    for _ in range(34):  # and those of the street once the shops end
        s, z = pick.choice((-1, 1)), pick.uniform(172, 318)
        clump(m, s * pick.uniform(9, 22), z, pick.uniform(3, 5), pick.uniform(8, 12), pick.randrange(9999))

    def first(n):
        return random.Random(n * 31).choice((4.9, 5.4, 7.4, 8.2))

    flank_plain(m, 6.3, 20.2, 75, first(6), 7)
    flank_plain(m, -20.2, -6.3, 75, first(1), 4)
    for a, b in ((7.6, 32.8), (-58, -7.6)):
        m.flat(a, b, -61.8, -52.2, 0.006, "lawn")
    pick = random.Random(12)
    for _ in range(46):
        x = pick.choice((-pick.uniform(8, 50), pick.uniform(8, 32)))
        z = pick.uniform(53, 61.5)
        q = pick.uniform(0.5, 2.2)
        n_ = 7
        m.add(
            [
                (
                    x + math.cos(math.tau * i / n_) * q * pick.uniform(0.6, 1.2),
                    -z + math.sin(math.tau * i / n_) * q * 0.7 * pick.uniform(0.6, 1.2),
                    0.012,
                )
                for i in range(n_)
            ],
            [tuple(range(n_))],
            pick.choice(("land", "land", "red clay lawn")),
        )
    # Beside the crossing: a lot with its chain-link fence, a filling station that has closed, the sides of the blocks.
    for i, (x, w) in enumerate(((-24, 11), (-36, 12), (-49, 13), (-63, 14))):
        shops(
            m,
            x,
            75,
            180,
            w - 0.2,
            (5.4, 7.4, 6.8, 8.2)[i],
            14,
            50 + i,
            sign=("AUTO GLASS", "THRIFT", "TABERNACLE", "UNION HALL")[i],
            tone=("sign red", "sign green", "navy", "maroon")[i],
        )


def interstate(m, time):
    """Interstate 9, below the streets that cross it: one sees its masts, its signs, the fences of the bridge."""
    layer(m, time, 0.96)

    def strip(a, b, y, paint, x0=-700, x1=700):
        xs = [x0 + (x1 - x0) * i / 70 for i in range(71)]
        v = [(x, -relief.interstate(x) - b, y) for x in xs] + [(x, -relief.interstate(x) - a, y) for x in xs]
        m.add(v, [(i, i + 1, 72 + i, 71 + i) for i in range(70)], paint)

    strip(-21, 21, 0.05, "asphalt far")
    for lane in range(-5, 6):
        strip(lane * 3.6 - 0.1, lane * 3.6 + 0.1, 0.09, "road white")
    z0 = relief.interstate(0)
    for x in range(-690, 700, 12):
        m.b(x, relief.interstate(x), 12.2, 0.5, 0, 1.0, "city concrete")
    with m.turned((0, 0, 0), (0, -z0, 0)):  # the street's bridge; the cut below is lower than the street
        up = -relief.height(0, z0)
        m.box((16, 80, 1.4), (0, 0, up - 1.4), "city concrete")
        m.box((11.2, 80, 0.02), (0, 0, up), "street")
        for y in (-20, 0, 20):
            m.box((15, 1.2, up - 1.4), (0, y, 0), "city concrete")
        for s in (-1, 1):
            m.box((0.3, 80, 0.9), (s * 7.8, 0, up), "city concrete")
            for k in range(33):
                m.box((0.06, 0.06, 1.8), (s * 7.8, -40 + k * 2.5, up + 0.9), "steel")
            for h in (1.2, 1.8, 2.7):
                m.box((0.05, 80, 0.05), (s * 7.8, 0, up + h), "steel")
    for k, x in enumerate(range(-640, 700, 160)):
        far = 40 if k % 2 else -40
        x, z = x + 24, relief.interstate(x + 24) + far
        m.clear = clear_at(math.hypot(x, z))
        m.cyl(0.42, 45, (x, -z, 0), "steel mast", 0.18, sides=8)
        m.cyl(1.9, 0.5, (x, -z, 44.4), "city dark", sides=12)
        if NIGHT(m):
            m.cyl(1.8, 0.2, (x, -z, 44.2), "street glow", sides=12)
    m.clear = 0.96
    for z, side, word in ((296, 1, "SOUTH"), (310, -1, "NORTH")):
        m.cyl(0.07, 4.6, (side * 7.2, -z, 0), "steel", sides=6)
        m.box((1.9, 0.06, 1.5), (side * 7.2, -z + 0.08, 3.0), "sign blue")
        with m.turned((0, 0, 180), (side * 7.2, -z + 0.12, 0)):
            m.text(f"{word}\n9", (0, 0, 3.15), 1.15, "white a", "plain", 0.01, wide=1.6)


def low_city(m, time):
    """The streets of houses, the yards, the workshops, between us and downtown."""
    pick = random.Random(2031)
    layer(m, time, 0.93)

    def block(x, z, w, d, kind):
        if kind == "homes":
            m.flat(x - w / 2, x + w / 2, -z - d / 2, -z + d / 2, 0.0, "lawn")
            n = int(w / 13)
            for i in range(n):
                X = x - w / 2 + (i + 0.5) * w / n
                for s in (-1, 1):
                    house(m, X, z + s * (d / 2 - 10), 0 if s > 0 else 180, pick.randrange(9999))
                    for _ in range(2):
                        clump(
                            m,
                            X + pick.uniform(-6, 6),
                            z + s * pick.uniform(1, 24),
                            pick.uniform(2.6, 4.6),
                            pick.uniform(7, 12),
                            pick.randrange(999),
                        )
                    if pick.random() < 0.5:
                        small_car(m, X + 5, z + s * (d / 2 - 4), 0, pick.randrange(999))
        elif kind == "garden":
            m.flat(x - w / 2, x + w / 2, -z - d / 2, -z + d / 2, 0.0, "lawn")
            m.flat(x - w / 2 + 6, x + w / 2 - 6, -z - 6, -z + 6, 0.03, "asphalt far")
            for X, Z, t in (
                (x - 16, z - 16, 0),
                (x + 18, z - 15, 0),
                (x - 17, z + 16, 180),
                (x + 17, z + 17, 180),
            ):
                garden_flats(m, X, Z, t, pick.randrange(9999))
            for k in range(9):
                if pick.random() < 0.6:
                    small_car(m, x - 24 + k * 5.4, z + pick.choice((-3, 3)), 0, pick.randrange(999))
            for _ in range(9):
                clump(
                    m,
                    x + pick.uniform(-32, 32),
                    z + pick.choice((-1, 1)) * pick.uniform(8, 25),
                    pick.uniform(3, 5),
                    pick.uniform(9, 14),
                    pick.randrange(999),
                )
        elif kind == "podium":
            m.flat(x - w / 2, x + w / 2, -z - d / 2, -z + d / 2, 0.0, "city concrete")
            podium_flats(m, x, z + 13, 0, pick.randrange(9999))
            podium_flats(m, x, z - 13, 180, pick.randrange(9999))
            for k in range(6):
                for q in (-1, 1):
                    clump(m, x - 28 + k * 11, z + q * 26, 2.4, 6.5, pick.randrange(999))
        elif kind == "works":
            m.flat(x - w / 2, x + w / 2, -z - d / 2, -z + d / 2, 0.0, "asphalt far")
            for i in range(3):
                a, b, h = pick.uniform(14, 26), pick.uniform(14, 24), pick.uniform(5, 9)
                X, Z = x + (i - 1) * w / 3.1, z + pick.uniform(-6, 6)
                m.b(X, Z, a, b, 0, h, pick.choice(("city brick", "city concrete", "siding b", "city buff")))
                m.b(X, Z, a + 0.4, b + 0.4, h, h + 0.4, "city roof")
                for k in range(3):
                    m.b(X + (k - 1) * a * 0.28, Z, 2.4, 2.0, h, h + 1.6, "city white")
                for k in range(3):
                    m.b(X - a * 0.3 + k * a * 0.3, Z + b / 2 + 0.05, a * 0.2, 0.1, 0, 3.4, "city dark")
        else:
            m.flat(x - w / 2, x + w / 2, -z - d / 2, -z + d / 2, 0.0, "city roof")
            X = x - w / 2
            while X < x + w / 2 - 8:
                q = pick.uniform(9, 14)
                shops(
                    m,
                    X + q / 2,
                    z + d / 2 - 1,
                    0,
                    q - 0.2,
                    pick.choice((7.4, 10.4, 10.4, 13.6, 16.6)),
                    d * 0.4,
                    pick.randrange(9999),
                    lit=0.35,
                )
                shops(
                    m,
                    X + q / 2,
                    z - d / 2 + 1,
                    180,
                    q - 0.2,
                    pick.choice((7.4, 10.4, 13.6)),
                    d * 0.4,
                    pick.randrange(9999),
                    lit=0.35,
                )
                X += q

    m.flat(-5.6, 5.6, -900, -401, 0.004, "street")  # Ledger Street, past the interstate
    for s in (-1, 1):
        m.flat(*sorted((s * 5.6, s * 7.4)), -900, -401, 0.016, "paving b")
    HOMES, WORKS, MIXED = (6, 2, 0.6, 1.6, 0.2), (1, 6, 1, 0.6, 0.4), (2, 1.5, 2.4, 1.2, 2)
    quarters = (  # the middles of their blocks: along x, along z, what they are made of
        (range(-164, -560, -78), (-232, -170, -108, -20, 33, 108, 170, 232, 290), HOMES),
        ((-45, 45, 123, 201, 279), (262,), MIXED),
        (range(165, 560, 78), (-232, -170, -108, -20, 33), WORKS),
        (range(165, 560, 78), (108, 170, 232), HOMES),
        ((-45, 45, 123, 201, 279, 357, 435, -123, -201, -279, -357, -435), (436, 498, 560), MIXED),
        ((-420, -342, -264, -186, -108, -30, 48, 126, 204, 282), (-216, -278, -340, -402, -464), HOMES),
    )
    for xs, zs, shares in quarters:
        for x in xs:
            for z in zs:
                if shares is HOMES and -200 < x < 120 and -250 < z < -140 and abs(x - 62) < 60:
                    continue  # the ravine goes on to the north
                m.clear = clear_at(math.hypot(x, z))
                block(x, z, 66, 50, pick.choices(("homes", "works", "shops", "garden", "podium"), shares)[0])
                lamp_row(m, [(x + 38.5, z + 24, 1)], 8)
    for k, (x0, x1, z0, z1, count) in enumerate(
        (
            (-560, 560, 400, 640, 420),
            (-760, -540, -520, 420, 420),
            (540, 760, -520, 420, 420),
            (-560, 560, -660, -480, 420),
            (-520, -128, -260, 316, 210),
            (128, 540, -260, 316, 170),
            (-420, 320, -480, -196, 170),
        )
    ):
        woods(m, x0, x1, z0, z1, count, 60 + k)
    m.clear = 0.97
    church(m, -118, 38, 60)
    church(m, 128, 92, -90)
    parking_deck(m, -74, 210, 0)
    tall_sign(m, -96, 172, 24, "FOOD GAS\nLODGING", "sign red", turn=35)
    tall_sign(m, 34, 186, 20, "PARKWAY\nMOTORS", "sign blue", turn=0)
    m.clear = 0.94
    tank_tower(m, -420, 262, 40, "WEST END")


def downtown(m, time):
    """The towers: downtown to the south, two kilometres away; a second cluster to the west, a third far in the north; none to the east."""
    pick = random.Random(77)
    layer(m, time, 0.8)

    def body(x, z, h, k):
        m.clear = clear_at(math.hypot(x, z))
        kind = pick.random()
        if kind < 0.45:
            prewar(
                m, x, z, h, pick.uniform(20, 38), pick.uniform(18, 30), 0, k,
                pick.choice(("city brick", "city buff", "city brown", "city stone")), pick.random() < 0.10,
            )  # fmt: skip
        elif kind < 0.8:
            shaft(
                m, x, z, pick.uniform(22, 44), pick.uniform(20, 30), 0, h,
                pick.choice(("city concrete", "city white", "city dark")), 0, 4, 3.9,
                pick.choice(("ribbon", "piers", "curtain")),
                pick.choice(("city glass", "city glass b", "city glass c")), 0.2, k,
            )  # fmt: skip
        elif kind < 0.9:
            flats(m, x, z, h * 1.2, seed=k)
        else:
            parking_deck(m, x, z, 0)

    for k in range(26):  # what stands between: new flats, old workshops made into homes, a hospital
        x, z = pick.uniform(-420, 330), pick.uniform(600, 900)
        if abs(x) > 24:
            body(x, z, pick.uniform(17, 44), 900 + k)
    for k in range(150):  # the feet of the towers, lower as one goes away
        x, z = pick.gauss(-300, 420), pick.uniform(1180, 1960)
        body(x, z, pick.uniform(14, 30) + math.exp(-(((x + 280) / 330) ** 2)) * pick.uniform(5, 80), k)

    def tower(build, x, z, h, *more):
        """`x` and `z` as the towers stand to one another; the tallest is a little east of the street's end."""
        x, z = -30 + (x - 40) * 1.75, 1750 + (z - 830) * 1.3
        m.clear = clear_at(math.hypot(x, z))
        build(m, x, z, h, *more)

    tower(deco, -78, 800, 226, 44, "city buff", 0, 1)
    tower(pyramid_top, -190, 860, 252, 46, "city pink", 45, 2)
    tower(slab, -44, 880, 176, 50, 32, "city glass", "city dark", 0, 3)
    tower(gold_spire, 40, 830, 214, 44, 31)
    tower(drum, -130, 760, 200, 25, 4)
    tower(slant, -262, 800, 214, 42, 36, 0, 5)
    tower(slab, -330, 880, 168, 44, 44, "city glass b", "city white", 12, 6)
    tower(flats, -300, 740, 140, 36, 24, 0, 7)
    tower(unfinished, 108, 742, 112)
    tower(deco, -8, 930, 172, 38, "city stone", 0, 8, False)
    tower(slab, -240, 930, 228, 40, 40, "city glass c", "city dark", 0, 9, "piers")
    tower(slant, 84, 860, 132, 38, 34, 0, 10)
    tower(prewar, -30, 740, 98, 44, 30, 0, 11, "city buff")
    tower(prewar, -170, 730, 112, 40, 28, 0, 12, "city stone")
    tower(slab, -400, 800, 118, 54, 28, "city glass", "city concrete", 0, 13, "ribbon")
    tower(flats, 120, 790, 98, 32, 22, 0, 14, "city concrete")
    tower(deco, -130, 960, 206, 42, "city brown", 0, 15)
    tower(slab, 4, 790, 134, 46, 30, "city glass b", "city concrete", 0, 16, "ribbon")
    tower(slab, -220, 750, 150, 44, 30, "city glass", "city stone", 0, 17, "piers")
    tower(slant, -100, 900, 186, 38, 34, 0, 18)

    def there(bearing, far):
        """What is seen in the direction `bearing`, clockwise from the north."""
        return far * math.sin(math.radians(bearing)), -far * math.cos(math.radians(bearing))

    for k in range(22):  # the second cluster, newer: glass, flats
        x, z = there(258 + 16 * k / 21 + pick.uniform(-0.5, 0.5), pick.uniform(2300, 2620))
        m.clear = clear_at(math.hypot(x, z))
        h = pick.uniform(100, 170) + 66 * (k % 5 == 2)
        (
            lambda: slab(m, x, z, h, 34, 44, "city glass b", "city white", 0, 20 + k),
            lambda: flats(m, x, z, h, 32, 24, 90, 20 + k),
            lambda: slant(m, x, z, h, 36, 34, 90, 20 + k),
            lambda: slab(m, x, z, h, 30, 44, "city glass", "city dark", 0, 20 + k, "ribbon"),
            lambda: pyramid_top(m, x, z, h, 38, "city buff", 45, 20 + k),
        )[k % 5]()
    for k in range(46):
        x, z = there(pick.uniform(252, 282), pick.uniform(1700, 2500))
        body(x, z, pick.uniform(14, 48), 300 + k)
    for k in range(14):  # the third, outlines
        x, z = there(332 + 12 * k / 13 + pick.uniform(-0.3, 0.3), pick.uniform(4600, 5200))
        m.clear = clear_at(math.hypot(x, z))
        m.b(x, z, pick.uniform(34, 50), pick.uniform(30, 40), 0, pick.uniform(95, 172), pick.choice(("city glass", "city concrete", "city glass b", "city buff")))
    x, z = there(322, 3200)  # the mast of the television
    m.clear = clear_at(3200)
    for k in range(8):
        m.cyl(1.7 - k * 0.12, 40, (x, -z, k * 40), "sign red" if k % 2 == 0 else "city white", 1.6 - k * 0.12, sides=6)
        if k % 2:
            beacon(m, x, z, k * 40 + 40)


def lines(first, last, near):
    """Where the ground is cut between `first` and `last`: every 8 m close to `near`, wider and wider away from it."""
    out = []
    for way, end in ((-1, first), (1, last)):
        at, step = near, 8.0
        while (end - at) * way > 0:
            out.append(at)
            at += way * step
            if abs(at - near) > 200:
                step *= 1.16
        out.append(end)
    return out


def land(m, time):
    """The ground that nothing else covers, its hills, and the forest of the horizon."""
    layer(m, time, 1)
    hole = (33, 88, -139, 139)  # where the ravine has a ground of its own
    xs = sorted({*lines(-6400, 6400, 0), hole[0], hole[1]})
    zs = sorted({*lines(-6400, 6400, 0), *range(320, 440, 6), hole[2], hole[3]})
    at = {}

    def corner(x, z):
        far = math.hypot(x, z)
        low = 0.10 + 0.0012 * max(0, far - 120)
        return x, -z, relief.height(x, z) - low

    m.held += 1  # its corners say how high they are
    for x0, x1 in zip(xs, xs[1:]):
        for z0, z1 in zip(zs, zs[1:]):
            x, z = (x0 + x1) / 2, (z0 + z1) / 2
            if hole[0] < x < hole[1] and hole[2] < z < hole[3]:
                continue
            far = math.hypot(x, z)
            m.clear = clear_at(far)
            for c in ((x0, z0), (x1, z0), (x1, z1), (x0, z1)):
                if c not in at:
                    at[c] = corner(*c)
            four = [at[c] for c in ((x0, z1), (x1, z1), (x1, z0), (x0, z0))]
            m.add(four, [(0, 1, 2, 3)], "land" if far < 620 else "tree far")
    m.held -= 1
    pick = random.Random(9)
    for k, (a, b, count, wide) in enumerate(((620, 1000, 900, (9, 16)), (1000, 1700, 1300, (13, 24)), (1700, 2700, 1300, (20, 38)))):
        for _ in range(count):  # the forest that the town is built in
            t, r = pick.uniform(0, math.tau), math.sqrt(pick.uniform(a * a, b * b))
            woods(m, *(q for c in (math.cos(t) * r, math.sin(t) * r) for q in (c, c)), 1, pick.randrange(1 << 30), (17, 30), wide)
    for k, (r, h) in enumerate(((3000, 44), (4300, 74), (6000, 118))):  # ridges, their edge made of trees
        m.clear = clear_at(r)
        n = 420
        p = [pick.uniform(0, 6) for _ in range(5)]
        turn = [math.tau * i / n for i in range(n)]
        top = [
            relief.height(math.cos(t) * r, -math.sin(t) * r)
            + h * (0.62 + 0.22 * math.sin(3 * t + p[0]) + 0.16 * math.sin(7 * t + p[1]) + 0.07 * math.sin(17 * t + p[2]))
            + pick.uniform(0, 9)
            for t in turn
        ]
        v = [(math.cos(t) * r, math.sin(t) * r, y) for t, high in zip(turn, top) for y in (-60, high)]
        m.held += 1
        m.add(v, [(2 * i, 2 * ((i + 1) % n), 2 * ((i + 1) % n) + 1, 2 * i + 1)[::-1] for i in range(n)], "tree far")
        m.held -= 1


MATERIALS["land"] = P(0.088, 0.103, 0.050, r=0.95)
LAYERS = dict(land=land, near=near, interstate=interstate, low=low_city, downtown=downtown)


def add_to(T):
    for n_, f in LAYERS.items():
        for time in ("day", "night"):
            T[f"st_city_{n_}_{time}"] = (f, (time,), {"city": True})
