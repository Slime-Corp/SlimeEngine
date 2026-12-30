from core import *


# ------------------------------------------------ the row of brick stores, west
def upper(
    m, w, floors, kind, xs, size=(1.05, 1.75), base=3.6, rise=3.1, frame="cream", seed=1, ply=(), ac=()
):
    holes, fills = [], []
    for f in range(floors):
        z = base + 0.75 + f * rise
        for i, x in enumerate(xs):
            holes.append((x - size[0] / 2, x + size[0] / 2, z, z + size[1]))
            fills.append((x, z, f, i))
    return holes, lambda: [
        m.window(x, z, *size, frame=frame, seed=seed + f * 10 + i, ply=(f, i) in ply, ac=(f, i) in ac)
        for x, z, f, i in fills
    ]


def store(
    m,
    w,
    h,
    kind,
    front,
    floors=2,
    xs=(-2.7, -0.9, 0.9, 2.7),
    seed=1,
    frame="cream",
    trim="stone",
    cornice="dark stone",
    depth=13,
    ply=(),
    ac=(),
    side=None,
):
    holes, fill = upper(m, w, floors, kind, xs, frame=frame, seed=seed, ply=ply, ac=ac)
    m.wall(-w / 2, w / 2, 3.55, h, holes, kind, seed)
    fill()
    m.shell(w, depth, h, f"wall {kind}")
    m.cornice(-w / 2, w / 2, h, cornice)
    # The shop's front: two posts, a beam, a display set back, a door in the middle or aside.
    for x in (-w / 2 + 0.22, w / 2 - 0.22):
        m.box((0.44, 0.36, 3.0), (x, 0.1, 0), trim)
        m.box((0.52, 0.42, 0.3), (x, 0.08, 0), trim)
        m.box((0.52, 0.42, 0.16), (x, 0.08, 2.84), trim)
    m.box((w, 0.4, 0.6), (0, 0.12, 3.0), trim)
    for s in "ewn":
        m.side(s, w, depth, h - 0.02, kind)


def display(m, x0, x1, back=1.3, foot=0.55, top=2.75, tone="black", floor="wood"):
    """A window whose glass is not drawn: its foot, its frame, its box."""
    w, c = x1 - x0, (x0 + x1) / 2
    m.box((w, 0.16, foot), (c, 0.12, 0), tone)
    m.box((w, back, 0.06), (c, back / 2 + 0.06, foot - 0.05), floor)
    m.quad(x0, x1, foot, top + 0.25, back, "display")
    m.box((0.04, back, top - foot + 0.25), (x0, back / 2 + 0.06, foot), "display")
    m.box((0.04, back, top - foot + 0.25), (x1, back / 2 + 0.06, foot), "display")
    m.box((w, back, 0.05), (c, back / 2 + 0.06, top + 0.2), "display")
    for x in (x0 + 0.03, x1 - 0.03):
        m.box((0.06, 0.08, top - foot), (x, 0.08, foot), tone)
    for z in (foot, top - 0.06):
        m.box((w, 0.1, 0.07), (c, 0.08, z), tone)
    m.box((w, 0.1, top + 0.25 - top), (c, 0.08, top), tone)


def board(m, x0, x1, tone, z=3.02, h=0.62, y=-0.14):
    m.soft((x1 - x0, 0.12, h), ((x0 + x1) / 2, y, z), tone, 0.02)


def records(m):
    store(
        m, 8, 10, "brick", None, seed=3, xs=(-2.55, 0, 2.55), ac={(0, 2)}, frame="dark", cornice="dark stone"
    )
    display(m, -3.5, 0.6, tone="black")
    display(m, 2.0, 3.5, tone="black")
    m.door(1.3, 1.1, 2.5, 0.95, "orange")
    m.box((1.4, 0.9, 0.06), (1.3, 0.5, 2.62), "black")
    m.box((1.36, 0.9, 0.04), (1.3, 0.5, 0), "dark stone")
    pick = random.Random(5)
    for r in range(3):
        for i in range(8):
            x, z = -3.2 + i * 0.46, 0.95 + r * 0.56
            c = pick.choice(
                ("orange", "turquoise", "strawberry", "yellow", "cream", "navy", "poster b", "pistachio")
            )
            with m.turned((0, pick.uniform(-3, 3), 0), (x, 1.24, z)):
                m.quad(-0.17, 0.17, 0, 0.34, 0, c)
                m.cyl(
                    0.09, 0.004, (0, -0.006, 0.17), pick.choice(("dark", "cream", "red")), axis="y", sides=12
                )
    for i, (x, z, r) in enumerate(((-2.7, 2.1, 0.3), (-1.3, 1.9, 0.42), (0, 2.15, 0.26))):
        m.cyl(r, 0.015, (x, 0.5, z), "black", axis="y", sides=24)
        m.cyl(r * 0.34, 0.02, (x, 0.492, z), ("yellow", "strawberry", "turquoise")[i], axis="y")
        m.tube([(x, 0.5, z + r), (x, 0.5, 2.95)], 0.004, "steel", 4)
    for i in range(3):
        m.soft((0.55, 0.4, 0.5), (-2.7 + i * 1.25, 0.55, 0.55), "wood", 0.02)
        m.box((0.5, 0.3, 0.1), (-2.7 + i * 1.25, 0.55, 1.0), ("cream", "orange", "navy")[i])
    m.poster(2.4, 1.1, 0.5, 0.75, 0.062 + 0.02, 4)
    m.poster(3.05, 1.3, 0.55, 0.8, 0.08, 9)
    board(m, -3.9, 3.9, "black", h=0.72)
    m.text("Side B Records", (-1.9, -0.21, 3.1), 0.56, "orange", "groove", 0.03)
    m.text("NEW & USED - WE BUY VINYL", (1.75, -0.21, 3.27), 0.2, "cream", "plain", 0.02)


def records_sign(m):
    """A record that sticks out of the wall, seen from along the street."""
    for y in (-0.14, 0.14):
        with m.turned((0, 0, 0 if y < 0 else 180), (0, 0, 0)):
            for r, c in ((0.78, "orange tube"), (0.62, "pink tube"), (0.46, "violet tube")):
                m.tube([(x, -0.16, z) for x, z in arc(0, 0, r, 0, 360, 36)], 0.02, tube(c), 5)
            m.text("B", (0, -0.17, -0.17), 0.34, tube("white tube"), "groove", 0.02)


def records_sign_back(m):
    m.cyl(0.92, 0.24, (0, -0.12, 0), "black", axis="y", sides=36)
    m.cyl(0.3, 0.27, (0, -0.135, 0), "poster b", axis="y", sides=24)
    m.tube([(0.9, 0, 0.0), (1.5, 0, 0)], 0.04, "steel")
    m.tube([(0.6, 0, 0.7), (1.5, 0, 0.95)], 0.025, "steel")


def laundry(m):
    store(
        m,
        8,
        10.6,
        "tan",
        None,
        seed=11,
        frame="turquoise",
        trim="turquoise",
        cornice="stone",
        ply={(1, 3)},
        ac={(0, 0)},
    )
    display(m, -3.5, 0.9, back=2.6, tone="cream", floor="paving a")
    display(m, 2.3, 3.5, tone="cream")
    m.door(1.6, 1.1, 2.5, 0.8, "turquoise")
    m.box((1.4, 0.8, 0.05), (1.6, 0.45, 2.6), "cream")
    for i in range(5):
        x = -3.05 + i * 0.82
        for z in (0.6, 1.52):
            m.soft((0.76, 0.8, 0.88), (x, 2.15, z), "white a", 0.02)
            m.cyl(0.27, 0.05, (x, 1.70, z + 0.42), "chrome", axis="y", sides=24)
            m.cyl(0.21, 0.03, (x, 1.69, z + 0.42), "glass", axis="y", sides=24)
            m.box((0.6, 0.02, 0.1), (x, 1.74, z + 0.74), "turquoise")
    m.soft((2.2, 0.45, 0.1), (-1.6, 0.75, 0.95), "orange", 0.02)
    for x in (-2.4, -0.8):
        m.box((0.06, 0.3, 0.45), (x, 0.75, 0.52), "chrome")
    m.box((0.3, 0.02, 0.5), (-2.0, 0.75, 1.05), "strawberry")
    m.box((0.26, 0.1, 0.1), (-2.12, 0.7, 1.05), "strawberry")
    m.poster(2.9, 1.0, 0.7, 1.0, 0.09, 12)
    board(m, -3.9, 3.9, "sky blue", h=0.72)
    m.text("Ledger Wash", (-1.35, -0.21, 3.1), 0.5, "cream", "round", 0.03)
    m.text("COIN LAUNDRY", (2.35, -0.21, 3.26), 0.24, "navy", "poster", 0.02)


def laundry_sign_back(m):
    m.prism([(-0.6, -1.0), (0.6, -1.0), (0.6, 1.0), (-0.6, 1.0)], -0.1, 0.1, "sky blue", "cream")
    m.tube([(0.6, 0, 0.6), (1.2, 0, 0.6)], 0.04, "steel")
    m.tube([(0.6, 0, -0.6), (1.2, 0, -0.6)], 0.04, "steel")


def laundry_sign(m):
    sock = [
        (-0.12, 0.8),
        (0.28, 0.8),
        (0.28, -0.1),
        *arc(0.02, -0.42, 0.27, 20, -90, 6),
        (-0.42, -0.72),
        *arc(-0.42, -0.52, 0.2, 270, 90, 6),
        (-0.12, -0.22),
        (-0.12, 0.8),
    ]
    for turn in (0, 180):
        with m.turned((0, 0, turn)):
            m.tube([(x, -0.13, z) for x, z in sock], 0.024, tube("sea tube"), 5)
            m.tube([(-0.12, -0.13, 0.58), (0.28, -0.13, 0.58)], 0.02, tube("pink tube"), 5)
            m.tube([(-0.12, -0.13, 0.46), (0.28, -0.13, 0.46)], 0.02, tube("pink tube"), 5)


