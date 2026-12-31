"""The Dogwood: an office by the street, a court, fourteen rooms on two floors, and who slept in each."""

from buildings import *

ROOMS = [-10.4 + i * 3.45 for i in range(7)]
Y = 13
RISE = 3.1
WALLS = ("peach", "mint", "cream", "sky blue")
DOOR = (
    "door_motel",
    "door_motel",
    "door_motel_orange",
    "door_motel",
    "door_motel_yellow",
    "door_motel",
    "door_motel",
)


def shell(m):
    w = 24
    for f in range(2):
        z = f * RISE
        holes = []
        for x in ROOMS:
            holes += [(x - 1.3, x - 0.35, z, z + 2.17), (x, x + 1.55, z + 0.85, z + 2.1)]
        with m.turned((0, 0, 0), (0, Y, 0)):
            m.wall(-w / 2, w / 2, z, z + RISE, holes, "pink" if f else "pale pink")
            for x in ROOMS:
                m.solid(x, x + 1.55, 0.1, 0.3, z + 0.85, z + 2.1)
            if f:
                m.solid(-12, 12, 0, 0.3, RISE + 2.17, RISE * 2)
        for i, x in enumerate(ROOMS):
            m.box((0.95, 0.3, 0.03), (x - 0.825, Y + 0.15, z), "stone")
            m.text(str((f + 1) * 100 + i + 1), (x - 0.17, Y - 0.012, z + 1.55), 0.13, "navy", "poster", 0.012)
            for q in (0.025, 0.775, 1.525):
                m.box((0.05, 0.08, 1.25), (x + q, Y + 0.1, z + 0.85), "white a")
            for q in (0.85, 2.05):
                m.box((1.55, 0.08, 0.05), (x + 0.775, Y + 0.1, z + q), "white a")
            m.box((1.7, 0.34, 0.06), (x + 0.77, Y + 0.05, z + 0.79), "white a")
            m.soft((0.7, 0.3, 0.42), (x + 0.8, Y - 0.1, z + 0.3), "white b")
            for k in range(6):
                m.box((0.6, 0.01, 0.015), (x + 0.8, Y - 0.255, z + 0.36 + k * 0.05), "dark")
            m.cyl(0.06, 0.1, (x - 1.5, Y - 0.1, z + 2.1), "cream", 0.09)
    with m.turned((0, 0, 0), (0, Y, 0)):
        for i, f in enumerate("ewn"):
            m.side(f, w, 7.9, 6.2, "pink" if f != "n" else "pale pink", 30 + i)
    m.box((w, 7.6, 0.28), (0, Y + 4, 2 * RISE), "white a")
    m.box((w + 0.6, 9.9, 0.22), (0, Y + 3.2, 6.5), "turquoise")
    m.flat_roof(-w / 2 - 0.1, w / 2 + 0.1, Y - 1.55, Y + 7.95, 6.724, "gravel", 3, False)
    m.box((w, 0.3, 6.2), (0, Y + 7.75, 0), "pale pink")
    for s in (-1, 1):
        m.box((0.3, 7.6, 6.2), (s * (w / 2 - 0.15), Y + 4, 0), "pink")
    m.solid(-12, 12, Y + 7.6, Y + 7.9, 0, 6.2)
    for s in (-1, 1):
        m.solid(*sorted((s * 12, s * 11.7)), Y, Y + 7.9, 0, 6.2)
    slab(m, -12, 12, Y - 1.7, Y + 7.9, 6.2, 6.5)
    for i in range(6):
        x = ROOMS[i] + 1.725
        m.box((0.12, 7.4, 6.2), (x, Y + 4, 0), "white b")
        m.solid(x - 0.06, x + 0.06, Y, Y + 7.8, 0, 6.2)
    slab(m, -12, 12, Y + 0.3, Y + 7.8, RISE - 0.3, RISE, paint=None)
    m.box((w, 1.6, 0.2), (0, Y - 0.8, RISE - 0.2), "white a")
    m.solid(-12, 12, Y - 1.6, Y, RISE - 0.2, RISE)
    m.box((w, 1.6, 0.03), (0, Y - 0.8, 0), "paving a")
    for i in range(9):
        x = -w / 2 + 0.1 + i * (w - 0.2) / 8
        m.box((0.12, 0.12, 6.4), (x, Y - 1.5, 0), "white a")
        m.solid(x - 0.07, x + 0.07, Y - 1.57, Y - 1.43, 0, 6.2)
    for i in range(int((w - 1.5) / 0.5)):
        x = -10.5 + i * 0.5
        m.prism(
            [(x + 0.02, RISE + 0.1), (x + 0.07, RISE + 0.1), (x + 0.48, 4.05), (x + 0.43, 4.05)],
            Y - 1.52,
            Y - 1.48,
            "turquoise",
        )
    m.box((22.5, 0.08, 0.07), (0.75, Y - 1.5, 4.08), "turquoise")
    m.box((22.5, 0.06, 0.05), (0.75, Y - 1.5, RISE + 0.1), "turquoise")
    m.solid(-10.55, 12, Y - 1.55, Y - 1.45, RISE, RISE + 1.05)
    for k in range(17):
        x = -6.3 - 0.255 * k
        m.box((0.29, 1.1, 0.06), (x, Y - 2.3, 0.172 * k + 0.12), "white a")
        m.solid(x - 0.15, x + 0.15, Y - 2.85, Y - 1.75, max(0, 0.172 * k - 0.1), 0.172 * k + 0.18)
    for s in (-1.75, -2.85):
        m.tube([(-6.15, Y + s, 0.1), (-10.5, Y + s, 3.05)], 0.06, "turquoise")
        m.tube([(-6.15, Y + s, 1.08), (-10.5, Y + s, 4.03)], 0.03, "turquoise")
        for k in range(9):
            m.tube(
                [(-6.35 - k * 0.5, Y + s, 0.235 + k * 0.339), (-6.35 - k * 0.5, Y + s, 1.215 + k * 0.339)],
                0.015,
                "turquoise",
                5,
            )
    m.box((1.5, 1.35, 0.1), (-11.25, Y - 2.2, 3.0), "white a")
    m.solid(-12, -10.5, Y - 2.9, Y - 1.5, 2.9, 3.1)
    m.solid(-12.05, -11.95, Y - 2.9, Y, 3.1, 4.1)
    m.solid(-12, -10.5, Y - 2.95, Y - 2.85, 3.1, 4.1)
    m.box((0.05, 2.9, 0.06), (-12, Y - 1.45, 4.05), "turquoise")
    m.box((1.5, 0.05, 0.06), (-11.25, Y - 2.88, 4.05), "turquoise")
    for k in range(7):
        for s in (-2.9, -1.68):
            m.solid(
                -10.5 + k * 0.6,
                -10.5 + (k + 1) * 0.6,
                Y + s - 0.04,
                Y + s + 0.04,
                max(0, 2.45 - k * 0.405),
                4.05 - k * 0.405,
            )


def guest(m, i, f, bed="bed", turn=False, story=None, lit=True, tub="bathtub", seen="curtain_teal"):
    """A room and its bath: what every one has, then the guest's own things. Its middle is at x = 0, its front at y = 0."""
    x, z = ROOMS[i], f * RISE
    k = i + f * 7
    wall = WALLS[(k * 3 + f) % 4]
    carpet = ("carpet", "carpet teal", "olive")[k % 3]
    with m.turned((0, 0, 0), (x, Y, z)):
        m.hang(DOOR[(i + f * 3) % 7], -0.825, 0.16, 0, 0.02, story and story.get("door", 0) or 0)
        room(
            m,
            -1.665,
            1.665,
            0.3,
            5.24,
            0,
            2.75,
            wall,
            ("plain", carpet),
            "white a",
            None,
            "white a",
            holes={"s": [(-1.3, -0.35, 0, 2.17), (0, 1.55, 0.85, 2.1)], "n": [gap(-1.05)]},
            seed=k,
        )
        wall_x(m, 5.3, -1.665, 1.665, [(-1.05, "door_in", (0, 75, -70, 0, 82)[k % 5])], 2.75)
        room(
            m,
            -1.665,
            1.665,
            5.36,
            7.6,
            0,
            2.75,
            "tile white",
            ("tiles", ("tile pink", "tile mint")[f], "tile white"),
            "white a",
            (("tile pink", "tile mint")[f], 1.3),
            None,
            holes={"s": [gap(-1.05)]},
            size=0.15,
            seed=k + 20,
        )
        m.put(bed, 0.62, 2.9, -90, 0.02)
        m.put("nightstand", 1.42, 1.85, -90, 0.02)
        m.put("nightstand", 1.42, 3.95, -90, 0.02)
        for y in (1.85, 3.95):
            lit and (
                m.put("light_bedside_lit", 1.45, y, 0, 0.57, when="LampsOn"),
                m.put("light_bedside_out", 1.45, y, 0, 0.57, when="LampsOff"),
            ) or m.put("light_bedside_out", 1.45, y, 0, 0.57)
        if lit:
            m.lamp(1.2, 3.9, 1.5, (1, 0.60, 0.30), 16, 5)
        m.put("dresser" if k % 3 else "dresser_open", -1.4, 3.1, 90, 0.02)
        m.put("tv" if k % 4 else "tv_flat", -1.42, 3.1, 90, 0.8)
        m.put(seen, 0.775, 0.42, 180, 0.72)
        m.put("table_small", 0.75, 1.0, 0, 0.02)
        if story is None or not story.get("nochair"):
            m.put(
                "chair" if k % 2 else "armchair_rust",
                (0.05 if k % 2 else -0.0),
                1.15,
                80 if k % 2 else 95,
                0.02,
            )
        picture(m, "e", 1.655, 2.9, 1.65, 0.9, 0.55, "wood pale", scene=k)
        if k % 5 == 0:
            m.put("clock", -1.655, 1.3, 90, 1.9)
        for q in ():
            m.box((0.02, 0.03, 0.02), (-1.6 + q * 0.12, 5.2, 1.7), "brass")
        m.box((0.9, 0.3, 0.03), (0.9, 5.05, 1.75), "wood pale")
        m.tube([(0.5, 5.05, 1.68), (1.3, 5.05, 1.68)], 0.012, "chrome", 5)
        for q in range(4):
            m.tube(
                [
                    (0.6 + q * 0.15, 5.05, 1.68),
                    (0.55 + q * 0.15, 4.9, 1.55),
                    (0.6 + q * 0.15, 5.2, 1.55),
                    (0.6 + q * 0.15, 5.05, 1.68),
                ],
                0.004,
                "chrome",
                4,
            )
        m.put(tub, 0.85, 7.22, 0, 0.02)
        against(m, "e", 1.665, 6.2, "toilet_up" if k % 3 == 1 else "toilet", 0.02)
        against(m, "w", -1.665, 6.6, "basin", 0.02)
        m.put("mat_pink", 0.4, 6.4, 0, 0.025)
        m.box((0.5, 0.02, 0.03), (0.55, 5.39, 1.2), "chrome")
        m.box((0.4, 0.025, 0.5), (0.5, 5.41, 0.72), ("sheet", "turquoise")[f])
        if story:
            story["do"](m, 0.02)