def pawn(m):
    store(m, 8, 7, "brown", None, floors=1, seed=21, frame="stone", cornice="stone", xs=(-2.6, 0, 2.6))
    m.box((7.12, 0.16, 0.5), (0, 0.12, 0), "navy")
    m.quad(-3.56, 3.56, 0, 3, 0.3, "display")
    m.shutter(-3.5, -0.9, 0.5, 2.85, 0.1)
    m.shutter(1.9, 3.5, 0.5, 2.85, 0.1)
    m.box((0.14, 0.2, 3), (-0.85, 0.1, 0), "navy")
    m.box((0.14, 0.2, 3), (1.85, 0.1, 0), "navy")
    display(m, -0.75, 0.55, back=0.9, tone="navy")
    m.door(1.2, 1.1, 2.5, 0.22, "navy")
    m.box((0.3, 0.05, 0.9), (-0.35, 0.5, 0.8), "wood")
    m.cyl(0.2, 0.1, (-0.35, 0.47, 0.82), "orange", axis="y")
    m.cyl(0.15, 0.1, (-0.35, 0.47, 1.08), "orange", axis="y")
    m.soft((0.5, 0.35, 0.4), (0.2, 0.55, 0.55), "dark")
    m.quad(0, 0.4, 0.62, 0.9, 0.37, "glass")
    m.text("CLOSED\nDUE TO STORM", (-2.2, 0.055, 1.35), 0.75, "orange", "stencil", 0.01, slant=0.05)
    board(m, -3.9, 3.9, "yellow", h=0.72)
    m.text("PAWN", (-1.1, -0.21, 3.12), 0.46, "navy", "slab", 0.03)
    m.text("BELLSCAR JEWELRY & PAWN", (2.65, -0.21, 3.26), 0.24, "navy", "poster", 0.02)
    for i, (x, z) in enumerate(((0, 0.1), (-0.24, -0.28), (0.24, -0.28))):
        m.ball(0.19, (3.0 + x, -0.85, 4.6 + z), "brass")
        m.tube([(3.0 + x, -0.85, 4.6 + z), (3.0, -0.85, 5.1)], 0.02, "brass")
    m.tube([(3.0, 0, 5.1), (3.0, -0.95, 5.1)], 0.03, "dark")


def wings(m):
    w = 7
    m.shell(w, 9, 4, "white b", parapet=0.5)
    m.wall(-3.5, 3.5, 0, 4.4, [(-2.9, 1.1, 1.05, 2.55), (1.75, 2.85, 0, 2.4)], "lemon", 1)
    for r in range(6):  # tiles
        for i in range(20):
            if (r + i) % 2 == 0:
                m.quad(-3.5 + i * 0.35, -3.15 + i * 0.35, r * 0.175, (r + 1) * 0.175, -0.004, "white a")
    m.box((4.2, 0.5, 0.08), (-0.9, -0.12, 1.02), "chrome")
    m.quad(-2.9, 1.1, 1.05, 2.55, 2.2, "display")
    m.box((4, 2, 0.05), (-0.9, 1.2, 1.0), "chrome")
    m.box((4, 2, 0.05), (-0.9, 1.2, 2.55), "display")
    for i in range(4):
        m.quad(-2.75 + i * 0.95, -1.9 + i * 0.95, 1.7, 2.45, 2.15, "cream")
        m.quad(-2.68 + i * 0.95, -2.2 + i * 0.95, 2.2, 2.34, 2.14, "red")
        for k in range(4):
            m.quad(-2.68 + i * 0.95, -2.0 + i * 0.95, 1.78 + k * 0.1, 1.82 + k * 0.1, 2.14, "dark")
    m.shutter(-2.9, -0.95, 1.35, 2.55, 0.12, "steel")
    m.door(2.3, 1.06, 2.36, 0.2, "red")
    m.awning(-3.2, 1.4, 3.0, 1.3, 0.35, ("red", "cream"))
    m.box((7.2, 0.5, 0.3), (0, 0.1, 4.2), "red")
    m.soft((4.6, 0.2, 1.2), (-0.6, -0.05, 4.65), "red", 0.05)
    m.text("Big Lem's", (-0.6, -0.17, 4.86), 0.78, "lemon", "comic", 0.05, slant=0.12)
    m.text("WINGS", (2.6, -0.02, 4.6), 0.42, "cream", "poster", 0.05)
    with m.turned((0, 18, 0), (2.55, 0.35, 5.75)):  # the lemon that burns
        m.ball(0.62, (0, 0, 0), "lemon", 0.78, 20)
        m.cyl(0.16, 0.28, (0, 0, 0.4), "lemon", 0.05)
        m.cyl(0.16, 0.24, (0, 0, -0.62), "lemon", 0.2)
    for x, h, c in (
        (-0.35, 1.0, "red"),
        (0, 1.35, "orange"),
        (0.33, 0.9, "red"),
        (0.12, 0.8, "yellow"),
        (-0.18, 0.75, "yellow"),
    ):
        m.prism(
            [
                (2.55 + x - 0.17, 6.15),
                (2.55 + x + 0.17, 6.15),
                (2.55 + x + 0.1, 6.15 + h * 0.55),
                (2.55 + x + 0.02, 6.15 + h),
                (2.55 + x - 0.12, 6.15 + h * 0.5),
            ],
            0.28 - abs(x) * 0.3,
            0.4 - abs(x) * 0.3,
            c,
        )


def wings_tubes(m):
    m.tube(
        [
            (-2.95, -0.18, 4.62),
            (1.75, -0.18, 4.62),
            (1.75, -0.18, 5.88),
            (-2.95, -0.18, 5.88),
            (-2.95, -0.18, 4.62),
        ],
        0.022,
        tube("yellow tube"),
        5,
    )


def fire_escape(m, floors=2, w=5.4, rise=3.1, base=4.1):
    for f in range(floors):
        z = base + f * rise
        m.box((w, 1.05, 0.05), (0, -0.62, z), "dark")
        for q in (0.5, 1.0):
            m.box((w, 0.035, 0.035), (0, -1.13, z + q), "dark")
            for s in (-1, 1):
                m.box((0.035, 1.05, 0.035), (s * w / 2, -0.62, z + q), "dark")
        for i in range(int(w / 0.16) + 1):
            m.box((0.018, 0.018, 1.0), (-w / 2 + i * w / int(w / 0.16), -1.13, z), "dark")
        for s in (-1, 1):
            m.tube([(s * w * 0.42, 0, z - 0.8), (s * w * 0.42, -1.0, z)], 0.02, "dark", 4)
        if f < floors - 1:
            a, b = -1.5, 1.5
            for y in (-0.42, -0.95):
                m.tube([(a, y, z + 0.05), (b, y, z + rise)], 0.03, "dark", 4)
            for k in range(1, 14):
                m.box((0.2, 0.53, 0.025), (a + (b - a) * k / 14, -0.685, z + rise * k / 14), "dark")
    for x in (1.9, 2.3):
        m.tube([(x, -1.0, base - 1.5), (x, -1.0, base + 1)], 0.02, "dark", 4)
    for k in range(8):
        m.box((0.4, 0.02, 0.02), (2.1, -1.0, base - 1.45 + k * 0.3), "dark")


# ------------------------------------------------ the club
def club_outside(m):
    m.shell(16, 18, 7, "wall plum", parapet=0.9)
    for f in "ewn":
        m.side(f, 16, 18, 6.98, "plum")
    m.wall(-8, 8, 0, 7.6, [(-2.4, 2.4, 0, 3.7)], "plum", 41, solid_=False)
    m.box((16.1, 0.5, 0.3), (0, 0.05, 0), "black")
    m.cornice(-8, 8, 7.6, "black", 0.35, 0.8)
    for s in (-1, 1):
        for i, h in enumerate((9.6, 9.0, 8.4)):
            m.box((0.34, 0.5 - i * 0.1, h - 0), (s * (2.75 + i * 0.55), -0.12, 0), "black")
            m.box((0.12, 0.52 - i * 0.1, h - 0.25), (s * (2.75 + i * 0.55), -0.16, 0.1), "brass")
    m.box((5.2, 0.5, 1.6), (0, 0.05, 7.6), "black")
    m.box((5.2, 0.55, 0.08), (0, 0.05, 9.2), "brass")
    # Two frames for what plays, with words alone.
    for s, a, b in ((-1, "THURSDAYS", "Ladies\nNight"), (1, "DOORS 9 PM", "21 and Up\nID Required")):
        x = s * 5.6
        m.soft((1.7, 0.12, 2.5), (x, -0.05, 1.0), "brass", 0.03)
        m.quad(x - 0.74, x + 0.74, 1.12, 3.38, -0.115, "black")
        m.text(a, (x, -0.125, 2.95), 0.22, "brass", "poster", 0.01)
        m.text(b, (x, -0.125, 1.75), 0.9, "cream", "deco", 0.01, wide=1.3)
        m.quad(x - 0.5, x + 0.5, 1.42, 1.46, -0.12, "velvet")
    # The marquee, and its board.
    m.prism([(-3.3, 3.95), (3.3, 3.95), (3.3, 4.95), (-3.3, 4.95)], -2.0, 0, "black")
    m.box((6.7, 2.05, 0.07), (0, -1.0, 4.95), "brass")
    m.box((6.7, 2.05, 0.07), (0, -1.0, 3.9), "brass")
    m.quad(-3.1, 3.1, 4.05, 4.88, -2.01, "cream")
    for z in (4.45,):
        m.quad(-3.1, 3.1, z, z + 0.015, -2.012, "dark stone")
    m.text("CLOSED DUE TO STORM", (0, -2.02, 4.52), 0.29, "dark", "poster", 0.01)
    m.text("PLEASE COME AGAIN", (0, -2.02, 4.11), 0.27, "velvet", "poster", 0.01)
    for x in (-2.9, 2.9):
        m.tube([(x, -1.9, 4.95), (x, 0, 6.3)], 0.025, "dark")


def club_bulbs(m):
    for i in range(17):
        m.ball(0.05, (-3.2 + i * 0.4, -2.06, 4.94), tube("yellow tube"), sides=8)
        m.ball(0.05, (-3.2 + i * 0.4, -2.06, 3.95), tube("yellow tube"), sides=8)
    for s in (-1, 1):
        for i in range(3):
            m.tube(
                [
                    (s * (3.02 + i * 0.55), -0.42 + i * 0.05, 0.5),
                    (s * (3.02 + i * 0.55), -0.42 + i * 0.05, 8.9 - i * 0.6),
                ],
                0.022,
                tube("violet tube"),
                5,
            )
    m.text("Club Velour", (0, -0.25, 7.95), 0.98, tube("pink tube"), "deco", 0.05, wide=4.9)
    for i in range(4):
        for j in range(3):
            m.quad(-2.1 + i * 1.2, -1.9 + i * 1.2, 0.4 + j, 0.42 + j, -9, "black")


def club_blade_back(m):
    """The blade, seen from along the street: it sticks out of the wall towards Blender's -y, which is its x here."""
    m.prism(
        [(-0.75, 0), (0.55, 0), (0.55, 5.4), (0.2, 6.0), (-0.4, 6.0), (-0.75, 5.6)],
        -0.17,
        0.17,
        "black",
        "brass",
    )
    m.tube([(0.5, 0, 0.7), (1.1, 0, 0.7)], 0.05, "dark")
    m.tube([(0.5, 0, 4.8), (1.1, 0, 4.8)], 0.05, "dark")