STORIES = {}


def story(n, **k):
    def keep(f):
        STORIES[n] = dict(do=f, **k)
        return f

    return keep


@story(101, bed="bed_slept", door=85)
def trucker(m, z):  # a driver whose truck could not go on
    m.put("cooler_box", -1.2, 1.7, 80, z)
    shoes(m, -0.3, 2.1, z, "wood", 30, kind="boot")
    clothes(m, 0.5, 2.7, z + 0.56, 3, 2, 0.15, ("denim", "red"))
    papers(m, 0.75, 1.0, z + 0.74, 2, 1, 0.08, ("yellow", "paper"))
    m.flat(0.45, 1.05, 0.78, 1.2, z + 0.742, "sky blue")
    for q in range(3):
        m.tube(
            [
                (0.5, 0.8 + 0.1 * q, z + 0.744),
                (0.8, 0.9 + 0.08 * q, z + 0.744),
                (1.0, 0.85 + 0.1 * q, z + 0.744),
            ],
            0.003,
            "red",
            3,
        )
    cup(m, 1.4, 1.75, z + 0.57)
    for q in range(3):
        can(m, -1.35 + q * 0.08, 2.4, z + 0.79, "lemon")
    m.soft((0.22, 0.2, 0.1), (-1.35, 3.75, z + 0.79), "red", 0.03)
    m.put("suitcase", -1.4, 4.4, 90, z)


@story(102, bed="bed_teal")
def nobody(m, z):  # ready, and waiting
    m.box((0.3, 0.22, 0.003), (0.62, 2.6, z + 0.57), "paper")
    m.box((0.16, 0.1, 0.02), (-1.4, 3.6, z + 0.79), "paper")
    for q in range(2):
        m.soft((0.3, 0.22, 0.06), (0.15, 3.3, z + 0.56 + q * 0.06), "sheet", 0.02)
    m.cyl(0.03, 0.1, (-1.4, 2.5, z + 0.79), "bottle clear", sides=10)


@story(103, bed="bed_slept_rust", tub="bathtub_pink", nochair=True)
def family(m, z):  # two parents, two children, one bed
    m.soft((0.7, 1.5, 0.1), (-0.75, 1.75, z), "strawberry", 0.05)
    m.soft((0.4, 0.28, 0.1), (-0.75, 2.35, z + 0.08), "sheet", 0.04)
    m.ball(0.09, (-0.6, 1.9, z + 0.2), "fur", 1, 10)
    m.ball(0.06, (-0.6, 1.9, z + 0.33), "fur", 1, 10)
    for s in (-1, 1):
        m.ball(0.025, (-0.6 + s * 0.05, 1.9, z + 0.38), "fur", 1, 8)
    for q in range(12):
        m.box(
            (0.05, 0.05, 0.05),
            (-0.2 + C(q).uniform(-0.25, 0.25), 1.2 + C(q + 9).uniform(-0.3, 0.3), z),
            ("red", "yellow", "sign blue", "leaf light")[q % 4],
        )
    shoes(m, -1.4, 4.6, z, "strawberry", 0, 0.1)
    shoes(m, -1.1, 4.7, z, "dark", 10)
    m.quad(-0.2, 0.1, 1.35, 1.75, 5.23, "paper")
    m.cyl(0.06, 0.003, (-0.05, 5.225, 1.62), "yellow", axis="y", sides=12)
    m.quad(-0.17, 0.07, 1.38, 1.46, 5.226, "leaf light")
    jug(m, -1.5, 2.3, z)
    jug(m, -1.5, 2.1, z, "red")
    for q in range(4):
        cup(m, 0.5 + q * 0.13, 1.0, z + 0.74, "white a", False)