def club_blade(m):
    for turn in (0, 180):
        with m.turned((0, 0, turn), (-0.1 if turn == 0 else -0.1, 0, 0)):
            for i, c in enumerate("VELOUR"):
                m.text(c, (0, -0.2, 4.95 - i * 0.82), 0.62, tube("pink tube"), "deco", 0.04)
            m.tube(
                [
                    (x, -0.19, z)
                    for x, z in (
                        (-0.56, 0.1),
                        (0.56, 0.1),
                        (0.56, 5.3),
                        (0.22, 5.85),
                        (-0.25, 5.85),
                        (-0.56, 5.45),
                        (-0.56, 0.1),
                    )
                ],
                0.02,
                tube("violet tube"),
                5,
            )


def rope(m):
    posts = ((-1.9, -1.0), (-1.9, -2.6), (0.0, -2.6), (1.9, -2.6))
    for x, y in posts:
        m.cyl(0.16, 0.03, (x, y, 0), "brass")
        m.cyl(0.025, 0.95, (x, y, 0), "brass", sides=10)
        m.ball(0.05, (x, y, 0.98), "brass", sides=10)
    for (a, b), (c, d) in zip(posts, posts[1:]):
        if a == 0:
            continue
        m.tube(
            [
                (a + (c - a) * t / 10, b + (d - b) * t / 10, 0.9 - 0.26 * math.sin(math.pi * t / 10))
                for t in range(11)
            ],
            0.022,
            "velvet",
        )
    # A banner torn from somewhere, caught on it.
    n = 9
    for k in range(n):
        a = k / n
        x = -1.7 + a * 1.4
        z = 0.72 + 0.06 * math.sin(k)
        m.add(
            [
                (x, -2.63, z),
                (x + 0.17, -2.66, z + 0.02),
                (x + 0.2, -2.72 - 0.03 * k, 0.08 + 0.04 * (k % 3)),
                (x + 0.02, -2.7 - 0.03 * k, 0.1),
            ],
            [(3, 2, 1, 0), (0, 1, 2, 3)],
            "orange" if k % 2 else "cream",
        )


# ------------------------------------------------ the diner
def rounded(w, d, r, n=6):
    pts = []
    for cx, cy, a in (
        (w / 2 - r, r, -90),
        (w / 2 - r, d - r, 0),
        (-w / 2 + r, d - r, 90),
        (-w / 2 + r, r, 180),
    ):
        pts += [
            (cx + r * math.cos(math.radians(a + 90 * i / n)), cy + r * math.sin(math.radians(a + 90 * i / n)))
            for i in range(n + 1)
        ]
    return pts


def band(m, pts, z0, z1, out, paint, skip=None):
    """A band around an outline, moved outwards; `skip` leaves out what lies in it."""
    n = len(pts)
    sum(p[0] for p in pts) / n
    sum(p[1] for p in pts) / n
    grown = []
    for i, p in enumerate(pts):
        a, b = Vector(pts[i - 1]), Vector(pts[(i + 1) % n])
        t = (b - a).normalized()
        grown.append((p[0] + t.y * out, p[1] - t.x * out))
    for i in range(n):
        a, b = grown[i], grown[(i + 1) % n]
        e = [(a, b)]
        if skip:
            e = skip(a, b)
        for a, b in e:
            t = (Vector(b) - Vector(a)).normalized()
            q = Vector((-t.y, t.x)) * 0.08
            v = [(a[0], a[1], z0), (b[0], b[1], z0), (b[0], b[1], z1), (a[0], a[1], z1)] + [
                (p[0] + q.x, p[1] + q.y, z) for p, z in ((a, z0), (b, z0), (b, z1), (a, z1))
            ]
            m.add(
                v, [(0, 1, 2, 3), (5, 4, 7, 6), (3, 2, 6, 7), (1, 0, 4, 5), (1, 5, 6, 2), (4, 0, 3, 7)], paint
            )


def diner_gap(a, b, x0=1.4, x1=2.7):
    if abs(a[1]) < 0.3 and abs(b[1]) < 0.3 and a[0] < x0 and b[0] > x1:
        return [(a, (x0, a[1])), ((x1, a[1]), b)]
    return [(a, b)]


def diner(m):
    w, d = 14.6, 12
    pts = rounded(w, d, 1.6)
    for z0, z1, out, c in (
        (0, 0.25, 0.06, "black"),
        (0.25, 0.5, 0, "chrome"),
        (0.5, 0.62, 0.03, "red"),
        (0.62, 0.86, 0, "chrome"),
        (0.86, 1.0, 0.05, "red"),
    ):
        band(m, pts, z0, z1, out, c, diner_gap)
    for z0, z1, out, c in (
        (2.55, 2.75, 0.02, "chrome"),
        (2.75, 2.95, 0.06, "red"),
        (2.95, 3.3, 0.02, "chrome"),
        (3.3, 3.45, 0.10, "red"),
        (3.45, 3.75, 0.05, "cream"),
    ):
        band(m, pts, z0, z1, out, c)
    # The posts between the windows, which have no glass.
    for i, p in enumerate(pts):
        if i % 2 == 0:
            m.box((0.1, 0.1, 1.6), (p[0], p[1], 0.97), "chrome")
    for x in (-5.4, -4.0, -2.6, -1.2, 0.1, 1.35, 2.75, 4.1, 5.5):
        m.box((0.09, 0.1, 1.6), (x, 0.05, 0.97), "chrome")
    for y in (3, 4.6, 6.2, 7.8, 9.2):
        for s in (-1, 1):
            m.box((0.1, 0.09, 1.6), (s * (w / 2 - 0.05), y, 0.97), "chrome")
    m.quad(-w / 2 + 0.3, w / 2 - 0.3, 0, 3.4, 9.0, "cream")
    m.box((w - 1, 0.1, 3.4), (0, 9.05, 0), "cream")
    m.box((w - 1, 0.06, 1.0), (0, 8.97, 0), "red")
    m.box((w - 0.3, d - 0.3, 0.12), (0, d / 2, 3.3), "cream")
    m.box((w - 1, d - 1, 0.3), (0, d / 2, 3.75), "tar")
    band(m, pts, 3.75, 4.1, -0.4, "chrome")
    # The floor, in checks.
    for i in range(24):
        for j in range(15):
            m.flat(
                -w / 2 + 0.2 + i * 0.592,
                -w / 2 + 0.2 + (i + 1) * 0.592,
                0.2 + j * 0.59,
                0.2 + (j + 1) * 0.59,
                0.035,
                "cream" if (i + j) % 2 else "black",
            )
    # Its counter, its stools: they are stacked, but for one place that is laid.
    m.box((8.6, 0.7, 1.0), (-1.6, 6.3, 0.03), "red")
    m.box((8.7, 0.06, 0.16), (-1.6, 5.93, 0.3), "chrome")
    m.box((8.7, 0.06, 0.16), (-1.6, 5.93, 0.6), "chrome")
    m.soft((8.9, 0.9, 0.07), (-1.6, 6.25, 1.03), "cream", 0.02)
    m.box((8.92, 0.05, 0.09), (-1.6, 5.79, 1.02), "chrome")

    def stool(x, y, z=0, up=False):
        if up:
            m.cyl(0.2, 0.1, (x, y, z), "red")
            m.cyl(0.04, 0.6, (x, y, z + 0.1), "chrome")
            m.cyl(0.18, 0.03, (x, y, z + 0.68), "chrome")
        else:
            m.cyl(0.18, 0.03, (x, y, z), "chrome")
            m.cyl(0.04, 0.62, (x, y, z), "chrome")
            m.cyl(0.2, 0.1, (x, y, z + 0.62), "red")
            m.cyl(0.205, 0.035, (x, y, z + 0.65), "chrome")

    for i in range(9):
        if i == 6:
            stool(-5.4 + i * 0.95, 5.35, 0.035)
        else:
            stool(-5.4 + i * 0.95, 6.2, 1.1, True)
    x = 0.3
    m.cyl(0.14, 0.02, (x, 6.0, 1.1), "white c", sides=20)
    m.cyl(0.045, 0.09, (x + 0.27, 6.02, 1.1), "red", 0.05)
    m.box((0.02, 0.18, 0.01), (x - 0.2, 6.0, 1.1), "chrome")
    m.box((0.02, 0.18, 0.01), (x + 0.18, 6.0, 1.1), "chrome")
    m.quad(x - 0.1, x + 0.1, 1.1, 1.3, 6.2, "poster a")
    # Behind it: machines, a hatch, the menu.
    m.box((8.6, 0.6, 0.95), (-1.6, 8.6, 0.03), "chrome")
    m.box((2.6, 0.06, 0.9), (-3.4, 8.96, 1.25), "display")
    m.box((2.8, 0.3, 0.05), (-3.4, 8.8, 1.2), "chrome")
    for x, h, c in ((0.2, 0.55, "chrome"), (0.8, 0.42, "chrome"), (1.4, 0.3, "red"), (2.0, 0.5, "white b")):
        m.soft((0.45, 0.4, h), (x, 8.6, 0.98), c, 0.03)
    for i in range(4):
        m.quad(-1.4 + i * 1.15, -0.35 + i * 1.15, 2.05, 2.85, 8.93, "black")
        m.quad(-1.3 + i * 1.15, -0.8 + i * 1.15, 2.62, 2.74, 8.92, "yellow")
        for k in range(4):
            m.quad(-1.3 + i * 1.15, -0.5 + i * 1.15, 2.13 + k * 0.11, 2.16 + k * 0.11, 8.92, "cream")

    # The booths along the front and the south.
    def booth(x, y, turn=0):
        with m.turned((0, 0, turn), (x, y, 0.03)):
            for s in (-1, 1):
                m.soft((0.55, 1.25, 0.45), (s * 0.78, 0, 0), "red", 0.04)
                m.soft((0.14, 1.25, 1.1), (s * 1.08, 0, 0), "red", 0.04)
                m.box((0.16, 1.27, 0.05), (s * 1.08, 0, 1.08), "chrome")
            m.soft((0.72, 1.2, 0.05), (0, 0.02, 0.7), "cream", 0.02)
            m.cyl(0.04, 0.7, (0, 0, 0), "chrome")
            m.cyl(0.25, 0.03, (0, 0, 0), "chrome")
            m.cyl(0.03, 0.14, (0.1, 0.5, 0.75), "red", 0.015)
            m.cyl(0.03, 0.14, (0.02, 0.5, 0.75), "yellow", 0.015)
            m.box((0.14, 0.06, 0.1), (-0.12, 0.5, 0.75), "chrome")

    for x in (-5.0, -2.55, -0.1):
        booth(x, 0.95)
    booth(4.4, 0.95)
    for y in (3.2, 5.6):
        booth(6.2, y, 90)
    m.soft((1.1, 0.7, 1.7), (5.9, 8.4, 0.03), "orange", 0.2)
    m.box((0.8, 0.03, 0.5), (5.9, 8.03, 1.0), "yellow")
    # The door, propped open by a chair, and its step.
    with m.turned((0, 0, -78), (1.42, 0.05, 0)):
        m.box((1.2, 0.05, 2.45), (0.6, 0, 0.05), "chrome")
        m.box((1.0, 0.06, 1.9), (0.6, 0, 0.35), "red")
    m.box((1.36, 0.12, 0.12), (2.05, 0.05, 2.45), "chrome")
    # What carries the sign.
    for x in (-4.6, -1.5, 1.5, 4.6):
        m.tube([(x, 0.4, 3.7), (x, 0.4, 6.0)], 0.05, "dark")
        m.tube([(x, 2.2, 3.9), (x, 0.4, 5.4)], 0.035, "dark")
    m.box((10.4, 0.06, 0.08), (0, 0.4, 4.35), "dark")
    m.box((10.4, 0.06, 0.08), (0, 0.4, 5.7), "dark")
    m.soft((3.6, 0.1, 0.5), (4.3, -0.1, 3.95), "black", 0.02)


def diner_tubes(m):
    m.text("Dot's", (-3.75, 0.28, 4.35), 1.75, tube("red tube"), "diner", 0.1)
    m.text("Diner", (1.45, 0.28, 4.4), 1.4, tube("white tube"), "diner", 0, neon=0.024)
    m.text("OPEN 24 HOURS", (4.3, -0.17, 4.02), 0.34, tube("yellow tube"), "poster", 0.02, spacing=1.4)
    pts = rounded(14.6, 12, 1.6)
    for z, c in ((3.62, "sea tube"), (2.85, "red tube")):
        for i in range(len(pts)):
            a, b = pts[i], pts[(i + 1) % len(pts)]
            k = Vector((b[0] - a[0], b[1] - a[1])).normalized()
            o = (k.y * 0.16, -k.x * 0.16)
            m.tube([(a[0] + o[0], a[1] + o[1], z), (b[0] + o[0], b[1] + o[1], z)], 0.022, tube(c), 5)
    # A cup and its steam.
    cup = [(5.0, 5.3), (5.15, 4.55), (5.95, 4.55), (6.1, 5.3), (5.0, 5.3)]
    m.tube([(x, 0.3, z) for x, z in cup], 0.026, tube("sea tube"), 5)
    m.tube([(x, 0.3, z) for x, z in arc(6.12, 4.98, 0.2, 80, -80, 8)], 0.024, tube("sea tube"), 5)
    for dx in (0, 0.3, 0.6):
        m.tube(
            [(5.25 + dx + 0.07 * math.sin(t * 1.3), 0.3, 5.45 + t * 0.11) for t in range(8)],
            0.018,
            tube("white tube"),
            5,
        )
    for y in (6.3,):
        for i in range(4):
            m.cyl(0.16, 0.1, (-5 + i * 2.2, y, 2.2), tube("white tube"), 0.05)


# ------------------------------------------------ the motel
def motel(m):
    """24 m along the street; the wing stands 13 m behind the front, its rooms on two floors along a gallery."""
    y = 13
    w = 24
    rooms = [-10.4 + i * 3.45 for i in range(7)]
    for f in range(2):
        z = f * 3.1
        holes = []
        for x in rooms:
            holes += [(x - 1.3, x - 0.35, z + 0.0, z + 2.15), (x + 0.0, x + 1.55, z + 0.85, z + 2.1)]
        with m.turned((0, 0, 0), (0, y, 0)):
            m.wall(-w / 2, w / 2, z, z + 3.1, holes, "pink" if f else "pale pink")
        for i, x in enumerate(rooms):
            c = ("turquoise", "turquoise", "orange", "turquoise", "yellow", "turquoise", "turquoise")[
                (i + f * 3) % 7
            ]
            m.box((0.95, 0.06, 2.15), (x - 0.825, y + 0.14, z), c)
            m.box((0.06, 0.06, 0.06), (x - 0.48, y + 0.08, z + 1.0), "brass")
            m.text(str((f + 1) * 100 + i + 1), (x - 0.825, y + 0.09, z + 1.6), 0.16, "cream", "poster", 0.01)
            m.quad(x, x + 1.55, z + 0.85, z + 2.1, y + 0.2, "glass")
            m.quad(
                x,
                x + (0.7 if i % 2 else 1.55),
                z + 0.85,
                z + 2.1,
                y + 0.19,
                ("cream", "poster a", "turquoise")[i % 3],
            )
            for q in (0.03, 0.77, 1.52):
                m.box((0.06, 0.08, 1.25), (x + q, y + 0.1, z + 0.85), "white a")
            m.box((1.7, 0.3, 0.08), (x + 0.77, y - 0.02, z + 0.78), "white a")
            m.soft((0.7, 0.35, 0.42), (x + 0.8, y - 0.08, z + 0.3), "white b")
            m.cyl(0.07, 0.12, (x - 0.2, y - 0.1, z + 2.2), "cream", 0.1)
            if (i + f) % 3 == 0:
                m.quad(x - 1.0, x - 0.75, z + 1.2, z + 1.5, y + 0.1, "orange")  # the mark of an evacuation
    m.box((w, 8, 0.3), (0, y + 4, 6.2), "white a")
    m.box((w + 0.6, 9.9, 0.22), (0, y + 3.2, 6.5), "turquoise")
    m.box((w, 0.3, 6.2), (0, y + 7.8, 0), "pale pink")
    for s in (-1, 1):
        m.box((0.3, 7.6, 6.2), (s * (w / 2 - 0.15), y + 4, 0), "pink")
    m.box((w, 1.6, 0.18), (0, y - 0.8, 2.95), "white a")
    m.box((w, 1.6, 0.06), (0, y - 0.8, 0.0), "paving a")
    for i in range(9):
        m.box((0.12, 0.12, 6.4), (-w / 2 + 0.1 + i * (w - 0.2) / 8, y - 1.5, 0), "white a")
    for i in range(int(w / 0.5)):
        m.prism(
            [
                (-w / 2 + i * 0.5 + 0.02, 3.2),
                (-w / 2 + i * 0.5 + 0.07, 3.2),
                (-w / 2 + i * 0.5 + 0.48, 4.05),
                (-w / 2 + i * 0.5 + 0.43, 4.05),
            ],
            y - 1.52,
            y - 1.48,
            "turquoise",
        )
    m.box((w, 0.08, 0.07), (0, y - 1.5, 4.08), "turquoise")
    m.box((w, 0.06, 0.05), (0, y - 1.5, 3.2), "turquoise")
    # The stair on the outside, at the south end.
    for k in range(17):
        m.box((0.3, 1.1, 0.06), (-7.0 - 0.28 * k + 0, y - 2.3, 0.17 * k + 0.1), "white a")
    for s in (-1.75, -2.85):
        m.tube([(-6.8, y + s, 0.2), (-11.7, y + s, 3.1)], 0.06, "turquoise")
        m.tube([(-6.8, y + s, 1.1), (-11.7, y + s, 4.0)], 0.03, "turquoise")
    m.box((1.4, 1.2, 0.1), (-11.3, y - 2.3, 3.0), "white a")
    # The office, at the north end by the street, with the diving board painted on its wall.
    m.box((6, 6, 3.3), (8.8, 4.2, 0), "pale pink")
    m.box((7.0, 7.2, 0.2), (8.8, 4.0, 3.3), "turquoise")
    m.box((7.1, 7.3, 0.1), (8.8, 4.0, 3.5), "white a")
    m.quad(6.5, 9.4, 0.7, 2.5, 1.19, "glass")
    for x in (6.5, 7.47, 8.43, 9.4):
        m.box((0.07, 0.1, 1.8), (x, 1.17, 0.7), "white a")
    m.box((1.1, 0.08, 2.3), (10.8, 1.17, 0), "turquoise")
    m.text("OFFICE", (10.8, 1.11, 2.42), 0.24, "navy", "poster", 0.02)
    with m.turned((0, 0, -90), (5.79, 4.2, 0)):
        m.quad(-2.6, 2.6, 0.5, 3.0, -0.005, "sky blue")
        m.box((1.7, 0.015, 0.1), (-1.7, 0, 2.1), "white a")
        m.box((0.12, 0.015, 1.6), (-2.3, 0, 0.5), "white a")
        with m.turned((0, 35, 0), (-0.1, -0.01, 1.95)):
            m.box((0.75, 0.01, 0.12), (0, 0, 0), "navy")
            m.cyl(0.09, 0.01, (0.5, 0, 0.06), "navy", axis="y")
            m.box((0.5, 0.01, 0.07), (0.62, 0, 0.12), "navy")
        for r in (0,):
            m.tube(
                [(-2.5 + k * 0.25, -0.01, 0.85 + 0.07 * math.sin(k * 1.6 + r)) for k in range(21)],
                0.025,
                "white a",
                4,
            )
    # The court: bays, a plant in the middle, a low wall.
    m.flat(-w / 2, w / 2, -0.0, y - 1.6, 0.012, "court")
    for i in range(6):
        m.box((0.1, 4.6, 0.012), (-10.6 + i * 2.7, y - 4.3, 0.01), "road white")
    m.box((0.2, 5.5, 0.55), (-w / 2 + 0.1, 2.75, 0), "pink")
    m.box((0.3, 5.6, 0.08), (-w / 2 + 0.1, 2.75, 0.55), "white a")
    m.box((6, 0.25, 0.55), (-8.8, 0.3, 0), "pink")
    m.box((6.1, 0.35, 0.08), (-8.8, 0.3, 0.55), "white a")
    for i, x in enumerate((-11, -10, -9, -8, -7)):
        m.box((0.2, 0.28, 0.3), (x + 0.2, 0.3, 0.1), "white a")


def motel_sign_back(m):
    """Two poles, a board like a wave, a box for its rooms; its faces are towards Blender's -y and +y."""
    m.box((0.24, 0.24, 9.4), (-1.3, 0, 0), "turquoise")
    m.box((0.24, 0.24, 7.6), (1.1, 0, 0), "white a")
    m.box((3.4, 0.9, 0.4), (0, 0, 0), "paving a")
    shape = [(-2.6, 5.4), (2.2, 5.1), (2.9, 6.1), (2.5, 7.3), (-1.9, 7.9), (-2.9, 6.9)]
    m.prism(shape, -0.2, 0.2, "strawberry", "white a")
    m.prism([(-1.9, 4.2), (1.8, 4.2), (1.8, 5.0), (-1.9, 5.0)], -0.16, 0.16, "white a", "turquoise")
    m.prism([(-1.5, 2.9), (1.4, 2.9), (1.4, 4.0), (-1.5, 4.0)], -0.08, 0.08, "cream", "dark stone")
    for s in (-1, 1):
        with m.turned((0, 0, 0 if s < 0 else 180)):
            m.text(
                "FREE CABLE - A/C\nWEEKLY RATES\nVACANCY",
                (-0.1 if s < 0 else 0.1, -0.1, 3.0),
                0.84,
                "navy",
                "poster",
                0.01,
                wide=1.9,
            )
    m.prism(
        [
            (-1.9, 9.3),
            (-1.42, 9.3),
            (-1.3, 8.7),
            (-1.18, 9.3),
            (-0.7, 9.3),
            (-1.08, 9.65),
            (-0.9, 10.3),
            (-1.3, 9.9),
            (-1.7, 10.3),
            (-1.52, 9.65),
        ][::-1][::-1],
        -0.06,
        0.06,
        "yellow",
    )