@story(104, bed="bed_slept", tub="bathtub_yellow", door=-88)
def musician(m, z):  # the drummer that Side B Records looks for?
    m.put("guitar_electric_red", -1.3, 1.5, 60, z)
    m.put("amp", -1.4, 4.4, 90, z)
    papers(m, 0.3, 2.7, z + 0.57, 6, 6, 0.25)
    clothes(m, -0.7, 4.3, z, 9, 4, 0.2, ("black", "burgundy", "denim"))
    bottle(m, 1.35, 1.75, z + 0.57, "whisky")
    bottle(m, 0.6, 0.95, z + 0.74, "bottle brown", 0.22)
    bottle(m, 0.75, 1.05, z + 0.74, "bottle brown", 0.22)
    for q in range(2):
        m.tube([(-0.4 + q * 0.06, 3.6, z + 0.01), (-0.1 + q * 0.05, 3.9, z + 0.01)], 0.008, "wood pale", 6)
    shoes(m, -0.2, 3.2, z, "red", 80)
    bill(m, "w", -1.655, 4.3, 1.3, 0.45, 0.6, "orange", "THE LONG\nWEEKENDS", "dark", art="sun")


@story(105, bed="bed_mustard", nochair=True)
def sealed(m, z):  # the ceiling gave way: kept shut, a bucket, a tarpaulin
    leak(m, -0.6, 2.0, z, 2.7)
    leak(m, 0.1, 4.4, z, 2.7)
    m.box((1.5, 1.9, 0.02), (0.6, 2.9, z + 0.56), "sign blue")
    m.put("mop", -1.4, 1.5, 90, z)
    m.put("folding_chair", -0.5, 1.2, 160, z)
    m.soft((0.6, 0.4, 0.1), (-0.2, 3.4, z), "sheet", 0.04)


@story(106, bed="bed_slept_rust", tub="bathtub")
def writer(m, z):  # three weeks, one page
    m.soft((0.34, 0.3, 0.12), (0.75, 1.0, z + 0.74), "seafoam", 0.03)
    m.cyl(0.03, 0.4, (0.55, 1.1, z + 0.86), "dark", axis="x", sides=10)
    m.quad(0.63, 0.87, z + 0.92, z + 1.14, 1.12, "paper")
    for q in range(17):
        m.ball(0.045, (C(q).uniform(-1.2, 0.1), C(q + 5).uniform(0.8, 2.4), z + 0.04), "paper", 0.9, 6)
    pile(m, 0.45, 0.95, z + 0.74, 9, 4, 0.21, 0.29, (0.004, 0.01), ("paper",))
    for q, c in enumerate(("red", "white c", "sky blue")):
        mug(m, 1.1 - q * 0.01, 0.85 + q * 0.12, z + 0.74, c)
    for q in range(3):
        pile(m, -1.4, 4.3 + q * 0.3, z, 6 + q, q, 0.15, 0.22)
    m.put("suitcase", -1.4, 1.4, 90, z)
    for q in range(2):
        m.quad(
            -1.0 + q * 0.24,
            -0.82 + q * 0.24,
            1.5 + 0.03 * (q % 2),
            1.72,
            5.23,
            ("yellow", "strawberry", "sky blue")[q % 3],
        )


@story(107, bed="bed")
def lovers(m, z):  # left in a hurry, or arrived in one
    m.soft((0.24, 0.12, 0.3), (-1.4, 3.7, z + 0.79), "candy red", 0.03)
    for q in range(6):
        m.ball(0.045, (0.35 + 0.1 * math.cos(q), 2.9 + 0.1 * math.sin(q), z + 0.6), "candy red", 0.6, 8)
    m.cyl(0.09, 0.2, (0.75, 1.0, z + 0.74), "steel bright", 0.11, sides=18)
    bottle(m, 0.77, 1.02, z + 0.8, "bottle green", 0.32)
    for q in range(2):
        m.cyl(0.025, 0.12, (0.45 + q * 0.1, 0.9, z + 0.74), "bottle clear", 0.035, sides=10)
    shoes(m, -0.5, 1.4, z, "candy red", 50)
    shoes(m, -0.7, 2.0, z, "black", 100)
    m.put("suitcase_teal", -1.35, 4.5, 90, z)