def motel_tubes(m):
    for s in (-1, 1):
        with m.turned((0, 0, 0 if s < 0 else 180)):
            m.text("Dogwood", (0, -0.24, 5.75), 1.45, tube("white tube"), "brush", 0.03, wide=4.3, slant=0.0)
            m.text("MOTEL", (0.0, -0.2, 4.36), 0.5, tube("sea tube"), "poster", 0.03, spacing=1.5)
            e = [(-2.6, 5.4), (2.2, 5.1), (2.9, 6.1), (2.5, 7.3), (-1.9, 7.9), (-2.9, 6.9), (-2.6, 5.4)]
            q = 1 if s < 0 else -1
            m.tube([(x * q, -0.22, z) for x, z in e], 0.022, tube("sea tube"), 5)
    for a in range(5):
        t = math.radians(90 + a * 72)
        m.tube(
            [(-1.3, 0, 9.65), (-1.3 + 1.0 * math.cos(t), 0, 9.65 + 1.0 * math.sin(t))],
            0.02,
            tube("yellow tube"),
            5,
        )


def motel_strip(m):
    m.tube([(-12, 11.35, 6.44), (12, 11.35, 6.44)], 0.03, tube("sea tube"), 5)
    m.tube([(5.2, 0.36, 3.42), (12.2, 0.36, 3.42)], 0.03, tube("pink tube"), 5)


# ------------------------------------------------ Gelato
def cone_sign(m):
    m.box((1.4, 1.4, 0.5), (0, 0, 0), "paving a")
    m.cyl(0.16, 4.2, (0, 0, 0.4), "white a", sides=20)
    m.lathe([(0.18, 4.2), (1.2, 7.2), (1.28, 7.25), (1.28, 7.55), (1.18, 7.6)], (0, 0, 0), "waffle", 28)
    for k in range(14):
        for s in (-1, 1):
            m.tube(
                [
                    (
                        (0.19 + 1.02 * t / 8) * math.cos(math.tau * k / 14 + s * t * 0.13),
                        (0.19 + 1.02 * t / 8) * math.sin(math.tau * k / 14 + s * t * 0.13),
                        4.22 + 2.98 * t / 8,
                    )
                    for t in range(9)
                ],
                0.022,
                "waffle line",
                4,
            )
    m.ball(1.12, (-0.42, 0.1, 8.1), "strawberry", 0.9, 28)
    m.ball(1.1, (0.5, -0.1, 8.2), "pistachio", 0.9, 28)
    m.ball(1.08, (0.02, 0.05, 9.35), "vanilla", 0.92, 28)
    pick = random.Random(3)
    for k in range(18):
        a = math.tau * k / 18
        m.ball(
            0.16,
            (1.12 * math.cos(a), 1.12 * math.sin(a), 7.52 - pick.random() * 0.12),
            "strawberry" if math.cos(a) < 0 else "pistachio",
            1.4,
            8,
        )
    m.ball(0.24, (0.1, 0, 10.45), "red", 1, 14)
    m.tube([(0.1, 0, 10.6), (0.2, 0, 10.9), (0.42, 0.05, 11.05)], 0.02, "leaf")
    m.cyl(0.09, 1.6, (0.75, 0.3, 9.4), "waffle", 0.09, sides=10)


def cone_tubes(m):
    for z, r, c in ((7.40, 1.34, "pink tube"),):
        m.tube(
            [(r * math.cos(math.tau * k / 36), r * math.sin(math.tau * k / 36), z) for k in range(37)],
            0.03,
            tube(c),
            5,
        )
    for k in range(8):
        a = math.tau * k / 8
        m.tube(
            [(0.24 * math.cos(a), 0.24 * math.sin(a), 4.35), (1.22 * math.cos(a), 1.22 * math.sin(a), 7.1)],
            0.014,
            tube("yellow tube"),
            4,
        )


def fuel_sign(m):
    """The board of the prices, on the cone's pole's side: seen from both ways along the street."""
    m.soft((2.7, 0.34, 3.4), (0, 0, 0.55), "vanilla", 0.12)
    m.box((2.9, 0.5, 0.55), (0, 0, 0), "strawberry")
    for s in (-1, 1):
        with m.turned((0, 0, 0 if s < 0 else 180)):
            m.text("FUEL", (0, -0.18, 3.1), 0.62, "strawberry", "block", 0.03)
            for i, (a, b) in enumerate((("REGULAR", "2.95"), ("PLUS", "3.45"), ("DIESEL", "3.19"))):
                z = 2.3 - i * 0.72
                m.box((2.3, 0.02, 0.58), (0, -0.175, z), "black")
                m.text(a, (-1.05, -0.19, z + 0.2), 0.17, "cream", "poster", 0.01, align="LEFT")


def fuel_digits(m):
    for s in (-1, 1):
        with m.turned((0, 0, 0 if s < 0 else 180)):
            for i, b in enumerate(("2.95", "3.45", "3.19")):
                m.text(b, (0.62, -0.2, 2.3 - i * 0.72 + 0.1), 0.38, tube("orange tube"), "plain", 0.02)


def canopy(m):
    """8 m deep and 16 m long, along Blender's y; rounded like a bar of ice, in three layers."""

    def slab(w, d, r, z0, z1, c):
        pts = [(x, y - d / 2) for x, y in rounded(w, d, r, 8)]
        n = len(pts)
        m.add(
            [(x, y, z) for z in (z0, z1) for x, y in pts],
            [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
            + [tuple(range(n, 2 * n)), tuple(reversed(range(n)))],
            c,
        )

    slab(8.0, 16.0, 1.5, 4.35, 4.62, "strawberry")
    slab(8.12, 16.12, 1.55, 4.62, 4.90, "vanilla")
    slab(8.0, 16.0, 1.5, 4.90, 5.18, "pistachio")
    slab(7.6, 15.6, 1.3, 4.30, 4.36, "white a")
    pick = random.Random(8)
    for i in range(15):  # what melts over its edge
        for x, y in ((-4.03, -6.6 + i * 0.95),):
            h = pick.uniform(0.1, 0.42)
            m.cyl(0.09, h, (x, y, 4.62 - h), "vanilla", sides=8)
            m.ball(0.09, (x, y, 4.62 - h), "vanilla", sides=8)
    for y in (-4.6, 4.6):
        m.soft((1.3, 4.4, 0.16), (0, y, 0), "paving c", 0.05)
        for q in (-1.75, 1.75):
            m.cyl(0.2, 4.3, (0, y + q, 0.1), "white a", sides=20)
            m.cyl(0.22, 0.5, (0, y + q, 0.16), "strawberry", sides=20)
        for s in (-1, 1):
            m.cyl(0.07, 0.9, (0.48 * s, y - 2.05, 0.1), "yellow", sides=12)
            m.cyl(0.07, 0.9, (0.48 * s, y + 2.05, 0.1), "yellow", sides=12)
        for q in (-0.75, 0.75):  # its pumps
            m.soft((0.55, 0.95, 1.55), (0, y + q, 0.16), "white a", 0.06)
            m.soft((0.6, 1.0, 0.38), (0, y + q, 1.62), "strawberry" if q < 0 else "pistachio", 0.08)
            for s in (-1, 1):
                m.box((0.02, 0.55, 0.34), (s * 0.285, y + q, 1.2), "black")
                m.box((0.02, 0.3, 0.2), (s * 0.29, y + q - 0.1, 0.75), "vanilla")
                m.box((0.09, 0.1, 0.34), (s * 0.33, y + q + 0.36, 0.85), "black")
                m.tube(
                    [
                        (s * 0.33, y + q + 0.36, 0.85),
                        (s * 0.5, y + q + 0.42, 0.35),
                        (s * 0.42, y + q + 0.5, 0.22),
                        (s * 0.32, y + q + 0.5, 1.5),
                    ],
                    0.02,
                    "black",
                    5,
                )
    with m.turned((0, 0, -90), (-4.1, 0, 0)):
        m.text("GELATO", (0, -0.03, 5.25), 1.0, "strawberry", "block", 0.12)


def canopy_words(m):
    with m.turned((0, 0, -90), (-4.1, 0, 0)):
        m.tube([(-6.4, -0.04, 4.48), (6.4, -0.04, 4.48)], 0.03, tube("pink tube"), 5)
    with m.turned((0, 0, -90), (-4.18, 0, 0)):
        m.text("GELATO", (0, -0.01, 5.27), 0.96, tube("white tube"), "block", 0.02)
    for x in (-2.2, 2.2):
        for y in (-5, 0, 5):
            m.box((0.35, 1.5, 0.02), (x, y, 4.28), tube("white tube"))


def flat_roof(m):
    m.box((8.6, 11.6, 0.5), (0, 0, 0), "white b")
    m.box((8.0, 11.0, 0.03), (0, 0, 0.5), "tar")
    m.box((8.7, 11.7, 0.08), (0, 0, 0.42), "vanilla")


# ------------------------------------------------ Pruitt's
def garage(m):
    """24 m wide, 14 m deep, 7 m high; the bay in the middle is open."""
    w, d, h = 24, 14, 7
    bays = ((-8.6, -3.6), (-2.5, 2.5), (3.6, 8.6))
    holes = (
        [(a, b, 0, 4.4) for a, b in bays]
        + [(9.6, 10.8, 0, 2.3), (-11.2, -9.6, 1.2, 2.6)]
        + [(a + 0.2, b - 0.2, 5.0, 6.0) for a, b in ()]
    )
    m.wall(-w / 2, w / 2, 0, h, holes, "white", 61)
    m.box((w, 0.34, 0.06), (0, 0.1, h), "stone")
    m.box((0.3, d, h), (-w / 2 + 0.15, d / 2, 0), "white b")
    m.box((0.3, d, h), (w / 2 - 0.15, d / 2, 0), "white b")
    m.box((w, 0.3, h), (0, d - 0.15, 0), "white b")
    m.box((w - 0.6, d - 0.5, 0.2), (0, d / 2, 5.6), "steel")
    for i in range(7):
        m.box((0.16, d - 0.5, 0.3), (-9 + i * 3, d / 2, 5.3), "steel")
    m.flat(-w / 2, w / 2, 0.3, d - 0.3, 0.02, "concrete")
    # A band of blue paint, older than the rest, and the letters of the quarry's pay office that show through it.
    m.quad(-12, 12, 4.75, 6.75, -0.006, "sky blue")
    m.text(
        "BELLSCAR GRANITE CO.  OFFICE", (0, -0.009, 5.05), 0.62, "white mortar", "plain", 0.002, spacing=1.15
    )
    m.shutter(-8.6, -3.6, 0, 4.4, 0.16, "turquoise")
    m.text("NO", (-7.0, 0.1, 1.9), 0.8, "cream", "stencil", 0.01)
    m.text("PARKING", (-5.6, 0.1, 1.2), 0.5, "cream", "stencil", 0.01)
    m.shutter(3.6, 8.6, 1.5, 4.4, 0.16, "turquoise")
    m.quad(3.6, 8.6, 0, 4.4, 4, "display")
    for a, b in bays:
        for x in (a - 0.12, b + 0.12):
            m.box((0.25, 0.45, 4.5), (x, 0.1, 0), "yellow")
        m.box((b - a + 0.5, 0.45, 0.3), ((a + b) / 2, 0.1, 4.4), "yellow")
    m.door(10.2, 1.15, 2.28, 0.2, "red")
    m.quad(-11.2, -9.6, 1.2, 2.6, 0.15, "glass")
    for z in (1.2, 1.88, 2.54):
        m.box((1.6, 0.06, 0.06), (-10.4, 0.1, z), "white a")
    # Inside the open bay.
    m.box((0.2, d - 2, 3.4), (-3.1, d / 2 + 0.5, 0), "white b")
    m.box((0.2, d - 2, 3.4), (3.1, d / 2 + 0.5, 0), "white b")
    m.box((0.04, 9, 0.7), (-2.98, 6, 0), "navy")
    m.box((0.04, 9, 0.7), (2.98, 6, 0), "navy")
    m.soft((4, 0.7, 0.9), (0, 13.0, 0), "red", 0.02)
    m.box((4.1, 0.8, 0.05), (0, 13.0, 0.9), "chrome")
    m.box((4, 0.03, 1.2), (0, 13.6, 1.3), "plywood")
    pick = random.Random(4)
    for i in range(16):
        m.box(
            (0.05, 0.03, pick.uniform(0.2, 0.5)),
            (-1.8 + i * 0.24, 13.56, 1.5 + pick.uniform(0, 0.4)),
            pick.choice(("steel", "red", "dark")),
        )
    # The sign over it, on its own frame.
    for x in (-4.5, 0, 4.5):
        m.box((0.12, 0.12, 2.4), (x, 0.3, h), "dark")
    m.soft((11, 0.25, 1.9), (0, 0.1, h + 0.35), "navy", 0.05)
    m.box((11.1, 0.28, 0.1), (0, 0.1, h + 0.3), "orange")
    m.box((11.1, 0.28, 0.1), (0, 0.1, h + 2.2), "orange")
    for x in (-10.7, 11.2):
        m.tube([(x, -0.12, h), (x, -0.12, 0.2)], 0.06, "steel")


def garage_words(m):
    m.text("Pruitt's", (-1.35, -0.09, 7.55), 1.35, tube("orange tube"), "groove", 0.05)
    m.text("TIRE & AUTO\n& TOWING", (4.0, -0.07, 7.62), 1.1, tube("white tube"), "poster", 0.03, wide=2.2)


# ------------------------------------------------ the street
def street(m):
    """The road along Blender's y, its kerbs and its walks: 104 m, x across. The walks' tops are flush with the road."""
    pick = random.Random(12)
    z0, z1 = -56, 56
    m.flat(-2.68, 2.68, z0, z1, 0.010, "street")
    for s in (-1, 1):
        m.flat(*sorted((s * 2.68, s * 3.0)), z0, z1, 0.011, "gutter")

    def walks(s, a, b):
        x0 = 3.18
        y = a
        m.flat(*sorted((s * 3.0, s * 6.02)), a, b, 0.012, "paving joint")
        while y < b - 0.01:
            for i in range(3):
                c = pick.choice(("paving a", "paving a", "paving b", "paving c"))
                l = x0 + i * 0.945
                m.flat(*sorted((s * (l + 0.008), s * (l + 0.937))), y + 0.008, min(y + 0.94, b), 0.016, c)
            y += 0.945
        y = a
        while y < b - 0.01:
            m.soft(
                (0.17, min(1.45, b - y) - 0.015, 0.05),
                (s * 3.09, y + min(1.45, b - y) / 2, -0.022),
                pick.choice(("paving c", "paving c", "stone")),
                0.02,
            )
            y += 1.45

    cuts = {
        -1: [],
        1: [(-3, 4), (-29, -22), (13, 20), (22, 29)],
    }  # the driveways of the east side, in Blender's y: -z
    for s in (-1, 1):
        y = z0
        for a, b in sorted(cuts[s]):
            walks(s, y, a)
            m.flat(*sorted((s * 3.0, s * 6.02)), a, b, 0.013, "worn street")
            y = b
        walks(s, y, z1)
    for q in (-0.10, 0.10):
        m.flat(q - 0.05, q + 0.05, z0, z1, 0.013, "road yellow")
    # The crossing, at z = 21.
    for i in range(9):
        m.flat(-2.6 + i * 0.6, -2.6 + i * 0.6 + 0.34, -22.6, -19.4, 0.0135, "road white")
    for s, y in ((1, -23.6), (-1, -18.4)):
        m.flat(*sorted((0.2 * s, 2.6 * s)), y - 0.15, y + 0.15, 0.0135, "road white")
    for y in range(-14, 12, 6):
        m.flat(-2.62, -1.3, y - 0.05, y + 0.05, 0.0135, "road white")
        m.flat(-1.35, -1.25, y - 0.5, y + 0.5, 0.0135, "road white")


def street_wear(m):
    """Mended strips, cracks, covers, and what stays wet."""
    pick = random.Random(31)
    for x, a, b, w in ((1.55, -40, -17, 0.55), (-1.7, 2, 30, 0.5), (1.2, 10, 16, 1.5), (-1.2, -38, -33, 1.8)):
        m.flat(x - w / 2, x + w / 2, a, b, 0.0115, "worn street")
    for x, y, r in ((-1.4, 13, 0.33), (1.3, -9, 0.33), (-1.5, -30, 0.33), (1.5, 34, 0.33)):
        m.cyl(r + 0.06, 0.004, (x, y, 0.011), "dark", sides=24)
        m.cyl(r, 0.006, (x, y, 0.011), "rust", sides=24)
        for q in (-0.15, -0.05, 0.05, 0.15):
            m.box((r * 1.5, 0.02, 0.004), (x, y + q, 0.017), "dark")
    for _ in range(26):
        x, y = pick.uniform(-2.5, 2.5), pick.uniform(-54, 54)
        a = pick.uniform(0, math.tau)
        pts = [(x, y, 0.0125)]
        for _ in range(pick.randrange(4, 10)):
            a += pick.uniform(-0.7, 0.7)
            x += math.cos(a) * 0.45
            y += math.sin(a) * 0.45
            pts.append((max(-2.6, min(2.6, x)), y, 0.0125))
        for p, q in zip(pts, pts[1:]):
            d = Vector((q[0] - p[0], q[1] - p[1]))
            if d.length > 0.05:
                n = Vector((-d.y, d.x)).normalized() * 0.011
                m.add(
                    [
                        (p[0] + n.x, p[1] + n.y, 0.0125),
                        (p[0] - n.x, p[1] - n.y, 0.0125),
                        (q[0] - n.x, q[1] - n.y, 0.0125),
                        (q[0] + n.x, q[1] + n.y, 0.0125),
                    ],
                    [(0, 1, 2, 3)],
                    "dark",
                )


def outline(seed, w, d, n=26, rough=0.18):
    pick = random.Random(seed)
    a = [pick.uniform(0, math.tau) for _ in range(4)]
    return [
        (
            w / 2 * (1 + sum(rough / (k + 1) * math.sin((k + 2) * t + a[k]) for k in range(4))) * math.cos(t),
            d
            / 2
            * (1 + sum(rough / (k + 1) * math.sin((k + 2) * t + a[-k - 1]) for k in range(4)))
            * math.sin(t),
        )
        for t in (math.tau * i / n for i in range(n))
    ]


def wet(m, seed, w, d):
    """Water that lies in a hollow of the road: darker around, a mirror in its middle."""
    a = outline(seed, w * 1.35, d * 1.25)
    b = outline(seed, w, d)
    m.add([(x, y, 0.0142) for x, y in a], [tuple(range(len(a)))], "wet street")
    m.add([(x, y, 0.0150) for x, y in b], [tuple(range(len(b)))], "water")


def yard(m):
    pick = random.Random(77)
    for z in range(-48, 50, 6):
        m.flat(6.1, 31.5, z - 0.012, z + 0.012, 0.0052, "dark")
    for x in (12.5, 19.0, 25.5):
        m.flat(x - 0.012, x + 0.012, -50, 50, 0.0052, "dark")
    for i in range(34):
        x, y = pick.uniform(7, 30), pick.uniform(-47, 48)
        m.add(
            [
                (x + a, y + b, 0.0062 + 0.00005 * i)
                for a, b in outline(300 + i, pick.uniform(0.8, 4.5), pick.uniform(0.7, 3), 18, 0.3)
            ],
            [tuple(range(18))],
            pick.choice(("court", "street", "street", "gutter")),
        )
    for i, (x, y) in enumerate(((12, -8), (12.6, -15), (10.2, -17.4), (18.5, 23), (20, 22), (12.4, 14.0))):
        m.add(
            [(x + a, y + b, 0.0085) for a, b in outline(400 + i, 0.9 + 0.3 * (i % 3), 0.7, 16, 0.3)],
            [tuple(range(16))],
            "oil",
        )
    for q in (22.5, 25.4, 28.3):
        m.flat(8.2, 12.6, -q - 0.05, -q + 0.05, 0.009, "road white")
    for q, c in ((-1.4, "FUEL"),):
        m.flat(6.2, 8.5, 1.4, 1.6, 0.009, "road white")


def grate(m):
    m.box((0.75, 0.5, 0.012), (0, 0, 0.006), "dark")
    for i in range(9):
        m.box((0.03, 0.44, 0.012), (-0.33 + i * 0.083, 0, 0.014), "rust")


def ground(m):
    m.flat(-60, 60, -110, 60, -0.04, "earth")
    m.flat(3, 36, -52, 52, 0.004, "worn street")
    m.flat(-34, -3, -52, 52, 0.002, "court")


def lamp_post(m):
    """A street lamp, its arm towards +x, its head where the lamp's scene file puts its light."""
    m.cyl(0.16, 0.5, (0, 0, 0), "dark", 0.12, sides=12)
    m.cyl(0.085, 6.2, (0, 0, 0.4), "dark", 0.06, sides=12)
    m.tube([(0, 0, 6.4), (0.15, 0, 6.75), (0.6, 0, 6.85), (1.15, 0, 6.72)], 0.035, "dark")


def tree_pit(m):
    m.box((1.3, 1.3, 0.02), (0, 0, 0.006), "earth")
    for s in (-1, 1):
        m.box((1.5, 0.09, 0.06), (0, s * 0.7, 0), "rust")
    for s in (-1, 1):
        m.box((0.09, 1.5, 0.06), (s * 0.7, 0, 0), "rust")


def hydrant(m):
    m.cyl(0.15, 0.06, (0, 0, 0), "steel")
    m.cyl(0.105, 0.5, (0, 0, 0.05), "steel")
    m.cyl(0.14, 0.05, (0, 0, 0.5), "steel")
    m.ball(0.11, (0, 0, 0.56), "steel", 0.9)
    m.cyl(0.03, 0.08, (0, 0, 0.64), "chrome", sides=5)
    m.cyl(0.06, 0.4, (-0.2, 0, 0.38), "steel", axis="x")
    m.cyl(0.075, 0.05, (-0.23, 0, 0.38), "chrome", axis="x", sides=6)
    m.cyl(0.075, 0.05, (0.18, 0, 0.38), "chrome", axis="x", sides=6)
    m.cyl(0.085, 0.14, (0, -0.2, 0.33), "steel", axis="y")


def meter(m):
    m.cyl(0.035, 1.05, (0, 0, 0), "steel", sides=10)
    m.soft((0.2, 0.13, 0.3), (0, 0, 1.05), "dark stone", 0.04)
    m.quad(-0.07, 0.07, 1.2, 1.3, -0.068, "glass")


def mailbox(m):
    m.prism(
        [(-0.25, 0.3), (0.25, 0.3), (0.25, 1.0), *arc(0, 1.0, 0.25, 0, 180, 8), (-0.25, 1.0)][::1],
        -0.25,
        0.25,
        "navy",
    )
    for x in (-0.2, 0.2):
        for y in (-0.2, 0.2):
            m.box((0.05, 0.05, 0.3), (x, y, 0), "navy")
    m.box((0.38, 0.02, 0.05), (0, -0.26, 0.98), "cream")


def news(m):
    for i, c in enumerate(("red", "yellow", "turquoise")):
        m.soft((0.45, 0.42, 0.85), (i * 0.52 - 0.52, 0, 0.22), c, 0.03)
        m.quad(i * 0.52 - 0.69, i * 0.52 - 0.35, 0.55, 0.98, -0.215, "poster a")
        m.box((0.06, 0.3, 0.22), (i * 0.52 - 0.52, 0, 0), "dark")


def shelter(m):
    for x in (-1.7, 1.7):
        for y in (0, 1.1):
            m.box((0.07, 0.07, 2.4), (x, y, 0), "dark")
    m.soft((3.9, 1.7, 0.1), (0, 0.5, 2.4), "strawberry", 0.03)
    m.box((3.3, 0.03, 1.7), (0, 1.12, 0.4), "glass")
    m.box((2.2, 0.4, 0.06), (-0.4, 0.8, 0.45), "wood")
    for x in (-1.3, 0.5):
        m.box((0.06, 0.35, 0.45), (x, 0.8, 0), "dark")
    m.soft((0.12, 1.1, 1.8), (1.72, 0.55, 0.35), "dark", 0.02)
    m.quad(-1, -1, 0, 0, 0, "dark")
    m.box((3.0, 0.04, 0.22), (0, -0.33, 2.5), "cream")
    m.text("LEDGER ST & QUARRY LN", (0, -0.36, 2.54), 0.13, "dark", "poster", 0.01)


def street_name(m):
    m.cyl(0.04, 3.2, (0, 0, 0), "steel", sides=8)
    m.box((1.15, 0.03, 0.24), (0, 0, 2.85), "leaf dark")
    for _ in ():
        m.text("LEDGER ST", (0, 0, 0), 0.001, "cream", "plain", 0.001)
    for s in (0, 180):
        with m.turned((0, 0, s)):
            m.text("LEDGER ST", (0, -0.022, 2.9), 0.14, "cream", "poster", 0.008)
    with m.turned((0, 0, 90)):
        m.box((1.15, 0.03, 0.24), (0, 0, 3.12), "leaf dark")
        for s in (0, 180):
            with m.turned((0, 0, s)):
                m.text("QUARRY LN", (0, -0.022, 3.17), 0.14, "cream", "poster", 0.008)


def billboard(m):
    for x in (-2.8, 2.8):
        m.box((0.2, 0.2, 4.6), (x, 0.3, 0), "steel")
    m.box((8, 0.25, 3.6), (0, 0.1, 3.0), "dark")
    m.quad(-3.95, 3.95, 3.05, 6.55, -0.03, "yellow")
    m.box((8, 0.8, 0.06), (0, -0.4, 2.9), "steel")
    m.text("NEW & USED\nTIRES", (-1.0, -0.045, 3.95), 2.35, "dark", "poster", 0.02, wide=5.2)
    m.text("PRUITT'S   >   NEXT LIGHT", (-0.9, -0.045, 3.3), 0.36, "red", "poster", 0.02)
    m.cyl(1.05, 0.03, (2.65, -0.06, 4.85), "black", axis="y", sides=30)
    m.cyl(0.72, 0.04, (2.65, -0.07, 4.85), "chrome", axis="y", sides=9)
    m.cyl(0.2, 0.05, (2.65, -0.08, 4.85), "dark", axis="y")


def car(m, paint, kind="sedan", seed=0):
    """A car without a make, its front towards Blender's -y. Its side is drawn, then pushed across, narrower at the top."""
    L, R = {
        "sedan": (4.7, 0.33),
        "hatch": (4.0, 0.32),
        "coupe": (4.9, 0.35),
        "pickup": (5.2, 0.39),
        "van": (5.0, 0.35),
    }[kind]
    front, back = -L / 2, L / 2
    fw, bw = front + 0.92, back - 0.98
    W = 0.9
    top = {
        "sedan": [
            (front + 0.02, 0.72),
            (front + 0.15, 0.86),
            (front + 1.35, 1.0),
            (back - 1.05, 1.06),
            (back - 0.08, 0.98),
            (back, 0.78),
        ],
        "coupe": [
            (front, 0.66),
            (front + 0.12, 0.80),
            (front + 1.7, 0.96),
            (back - 0.9, 1.0),
            (back - 0.05, 0.92),
            (back, 0.7),
        ],
        "hatch": [(front, 0.74), (front + 0.12, 0.9), (front + 1.0, 1.06), (back - 0.15, 1.1), (back, 0.8)],
        "pickup": [
            (front, 0.85),
            (front + 0.1, 1.1),
            (front + 1.4, 1.2),
            (back - 2.0, 1.2),
            (back - 0.02, 1.2),
            (back, 0.8),
        ],
        "van": [(front, 0.8), (front + 0.1, 1.05), (front + 0.8, 1.25), (back - 0.1, 1.25), (back, 0.9)],
    }[kind]

    def arch(c):
        return [
            (c + (R + 0.09) * math.cos(math.radians(a)), R + (R + 0.09) * math.sin(math.radians(a)))
            for a in range(180, -1, -20)
        ]

    low = 0.27
    (
        [(front + 0.05, low + 0.05)]
        + [(fw - R - 0.09, low)]
        + arch(fw)
        + [(fw + R + 0.09, low), (bw - R - 0.09, low)]
        + arch(bw)
        + [(bw + R + 0.09, low), (back - 0.05, low + 0.05)]
        + top[::-1]
    )

    def side(points, w0, w1, z0, z1, p):
        """Both sides and the skin between them, `w` wide from the foot to the top."""
        n = len(points)

        def half(z):
            return w0 + (w1 - w0) * max(0, min(1, (z - z0) / (z1 - z0)))

        v = [(-half(z), y, z) for y, z in points] + [(half(z), y, z) for y, z in points]
        m.add(v, [tuple(reversed(range(n)))], p)
        m.add(v, [tuple(range(n, 2 * n))], p)
        m.add(v, [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], p)

    # The arches make the outline hollow: the body is cut in strips that are not.
    def zt(y):
        return next(
            (
                a[1] + (b[1] - a[1]) * (y - a[0]) / (b[0] - a[0])
                for a, b in zip(top, top[1:])
                if a[0] <= y <= b[0]
            ),
            top[0][1],
        )

    def zb(y):
        for c in (fw, bw):
            if abs(y - c) < R + 0.09:
                return R + math.sqrt(max(0, (R + 0.09) ** 2 - (y - c) ** 2))
        return low

    ys = sorted(
        {
            front,
            back,
            *[p[0] for p in top],
            *[c + (R + 0.09) * math.cos(math.radians(a)) for c in (fw, bw) for a in range(0, 181, 15)],
            *[front + L * i / 24 for i in range(25)],
        }
    )
    ys = [y for y in ys if front <= y <= back]

    def nose(y):
        return 1 - 0.16 * max(0, (front + 0.5 - y) / 0.5) ** 2 - 0.12 * max(0, (y - back + 0.4) / 0.4) ** 2

    rows = [(0, 0.97), (0.35, 1.0), (0.72, 1.0), (0.9, 0.965), (1, 0.88)]
    verts, faces, n = [], [], len(rows)
    for y in ys:
        b, t = zb(y), zt(y)
        for s in (-1, 1):
            for h, k in rows:
                verts.append((s * W * k * nose(y), y, b + (t - b) * h))
    for i in range(len(ys) - 1):
        a, b = i * 2 * n, (i + 1) * 2 * n
        for r in range(n - 1):
            faces += [
                (a + r, a + r + 1, b + r + 1, b + r),
                (a + n + r, b + n + r, b + n + r + 1, a + n + r + 1),
            ]
        faces += [(a + n - 1, a + 2 * n - 1, b + 2 * n - 1, b + n - 1), (a, b, b + n, a + n)]
    e = (len(ys) - 1) * 2 * n
    for r in range(n - 1):
        faces += [(r, n + r, n + r + 1, r + 1), (e + r, e + r + 1, e + n + r + 1, e + n + r)]
    m.add(verts, faces, paint)
    # The cabin: dark glass, its roof and its posts in the paint.
    a, b, c, d, h = {
        "sedan": (front + 1.25, front + 2.0, back - 1.65, back - 0.85, 1.44),
        "coupe": (front + 1.6, front + 2.35, back - 1.75, back - 0.75, 1.33),
        "hatch": (front + 0.95, front + 1.6, back - 0.6, back - 0.1, 1.5),
        "pickup": (front + 1.35, front + 1.95, front + 3.05, front + 3.2, 1.85),
        "van": (front + 0.55, front + 1.25, back - 0.15, back - 0.03, 2.05),
    }[kind]
    foot = zt((a + d) / 2) - 0.03
    t = 0.70

    def cabin(grow, z0, z1, p, only=None):
        def f(z):
            return (z - foot) / (h - foot)

        q = []
        for z in (z0, z1):
            k = f(z)
            y0, y1, w = a + (b - a) * k - grow, d + (c - d) * k + grow, 0.84 + (t - 0.84) * k + grow
            q += [(-w, y0, z), (w, y0, z), (w, y1, z), (-w, y1, z)]
        m.add(q, [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7)], p)

    if kind == "van":
        cabin(0, foot, h, paint)
        for s in (-1, 1):
            m.add(
                [
                    (s * 0.845, front + 1.05, 1.35),
                    (s * 0.845, front + 2.0, 1.35),
                    (s * 0.78, front + 2.0, 1.85),
                    (s * 0.78, front + 1.35, 1.85),
                ],
                [(0, 1, 2, 3), (3, 2, 1, 0)],
                "glass",
            )
        m.add(
            [
                (-0.7, a + 0.1 - 0.02, foot + 0.12),
                (0.7, a + 0.1 - 0.02, foot + 0.12),
                (0.62, b - 0.12, h - 0.15),
                (-0.62, b - 0.12, h - 0.15),
            ],
            [(0, 1, 2, 3)],
            "glass",
        )
    else:
        cabin(0, foot, h - 0.06, "glass")
        cabin(0.012, h - 0.07, h, paint)
        for s in (-1, 1):
            for y0, y1 in ((a, b), (d, c), ((a + d) / 2 + 0.1, (b + c) / 2 + 0.1)):
                m.tube([(s * 0.85, y0, foot), (s * (t + 0.012), y1, h - 0.04)], 0.035, paint, 5)
    if kind == "pickup":
        m.box((1.5, 1.8, 0.02), (0, back - 1.0, 0.8), "dark")
        m.box((1.62, 1.85, 0.02), (0, back - 1.0, 1.202), "dark")
    # Lamps, bumpers, plates, mirrors, the line of the doors.
    zf = zt(front + 0.1) - 0.22
    zr = zt(back - 0.06) - 0.24
    for s in (-1, 1):
        m.soft((0.34, 0.12, 0.15), (s * 0.55, front + 0.08, zf), "white c", 0.03)
        m.soft((0.3, 0.1, 0.16), (s * 0.58, back - 0.06, zr), "red", 0.03)
        m.soft((0.16, 0.1, 0.12), (s * 0.98, a + 0.25, foot + 0.08), paint, 0.03)
        m.box((0.012, 0.012, foot - 0.5), (s * 0.905, (a + d) / 2 + 0.1, 0.45), "dark")
        m.box((0.014, 0.16, 0.03), (s * 0.91, (a + d) / 2 + 0.35, foot - 0.16), "chrome")
    m.soft((1.55, 0.16, 0.18), (0, front + 0.04, 0.33), "dark" if seed % 2 else "chrome", 0.04)
    m.soft((1.55, 0.16, 0.18), (0, back - 0.04, 0.35), "dark" if seed % 2 else "chrome", 0.04)
    m.box((0.9, 0.03, 0.16), (0, front + 0.02, zf), "dark")
    m.box((0.4, 0.02, 0.13), (0, back + 0.045, 0.4), "cream")
    for s in (-1, 1):
        for y in (fw, bw):
            x = s * 0.82 - 0.11
            m.cyl(R, 0.22, (x, y, R), "black", axis="x", sides=24)
            m.cyl(
                R * 0.64,
                0.02,
                (x + (0.215 if s > 0 else -0.015), y, R),
                "chrome",
                axis="x",
                sides=7 if seed % 2 else 18,
            )
            m.cyl(R * 0.2, 0.03, (x + (0.22 if s > 0 else -0.03), y, R), "dark", axis="x", sides=10)