@story(201, bed="bed_slept", door=80)
def surfer(m, z):  # who thought the waves would be good
    with m.turned((0, 14, 0), (-1.3, 4.85, z)):
        m.prism(
            [
                (-0.24, 0.1),
                (0, 0),
                (0.24, 0.1),
                (0.28, 1.2),
                (0.16, 2.0),
                (0, 2.25),
                (-0.16, 2.0),
                (-0.28, 1.2),
            ],
            -0.03,
            0.03,
            "lemon",
            "white a",
        )
        m.box((0.03, 0.064, 2.1), (0, 0, 0.05), "strawberry")
    clothes(m, -0.4, 1.6, z, 3, 3, 0.15, ("turquoise", "orange", "cream"))
    m.soft((0.8, 0.1, 0.5), (-0.2, 5.1, z), "tan c", 0.04)
    m.put("cooler_shut", -1.3, 1.6, 90, z)
    for q in ():
        m.flat(
            -1.0 + C(q).uniform(-0.6, 0.8),
            -0.96 + C(q).uniform(-0.6, 0.8),
            0.6 + C(q + 4).uniform(0, 2),
            0.64 + C(q + 4).uniform(0, 2),
            z + 0.002,
            "tan c",
        )
    bottle(m, 1.35, 1.8, z + 0.57, "orange", 0.2, 0.035)


@story(202, bed="bed_mustard", tub="bathtub_pink")
def seller(m, z):  # sells vacuum cleaners; has four
    for q in range(4):
        a, b = -1.38, 1.0 + q * 0.36 if q < 2 else 3.95 + (q - 2) * 0.4
        m.soft((0.28, 0.3, 0.16), (a, b, z), ("red", "teal", "mustard", "navy")[q], 0.05)
        m.tube([(a, b + 0.02, z + 0.12), (a - 0.12, b + 0.06, z + 1.1)], 0.018, "chrome", 6)
        m.soft((0.16, 0.12, 0.5), (a - 0.06, b + 0.04, z + 0.4), "dark cloth", 0.05)
    m.box((0.4, 0.3, 0.1), (0.5, 2.6, z + 0.57), "wood dark")
    papers(m, 0.6, 3.2, z + 0.58, 6, 10, 0.15, ("yellow", "paper"))
    m.soft((0.42, 0.03, 0.7), (1.0, 5.0, z + 0.95), "grey cloth", 0.01)
    m.box((0.06, 0.035, 0.4), (1.0, 4.98, z + 1.2), "candy red")


@story(203, bed="bed_slept_rust")
def nurse(m, z):  # nights at the hospital: the curtain stays shut
    m.soft((0.42, 0.03, 0.75), (0.8, 5.0, z + 0.9), "tile mint", 0.01)
    m.soft((0.42, 0.03, 0.75), (1.0, 5.02, z + 0.9), "sky blue", 0.01)
    shoes(m, -1.4, 4.6, z, "white a", 0)
    m.soft((0.4, 0.16, 0.3), (-1.4, 1.2, z), "maroon", 0.05)
    mug(m, 1.35, 1.75, z + 0.57, "navy")
    m.box((0.14, 0.08, 0.06), (1.4, 2.0, z + 0.57), "dark")
    papers(m, 0.75, 1.0, z + 0.74, 3, 5, 0.08)
    pile(m, 1.0, 1.05, z + 0.74, 3, 8, 0.2, 0.27)
    plate(m, 0.5, 0.95, z + 0.74)