def scooter(m):
    m.cyl(0.11, 0.05, (-0.025, -0.5, 0.11), "black", axis="x")
    m.cyl(0.11, 0.05, (-0.025, 0.45, 0.11), "black", axis="x")
    m.box((0.16, 0.8, 0.05), (0, 0, 0.12), "black")
    m.tube([(0, -0.5, 0.12), (0, -0.42, 1.05)], 0.025, "pistachio")
    m.tube([(-0.22, -0.42, 1.05), (0.22, -0.42, 1.05)], 0.018, "black")


def leaves(m, pick, at, spread, count, flat=False):
    for _ in range(count):
        s = pick.uniform(0.028, 0.058)
        c = Vector(at) + Vector(
            (pick.gauss(0, spread), pick.gauss(0, spread), 0 if flat else abs(pick.gauss(0, spread * 0.5)))
        )
        u = Vector((pick.gauss(0, 1), pick.gauss(0, 1), 0 if flat else pick.gauss(0, 0.6))).normalized()
        w = u.cross(
            Vector((0, 0, 1)) if flat else Vector((pick.gauss(0, 1), pick.gauss(0, 1), 1.2))
        ).normalized()
        q = [tuple(c - u * s), tuple(c - w * s * 0.5), tuple(c + u * s), tuple(c + w * s * 0.5)]
        m.add(q, [(0, 1, 2, 3), (3, 2, 1, 0)], pick.choice(("leaf", "leaf light", "leaf", "dry leaves")))


def city(m):
    """The city, far to the west: nearer roofs, then towers, seen through the alley. Along Blender's y; its face towards +x."""
    pick = random.Random(2030)
    for k in range(70):
        y = pick.uniform(-330, 330)
        x = pick.uniform(-480, -330)
        w, h = pick.uniform(14, 34), pick.uniform(5, 15)
        m.box((w, pick.uniform(14, 30), h), (x, y, 0), "near far")
    for k in range(44):
        y = -300 + 600 * k / 43 + pick.uniform(-8, 8)
        near = 1 - min(1, abs(y - 10) / 260)
        h = 22 + near**1.3 * pick.uniform(45, 95)
        w, d = pick.uniform(14, 26), pick.uniform(14, 26)
        x = pick.uniform(-820, -620)
        c = pick.choice(("far a", "far b", "far c"))
        m.box((d, w, h), (x, y, 0), c)
        if pick.random() < 0.5:
            m.box((d * 0.6, w * 0.6, h * 0.16), (x, y, h), c)
        if h > 80:
            m.tube([(x, y, h), (x, y, h * 1.3)], 0.5, "far c", 4)


def alley_gate(m):
    for s in (-1, 1):
        m.box((0.14, 0.14, 2.7), (s * 2.92, 0, 0), "dark")
    for k in range(15):
        if not 6 <= k <= 8:
            m.cyl(0.018, 2.4, (-2.6 + k * 0.371, 0, 0.12), "dark", sides=6)
    for z in (0.15, 1.3, 2.45):
        for s in (-1, 1):
            m.box((2.35, 0.05, 0.06), (s * 1.62, 0, z), "dark")
    with m.turned((0, 0, 62), (0.42, 0, 0)):
        for k in range(5):
            m.cyl(0.018, 2.4, (k * 0.2, 0, 0.12), "dark", sides=6)
        for z in (0.15, 1.3, 2.45):
            m.box((0.9, 0.05, 0.06), (0.42, 0, z), "dark")


def dumpster(m):
    m.prism([(-1.0, 0.15), (1.0, 0.15), (1.05, 1.25), (-1.05, 1.25)], -0.6, 0.6, "leaf dark")
    m.box((2.2, 1.35, 0.06), (0, 0.0, 1.25), "dark")
    for y in (-0.62, 0.62):
        m.box((2.14, 0.05, 0.08), (0, y, 1.15), "leaf dark")
    for x in (-0.85, 0.8):
        for y in (-0.45, 0.45):
            m.cyl(0.09, 0.06, (x, y, 0.09), "dark", axis="x")
    m.text("PRIVATE PROPERTY\nNO DUMPING", (0, -0.62, 0.45), 0.5, "cream", "stencil", 0.01)


def bollard(m):
    m.cyl(0.07, 0.9, (0, 0, 0), "strawberry", sides=14)
    m.cyl(0.073, 0.12, (0, 0, 0.62), "white a", sides=14)
    m.ball(0.07, (0, 0, 0.9), "strawberry", 0.6, 14)


def sandwich(m, words, tone):
    for back in (0, 180):
        with m.turned((0, 0, back)), m.turned((-11, 0, 0), (0, -0.22, 0)):
            m.box((0.62, 0.03, 1.0), (0, 0, 0), tone)
            m.text(words, (0, -0.022, 0.3), 0.55, "cream", "poster", 0.006, wide=0.52)


def sandbags(m, seed):
    pick = random.Random(seed)
    for r, n in ((0, 5), (1, 4), (2, 2)):
        for i in range(n):
            m.soft(
                (0.5, 0.28, 0.15),
                ((i - (n - 1) / 2) * 0.5 + pick.uniform(-0.03, 0.03), pick.uniform(-0.03, 0.03), r * 0.135),
                pick.choice(("tan a", "tan b", "tan c")),
                0.06,
            )


def pole(m):
    m.cyl(0.17, 9.8, (0, 0, -0.2), "wood", 0.11, sides=12)
    m.box((2.1, 0.12, 0.14), (0, 0, 9.0), "wood")
    m.box((1.6, 0.12, 0.14), (0, 0, 8.2), "wood")
    for x in (-0.9, -0.45, 0.45, 0.9):
        m.cyl(0.04, 0.16, (x, 0, 9.14), "white b", sides=8)
    m.cyl(0.26, 0.8, (0.36, 0, 6.9), "steel", sides=16)
    for z in (1.3, 1.75):
        m.poster(0, z, 0.3, 0.4, -0.17, 60 + int(z * 9))


def meters_patch(m):
    m.quad(-1.4, 1.4, 0.3, 2.6, -0.006, "tan a")
    for i in range(5):
        m.soft((0.36, 0.16, 0.5), (-0.95 + i * 0.48, -0.08, 1.3), "steel", 0.02)
    for i in range(5):
        m.cyl(0.13, 0.06, (-0.95 + i * 0.48, -0.2, 1.62), "glass", axis="y")
    m.box((2.5, 0.05, 0.05), (0, -0.06, 1.2), "steel")
    for i in range(5):
        m.tube([(-0.95 + i * 0.48, -0.06, 1.8), (-0.95 + i * 0.48, -0.06, 2.6)], 0.02, "steel", 5)