@story(204, bed="bed_single_slept", tub="bathtub_yellow", nochair=True)
def birds(m, z):  # who came to count the birds
    m.tube([(0.0, 1.2, z + 1.3), (-0.25, 0.9, z)], 0.012, "iron", 5)
    m.tube([(0.0, 1.2, z + 1.3), (0.25, 0.95, z)], 0.012, "iron", 5)
    m.tube([(0.0, 1.2, z + 1.3), (0, 1.55, z)], 0.012, "iron", 5)
    m.cyl(0.05, 0.4, (0, 0.95, z + 1.36), "forest", axis="y", sides=14)
    m.cyl(0.03, 0.12, (0, 1.34, z + 1.38), "dark", axis="y", sides=12)
    for q in range(6):
        picture(
            m, "w", -1.655, 4.1 + (q % 3) * 0.24, z + 1.9 - (q // 3) * 0.32, 0.2, 0.26, "wood pale", scene=2
        )
    pile(m, 0.9, 1.0, z + 0.74, 5, 12, 0.16, 0.22)
    m.soft((0.3, 0.3, 0.12), (-1.4, 1.1, z), "olive", 0.05)
    m.lathe([(0.2, 0.0), (0.09, 0.06), (0.08, 0.14), (0.001, 0.16)], (0.6, 3.2, z + 0.56), "olive", 16)


@story(205, bed="bed", door=-84)
def cleaning(m, z):  # the maid's cart, where she left it when the siren went
    m.soft((0.5, 0.85, 0.8), (-1.38, 1.7, z + 0.12), "white a", 0.02)
    m.box((0.54, 0.9, 0.04), (-1.38, 1.7, z + 0.92), "wood pale")
    m.solid(-1.63, -1.13, 1.25, 2.15, 0, 0.95)
    for q in range(8):
        m.soft(
            (0.2, 0.26, 0.05),
            (-1.43, 1.45 + (q % 2) * 0.3, z + 0.96 + (q // 2) * 0.055),
            ("sheet", "turquoise")[q % 2],
            0.02,
        )
    m.soft((0.42, 0.3, 0.6), (-1.38, 2.3, z + 0.2), "navy", 0.06)
    for q, c in enumerate(("sky blue", "lemon", "pistachio")):
        bottle(m, -1.25, 1.9 + q * 0.09, z + 0.96, c, 0.22, 0.035)
    m.soft((0.9, 0.7, 0.3), (0.5, 2.5, z + 0.55), "sheet", 0.1)
    for q in range(4):
        m.cyl(0.04, 0.1, (-0.95, 1.35 + q * 0.1, z + 0.3), "white a", axis="x", sides=10)


@story(206, bed="bed_wide_slept", tub="bathtub")
def gamer(m, z):  # who has not noticed the storm
    m.soft((0.32, 0.22, 0.07), (-1.3, 3.75, z + 0.79), "black", 0.01)
    m.soft((0.16, 0.1, 0.04), (0.1, 3.0, z + 0.58), "black", 0.02)
    plug(
        m, [(-1.2, 3.75, z + 0.8), (-0.8, 3.6, z + 0.02), (-0.3, 3.3, z + 0.02), (0.1, 3.0, z + 0.58)], 0.005
    )
    for q in range(4):
        m.soft((0.36, 0.36, 0.05), (-0.4 + 0.02 * q, 1.4, z + q * 0.052), "card", 0.008)
    for q in range(8):
        can(
            m,
            1.32 + (q % 3) * 0.075,
            1.72 + (q // 3) * 0.08,
            z + 0.57,
            "leaf light",
        )
    clothes(m, -0.7, 4.4, z, 6, 4, 0.2)
    m.soft((0.5, 0.4, 0.3), (-0.6, 2.3, z), "teal", 0.12)
    m.put("trash_bag", -1.35, 1.3, 0, z)


@story(207, bed="bed_rust")
def painter(m, z):  # who does the motel's signs, for the rent
    for s in (-1, 1):
        m.tube([(-0.6 + s * 0.28, 1.7, z), (-0.6, 1.95, z + 1.6)], 0.014, "wood pale", 5)
    m.tube([(-0.6, 2.3, z), (-0.6, 1.95, z + 1.6)], 0.014, "wood pale", 5)
    m.box((0.6, 0.025, 0.04), (-0.6, 1.76, z + 0.62), "wood pale")
    with m.turned((-8, 0, 0), (-0.6, 1.78, z + 0.66)):
        m.box((0.8, 0.02, 0.6), (0, 0, 0), "white a")
        m.quad(-0.38, 0.38, 0.3, 0.58, -0.012, "sunset")
        m.quad(-0.38, 0.38, 0.02, 0.3, -0.012, "teal")
        m.cyl(0.09, 0.003, (0.1, -0.016, 0.33), "lemon", axis="y", sides=16)
    for q, c in enumerate(("turquoise", "strawberry", "yellow", "navy")):
        m.cyl(0.05, 0.12, (-0.2 + q * 0.13, 1.2 + 0.05 * (q % 2), z), c, sides=12)
    m.flat(-1.3, 0.1, 1.0, 2.6, z + 0.003, "newsprint")
    for q in range(3):
        m.box((0.6, 0.03, 0.45), (-1.3 + q * 0.06, 4.7 + q * 0.07, z), ("cream", "peach", "sky blue")[q])
    for q in range(2):
        picture(m, "w", -1.655, 1.6 + q * 0.5, z + 1.75, 0.4, 0.32, "wood pale", scene=q * 3)


def guests(m):
    m.flat(-0.01, 0, 0, 0.01, -0.05, "white a")
    for f in range(2):
        for i in range(7):
            n = (f + 1) * 100 + i + 1
            s = STORIES[n]
            guest(
                m,
                i,
                f,
                s.get("bed", "bed"),
                story=s,
                lit=n in (101, 104, 106, 201, 203, 205, 206),
                tub=s.get("tub", "bathtub"),
                seen={
                    203: "curtain_shut",
                    105: "curtain_shut",
                    104: "curtain_rust",
                    201: "curtain_rust",
                    206: "curtain_shut",
                }.get(n, "curtain_teal"),
            )


def office(m):
    """At the street, its door towards it; behind the counter, where the keeper lives."""
    x0, x1, y0, y1 = 5.8, 11.8, 1.2, 7.2
    hs = [(6.5, 9.4, 0.7, 2.5), (10.27, 11.33, 0, 2.42)]
    with m.turned((0, 0, 0), (0, y0, 0)):
        m.wall(x0, x1, 0, 3.3, hs, "pale pink", thick=0.25)
        m.solid(6.5, 9.4, 0.05, 0.2, 0.7, 2.5)
    with m.turned((0, 0, 0), ((x0 + x1) / 2, y0, 0)):
        for i, f in enumerate("ewn"):
            m.side(f, x1 - x0, y1 - y0, 3.3, "pale pink", 50 + i)
    for x in (x0 + 0.125, x1 - 0.125):
        m.box((0.25, 6, 3.3), (x, 4.2, 0), "pale pink")
    m.box((6, 0.25, 3.3), (8.8, y1 - 0.125, 0), "pale pink")
    m.solid(x0, x0 + 0.25, y0, y1, 0, 3.3)
    m.solid(x1 - 0.25, x1, y0, y1, 0, 3.3)
    m.solid(x0, x1, y1 - 0.25, y1, 0, 3.3)
    m.box((7.0, 7.2, 0.2), (8.8, 4.0, 3.3), "turquoise")
    m.box((7.1, 7.3, 0.1), (8.8, 4.0, 3.5), "white a")
    slab(m, 5.3, 12.3, 0.4, 7.6, 3.0, 3.6)
    for x in (6.53, 7.47, 8.43, 9.37):
        m.box((0.07, 0.1, 1.8), (x, y0 + 0.1, 0.7), "white a")
    for z in (0.7, 2.44):
        m.box((2.9, 0.1, 0.06), (7.95, y0 + 0.1, z), "white a")
    m.box((3.1, 0.4, 0.05), (7.95, y0 + 0.05, 0.66), "white a")
    m.hang("door_shop_teal", 10.8, y0 + 0.13, 0, 0.02, -78)
    m.box((1.16, 0.3, 0.06), (10.8, y0 + 0.12, 2.4), "navy")
    m.text("OFFICE", (10.8, y0 - 0.04, 2.62), 0.26, "navy", "poster", 0.02)
    m.flat(10.0, 11.6, 0.2, 1.2, 0.03, "paving a")
    with m.turned((0, 0, -90), (5.777, 4.2, 0)):  # the diver painted on its wall
        m.painted(-2.6, 2.6, 0.5, 3.0, -0.001, "sky blue")
        m.box((1.7, 0.015, 0.1), (-1.7, 0, 2.1), "white a")
        m.box((0.12, 0.015, 1.6), (-2.3, 0, 0.5), "white a")
        with m.turned((0, 35, 0), (-0.1, -0.01, 1.95)):
            m.box((0.75, 0.01, 0.12), (0, 0, 0), "navy")
            m.cyl(0.09, 0.01, (0.5, 0, 0.06), "navy", axis="y")
            m.box((0.5, 0.01, 0.07), (0.62, 0, 0.12), "navy")
        m.tube(
            [(-2.5 + k * 0.25, -0.01, 0.85 + 0.07 * math.sin(k * 1.6)) for k in range(21)],
            0.025,
            "white a",
            4,
        )
    a, b, c, d = 6.05, 11.55, 1.45, 6.95
    room(
        m,
        a,
        b,
        c,
        4.6,
        0,
        2.95,
        "mint",
        ("tiles", "tan c", "peach pale"),
        "white a",
        ("wood pale", 1.0),
        "wood pale",
        holes={"s": hs, "n": [gap(6.7, "curtain")]},
        size=0.35,
    )
    wall_x(m, 4.66, a, b, [(6.7, "opening", 0)], 2.95)
    m.put("curtain_door", 6.7, 4.62, 0, 0.02)
    m.put("till_counter_plain", 8.5, 3.55, 0)
    m.solid(9.4, 9.9, 3.3, 3.8, 0, 1)
    m.box((0.5, 0.5, 0.98), (9.65, 3.55, 0), "wood red")
    m.put("register", 9.0, 3.6, 0, 1.0)
    m.put("phone", 8.2, 3.6, 0, 1.0)
    m.lathe([(0.05, 0), (0.05, 0.02), (0.035, 0.045), (0.005, 0.06)], (8.6, 3.4, 1.0), "brass", 14)
    m.box((0.36, 0.25, 0.03), (7.9, 3.45, 1.0), "maroon")
    m.box((0.34, 0.23, 0.008), (7.9, 3.45, 1.03), "paper")
    m.put("key_rack", 8.6, 4.59, 0, 1.5)
    m.put("clock", 7.6, 4.58, 0, 2.1)
    m.put("clock", 9.6, 4.58, 0, 2.1)
    m.text("CHECK IN", (7.6, 4.58, 1.85), 0.08, "dark", "poster", 0.002)
    m.text("PAY HERE", (9.6, 4.58, 1.85), 0.08, "dark", "poster", 0.002)
    m.put("bar_stool", 8.6, 4.2)
    m.put("brochures", 11.35, 3.4, -90)
    m.put("armchair_mustard", 7.0, 2.0, 160)
    m.put("plant_tall", 6.35, 3.2)
    m.put("table_small", 8.0, 1.85)
    m.soft((0.2, 0.2, 0.3), (7.8, 1.85, 0.74), "steel bright", 0.02)
    for k in range(4):
        m.cyl(0.035, 0.08, (8.0 + k * 0.08, 1.85, 0.74), "white a", 0.042, sides=10)
    plate(m, 8.3, 1.75, 0.74)
    bill(m, "w", 6.06, 2.4, 1.4, 0.8, 0.6, "sky blue", "WEEKLY\nRATES\nFROM $289", "navy")
    bill(
        m,
        "e",
        11.54,
        2.2,
        1.4,
        0.5,
        0.65,
        "yellow",
        "NO REFUNDS\nNO VISITORS\nAFTER 10 PM\nID REQUIRED",
        "dark",
    )
    m.lamp(9.0, 2.7, 2.95, (1, 0.72, 0.42), 34, 6, fixture="light_globe")
    m.put("suitcase", 10.0, 2.0, 30)
    room(
        m,
        a,
        b,
        4.72,
        d,
        0,
        2.95,
        "peach",
        ("boards", "wood pale", "wood"),
        "white a",
        None,
        "wood pale",
        holes={"s": [gap(6.7, "curtain")]},
    )
    m.put("cot", 10.5, 6.45, 90, 0.02)
    m.put("tv", 9.4, 5.0, 180, 0.56)
    m.put("nightstand_pale", 9.4, 4.98, 180, 0.02)
    m.put("kitchen_small", 7.0, 6.6, 0, 0.02)
    m.put("microwave", 6.8, 6.7, 0, 0.94)
    m.put("armchair", 8.6, 6.3, 0, 0.02)
    against(m, "e", b, 5.2, "bookcase_low", 0.02)
    shoes(m, 9.9, 5.7, 0.02, "teal", 80)
    m.put("plant_small", 11.3, 5.2, 0, 1.12)
    for k in range(4):
        picture(m, "n", 6.94, 8.2 + k * 0.5, 1.7 + 0.1 * (k % 2), 0.36, 0.3, "brass", scene=k + 1)
    m.lamp(8.4, 5.9, 2.95, (1, 0.66, 0.38), 18, 4.5, fixture="light_globe")
    cat(m, 8.6, 6.25, 0.47, 30, "grey cloth", "white a")
    m.put("rug_round", 8.4, 5.6, 0, 0.025)


def LOW(m):
    """The blocks of the low walls that hold the flowers."""
    for a, b, turn, at in (
        (0, 5.5, -90, (-12.012, 5.5, 0)),
        (0, 5.5, 90, (-11.788, 0, 0)),
        (0, 6, 0, (-11.8, 0.163, 0)),
        (0, 6, 180, (-5.8, 0.437, 0)),
    ):
        with m.turned((0, 0, turn), at):
            m.wall(a, b, 0, 0.55, [], "pink", 3, thick=0.02, solid_=False)


def court(m):
    w = 24
    m.flat(-w / 2, w / 2, 0, Y - 1.6, 0.012, "court")
    for i in range(6):
        m.box((0.1, 4.6, 0.012), (-10.6 + i * 2.7, Y - 4.3 - 0.4, 0.01), "road white")
    m.box((0.2, 5.5, 0.55), (-w / 2 + 0.1, 2.75, 0), "pink")
    LOW(m)
    m.box((0.3, 5.6, 0.08), (-w / 2 + 0.1, 2.75, 0.55), "white a")
    m.box((6, 0.25, 0.55), (-8.8, 0.3, 0), "pink")
    m.box((6.1, 0.35, 0.08), (-8.8, 0.3, 0.55), "white a")
    m.solid(-11.8, -5.8, 0.15, 0.45, 0, 0.6)
    m.solid(-12, -11.8, 0, 5.5, 0, 0.6)
    for x in (-11, -10, -9, -8, -7):
        m.box((0.2, 0.28, 0.3), (x + 0.2, 0.3, 0.1), "white a")


def motel(m):
    shell(m)
    court(m)
    office(m)
