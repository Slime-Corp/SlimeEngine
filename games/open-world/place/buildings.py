"""The buildings one goes into, each from its front to its last cupboard. The front is towards -y; x runs along it."""

from core import *
from props import *
import street

DEPTH = dict(
    washer=0.72,
    dryers=0.8,
    bookcase=0.32,
    metal_shelf=0.44,
    wardrobe=0.62,
    dresser=0.48,
    nightstand=0.42,
    bin=0.36,
    kitchen=0.64,
    stove=0.64,
    fridge=0.7,
    sofa=0.9,
    armchair=0.86,
    toilet=0.72,
    basin=0.5,
    bathtub=0.74,
    vending=0.82,
    drinks_cooler=0.74,
    coffee_station=0.62,
    magazine_rack=0.32,
    filing_cabinet=0.62,
    office_desk=0.72,
    safe=0.62,
    atm=0.6,
    water_heater=0.58,
    deep_sink=0.68,
    table_steel=0.72,
    grill=0.82,
    fryer=0.82,
    back_bar=0.52,
    lounge=0.82,
    dressing_table=0.52,
    tool_chest=0.52,
    workbench=0.72,
    tyre_wall=0.62,
    speaker=0.42,
    amp=0.3,
    plant=0.4,
    chair=0.5,
    plastic_chair=0.5,
    rack=0.46,
    bed_single=1.06,
    bed=1.5,
    cot=0.82,
    glass_case=0.58,
    till_counter=0.66,
    gondola=0.74,
    cartons=0.66,
    brochures=0.32,
    radiator=0.18,
    guitar=0.4,
    trash_bag=0.5,
    walk_in=0.12,
    table=0.76,
)


def depth(piece):
    return next((DEPTH[k] for k in sorted(DEPTH, key=len, reverse=True) if piece.startswith(k)), 0.03)


def against(m, side, at, t, piece, z=0, gap=0.02, **k):
    """Puts a piece with its back to a wall: `side` and `at` as for a pane, `t` along the wall."""
    d = depth(piece) / 2 + gap
    x, y, turn = {"n": (t, at - d, 0), "s": (t, at + d, 180), "w": (at + d, t, 90), "e": (at - d, t, -90)}[
        side
    ]
    m.put(piece, x, y, turn, z, **k)


def slab(m, x0, x1, y0, y1, z0, z1, hole=None, paint=None, top=None):
    for a, b, c, d in cut(x0, x1, y0, y1, [hole] if hole else []):
        m.solid(a, b, c, d, z0, z1)
        if paint:
            m.box((b - a, d - c, z1 - z0), ((a + b) / 2, (c + d) / 2, z0), paint)


def front(m, w, windows, door, trim, leaf, opened=0, foot=0.5, top=2.62, high=3.55, step=True, inner="cream"):
    """The front of a store whose windows one sees through: posts, panels under the windows, frames, a door."""
    door_ = [(door - 0.53, door + 0.53, 0, 2.42)] if door is not None else []
    for a, b, c, d in cut(-w / 2, w / 2, 0, high, [(p, q, foot, top) for p, q in windows] + door_):
        m.box((b - a, 0.28, d - c), ((a + b) / 2, 0.15, c), trim)
        m.solid(a, b, 0, 0.3, c, d)
    for p, q in windows:
        c = (p + q) / 2
        m.solid(p, q, 0.05, 0.2, foot, top)
        n = max(1, round((q - p) / 1.7))
        for i in range(n + 1):
            m.box(
                (0.07, 0.12, top - foot),
                (p + (q - p) * i / n + (0.035 if i == 0 else -0.035 if i == n else 0), 0.1, foot),
                "dark" if trim != "dark" else "chrome",
            )
        for z in (foot, top - 0.38, top - 0.06):
            m.box((q - p, 0.1, 0.06), (c, 0.1, z), "dark" if trim != "dark" else "chrome")
        m.box((q - p + 0.1, 0.36, 0.05), (c, 0.14, foot - 0.04), "stone")
        m.box((q - p - 0.12, 0.02, foot - 0.2), (c, 0.0, 0.1), "dark")
    for x in (-w / 2 + 0.2, w / 2 - 0.2):
        m.box((0.4, 0.34, high), (x, 0.11, 0), trim)
        m.box((0.48, 0.42, 0.28), (x, 0.1, 0), trim)
        m.box((0.48, 0.42, 0.14), (x, 0.1, 2.86), trim)
    if door is not None:
        for s in (-1, 1):
            m.box((0.05, 0.32, 2.42), (door + s * 0.515, 0.14, 0), "dark")
        m.box((1.1, 0.34, 0.05), (door, 0.15, 2.4), "dark")
        m.hang(leaf, door, 0.15, 0, 0.02, opened)
        if step:
            m.flat(door - 0.8, door + 0.8, -0.75, 0, 0.022, "dark stone")
            m.box((1.0, 0.55, 0.02), (door, 0.75, 0.02), "dark cloth")


def base(m, w, d, h, kind, floors, xs, seed, frame, cornice, ply=(), ac=(), side=None):
    holes, fill = street.upper(m, w, floors, kind, xs, frame=frame, seed=seed, ply=ply, ac=ac)
    m.wall(-w / 2, w / 2, 3.55, h, holes, kind, seed)
    fill()
    m.shell(w, d, h, f"wall {kind}")
    m.cornice(-w / 2, w / 2, h, cornice)
    for s in "ew":
        m.side(s, w, d, h - 0.02, kind, seed + 50 + (s == "w"))


def wall_x(m, y, a, b, doors, h=3.0, z=0, thick=0.12):
    """A partition along x at y; `doors`: where, which leaf, how far open, and whether to that side alone."""
    with m.turned((0, 0, 0), (0, y, 0)):
        m.partition(
            a,
            b,
            [
                (
                    x - WIDTH.get(k, 1) / 2 - 0.02,
                    x + WIDTH.get(k, 1) / 2 + 0.02,
                    0,
                    DOORS[k][2] + 0.03 if k in DOORS else 2.1,
                )
                for x, k, *_ in doors
            ],
            h,
            z,
            thick,
        )
        for x, k, *opens in doors:
            if k in DOORS:
                m.hang(k, x, 0, 0, z + 0.02, *opens)


def wall_y(m, x, a, b, doors, h=3.0, z=0, thick=0.12):
    """The same along y at x."""
    with m.turned((0, 0, 90), (x, 0, 0)):
        m.partition(
            a,
            b,
            [
                (
                    y - WIDTH.get(k, 1) / 2 - 0.02,
                    y + WIDTH.get(k, 1) / 2 + 0.02,
                    0,
                    DOORS[k][2] + 0.03 if k in DOORS else 2.1,
                )
                for y, k, *_ in doors
            ],
            h,
            z,
            thick,
        )
        for y, k, *opens in doors:
            if k in DOORS:
                m.hang(k, y, 0, 0, z + 0.02, *opens)


def gap(at, kind="door_in"):
    w, h = (WIDTH[kind], DOORS[kind][2]) if kind in DOORS else (1, 2.1)
    return (at - w / 2 - 0.02, at + w / 2 + 0.02, 0, h + 0.03)


def table_set(m, x, y, z=0.74, seed=0):
    C(seed)
    k = seed % 4
    if k == 0:
        mug(m, x - 0.1, y, z)
        papers(m, x + 0.12, y, z, 3, seed, 0.06)
    elif k == 1:
        plate(m, x, y - 0.05, z, "fries")
        cup(m, x + 0.2, y + 0.08, z)
    elif k == 2:
        pile(m, x, y, z, 4, seed)
        m.box((0.07, 0.14, 0.01), (x + 0.2, y, z), "dark")
    else:
        can(m, x, y, z, "red")
        can(m, x + 0.09, y + 0.05, z, "lemon")
        m.soft((0.12, 0.16, 0.03), (x - 0.16, y, z), "white a", 0.01)


def storm_box(m, x, y, z=0, turn=0):
    """What one gathers when a storm is announced: water, a torch, candles, batteries, tins."""
    with m.turned((0, 0, turn), (x, y, z)):
        carton(m, 0, 0, 0, 0.44, 0.32, 0.24, 0, 0, True, "STORM")
        jug(m, -0.1, 0, 0.02)
        jug(m, 0.08, 0.04, 0.02, "red")
        torch(m, -0.12, -0.3, 0, 30)
        candle(m, 0.3, -0.05, 0)
        candle(m, 0.36, 0.08, 0, 0.07)
        for k, c in enumerate(("red", "leaf dark", "lemon")):
            can(m, 0.28 + k * 0.08, 0.2, 0, c)


def leak(m, x, y, z=0, top=2.9):
    m.cyl(0.14, 0.26, (x, y, z), "sign blue", 0.17, sides=14)
    m.cyl(0.155, 0.003, (x, y, z + 0.17), "water", sides=14)
    m.add(
        [(x + a, y + b, z + top - 0.003) for a, b in street.outline(int(x * 9 + y), 0.9, 0.7, 16, 0.3)][::-1],
        [tuple(range(16))],
        "waffle",
    )
    m.add(
        [
            (x + a * 0.6, y + b * 0.6, z + top - 0.004)
            for a, b in street.outline(int(x * 9 + y), 0.9, 0.7, 16, 0.3)
        ][::-1],
        [tuple(range(16))],
        "tan b",
    )


# ------------------------------------------------ Side B Records, and the flat of who keeps it
def records(m):
    base(m, 8, 13, 10, "brick", 2, (-2.55, 0, 2.55), 3, "dark", "dark stone", ac={(1, 2)})
    front(m, 8, [(-3.55, 0.55), (2.05, 3.55)], 1.3, "black", "door_shop_orange", -84)
    dict(h=3.0)
    room(
        m,
        -3.7,
        3.7,
        0.3,
        8.2,
        0,
        3.0,
        "teal",
        ("boards", "wood", "wood red"),
        "black",
        ("wood dark", 1.0),
        "black",
        holes={
            "s": [(-3.55, 0.55, 0.5, 2.62), (2.05, 3.55, 0.5, 2.62), (0.77, 1.83, 0, 2.42)],
            "n": [gap(0.9, "door_black")],
        },
        seed=4,
    )
    wall_x(m, 8.26, -3.7, 3.7, [(0.9, "door_black", 0)])
    m.box((4.0, 0.72, 0.06), (-1.5, 0.68, 0.44), "wood")
    m.box((1.4, 0.72, 0.06), (2.8, 0.68, 0.44), "wood")  # what the windows show
    for i, x in enumerate((-3.1, -2.5, -1.9, -0.2, 0.3)):
        m.turned
        m.box((0.32, 0.02, 0.32), (x, 0.62, 0.5), ("orange", "cream", "strawberry", "yellow", "navy")[i])
        m.cyl(0.1, 0.025, (x, 0.605, 0.66), ("dark", "orange", "cream", "dark", "red")[i], axis="y", sides=16)
    m.put("guitar_electric", -1.2, 0.72, 0, 0.5)
    m.put("plant_small", 3.3, 0.7, 0, 0.5)
    m.put("speaker_small", 2.4, 0.7, 0, 0.5)
    cat(m, 2.85, 0.68, 0.5, 200)
    for y in (2.6, 4.2, 5.8):
        m.put(f"record_bin_{'abcd'[int(y) % 4]}", -3.3, y, 90)
    for i, y in enumerate((2.7, 4.35, 6.0)):
        m.put(f"record_bin_{'bcd'[i]}", -1.37, y, 90)
        m.put(f"record_bin_{'cda'[i]}", -0.63, y, -90)
    for i, t in enumerate(("SOUL", "PUNK", "JAZZ", "ROCK", "GOSPEL")):
        x, y = ((-3.3, 2.6), (-3.3, 4.2), (-1, 2.7), (-1, 4.35), (-1, 6.0))[i]
        m.box((0.02, 0.5, 0.16), (x, y, 1.02), "cream")
        m.box((0.015, 0.015, 0.2), (x, y, 0.85), "dark")
        for s, q in ((90, 0.012), (-90, -0.012)):
            with m.turned((0, 0, s), (x + q, y, 0)):
                m.text(t, (0, 0, 1.05), 0.1, "dark", "poster", 0.002)
    m.put("till_counter_plain", 2.05, 4.0, -90)
    m.put("register", 2.05, 3.5, -90, 1.0)
    m.put("turntable", 2.1, 4.35, -90, 1.0)
    headphones(m, 2.0, 4.75, 1.0)
    mug(m, 1.85, 3.85, 1.0, "orange")
    papers(m, 2.0, 3.05 + 0.1, 1.0, 3, 3, 0.05)
    m.put("bar_stool", 2.85, 4.1)
    clothes(m, 3.0, 5.0, 0, 4, 1, 0.02, ("denim",))
    against(m, "e", 3.7, 3.5, "bookcase_2")
    against(m, "e", 3.7, 4.6, "bookcase_low")
    m.put("amp", 3.5, 4.4, -90, 1.1)
    m.put("speaker_small", 3.5, 4.95, -90, 1.1)
    for i in range(11):
        if i < 4:
            m.box((0.02, 0.31, 0.31), (3.68, 2.1 + (i % 4) * 0.4, 1.3 + (i // 4) * 0.4), COVERS[(i * 5) % 14])
    for r in range(3):  # sleeves on the west wall, in rows
        for i in range(12):
            c = COVERS[(i * 3 + r * 5) % 14]
            y = 1.7 + i * 0.42
            m.box((0.015, 0.32, 0.32), (-3.67, y, 1.35 + r * 0.42), c)
            m.cyl(0.1, 0.004, (-3.662, y, 1.51 + r * 0.42), COVERS[(i + r * 4 + 3) % 14], axis="x", sides=14)
    m.put("rug_teal", 1.0, 6.9, 0, 0.02)
    m.put("armchair_mustard", 2.9, 7.3, -50)
    against(m, "n", 8.2, -2.8, "table_small")
    m.put("turntable", -2.9, 7.8, 0, 0.74)
    headphones(m, -2.5, 7.75, 0.74)
    m.put("stool", -2.8, 7.1)
    m.put("round_table_black", 2.0, 7.7)
    mug(m, 1.95, 7.65, 0.74, "turquoise")
    pile(m, 2.1, 7.8, 0.74, 5, 5, 0.2, 0.27)
    bill(m, "n", 8.2, -1.7, 1.25, 0.6, 0.85, "orange", "THE LONG\nWEEKENDS", "dark", "poster", 2, "sun")
    bill(m, "n", 8.2, -0.9, 1.3, 0.55, 0.8, "cream", "LIVE JAZZ\nSUNDAYS\n$5", "dark", "poster", -1)
    bill(
        m, "n", 8.2, 0.05, 1.2, 0.62, 0.9, "strawberry", "CLUB\nVELOUR\nFRIDAYS", "cream", "deco", 1, "record"
    )
    m.put("clock", 1.75, 8.18, 0, 2.2)
    m.put("notice_board_small", 2.5, 8.17, 0, 1.3)
    m.put("notice_board", 3.68, 6.4, -90, 1.3)
    m.text("ALL SALES FINAL ON USED", (1.0, 8.17, 2.5), 0.13, "cream", "poster", 0.004)
    m.put("fan", -1.5, 4.4, 0, 3.0)
    m.lamp(-1.0, 3.2, 3.0, (1, 0.62, 0.32), 42, 7, fixture="light_pendant")
    m.lamp(1.6, 5.6, 3.0, (1, 0.62, 0.32), 42, 7, fixture="light_pendant")
    storm_box(m, 3.3, 5.75, 0, 80)
    # The back room.
    room(
        m,
        -3.7,
        3.7,
        8.32,
        12.7,
        0,
        3.0,
        "white b",
        ("plain", "concrete"),
        None,
        None,
        "dark stone",
        holes={"s": [gap(0.9, "door_black")], "n": []},
        seed=6,
    )
    hole = (2.5, 3.7, 8.7, 12.4)
    for a, b, c, d in cut(-3.7, 3.7, 8.32, 12.7, [hole]):
        m.add([(a, d, 3.0), (b, d, 3.0), (b, c, 3.0), (a, c, 3.0)], [(0, 1, 2, 3)], "white b")
    against(m, "w", -3.7, 8.95, "metal_shelf_a")
    against(m, "w", -3.7, 10.0, "metal_shelf_b")
    against(m, "n", 12.7, -3.1, "cartons_a")
    for x, y, t, z in ((-1.9, 12.4, 4, 0), (-1.9, 12.4, -5, 0.31), (-1.3, 12.42, 8, 0)):
        m.put("crate_records", x, y, t, z)
    m.put("office_desk", 0.6, 12.3, 0)
    m.put("computer", 0.3, 12.35, 0, 0.75)
    m.put("office_chair", 0.5, 11.5, 200)
    papers(m, 0.95, 12.2, 0.75, 7, 4, 0.12)
    mug(m, 0.8, 12.4, 0.75, "yellow")
    m.put("calendar", 0.1, 12.69, 0, 1.4)
    m.put("electric_box", 1.5, 12.7, 0, 1.3)
    m.put("amp", -0.6, 8.6, 180)
    m.put("guitar_electric_red", -1.3, 8.65, 180)
    m.put("guitar", -1.9, 8.7, 170)
    m.put("speaker", -2.7, 8.62, 180)
    m.put("mop", 1.9, 8.75, 180)
    m.put("bin_room", 1.6, 12.4)
    m.put("bicycle_red", -1.4, 10.2, 12)
    bill(m, "n", 12.7, -0.6, 1.3, 0.5, 0.7, "yellow", "DRUMMER\nWANTED\nR&B / SOUL\n555-0164", "dark")
    m.lamp(-0.5, 10.6, 3.0, (0.95, 0.95, 0.85), 40, 7, fixture="light_tube")
    # The stair goes up towards the street.
    for k in range(20):
        y = 12.35 - k * 0.19
        z = (k + 1) * 0.175
        m.box((1.1, 0.24, 0.04), (3.1, y - 0.095, z - 0.04), "wood red")
        m.box((1.1, 0.02, 0.175), (3.1, y + 0.0, z - 0.175), "white b")
        m.solid(2.52, 3.7, y - 0.19, y, max(0, z - 0.5), z)
    m.box((0.06, 3.8, 0.1), (2.52, 10.45, 0), "wood dark")
    m.tube([(2.52, 12.4, 0.95), (2.52, 8.6, 4.45)], 0.025, "wood dark", 8)
    for k in range(11):
        m.box((0.03, 0.03, 0.95), (2.52, 12.25 - k * 0.38, k * 0.35), "white b")
    m.solid(2.46, 2.52, 8.7, 11.8, 0, 3.0)
    pile(m, 3.45, 10.2, 1.93, 3, 7, 0.2, 0.27)
    shoes(m, 3.4, 12.0 - 0.5, 0.53, "maroon", 90)
    flat_over_records(m)


def flat_over_records(m):
    z = 3.5
    h = 2.75
    hole = (2.5, 3.7, 8.7, 12.4)
    slab(m, -3.7, 3.7, 0.3, 12.7, 3.02, z, hole)
    win = [(x - 0.525, x + 0.525, 0.85, 2.6) for x in (-2.55, 0, 2.55)]
    for x in (-2.55, 0, 2.55):
        m.solid(x - 0.5, x + 0.5, 0, 0.3, 4.3, 6.2)
    slab(m, -3.7, 3.7, 0.3, 12.7, z + h, z + h + 0.2)
    room(
        m,
        -3.7,
        3.7,
        0.3,
        6.6,
        z,
        h,
        "peach",
        ("boards", "wood pale", "wood"),
        "white a",
        None,
        "white a",
        holes={"s": win, "n": [(-1.48, 1.2, 0, 2.4), (1.32, 2.42, 0, 2.3), (2.42, 3.7, 0, 2.3)]},
        seed=12,
        cornice="white a",
    )
    # The kitchen, a recess; the bath behind it; the bedroom; the head of the stair.
    room(
        m,
        -1.48,
        1.2,
        6.6,
        8.7,
        z,
        h,
        "sage",
        ("tiles", "lino", "lino b"),
        "white a",
        None,
        "white a",
        holes={"s": [(-1.48, 1.2, 0, 2.4)], "w": [(7.4, 8.3, 0, 2.08)]},
        size=0.3,
    )
    room(
        m,
        -3.7,
        -1.6,
        6.72,
        8.7,
        z,
        h,
        "tile mint",
        ("tiles", "tile white", "tile black"),
        "white a",
        ("tile white", 1.4),
        None,
        holes={"e": [(7.4, 8.3, 0, 2.08)]},
        size=0.12,
    )
    room(
        m,
        -3.7,
        1.2,
        8.82,
        12.7,
        z,
        h,
        "lilac",
        ("boards", "wood pale", "wood"),
        "white a",
        None,
        "white a",
        holes={"e": [gap(10.2)]},
        seed=15,
    )
    room(
        m,
        1.32,
        3.7,
        6.6,
        12.7,
        z,
        h,
        "peach",
        None,
        "white a",
        None,
        "white a",
        holes={"w": [gap(10.2)], "s": [(1.32, 3.7, 0, 2.3)]},
    )
    for a, b, c, d in cut(1.32, 3.7, 6.6, 12.7, [hole]):
        floor(m, a, b, c, d, z + 0.02, "boards", "wood pale", "wood")
    wall_x(m, 6.66, -3.7, -1.48, [], h, z)
    wall_x(m, 8.76, -3.7, 1.26, [], h, z)
    wall_y(m, -1.54, 6.6, 8.76, [(7.85, "door_in", 70)], h, z)
    wall_y(m, 1.26, 6.6, 12.7, [(10.2, "door_in", 78, True)], h, z)
    m.box((0.06, 3.8, 0.06), (2.47, 10.55, z + 0.9), "wood dark")
    for k in range(13):
        m.box((0.03, 0.03, 0.9), (2.47, 8.75 + k * 0.3, z), "white a")
    m.solid(2.42, 2.52, 8.7, 12.4, z, z + 0.95)
    Z = z + 0.02
    dict(z=Z)
    m.put("sofa_teal", -2.0, 5.95, 0, Z)
    clothes(m, -2.6, 5.8, Z + 0.45, 6, 2, 0.1)
    m.soft((0.4, 0.16, 0.38), (-1.4, 6.05, Z + 0.45), "mustard", 0.06)
    m.put("rug", -1.9, 4.4, 0, Z)
    m.put("coffee_table", -1.95, 4.5, 4, Z)
    mug(m, -2.2, 4.5, Z + 0.42, "red")
    mug(m, -1.75, 4.62, Z + 0.42, "white c")
    pile(m, -1.9, 4.4, Z + 0.42, 3, 9)
    torch(m, -1.65, 4.35, Z + 0.42, 140)
    candle(m, -2.35, 4.35, Z + 0.42, 0.05)
    for x in (-3.3, -2.8):
        m.put("crate_records", x, 2.0, 0, Z)
        m.put("crate_records", x, 2.0, 0, Z + 0.31)
    m.put("turntable", -3.05, 2.0, 180, Z + 0.62)
    m.put("speaker", -3.45, 1.1, 90, Z)
    m.put("speaker", -3.45, 2.9, 90, Z)
    m.put("tv", -2.0, 2.0, 180, Z + 0.31)
    m.put("crate", -2.0, 2.0, 0, Z)
    against(m, "w", -3.7, 4.4, "bookcase_1", Z)
    against(m, "w", -3.7, 5.35, "bookcase_3", Z)
    m.put("plant_tall", -1.1, 0.8, 0, Z)
    m.put("plant_small", 0.4, 0.62, 0, Z + 0.0)
    m.put("bicycle", 3.4, 4.9, 90, Z)
    m.put("guitar_dark", 1.2, 0.8, 160, Z)
    m.put("table", 1.6, 3.6, 90, Z)
    m.put("chair", 2.35, 3.4, 90 + 180, Z)
    m.put("chair_teal", 0.85, 3.9, -70, Z)
    plate(m, 1.6, 3.4, Z + 0.74, "pie")
    bottle(m, 1.75, 3.7, Z + 0.74, "whisky")
    papers(m, 1.55, 3.95, Z + 0.74, 6, 21, 0.1)
    m.put("phone", 1.7, 4.0, -90, Z + 0.74)
    m.put("curtain_home", -2.55, 0.42, 180, Z + 0.55)
    m.put("curtain_home", 2.55, 0.42, 180, Z + 0.55)
    shoes(m, 2.1, 6.2, Z, "red", 20)
    shoes(m, 1.75, 6.3, Z, "dark", -5, kind="boot")
    for i, (t, a, w, q) in enumerate(
        ((3.0, 1.5, 0.5, 0.4), (3.7, 1.62, 0.34, 0.44), (4.35, 1.45, 0.6, 0.45), (3.4, 2.05, 0.3, 0.24))
    ):
        picture(m, "e", 3.69, t - 0.8, z + a, w, q, scene=i)
    for i, t in enumerate((1.6, 2.4)):
        picture(m, "w", -3.69, t, z + 1.55, 0.5, 0.42, "brass", scene=i + 2)
    storm_box(m, -0.3, 5.5, Z, 30)
    leak(m, 0.9, 5.4, Z, 2.72)
    m.lamp(-1.6, 4.2, z + h, (1, 0.64, 0.34), 34, 6, fixture="light_globe")
    against(m, "n", 8.7, -0.55, "kitchen_sink", Z)
    against(m, "n", 8.7, 0.75, "stove", Z)
    against(m, "e", 1.2, 7.4, "fridge_mint", Z)
    m.put("trash_bag", 0.95, 6.9, 0, Z)
    m.lamp(-0.1, 7.5, z + h, (1, 0.80, 0.55), 18, 4, fixture="light_bulb")
    picture(m, "w", -1.47, 7.0, z + 1.6, 0.2, 0.26, scene=1)
    against(m, "n", 8.7, -2.7, "bathtub", Z)
    against(m, "w", -3.7, 7.2, "toilet_up", Z)
    against(m, "s", 6.72, -2.35, "basin", Z)
    m.put("mat_pink", -2.6, 7.75, 0, Z)
    clothes(m, -2.0, 7.1, Z, 11, 2, 0.08)
    for k in range(3):
        m.cyl(0.055, 0.1, (-3.5, 6.8 + k * 0.0, Z + k * 0.102), "white a", sides=12)
    m.put("bed_wide_slept", -2.2, 11.5, 0, Z)
    m.put("nightstand_pale", -1.05, 12.4, 0, Z)
    m.put("light_bedside_lit", -1.05, 12.42, 0, Z + 0.57, when="LampsOn")
    m.put("light_bedside_out", -1.05, 12.42, 0, Z + 0.57, when="LampsOff")
    mug(m, -1.2, 12.3, Z + 0.57)
    m.put("dresser_open", -0.2, 9.1, 180, Z)
    m.put("rack", 0.7, 11.9, 90, Z)
    clothes(m, -1.0, 10.0, Z, 14, 5, 0.3)
    for i in range(3):
        picture(m, "n", 12.69, -2.9 + i * 0.7, z + 1.75, 0.5, 0.5, "black", scene=i)
    pile(m, -3.4, 10.2, Z, 14, 31, 0.31, 0.31, (0.004, 0.006))
    shoes(m, -1.0, 11.0, Z, "white a", 30)
    m.lamp(-1.05, 12.3, Z + 1.0, (1, 0.58, 0.28), 14, 4)
    m.put("guitar", 0.85, 9.2, 200, Z)
    for k, c in enumerate(("brass",)):
        m.box((0.06, 0.16, 0.07), (1.4, 7.3 + k * 0.18, z + 1.6), c)
    m.box((0.05, 0.8, 0.05), (1.36, 7.6, z + 1.65), "wood dark")
    for k, c in enumerate(("yellow", "denim", "maroon")):
        m.add(
            [
                (1.42, 7.3 + k * 0.2, z + 1.62),
                (1.5, 7.24 + k * 0.2, z + 0.75),
                (1.42, 7.42 + k * 0.2, z + 0.75),
            ],
            [(0, 1, 2), (2, 1, 0)],
            c,
        )


# ------------------------------------------------ Ledger Wash
def laundry(m):
    base(
        m, 8, 13, 10.6, "tan", 2, (-2.7, -0.9, 0.9, 2.7), 11, "turquoise", "stone", ply={(1, 3)}, ac={(0, 0)}
    )
    front(m, 8, [(-3.55, 0.85), (2.35, 3.55)], 1.6, "turquoise", "door_shop_teal", 0)
    room(
        m,
        -3.7,
        3.7,
        0.3,
        9.4,
        0,
        3.0,
        "sky blue",
        ("vct", "vct pale", "vct pale b"),
        "white a",
        ("tile white", 1.25),
        None,
        holes={
            "s": [(-3.55, 0.85, 0.5, 2.62), (2.35, 3.55, 0.5, 2.62), (1.07, 2.13, 0, 2.42)],
            "n": [gap(2.7, "door_steel")],
        },
        tiles=True,
        size=0.45,
        rail="turquoise",
    )
    wall_x(m, 9.46, -3.7, 3.7, [(2.7, "door_steel", 60, True)])
    for i in range(8):
        m.put("washer_open" if i in (2, 5) else "washer", -3.32, 2.2 + i * 0.72, 90)
    for i in range(7):
        m.put("dryers_open" if i in (1, 4) else "dryers", 3.28, 3.2 + i * 0.8, -90)
    m.box((0.5, 5.9, 0.04), (-3.42, 4.7, 1.02), "white a")
    for k in range(4):
        m.soft(
            (0.28, 0.34, 0.16),
            (-3.4, 2.5 + k * 1.5, 1.06),
            ("sheet", "strawberry", "yellow", "denim")[k],
            0.05,
        )
    bottle(m, -3.35, 3.3, 1.06, "orange", 0.3, 0.06)
    bottle(m, -3.4, 6.2, 1.06, "sky blue", 0.28, 0.06)
    for y in (3.9, 6.6):
        m.put("table_long", 0, y, 90)
    for k, (y, c) in enumerate(
        ((3.1, "sheet"), (3.5, "denim"), (4.4, "strawberry"), (6.1, "sheet"), (7.2, "mustard"))
    ):
        for j in range(6 - k % 3):
            m.soft(
                (0.36, 0.28, 0.035),
                (0.05 + 0.02 * (j % 2), y, 0.8 + j * 0.036),
                c if j % 3 else "white a",
                0.012,
            )
    clothes(m, -0.15, 5.0 - 0.2, 0.8, 21, 3, 0.12)
    for k in range(4):
        m.soft((0.09, 0.26, 0.03), (-0.25 + k * 0.07, 6.75, 0.8), ("red", "cream", "navy", "lemon")[k], 0.012)

    def cart(x, y, t, full):
        with m.turned((0, 0, t), (x, y, 0)):
            m.solid(-0.3, 0.3, -0.4, 0.4, 0, 0.8)
            for a in (-0.27, 0, 0.27):
                for b in (-0.37, 0, 0.37):
                    if a or b:
                        m.tube([(a, b, 0.28), (a * 1.12, b * 1.12, 0.8)], 0.01, "chrome", 5)
            for a, b, z in ((0.27, 0.37, 0.28), (0.285, 0.39, 0.5), (0.3, 0.415, 0.8)):
                m.tube([(-a, -b, z), (a, -b, z), (a, b, z), (-a, b, z), (-a, -b, z)], 0.01, "chrome", 5)
            m.box((0.52, 0.72, 0.01), (0, 0, 0.28), "chrome")
            for a in (-0.24, 0.24):
                for b in (-0.32, 0.32):
                    m.ball(0.04, (a, b, 0.04), "dark", 1, 8)
            for a in (-0.24, 0.24):
                for b in (-0.32, 0.32):
                    m.tube([(a, b, 0.04), (a, b, 0.28)], 0.01, "chrome", 5)
            m.tube(
                [(-0.24, 0.32, 0.28), (-0.24, 0.32, 1.7), (0.24, 0.32, 1.7), (0.24, 0.32, 0.28)],
                0.012,
                "chrome",
                6,
            )
            if full:
                clothes(m, 0, 0, 0.3, 5, 4, 0.1)
                clothes(m, 0, 0, 0.42, 8, 3, 0.1)

    cart(-1.6, 3.2, 20, True)
    cart(1.6, 7.4, -12, False)
    cart(-1.7, 7.9, 80, True)
    for i in range(4):
        m.put(
            "plastic_chair" if i != 2 else "plastic_chair_blue", -3.0 + i * 0.62, 1.05, 180 if i != 3 else 160
        )
    m.put("plastic_chair", 0.3, 1.1, 150)
    m.put("magazine_rack", 2.95, 1.0, 180)
    pile(m, -1.1, 1.0, 0.46, 3, 3)
    m.put("tv", 0.2, 9.1, 0, 2.05)
    m.box((0.6, 0.5, 0.04), (0.2, 9.15, 2.0), "steel")
    m.put("vending_soap", -3.1, 8.98)
    m.put("vending", -2.1, 8.98)
    m.put("change_machine", -1.25, 9.39, 0, 1.0)
    m.put("bin_room", 1.8, 9.1)
    m.put("clock", 1.4, 9.38, 0, 2.3)
    # The board of the socks that nobody claimed.
    m.box((1.5, 0.025, 1.0), (0.3 + 0.45, 9.385, 1.0 - 0.1), "wood pale")
    m.quad(0.05, 1.45, 0.95, 1.85, 9.37, "skin paper")
    m.text("LOST SOCKS", (0.75, 9.365, 1.7), 0.1, "red", "round", 0.003)
    pick = C(4)
    for k in range(14):
        x, z = 0.15 + (k % 7) * 0.195, 1.62 - (k // 7) * 0.33
        c = pick.choice(("red", "cream", "navy", "lemon", "strawberry", "pistachio", "orange"))
        m.prism(
            [
                (x - 0.035, z - 0.22),
                (x + 0.06, z - 0.26),
                (x + 0.09, z - 0.2),
                (x + 0.035, z - 0.15),
                (x + 0.035, z),
                (x - 0.035, z),
            ],
            9.35,
            9.362,
            c,
        )
        m.quad(x - 0.035, x + 0.035, z - 0.03, z, 9.348, "white a")
        m.ball(0.008, (x, 9.345, z - 0.01), "yellow", 1, 6)
    bill(m, "w", -3.69, 8.2, 1.7, 0.7, 0.55, "yellow", "NO DYEING\nDO NOT\nOVERLOAD", "dark")
    bill(m, "e", 3.69, 1.9, 1.5, 0.55, 0.75, "paper", "OPEN\n7 DAYS\n6AM-11PM", "navy")
    bill(m, "n", 9.4, -0.35, 1.9, 0.5, 0.35, "paper", "LAST WASH 9:30 PM", "dark")
    papers(m, 0.4, 2.2, 0.025, 3, 8, 0.3)
    for x, y in ((0, 3.0), (0, 6.8)):
        m.lamp(x, y, 3.0, (0.80, 0.94, 1.0), 46, 7.5, fixture="light_tube")
    # Behind: the boiler, and the bed of somebody who waited for the storm to pass.
    room(
        m,
        -3.7,
        3.7,
        9.52,
        12.7,
        0,
        3.0,
        "white b",
        ("plain", "concrete"),
        "white b",
        None,
        "dark stone",
        holes={"s": [gap(2.7, "door_steel")]},
    )
    m.put("water_heater", -3.35, 12.3)
    m.put("water_heater", -2.65, 12.3)
    against(m, "n", 12.7, -1.3, "deep_sink")
    against(m, "n", 12.7, 0.1, "metal_shelf_f")
    against(m, "n", 12.7, 1.2, "metal_shelf_e")
    m.put("mop", 2.1, 12.3)
    m.put("cot", -1.9, 10.2, 90)
    m.put("cooler_box", -0.5, 10.1, 20)
    torch(m, -0.9, 9.75, 0, 40)
    shoes(m, -1.4, 10.9, 0, "olive", 60)
    candle(m, -0.7, 10.5, 0, 0.04)
    m.put("electric_box", 3.69, 11.4, -90, 1.2)
    m.put("pipes", -3.6, 10.0, 90)
    m.put("trash_bag", 3.3, 12.3)
    m.put("trash_bag_white", 2.8, 12.4)
    m.put("suitcase_teal", -2.9, 9.85, 15)
    m.lamp(-0.3, 11.2, 3.0, (1, 0.8, 0.5), 22, 5.5, fixture="light_bulb")
    m.put("folding_chair", 0.8, 10.4, 60)
    papers(m, 0.8, 10.4, 0.47, 2, 6, 0.05)


# ------------------------------------------------ PAWN
def pawn(m):
    base(m, 8, 13, 7, "brown", 1, (-2.6, 0, 2.6), 21, "stone", "stone")
    front(m, 8, [(-3.55, -0.95), (-0.75, 0.55), (1.95, 3.55)], 1.2, "navy", "door_shop_navy", 0)
    m.shutter(-3.5, -0.95, 0.5, 2.62, 0.02)
    m.shutter(1.95, 3.5, 0.5, 2.62, 0.02)
    m.text("CLOSED\nDUE TO STORM", (-2.2, -0.025, 1.2), 0.75, "orange", "stencil", 0.01, slant=0.05)
    for s in range(7):
        m.box((0.018, 0.02, 2.1), (-0.7 + s * 0.2, 0.26, 0.52), "iron")
    room(
        m,
        -3.7,
        3.7,
        0.3,
        8.4,
        0,
        3.0,
        "sage",
        ("plain", "carpet"),
        "white a",
        ("wood dark", 1.05),
        "wood dark",
        holes={"s": [(-0.75, 0.55, 0.5, 2.62), (0.67, 1.73, 0, 2.42)], "n": [gap(-2.7, "door_steel")]},
        tiles=True,
    )
    wall_x(m, 8.46, -3.7, 3.7, [(-2.7, "door_steel", 0)])
    m.box((1.4, 0.5, 0.05), (-0.1, 0.6, 0.45), "velvet")
    m.put("guitar_dark", -0.35, 0.62, 0, 0.5)
    m.soft((0.4, 0.3, 0.32), (0.25, 0.62, 0.5), "dark", 0.02)
    m.cyl(0.09, 0.1, (0.25, 0.42, 0.66), "chrome", axis="y", sides=14)
    for i, x in enumerate((-2.85, -1.2, 0.45)):
        m.put("glass_case" if i % 2 else "glass_case_b", x, 5.6)
    m.put("glass_case", 2.9, 3.4, -90)
    m.put("glass_case_b", 2.9, 1.75, -90)
    m.put("register", 0.9, 5.65, 0, 1.0)
    m.put("bar_stool", 0.3, 6.4)
    m.put("bar_stool", -1.9, 6.5)
    for i, k in enumerate(
        (
            "guitar_hung",
            "guitar_hung_electric",
            "guitar_hung_white",
            "guitar_hung",
            "guitar_hung_electric",
            "guitar_hung",
        )
    ):
        m.put(k, -3.6, 1.6 + i * 0.55, 90, 1.3)
    for i in range(3):
        m.put("amp", -3.5, 1.7 + i * 0.7, 90)
    m.put("bicycle", -2.4, 4.3, 82)
    m.put("speaker_tall", -3.4, 4.6, 90)
    m.box((0.5, 3.6, 0.04), (3.45, 6.6, 1.0), "wood")
    m.box((0.5, 3.6, 0.04), (3.45, 6.6, 1.75), "wood")
    m.solid(3.2, 3.7, 4.8, 8.4, 0, 2.2)
    for i in range(4):
        m.put(("tv", "tv_big", "tv", "microwave")[i], 3.42, 5.2 + i * 0.88, -90, 1.04)
        m.put(("computer", "tv", "turntable", "tv_flat")[i], 3.42, 5.2 + i * 0.88, -90, 1.79)
        m.put(("amp", "speaker_small", "suitcase", "amp")[i], 3.42, 5.2 + i * 0.85, -90)
    with m.turned((0, 0, 0), (0, 8.36, 2.3)):  # a fish that somebody was proud of
        m.ball(0.2, (0, -0.1, 0), "teal", 0.8, 14)
        m.cyl(0.15, 0.8, (0.1, -0.1, 0), "teal", 0.03, axis="x", sides=14)
        m.tube([(-0.15, -0.1, 0), (-0.75, -0.1, 0.06)], 0.015, "gunmetal", 6)
        m.add(
            [(0.9, -0.1, 0), (1.15, -0.1, 0.25), (1.05, -0.1, 0), (1.15, -0.1, -0.25)],
            [(0, 1, 2, 3), (3, 2, 1, 0)],
            "teal",
        )
        m.add([(-0.1, -0.1, 0.12), (0.35, -0.1, 0.1), (0.1, -0.1, 0.42)], [(0, 1, 2), (2, 1, 0)], "navy")
        m.box((1.6, 0.03, 0.3), (0.1, -0.0, -0.15), "wood dark")
    m.text("WE BUY GOLD - TOOLS - TVS - GUITARS", (0.9, 8.37, 2.78), 0.13, "wood dark", "poster", 0.003)
    m.put("notice_board", 1.2, 8.38, 0, 1.2)
    m.put("clock", 2.4, 8.38, 0, 2.2)
    m.put("clock", 2.85, 8.38, 0, 2.05)
    m.put("clock", 2.6, 8.38, 0, 1.75)
    m.put("office_desk_small", -0.6, 7.95)
    m.put("safe", 0.8, 8.05)
    m.put("phone", -0.9, 7.95, 0, 0.75)
    papers(m, -0.45, 7.9, 0.75, 5, 4, 0.12)
    m.put("filing_cabinet", 1.5, 8.05)
    m.put("office_chair_red", -0.6, 7.2, 160)
    m.put("rug_round", 0.9, 2.6, 0, 0.02)
    m.put("chair_pale", -1.5, 1.2, 200)
    bill(m, "w", -3.69, 5.6, 1.3, 0.7, 0.6, "yellow", "NO LOADED\nFIREARMS\nIN STORE", "dark")
    for x, y in ((-1.4, 3.0), (1.0, 6.6)):
        m.lamp(x, y, 3.0, (1, 0.86, 0.62), 34, 6.5, fixture="light_tray")
    m.put("plant_dead", 1.9 + 0.4, 0.8)
    room(
        m,
        -3.7,
        3.7,
        8.52,
        12.7,
        0,
        3.0,
        "white b",
        ("plain", "concrete"),
        "white b",
        None,
        "dark stone",
        holes={"s": [gap(-2.7, "door_steel")]},
    )
    for k, x, y, t in (
        ("a", -0.9, 10.0, 90),
        ("c", -0.9, 11.1, 90),
        ("b", 0.9, 10.0, 90),
        ("a", 0.9, 11.1, 90),
    ):
        m.put(f"metal_shelf_{k}", x, y, t)
    for y, k in ((9.2, "b"), (10.3, "c"), (11.4, "a")):
        against(m, "e", 3.7, y, f"metal_shelf_{k}")
    against(m, "n", 12.7, -2.8, "workbench_small")
    m.put("bicycle_red", 2.2, 12.3, 0)
    m.put("suitcase", 2.4, 9.0, 60)
    m.put("cartons_b", 2.5, 11.2, 20)
    m.put("guitar_electric", -3.3, 9.1, 60)
    m.lamp(-2.2, 10.8, 3.0, (0.95, 0.95, 0.85), 30, 6, fixture="light_tube")
    m.lamp(2.0, 10.5, 3.0, (1, 0.75, 0.45), 20, 5, fixture="light_bulb")
    m.put("cooler_shut", -1.7, 8.85)
    leak(m, -2.1, 11.2, 0, 2.98)
    m.put("mop", -3.3, 11.3, 90)


# ------------------------------------------------ Big Lem's
def wings(m):
    w = 7
    m.shell(w, 9, 4, "white b", parapet=0.5)
    for i, f in enumerate("ewn"):
        m.side(f, 7, 9, 3.98, "white", 11 + i)
    m.wall(-3.5, 3.5, 0, 4.4, [(-2.9, 1.1, 1.05, 2.55), (1.75, 2.85, 0, 2.42)], "lemon", 1)
    m.solid(-2.9, 1.1, 0.05, 0.25, 1.05, 2.55)
    for r in range(6):
        for i in range(20):
            if not (1.7 < -3.32 + i * 0.35 < 2.9):
                m.quad(
                    -3.49 + i * 0.35,
                    -3.16 + i * 0.35,
                    r * 0.175 + 0.004,
                    (r + 1) * 0.175 - 0.004,
                    -0.004,
                    "candy red" if r == 5 else "ceramic",
                )
    m.box((4.2, 0.5, 0.06), (-0.9, 0.1, 1.02), "chrome")
    for x in (-2.87, -1.55, -0.22, 1.07):
        m.box((0.06, 0.1, 1.5), (x, 0.12, 1.05), "red")
    m.box((4.0, 0.1, 0.06), (-0.9, 0.12, 2.5), "red")
    m.hang("door_shop_red", 2.3, 0.15, 0, 0.02, -80)
    m.awning(-3.2, 1.4, 3.0, 1.3, 0.35, ("red", "cream"))
    m.box((7.2, 0.5, 0.3), (0, 0.1, 4.2), "red")
    m.soft((4.6, 0.2, 1.2), (-0.6, -0.05, 4.65), "red", 0.05)
    m.text("Big Lem's", (-0.6, -0.17, 4.86), 0.78, "lemon", "comic", 0.05, slant=0.12)
    m.text("WINGS", (2.6, -0.02, 4.6), 0.42, "cream", "poster", 0.05)
    with m.turned((0, 18, 0), (2.55, 0.35, 5.75)):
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
    room(
        m,
        -3.2,
        3.2,
        0.3,
        3.9,
        0,
        3.0,
        "lemon",
        ("tiles", "quarry", "quarry b"),
        "white a",
        ("tile white", 1.1),
        None,
        holes={"s": [(-2.9, 1.1, 1.05, 2.55), (1.75, 2.85, 0, 2.42)], "n": [(-3.2, 3.2, 0, 3)]},
        size=0.4,
        rail="red",
    )
    for i in range(4):
        m.put("stool", -2.4 + i * 0.95, 0.95)
    cup(m, -1.5, 0.25, 1.08)
    plate(m, -0.6, 0.2, 1.08, "fries")
    for k, c in enumerate(("red", "lemon", "orange")):
        bottle(m, 0.4 + k * 0.08, 0.2, 1.08, c, 0.19, 0.028)
    papers(m, 0.75, 0.2, 1.08, 2, 3, 0.03)
    m.put("table_diner", -2.55, 2.4)
    m.put("chair_teal", -2.6, 1.8, 180)
    m.put("chair_teal", -2.0, 2.55, -100)
    cup(m, -2.5, 2.3, 0.74, "lemon")
    plate(m, -2.65, 2.5, 0.74, "fries")
    m.put("bin_kitchen", 2.85, 2.9, -90)
    m.put("till_counter_plain", -1.1, 3.65, 0)
    m.put("till_counter_plain", 0.7, 3.65, 0)
    m.put("register", 0.9, 3.7, 0, 1.0)
    for k in range(4):
        m.cyl(0.05, 0.13, (-1.6 + k * 0.16, 3.55, 1.0), ("white a", "red")[k % 2], 0.065, sides=12)
    m.soft((0.5, 0.4, 0.5), (-0.6, 3.7, 1.0), "steel bright", 0.02)
    m.quad(-0.8, -0.4, 1.1, 1.4, 3.49, "orange")
    m.solid(-3.2, -2.0, 3.3, 3.95, 0, 1.0)
    m.box((1.2, 0.6, 1.0), (-2.6, 3.65, 0), "wood red")
    m.put("plant_small", -2.8, 3.65, 0, 1.0)
    for i in range(5):
        x = -2.5 + i * 1.2
        m.box((1.1, 0.05, 0.7), (x, 3.9, 2.25), "red")
        m.quad(x - 0.5, x + 0.5, 2.3, 2.9, 3.87, "cream")
        m.text(
            ("LEMON PEPPER", "HOT", "MILD", "BBQ", "GARLIC")[i], (x, 3.865, 2.76), 0.1, "red", "poster", 0.002
        )
        m.text(
            ("6 PC 7.99", "10 PC 11.99", "20 PC 22.99", "30 PC 33.99", "50 PC 54.99")[i],
            (x + 0.2, 3.865, 2.39),
            0.085,
            "dark",
            "poster",
            0.002,
        )
        for k in range(3):
            m.ball(
                0.045,
                (x - 0.42 + k * 0.1, 3.86, 2.42 + 0.045 * (k % 2)),
                ("waffle", "lemon", "orange", "red", "chocolate")[i],
                0.7,
                8,
            )
    m.lamp(-0.8, 2.0, 3.0, (1, 0.78, 0.42), 40, 6.5, fixture="light_tray")
    room(
        m,
        -3.2,
        3.2,
        3.9,
        8.7,
        0,
        3.0,
        "tile white",
        ("tiles", "rust", "brown b"),
        "white a",
        None,
        "dark stone",
        holes={"s": [(-3.2, 3.2, 0, 3)]},
        size=0.2,
    )
    m.put("fryer", -2.75, 5.0, 90)
    m.put("fryer", -2.75, 5.85, 90)
    m.put("grill", -2.75, 6.9, 90)
    m.put("hood", -2.75, 5.9, 90, 2.0)
    m.put("table_steel", 0.2, 6.1, 90)
    against(m, "e", 3.2, 5.6, "deep_sink")
    against(m, "n", 8.7, 1.0, "fridge_steel")
    against(m, "n", 8.7, 1.8, "fridge_steel")
    against(m, "n", 8.7, -0.2, "metal_shelf_d")
    against(m, "e", 3.2, 7.3, "metal_shelf_f")
    for k in range(3):
        m.put("crate_lemons", -1.4, 8.4, 3 * k, k * 0.31)
    m.put("crate_lemons", -2.0, 8.4, -6)
    m.put("crate", -2.0, 8.4, 4, 0.31)
    m.put("mop", 2.85, 8.35, -90)
    m.put("trash_bag", 2.8, 4.5)
    m.put("extinguisher", 3.19, 4.3, -90, 1.0)
    for k in range(9):
        m.ball(
            0.045, (0.1 + C(k).uniform(-0.2, 0.25), 5.6 + C(k + 3).uniform(-0.2, 0.3), 0.94), "lemon", 1, 8
        )
    m.box((0.4, 0.3, 0.02), (0.2, 6.3, 0.9), "wood pale")
    m.box((0.2, 0.03, 0.004), (0.2, 6.4, 0.925), "chrome")
    m.cyl(0.16, 0.2, (0.2, 6.7, 0.9), "red", 0.18, sides=18)
    clothes(m, 0, 5.35, 0.9, 6, 1, 0.02, ("white a",))
    bill(m, "n", 8.7, 2.7, 1.3, 0.55, 0.7, "paper", "EMPLOYEES\nMUST WASH\nHANDS", "red")
    m.lamp(0.6, 6.2, 3.0, (0.86, 0.95, 1.0), 40, 6.5, fixture="light_tube")
    m.put("calendar", 3.19, 6.6, -90, 1.4)
    storm_box(m, -0.3, 4.4, 0)


# ------------------------------------------------ Corner 9
def corner(m):
    base(
        m,
        8,
        14,
        10,
        "white",
        2,
        (-2.7, -0.9, 0.9, 2.7),
        31,
        "leaf dark",
        "leaf dark",
        ac={(0, 1), (1, 2)},
        side=-1,
    )
    front(m, 8, [(-3.55, -0.5), (1.0, 3.55)], 0.25, "leaf dark", "door_shop_red", 82)
    m.awning(-3.9, 3.9, 3.05, 1.55, 0.5, ("leaf dark", "cream"))
    street.board(m, -3.9, 3.9, "red", 3.12, 0.62)
    m.text("LEDGER FOOD MART", (-1.2, -0.21, 3.2), 0.42, "cream", "block", 0.03)
    m.text("BEER - WINE - LOTTO", (2.4, -0.21, 3.28), 0.24, "yellow", "poster", 0.02)
    for i, c in enumerate(("orange", "lemon", "strawberry", "pistachio", "orange")):
        x = -3.2 + i * 0.56
        with m.turned((18, 0, 0), (x, -0.62, 0.55)):
            m.box((0.52, 0.62, 0.04), (0, 0, 0), "wood")
            for s in (-1, 1):
                m.box((0.52, 0.03, 0.16), (0, s * 0.3, 0), "wood")
            for s in (-1, 1):
                m.box((0.03, 0.62, 0.16), (s * 0.25, 0, 0), "wood")
            if i != 2:
                for a in range(5):
                    for b in range(6):
                        m.ball(0.055, (-0.18 + a * 0.09 + (b % 2) * 0.03, -0.22 + b * 0.09, 0.1), c, sides=8)
    m.box((2.9, 0.6, 0.5), (-2.1, -0.6, 0), "plywood")
    m.solid(-3.55, -0.65, -0.95, 0, 0, 0.8)
    m.soft((1.2, 0.7, 1.25), (2.6, -0.5, 0), "white a", 0.05)
    m.solid(2.0, 3.2, -0.85, 0, 0, 1.25)
    m.text("ICE", (2.6, -0.87, 0.5), 0.45, "navy", "poster", 0.01)
    for x, t in ((-3.0, "COLD BEER"), (-1.2, "LOTTO"), (1.6, "EBT"), (2.8, "ATM INSIDE")):
        m.quad(x - 0.42, x + 0.42, 2.26, 2.52, 0.03, ("red", "yellow", "sign blue", "leaf")[int(abs(x)) % 4])
        m.text(
            t,
            (x, 0.02, 2.32),
            0.14,
            "white a" if int(abs(x)) % 4 != 1 else "dark",
            "poster",
            0.003,
            wide=0.76,
        )
    with m.turned((0, 0, -90), (-4 - 0.06, 7.5, 0)):
        m.quad(-4.6, 4.6, 3.6, 9.0, -0.004, "poster b")
        m.text("Zuzu Cola", (0, -0.012, 6.2), 1.9, "cream", "script", 0.004, wide=8.2)
        m.text("ICE COLD   SOLD HERE", (0, -0.012, 4.4), 0.62, "yellow", "poster", 0.004)
        m.quad(-4.3, 4.3, 5.35, 5.43, -0.008, "cream")
    room(
        m,
        -3.7,
        3.7,
        0.3,
        10.2,
        0,
        3.0,
        "mustard",
        ("vct", "lino", "lino b"),
        "white a",
        None,
        "dark",
        holes={
            "s": [(-3.55, -0.5, 0.5, 2.62), (1.0, 3.55, 0.5, 2.62), (-0.28, 0.78, 0, 2.42)],
            "n": [gap(3.1, "door_steel")],
        },
        tiles=True,
        size=0.4,
    )
    wall_x(m, 10.26, -3.7, 3.7, [(3.1, "door_steel", 0)])
    for i, y in enumerate((2.6, 4.5, 6.4)):
        m.put(("gondola_tins", "gondola_home", "gondola_snacks")[i], -3.32, y, 90)
        m.put(("gondola_snacks", "gondola_sweets", "gondola_tins")[i], -1.1, y + 0.4, 90)
    m.put("gondola_sweets", 1.1, 6.6, 90)
    m.put("gondola_short", 1.1, 8.2 - 0.05, 90)
    m.put("till_counter", 2.2, 3.2, -90)
    m.put("register", 2.25, 2.6, -90, 1.0)
    m.put("cigarette_wall", 3.6, 3.2, -90, 1.15)
    m.box((0.4, 2.2, 1.0), (3.45, 3.2, 0), "wood dark")
    m.solid(3.25, 3.7, 2.1, 4.3, 0, 1.0)
    m.put("bar_stool", 2.85, 3.3)
    m.put("phone_beige", 3.45, 4.1, -90, 1.0)
    mug(m, 2.3, 3.6, 1.0, "navy")
    papers(m, 2.2, 4.0, 1.0, 2, 4, 0.03, ("newsprint",))
    m.put("atm", 3.35, 1.0 + 0.15, -90)
    m.put("magazine_rack", 1.9, 0.75, 180)
    pile(m, 0.95 + 0.2, 1.15, 0.0, 16, 6, 0.3, 0.38, (0.012, 0.02), ("newsprint", "newsprint", "paper"))
    cat(m, -2.0, 0.68, 0.5, 160)
    m.box((3.0, 0.7, 0.05), (-2.0, 0.66, 0.45), "wood")
    for k, x in (("limes", -3.2), ("apples", -0.85)):
        m.put("crate_" + k, x, 0.68, 0, 0.5)
    m.put("drinks_cooler_wide", -2.55, 9.82)
    m.put("drinks_cooler_wide", -0.35, 9.82)
    m.put("drinks_cooler_one", 1.12, 9.82)
    against(m, "e", 3.7, 6.3, "coffee_station")
    against(m, "e", 3.7, 8.2, "metal_shelf_d")
    m.put("bin_room", 3.4, 5.2)
    m.put("crate_oranges", -2.2, 1.6, 20)
    m.put("cartons_c", -2.3, 8.5, 90)
    m.put("mat", 0.25, 1.1, 0, 0.02)
    # What sold out first.
    m.put("cooler_shut", 1.3, 5.2, 80)
    m.text("SORRY - NO WATER, NO BREAD, NO BATTERIES", (-1.6, 10.18, 2.45), 0.13, "red", "poster", 0.003)
    bill(m, "w", -3.69, 8.4, 1.4, 0.6, 0.8, "sign green", "PLAY\nHERE\nMUST BE 18", "yellow", "poster", -1)
    bill(m, "e", 3.69, 5.0, 1.5, 0.5, 0.65, "paper", "LOST CAT\nGRAY TABBY\nREWARD\n555-0117", "dark")
    m.put("fan", -1.0, 5.4, 0, 3.0)
    for x, y in ((-0.8, 3.0), (-0.8, 7.4)):
        m.lamp(x, y, 3.0, (0.93, 0.98, 0.88), 44, 7.5, fixture="light_tube")
    leak(m, 0.2, 8.6, 0.02, 2.97)
    room(
        m,
        -3.7,
        3.7,
        10.32,
        13.7,
        0,
        3.0,
        "white b",
        ("plain", "concrete"),
        "white b",
        None,
        "dark stone",
        holes={"s": [gap(3.1, "door_steel")], "w": []},
    )
    for x, k in ((-3.1, "a"), (-2.0, "d"), (-0.9, "c")):
        against(m, "n", 13.7, x, f"metal_shelf_{k}")
    m.put("cartons_a", -3.1, 11.2, 90)
    m.put("cartons_b", -2.0, 11.0, 5)
    m.put("office_desk_small", 0.6, 13.3)
    m.put("computer", 0.45, 13.3, 0, 0.75)
    m.put("office_chair", 0.6, 12.4, 170)
    papers(m, 0.95, 13.2, 0.75, 6, 11, 0.08)
    m.put("safe", 1.6, 13.35)
    m.put("calendar", 0.9, 13.69, 0, 1.5)
    picture(m, "n", 13.69, 0.3, 1.75, 0.3, 0.24, scene=1)
    picture(m, "n", 13.69, -0.1, 1.65, 0.2, 0.26, scene=5)
    m.put("mop", 3.35, 12.6, -90)
    m.put("plastic_chair", -0.6, 10.75, 180)
    m.put("microwave", 1.6, 13.4, 0, 0.87)
    m.lamp(-0.3, 12.0, 3.0, (1, 0.85, 0.6), 26, 6, fixture="light_bulb")
    bottle(m, 1.2, 13.4, 0.75, "bottle green")
    for k in range(4):
        m.put("crate", 2.6, 13.4, 5 * k, 0.31 * k)


# ------------------------------------------------ Velvet Cutoff
def club(m, outside):
    """`outside`: the front that the street sees, drawn apart."""
    outside(m)
    H = 4.3
    m.solid(-8, -2.4, 0, 0.3, 0, 7.6)
    m.solid(2.4, 8, 0, 0.3, 0, 7.6)
    slab(m, -7.7, 7.7, 0.3, 17.7, H, H + 0.3)
    room(
        m,
        -2.4,
        2.4,
        0.3,
        3.0,
        0,
        3.7,
        "velvet",
        ("plain", "burgundy"),
        "black",
        ("black", 1.0),
        "brass",
        holes={
            "s": [(-2.4, 2.4, 0, 3.7)],
            "n": [gap(-0.58, "door_velvet"), gap(0.58, "door_velvet")],
            "w": [(0.95, 2.35, 1.05, 2.3)],
            "e": [gap(1.6, "door_black")],
        },
        sockets=False,
        rail="brass",
    )
    wall_x(m, 3.06, -7.7, 7.7, [(-0.58, "door_velvet", 0), (0.58, "door_velvet", -70)], H)
    for _ in ():
        m.partition
    with m.turned((0, 0, 90), (-2.46, 0, 0)):
        m.partition(0.3, 3.0, [(0.95, 2.35, 1.05, 2.3)], 3.7)
    m.solid(-2.6, -2.3, 0.95, 2.35, 1.05, 1.1)
    m.box((0.5, 1.5, 0.05), (-2.46, 1.65, 1.03), "brass")
    wall_y(m, 2.46, 0.3, 3.0, [(1.6, "door_black", 0)], 3.7)
    m.put("rug", 0, 1.7, 90, 0.02)
    for s in (-1, 1):
        m.put("light_sconce_lit", s * 1.5, 2.98, 0, 2.0, when="LampsOn")
    for s in (-1, 1):
        m.put("light_sconce_out", s * 1.5, 2.98, 0, 2.0, when="LampsOff")
    m.lamp(0, 1.6, 3.65, (1, 0.24, 0.20), 30, 5.5)
    bill(m, "n", 3.0, 1.75, 1.15, 0.5, 0.7, "black", "COVER $10\nID REQUIRED\nNO RE-ENTRY", "brass")
    m.put("plant_tall", -1.9, 0.75)
    # The cloakroom; across the hall, the cash office.
    room(
        m,
        -7.7,
        -2.52,
        0.3,
        3.0,
        0,
        3.0,
        "plum c",
        ("boards", "wood dark", "wood dark"),
        "black",
        None,
        "black",
        holes={"e": [(0.95, 2.35, 1.05, 2.3)], "n": [gap(-6.6, "door_black")]},
    )
    m.put("rack_coats", -4.6, 1.2)
    m.put("rack_coats", -4.6, 2.2)
    m.put("rack", -6.4, 1.2)
    m.put("bar_stool", -3.0, 1.7)
    for k in ():
        m.box((0.05, 0.2, 0.14), (-2.75, 1.1 + k * 0.16, 1.4 + 0.0), "brass")
    m.put("cartons_c", -7.2, 2.4, 90)
    m.lamp(-4.4, 1.7, 3.0, (1, 0.6, 0.3), 16, 4.5, fixture="light_bulb")
    m.box((0.9, 0.3, 0.3), (-3.4, 2.8, 0), "wood dark")
    for k, c in enumerate(("maroon", "dark")):
        m.soft((0.3, 0.22, 0.18), (-3.6 + k * 0.4, 2.8, 0.3), c, 0.05)
    m.tube([(-3.2, 0.7, 0), (-3.2, 0.7, 0.9)], 0.02, "black")
    clothes(m, -5.6, 2.6, 0, 7, 2, 0.1)
    room(
        m,
        2.52,
        7.7,
        0.3,
        3.0,
        0,
        3.0,
        "plum c",
        ("plain", "burgundy"),
        "black",
        None,
        "black",
        holes={"w": [gap(1.6, "door_black")]},
    )
    m.put("office_desk", 5.6, 2.55)
    m.put("computer", 5.3, 2.6, 0, 0.75)
    m.put("office_chair_red", 5.5, 1.75, 190)
    m.put("safe", 7.35, 2.5, -90)
    m.put("filing_cabinet", 7.35, 1.6, -90)
    papers(m, 5.95, 2.5, 0.75, 5, 2, 0.1)
    mug(m, 5.8, 2.7, 0.75, "black")
    for i in range(2):
        picture(m, "n", 2.99, 4.0 + i * 0.5, 1.7, 0.38, 0.48, "brass", scene=1)
    m.put("sofa_leather", 4.2, 0.85, 180)
    m.lamp(5.4, 1.6, 3.0, (1, 0.7, 0.4), 18, 4.5, fixture="light_globe")
    m.put("clock", 6.6, 2.98, 0, 2.0)
    # The great room, which has its own file.
    import club as great

    great.great_room(m)
    wall_x(m, 12.66, -7.7, 7.7, [(-5.6, "door_black", 0), (5.6, "door_black", 75)], H)
    # Behind: where they get ready.
    room(
        m,
        -7.7,
        1.2,
        12.72,
        17.7,
        0,
        3.0,
        "tile pink",
        ("plain", "carpet"),
        "white a",
        None,
        "white a",
        holes={"s": [gap(-5.6, "door_black")], "e": [gap(14.6, "door_black")]},
        size=0.5,
    )
    wall_y(m, 1.26, 12.72, 17.7, [(14.6, "door_black", 0)], 3.0)
    slab(m, -7.7, 7.7, 12.7, 17.7, 3.0, 3.1)
    for i in range(4):
        m.put("dressing_table_lit", -6.4 + i * 1.75, 17.42, when="LampsOn")
        m.put("dressing_table_out", -6.4 + i * 1.75, 17.42, when="LampsOff")
        m.put(("chair_teal", "stool", "chair", "office_chair_red")[i], -6.4 + i * 1.75, 16.7, 180 + 20 * i)
        if i != 3:
            m.put(("wig_orange", "wig_blue", "wig_pink", "wig_orange")[i], -6.85 + i * 1.75, 17.4, 0, 0.78)
    m.put("rack_shiny", -6.9, 14.6, 90)
    m.put("rack_shiny_b", -6.0, 15.0, 80)
    m.put("sofa", -2.6, 13.25, 180)
    clothes(m, -2.3, 13.2, 0.44, 4, 3, 0.15, ("strawberry", "lilac", "black"))
    m.put("coffee_table", -2.6, 14.3)
    mug(m, -2.9, 14.25, 0.42, "strawberry")
    m.soft((0.36, 0.36, 0.05), (-2.5, 14.35, 0.42), "card", 0.01)
    pile(m, -2.2, 14.3, 0.42, 3, 4)
    for x, y, c, t in (
        (-5.2, 14.0, "red", 20),
        (-4.7, 14.3, "brass", 70),
        (-3.9, 16.2, "black", -30),
        (-1.0, 16.1, "lilac", 5),
    ):
        shoes(m, x, y, 0, c, t)
    m.put("rug_round", -3.6, 15.3, 0, 0.02)
    against(m, "s", 12.72, -0.2, "fridge")
    m.put("notice_board", 1.18, 16.4, -90, 1.2)
    bill(m, "w", -7.69, 16.4, 1.2, 0.5, 0.75, "lemon", "HOUSE\nRULES\nCHECK IN\nBY 8 PM", "dark")
    m.put("suitcase_open_red", -4.6, 13.4, 160)
    m.put("table_small", 0.5, 13.6, 90)
    m.box((0.36, 0.16, 0.24), (0.5, 13.6, 0.74), "black")
    m.cyl(0.03, 0.1, (0.36, 13.6, 0.98 - 0.02), "chrome", sides=10)
    clothes(m, 0.5, 13.95, 0.74, 6, 2, 0.05, ("turquoise", "brass"))
    m.lamp(-3.4, 15.8, 3.0, (1, 0.72, 0.56), 44, 7.5, fixture="light_tray")
    room(
        m,
        1.32,
        7.7,
        12.72,
        17.7,
        0,
        3.0,
        "white b",
        ("plain", "concrete"),
        "white b",
        None,
        "dark stone",
        holes={"s": [gap(5.6, "door_black")], "w": [gap(14.6, "door_black")]},
    )
    for x, k in ((2.2, "f"), (3.3, "a"), (4.4, "b")):
        against(m, "n", 17.7, x, f"metal_shelf_{k}")
    for k in range(6):
        m.put("crate", 6.2 + (k % 2) * 0.56, 17.4, 4 * k, (k // 2) * 0.31)
    for k in range(3):
        m.cyl(0.2, 0.6, (7.3, 13.4 + k * 0.45, 0), "steel bright", sides=18)
    m.solid(7.1, 7.5, 13.2, 14.5, 0, 0.6)
    m.put("speaker_tall", 7.3, 15.6, -90)
    m.put("table_long", 3.4, 15.2)
    m.box((0.8, 0.5, 0.12), (3.2, 15.2, 0.8), "black")
    for k in range(4):
        m.cyl(0.09, 0.22, (2.6 + k * 0.3, 13.1, 0), "black", 0.11, sides=14)
    m.put("cartons_a", 2.3, 13.6 + 0.1, 90)
    m.lamp(4.4, 15.0, 3.0, (0.95, 0.95, 0.85), 34, 6.5, fixture="light_tube")
    m.put("trash_bag", 6.8, 12.98 + 0.1)
    m.put("electric_box", 7.69, 16.6, -90, 1.2)


# ------------------------------------------------ Dot's
def diner(m):
    w, d = 14.6, 12
    pts = street.rounded(w, d, 1.6)
    band, away = street.band, lambda a, b: [(a, b)] if min(a[1], b[1]) > 8.8 else []
    for z0, z1, out, c in (
        (0, 0.25, 0.06, "black"),
        (0.25, 0.5, 0, "chrome"),
        (0.5, 0.62, 0.03, "red"),
        (0.62, 0.86, 0, "chrome"),
        (0.86, 1.0, 0.05, "red"),
    ):
        band(m, pts, z0, z1, out, c, street.diner_gap)
    for z0, z1, out, c in (
        (2.55, 2.75, 0.02, "chrome"),
        (2.75, 2.95, 0.06, "red"),
        (2.95, 3.3, 0.02, "chrome"),
        (3.3, 3.45, 0.10, "red"),
        (3.45, 3.75, 0.05, "cream"),
    ):
        band(m, pts, z0, z1, out, c)
    band(m, pts, 1.0, 2.55, 0, "chrome", away)
    for z in (1.4, 1.8, 2.2):
        band(m, pts, z, z + 0.02, 0.012, "dark", away)
    for i, p in enumerate(pts):
        if i % 2 == 0:
            m.box((0.1, 0.1, 1.6), (p[0], p[1], 0.97), "chrome")
    for x in (-5.4, -4.0, -2.6, -1.2, 0.1, 1.35, 2.75, 4.1, 5.5):
        m.box((0.09, 0.1, 1.6), (x, 0.05, 0.97), "chrome")
    for y in (3, 4.6, 6.2, 7.8, 9.2):
        for s in (-1, 1):
            m.box((0.1, 0.09, 1.6), (s * (w / 2 - 0.05), y, 0.97), "chrome")
    m.box((w - 0.3, d - 0.3, 0.12), (0, d / 2, 3.3), "cream")
    m.box((w - 1, d - 1, 0.3), (0, d / 2, 3.75), "roof membrane")
    m.flat_roof(-w / 2 + 0.55, w / 2 - 0.55, 0.55, d - 0.55, 4.053, "membrane", 5, False)
    m.lit_ceiling(-7.1, 7.1, 0.2, 11.8, 3.296)
    band(m, pts, 3.75, 4.1, -0.4, "chrome")
    # What nobody walks through: the walls, the opening of the door left out.
    m.solid(-7.3, 1.42, -0.05, 0.2, 0, 3.4)
    m.solid(2.68, 7.3, -0.05, 0.2, 0, 3.4)
    m.solid(1.42, 2.68, -0.05, 0.2, 2.5, 3.4)
    m.solid(-7.3, -7.1, 0, 12, 0, 3.4)
    m.solid(7.1, 7.3, 0, 12, 0, 3.4)
    m.solid(-7.3, 7.3, 11.8, 12, 0, 3.4)
    slab(m, -7.1, 7.1, 0.2, 11.8, 3.3, 3.8)
    floor(m, -7.1, 7.1, 0.2, 9.0, 0.035, "checks", "cream", "tile black", 0.59)
    hatch = (-4.6, -2.2, 1.1, 1.95)
    with m.turned((0, 0, 0), (0, 9.06, 0)):
        m.partition(-7.1, 7.1, [hatch, gap(2.1, "door_swing"), gap(4.3, "door_in")], 3.3)
        m.hang("door_swing", 2.1, 0, 0, 0.035, 0)
        m.hang("door_in", 4.3, 0, 0, 0.035, 0)
    for p, q, r, t in cut(-7.1, 7.1, 0, 3.3, [hatch, gap(2.1, "door_swing"), gap(4.3, "door_in")]):
        m.pane("n", 8.99, p, q, r, t, "cream")
    for p, q, r, t in cut(-7.1, 7.1, 0, 1.0, [gap(2.1, "door_swing"), gap(4.3, "door_in")]):
        m.box((q - p, 0.03, 1.0), ((p + q) / 2, 8.975, 0), "red")
    m.box((2.6, 0.4, 0.05), (-3.4, 8.95, 1.07), "chrome")
    m.text("RESTROOMS", (4.3, 8.97, 2.2), 0.13, "navy", "poster", 0.004)
    m.solid(-6.05, 2.85, 5.85, 6.72, 0, 1.1)
    m.box((8.6, 0.7, 1.0), (-1.6, 6.3, 0.03), "red")
    m.box((8.7, 0.06, 0.16), (-1.6, 5.93, 0.3), "chrome")
    m.box((8.7, 0.06, 0.16), (-1.6, 5.93, 0.6), "chrome")
    m.soft((8.9, 0.9, 0.07), (-1.6, 6.25, 1.03), "cream", 0.02)
    m.box((8.92, 0.05, 0.09), (-1.6, 5.79, 1.02), "chrome")
    for i in range(9):
        x = -5.4 + i * 0.95
        if i in (3, 6, 7):
            m.put("stool", x, 5.35 + (0.1 if i == 7 else 0), 0, 0.035)
        else:
            m.cyl(0.2, 0.1, (x, 6.2, 1.1), "red")
            m.cyl(0.04, 0.6, (x, 6.2, 1.2), "chrome")
            m.cyl(0.18, 0.03, (x, 6.2, 1.78), "chrome")
    plate(m, 0.3, 6.0, 1.1, "pie")
    mug(m, 0.55, 6.05, 1.1, "white c", 40)
    m.box((0.02, 0.18, 0.01), (0.1, 6.0, 1.1), "chrome")
    plate(m, -2.55, 6.0, 1.1, "fries")
    cup(m, -2.3, 6.1, 1.1)
    papers(m, -2.85, 6.05, 1.1, 1, 3, 0.01, ("newsprint",))
    m.put("register", 2.35, 6.3, 180, 1.1)
    for _ in (0,):
        m.cyl(0.13, 0.02, (-0.6, 6.4, 1.1), "chrome", sides=20)
        m.cyl(0.12, 0.16, (-0.6, 6.4, 1.12), "bottle clear", 0.11, sides=18)
        m.cyl(0.1, 0.05, (-0.6, 6.4, 1.13), "waffle", sides=16)
    # Behind the counter.
    m.solid(-6.0, 1.3, 8.3, 9.0, 0, 1.0)
    m.box((7.2, 0.6, 0.95), (-2.35, 8.65, 0.03), "chrome")
    m.box((7.2, 0.62, 0.03), (-2.35, 8.65, 0.96), "steel bright")
    for x, h, c in (
        (-1.6, 0.55, "steel bright"),
        (-1.0, 0.42, "steel bright"),
        (-0.4, 0.3, "red"),
        (0.2, 0.5, "white b"),
        (0.8, 0.34, "steel bright"),
    ):
        m.soft((0.45, 0.4, h), (x, 8.62, 0.99), c, 0.03)
        m.quad(x - 0.1, x + 0.1, 0.99 + h * 0.6, 0.99 + h * 0.8, 8.415, "dark")
    for k in range(16):
        m.cyl(0.035, 0.1, (-5.7 + (k % 8) * 0.1, 8.55 + (k // 8) * 0.1, 0.99), "white c", sides=10)
    for k in range(8):
        plate(m, -4.6, 8.6, 0.99 + k * 0.018)
    for i in range(4):
        x = -5.9 + i * 0
        if i == 0:
            pass
    for i in range(3):
        x = -1.2 + i * 1.05
        m.quad(x - 0.5, x + 0.5, 2.05, 2.85, 8.96, "black")
        m.text(
            ("2 EGGS\nTOAST 6.95", "PIE\n4.25", "SOUP\nOF THE DAY")[i],
            (x, 8.955, 2.3),
            0.42,
            ("yellow", "cream", "strawberry")[i],
            "poster",
            0.003,
            wide=0.8,
        )
    picture(m, "n", 8.99, -5.6, 2.0, 0.5, 0.6, "brass", scene=1)
    picture(m, "n", 8.99, -6.3, 1.9, 0.35, 0.45, scene=5)
    bill(m, "n", 8.99, -5.0 + 0.0, 2.3, 0.3, 0.3, "yellow", "FIRST\nDOLLAR", "dark")
    m.put("clock", -2.0 + 0.2, 8.98, 0, 2.6)
    for x in (-5.0, -2.55, -0.1):
        m.put("booth", x, 0.95, 0, 0.035)
    m.put("booth", 4.4, 0.95, 0, 0.035)
    m.put("booth", 6.2, 3.2, 90, 0.035)
    m.put("booth", 6.2, 5.6, 90, 0.035)
    mug(m, -5.0, 1.0, 0.79, "white c")
    plate(m, -4.9, 0.7, 0.79, "pie")
    papers(m, 4.45, 1.0, 0.79, 3, 6, 0.08, ("newsprint", "paper"))
    m.soft((0.3, 0.5, 0.3), (3.65, 1.0, 0.5), "denim", 0.08)
    for k in range(5):
        m.box((0.012, 0.09, 0.006), (6.2 + k * 0.02, 3.2, 0.79 + k * 0.002), "yellow")
    m.flat(6.05, 6.35, 5.35, 5.65, 0.792, "paper")
    for k, c in enumerate(("red", "sign blue", "leaf")):
        m.tube(
            [(6.1 + 0.05 * k, 5.4 + 0.02 * k, 0.794), (6.15 + 0.04 * k, 5.6 - 0.02 * k, 0.794)], 0.003, c, 3
        )
    m.solid(5.3, 6.5, 7.95, 8.85, 0, 1.7)
    m.soft((1.1, 0.7, 1.7), (5.9, 8.45, 0.03), "orange", 0.2)
    m.box((0.8, 0.03, 0.5), (5.9, 8.08, 1.0), "yellow")
    m.box((0.7, 0.03, 0.4), (5.9, 8.08, 0.35), "chrome")
    for s in (-1, 1):
        m.box((0.05, 0.035, 1.3), (5.9 + s * 0.47, 8.09, 0.2), "pistachio")
    for k in range(6):
        m.quad(5.57 + k * 0.11, 5.66 + k * 0.11, 1.08, 1.4, 8.06, COVERS[k])
    # People slept here: a mattress between the booths, blankets, a box.
    m.put("mattress", 1.2 - 0.05, 3.4, 78, 0.035)
    m.put("suitcase_teal", 0.1, 3.9, 30, 0.035)
    storm_box(m, -0.6, 4.1, 0.035)
    m.put("cot", -4.4, 3.6, 86, 0.035)
    shoes(m, -3.2, 3.2, 0.035, "white a", 40)
    m.put("cooler_box", -5.9, 4.6, 80, 0.035)
    m.put("plant", -6.6, 7.8, 0, 0.035)
    m.put("mat", 2.05, 0.9, 0, 0.04)
    # The door is pushed; the sign's frame above.
    m.hang("door_shop_red", 2.05, 0.05, 0, 0.035, -86)
    for x in (1.48, 2.62):
        m.box((0.13, 0.12, 2.5), (x, 0.05, 0.03), "chrome")
    m.box((1.36, 0.12, 0.12), (2.05, 0.05, 2.45), "chrome")
    for x in (-4.6, -1.5, 1.5, 4.6):
        m.tube([(x, 0.4, 3.7), (x, 0.4, 6.0)], 0.05, "dark")
        m.tube([(x, 2.2, 3.9), (x, 0.4, 5.4)], 0.035, "dark")
    m.box((10.4, 0.06, 0.08), (0, 0.4, 4.35), "dark")
    m.box((10.4, 0.06, 0.08), (0, 0.4, 5.7), "dark")
    m.soft((3.6, 0.1, 0.5), (4.3, -0.1, 3.95), "black", 0.02)
    m.lamp(-3.4, 5.0, 3.0, (1, 0.66, 0.34), 62, 8)
    m.lamp(3.2, 3.4, 3.0, (1, 0.62, 0.32), 56, 8)
    for x in (-5, -2.8, -0.6, 1.6):
        m.put("light_pendant_lit", x, 6.3, 0, 3.3, when="LampsOn")
        m.put("light_pendant_out", x, 6.3, 0, 3.3, when="LampsOff")
    # The kitchen, and the one restroom.
    room(
        m,
        -7.1,
        3.1,
        9.12,
        11.8,
        0,
        3.2,
        "tile white",
        ("tiles", "rust", "brown b"),
        "white a",
        None,
        "dark stone",
        holes={"s": [hatch, gap(2.1, "door_swing")]},
        size=0.2,
    )
    wall_y(m, 3.16, 9.12, 11.8, [], 3.2)
    m.put("grill", -4.6, 11.36)
    m.put("fryer", -3.55, 11.36)
    against(m, "n", 11.8, -5.55, "stove")
    m.put("hood", -4.2, 11.3, 0, 2.05)
    m.put("table_steel", -2.1, 11.4)
    against(m, "n", 11.8, -0.4, "deep_sink")
    m.put("walk_in", -7.0, 10.4, 90)
    against(m, "n", 11.8, 1.0, "metal_shelf_d")
    against(m, "n", 11.8, 2.2, "fridge_steel")
    m.put("trash_bag", 2.7, 9.5)
    m.put("mop", 0.7, 9.5, 180)
    for k in range(2):
        m.cyl(0.13, 0.25, (-2.5 + k * 0.33, 11.45, 0.92), "steel bright", sides=18)
    m.box((0.4, 0.3, 0.02), (-1.7, 11.3, 0.9), "wood pale")
    for k in range(6):
        m.tube([(-3.4 + k * 0.16, 9.2, 2.3), (-3.4 + k * 0.16, 9.2, 2.0)], 0.008, "chrome", 5)
    m.box((1.2, 0.03, 0.03), (-3.0, 9.18, 2.3), "steel bright")
    for k in range(3):
        m.quad(-4.4 + k * 0.3, -4.2 + k * 0.3, 1.75, 1.93, 9.005, "paper")
    bill(m, "e", 3.09, 10.6, 1.3, 0.5, 0.65, "paper", "LABEL\nAND DATE\nALL FOOD", "red")
    m.lamp(-2.4, 10.5, 3.15, (0.9, 0.96, 1.0), 40, 6.5, fixture="light_tube")
    room(
        m,
        3.22,
        7.1,
        9.12,
        11.8,
        0,
        3.2,
        "tile mint",
        ("tiles", "tile white", "tile black"),
        "white a",
        ("tile white", 1.3),
        None,
        holes={"s": [gap(4.3, "door_in")]},
        size=0.14,
    )
    against(m, "n", 11.8, 5.9, "toilet")
    against(m, "n", 11.8, 4.4, "basin_plain")
    m.put("bin_small", 5.1, 11.6)
    m.box((0.5, 0.03, 0.7), (6.4, 9.14, 1.0), "white a")
    m.text("SALT", (4.9 + 0.3, 11.79, 1.7), 0.12, "dark", "brush", 0.003)
    bill(m, "e", 7.09, 10.4, 1.3, 0.4, 0.5, "paper", "EMPLOYEES\nMUST WASH\nHANDS", "navy")
    m.lamp(5.1, 10.4, 3.15, (1, 0.85, 0.6), 16, 4, fixture="light_globe")
    for k in range(3):
        m.cyl(0.055, 0.1, (6.6, 11.6, 0.0 + k * 0.102), "white a", sides=12)


# ------------------------------------------------ Pruitt's
def garage(m):
    w, d, h = 24, 14, 7
    bays = ((-8.6, -3.6), (-2.5, 2.5), (3.6, 8.6))
    holes = [(a, b, 0, 4.4) for a, b in bays] + [(9.66, 10.74, 0, 2.42), (-11.2, -9.6, 1.1, 2.6)]
    m.wall(-12, 12, 0, h, holes, "white", 61)
    m.box((w, 0.34, 0.06), (0, 0.1, h), "stone")
    for a, b, c, e in ((-12, -11.7, 0, d), (11.7, 12, 0, d), (-12, 12, d - 0.3, d)):
        m.box((b - a, e - c, h), ((a + b) / 2, (c + e) / 2, 0), "white b")
        m.solid(a, b, c, e, 0, h)
    m.box((w - 0.6, d - 0.5, 0.2), (0, d / 2, 5.6), "steel")
    slab(m, -11.7, 11.7, 0.3, d - 0.3, 5.6, 5.8)
    for i in range(7):
        m.box((0.16, d - 0.5, 0.3), (-9 + i * 3, d / 2, 5.3), "steel")
    m.solid(-8.6, -3.6, 0.1, 0.3, 0, 4.4)
    m.solid(3.6, 8.6, 0.1, 0.3, 2.0, 4.4)
    m.solid(-11.2, -9.6, 0.1, 0.3, 1.1, 2.6)
    for s in (-1, 1):  # the blind sides wear bricks and a painted word
        with m.turned((0, 0, 90 * s), (s * 12.01, d / 2, 0)):
            m.wall(-d / 2, d / 2, 0, h - 0.02, [], "white", 70 + s, thick=0.05, solid_=False)
            m.painted(-6, 6, 1.2, 4.6, -0.003, "sky blue")
            m.text("TIRES - BRAKES\nALIGNMENT", (0, -0.01, 1.7), 2.4, "cream", "poster", 0.003, wide=10.5)
    m.side("n", w, d, h - 0.02, "white", 75)
    m.painted(-12, 12, 4.75, 6.75, -0.007, "sky blue")
    m.text(
        "BELLSCAR GRANITE CO.  OFFICE", (0, -0.012, 5.05), 0.62, "white mortar", "plain", 0.002, spacing=1.15
    )
    m.shutter(-8.6, -3.6, 0, 4.4, 0.16, "turquoise")
    m.text("NO", (-7.0, 0.1, 1.9), 0.8, "cream", "stencil", 0.01)
    m.text("PARKING", (-5.6, 0.1, 1.2), 0.5, "cream", "stencil", 0.01)
    m.shutter(3.6, 8.6, 2.0, 4.4, 0.16, "turquoise")
    for a, b in bays:
        for x in (a - 0.12, b + 0.12):
            m.box((0.25, 0.45, 4.5), (x, 0.1, 0), "yellow")
        m.box((b - a + 0.5, 0.45, 0.3), ((a + b) / 2, 0.1, 4.4), "yellow")
        for x in (a - 0.12, b + 0.12):
            for k in range(3):
                m.quad(x - 0.1, x + 0.1, 0.3 + k * 0.5, 0.5 + k * 0.5, -0.13, "dark")
    for z in (1.1, 1.82, 2.54):
        m.box((1.6, 0.06, 0.06), (-10.4, 0.1, z), "white a")
    for x in (-11.17, -10.4, -9.63):
        m.box((0.06, 0.06, 1.5), (x, 0.1, 1.1), "white a")
    m.hang("door_shop_red", 10.2, 0.15, 0, 0.02, 78)
    m.box((1.2, 0.32, 0.06), (10.2, 0.15, 2.4), "red")
    for x in (-4.5, 0, 4.5):
        m.box((0.12, 0.12, 2.4), (x, 0.3, h), "dark")
    m.soft((11, 0.25, 1.9), (0, 0.1, h + 0.35), "navy", 0.05)
    m.box((11.1, 0.28, 0.1), (0, 0.1, h + 0.3), "orange")
    m.box((11.1, 0.28, 0.1), (0, 0.1, h + 2.2), "orange")
    for x in (-10.7, 11.2):
        m.tube([(x, -0.12, h), (x, -0.12, 0.2)], 0.06, "steel")
    # One workshop behind the three doors.
    room(
        m,
        -9.0,
        9.0,
        0.3,
        13.7,
        0,
        5.3,
        "white b",
        ("plain", "concrete"),
        None,
        ("navy", 1.3),
        None,
        holes={
            "s": [(-8.6, -3.6, 0, 4.4), (-2.5, 2.5, 0, 4.4), (3.6, 8.6, 0, 4.4)],
            "e": [gap(3.2, "door_wood"), gap(9.0, "door_steel")],
            "w": [gap(4.0, "door_wood")],
        },
        rail="yellow",
    )
    wall_y(m, 9.06, 0.3, 13.7, [(3.2, "door_wood", 70), (9.0, "door_steel", 0)], 5.4)
    wall_y(m, -9.06, 0.3, 13.7, [(4.0, "door_wood", 0)], 5.4)
    for x in (-3.05, 3.05):
        m.flat(x - 0.06, x + 0.06, 0.5, 10, 0.026, "yellow")
        m.box((0.3, 0.3, 5.4), (x, 7.2, 0), "steel")
        m.solid(x - 0.15, x + 0.15, 7.05, 7.35, 0, 5.4)
    for i, (x, y, s) in enumerate(
        (
            (-0.4, 5.5, 1.6),
            (5.6, 4.2, 1.1),
            (-6.0, 6.5, 1.9),
            (1.0, 8.8, 0.8),
            (6.7, 7.5, 1.3),
            (-4.2, 11, 1.0),
        )
    ):
        m.add(
            [(x + a, y + b, 0.027 + i * 0.0002) for a, b in street.outline(500 + i, s, s * 0.8, 18, 0.3)],
            [tuple(range(18))],
            "oil",
        )
    m.box((0.35, 5, 0.012), (0, 5.0, 0.022), "dark")
    for k in range(24):
        m.box((0.3, 0.03, 0.015), (0, 2.6 + k * 0.2, 0.024), "iron")
    against(m, "n", 13.7, -4.9, "workbench")
    against(m, "n", 13.7, -2.6, "workbench")
    against(m, "n", 13.7, -0.8, "tool_chest")
    against(m, "n", 13.7, 0.1, "tool_chest_blue")
    against(m, "n", 13.7, 2.6, "tyre_wall")
    against(m, "n", 13.7, 5.2, "tyre_wall")
    against(m, "n", 13.7, 7.4, "metal_shelf_c")
    against(m, "n", 13.7, 8.45, "metal_shelf_b")
    against(m, "w", -9.0, 8.0, "metal_shelf_a")
    against(m, "w", -9.0, 9.1, "metal_shelf_f")
    m.put("tool_chest", -2.2, 8.7, 140)
    m.put("engine", 6.9, 9.6, 200)
    m.put("cartons_b", -8.4, 11.2, 90)
    m.put("bin_room", 1.1, 13.3)
    m.put("water_heater", -8.5, 12.9)
    for s in (-1, 1):
        m.put("extinguisher", s * 3.05, 7.03, 0, 1.0)
    m.put("stool", -2.6, 12.6)
    m.solid(-6.6 - 0.5, -6.6 + 0.5, 13.0, 13.7, 0, 1.4)
    m.cyl(0.32, 1.0, (-7.1, 13.3, 0.35), "candy red", axis="x", sides=20)
    m.box((0.5, 0.4, 0.3), (-6.6, 13.3, 0.68), "dark")
    for x in (-6.95, -6.25):
        m.box((0.06, 0.3, 0.1), (x, 13.3, 0), "dark")
    bill(m, "n", 13.7, 0, 2.2, 1.6, 0.9, "navy", "CUSTOMERS NOT ALLOWED\nIN SHOP AREA", "lemon")
    m.put("clock", 1.6, 13.68, 0, 3.0)
    bill(m, "n", 13.7, -7.8, 1.9, 0.6, 0.8, "poster b", "ZUZU\nCOLA", "cream", "script")
    for x, y in ((-6, 6), (0, 4.4), (6, 6), (0, 11)):
        m.lamp(x, y, 5.3, (0.88, 0.95, 1.0), 62, 11, fixture="light_industrial")
    plug(m, [(-3.05, 7.0, 0.03), (-2.6, 6.2, 0.03), (-1.8, 6.6, 0.03), (-1.4, 5.8, 0.03)], 0.012, "orange")
    m.put("folding_chair", 4.2, 11.6, 40)
    for k in range(4):
        m.cyl(0.3, 0.16, (6.0 + 0.05 * k, 11.6, 0.17 * k), "black", sides=22)
    m.solid(5.7, 6.35, 11.3, 11.9, 0, 0.7)
    # The office, where the coffee is older than the calendar.
    room(
        m,
        9.12,
        11.7,
        0.3,
        5.9,
        0,
        2.9,
        "mustard",
        ("vct", "vct grey", "vct grey b"),
        "white a",
        ("wood dark", 1.0),
        "wood dark",
        holes={"s": [(9.66, 10.74, 0, 2.42)], "w": [gap(3.2, "door_wood")]},
        tiles=True,
    )
    wall_x(m, 5.96, 9.06, 11.7, [], 5.4)
    slab(m, 9.12, 11.7, 0.3, 5.9, 2.9, 3.0)
    m.put("office_desk", 10.6, 4.4)
    m.put("computer", 10.9, 4.45, 0, 0.75)
    m.put("office_chair", 10.7, 5.35, 10)
    m.put("phone", 10.1, 4.4, 0, 0.75)
    papers(m, 10.4, 4.3, 0.75, 8, 9, 0.14)
    mug(m, 10.25, 4.6, 0.75, "sky blue")
    for k in range(3):
        m.put("plastic_chair", 11.4, 1.2 + k * 0.55, -90)
    m.put("filing_cabinet_shut", 9.45, 5.55)
    m.put("calendar", 10.4, 5.89, 0, 1.4)
    picture(m, "e", 11.69, 3.6, 1.7, 0.5, 0.4, scene=1)
    picture(m, "e", 11.69, 4.3, 1.75, 0.4, 0.5, "brass", scene=0)
    m.put("plant_dead", 9.45, 0.75)
    m.put("notice_board_small", 9.13, 4.5, 90, 1.3)
    bill(m, "e", 11.69, 1.8, 1.35, 0.8, 0.55, "red", "FREE ESTIMATES\nLABOR $85 / HR", "cream")
    m.lamp(10.4, 2.9, 2.9, (1, 0.82, 0.55), 26, 5, fixture="light_tray")
    room(
        m,
        9.12,
        11.7,
        6.02,
        13.7,
        0,
        2.9,
        "white b",
        ("plain", "concrete"),
        "white b",
        None,
        None,
        holes={"w": [gap(9.0, "door_steel")]},
    )
    slab(m, 9.12, 11.7, 6.02, 13.7, 2.9, 3.0)
    for k in range(6):
        against(m, "e", 11.7, 6.7 + k * 1.1, f"metal_shelf_{'cabafc'[k]}")
    for y, q in ((6.7, "a"), (11.0, "b"), (12.1, "c")):
        against(m, "w", 9.12, y, f"metal_shelf_{q}")
    for k in range(4):
        m.tube(
            [
                (9.5 + 0.27 * math.cos(q * 0.4488), 13.4 - k * 0.22, 0.4 + 0.27 * math.sin(q * 0.4488))
                for q in range(15)
            ],
            0.08,
            "black",
            7,
        )
    m.lamp(10.4, 9.8, 2.9, (1, 0.85, 0.6), 22, 5.5, fixture="light_tube")
    # Where they sit down: a table, a sink, a shower that serves as a cupboard.
    room(
        m,
        -11.7,
        -9.12,
        0.3,
        7.0,
        0,
        2.9,
        "sage",
        ("vct", "vct grey", "vct grey b"),
        "white a",
        None,
        "wood dark",
        holes={"s": [(-11.2, -9.6, 1.1, 2.6)], "e": [gap(4.0, "door_wood")]},
        size=0.4,
    )
    slab(m, -11.7, -9.12, 0.3, 7.0, 2.9, 3.0)
    wall_x(m, 7.06, -11.7, -9.12, [(-10.0, "door_in", 60)], 5.4)
    against(m, "w", -11.7, 5.3, "kitchen_sink")
    against(m, "w", -11.7, 3.9, "fridge")
    m.put("table", -10.4, 2.0, 0)
    for x, y, t in ((-10.7, 2.65, 0), (-10.0, 1.4, 180), (-11.2, 1.9, 90)):
        m.put("chair", x, y, t)
    table_set(m, -10.5, 2.0, seed=1)
    mug(m, -10.0, 2.1, 0.74, "leaf dark")
    for k in range(5):
        m.box((0.06, 0.09, 0.002), (-10.2 + 0.07 * k, 1.8 + 0.02 * (k % 2), 0.741 + k * 0.001), "paper")
    m.put("microwave", -11.4, 4.6, 90, 0.92)
    bill(m, "e", -9.13, 2.0, 1.3, 0.6, 0.8, "strawberry", "GELATO\nNEXT DOOR", "cream", "script", 2, "sun")
    m.lamp(-10.4, 3.0, 2.9, (1, 0.78, 0.5), 22, 5, fixture="light_globe")
    m.put("curtain_rust", -10.4, 0.42, 180, 1.0)
    room(
        m,
        -11.7,
        -9.12,
        7.12,
        9.4,
        0,
        2.9,
        "tile white",
        ("tiles", "tile white", "tile black"),
        "white a",
        None,
        None,
        holes={"s": [gap(-10.0)]},
        size=0.14,
    )
    slab(m, -11.7, -9.12, 7.0, 13.7, 2.9, 3.0)
    wall_x(m, 9.46, -11.7, -9.12, [], 5.4)
    against(m, "n", 9.4, -11.2, "toilet_up")
    against(m, "n", 9.4, -10.2, "basin_plain")
    m.lamp(-10.4, 8.2, 2.9, (1, 0.85, 0.6), 12, 3.5, fixture="light_bulb")
    clothes(m, -9.5, 8.9, 0, 12, 2, 0.05, ("sky blue", "navy"))


# ------------------------------------------------ Gelato
def gelato(m):
    """8.4 m by 11.4, one floor: the shop, then the back room with the electric panel."""
    w, d, h = 8.4, 11.4, 3.6
    windows = [(-3.8, 0.1), (1.6, 3.8)]
    hs = [(-3.8, 0.1, 0.5, 2.62), (1.6, 3.8, 0.5, 2.62), (0.32, 1.38, 0, 2.42)]
    front(m, w, windows, 0.85, "vanilla", "door_shop_pink", 0, high=h)
    for f in "ewn":
        m.side(f, w, d, h, "vanilla", 40 + ord(f))
    for s in (-1, 1):
        m.box((0.3, d - 0.3, h), (s * (w / 2 - 0.15), d / 2 + 0.15, 0), "vanilla")
        m.box((0.3, d - 0.3, 0.5), (s * (w / 2 - 0.135), d / 2 + 0.15, 0), "strawberry")
        m.box((0.3, d - 0.3, 0.12), (s * (w / 2 - 0.135), d / 2 + 0.15, 0.5), "pistachio")
        m.solid(*sorted((s * w / 2, s * (w / 2 - 0.3))), 0, d, 0, h)
    m.box((w, 0.3, h), (0, d - 0.15, 0), "vanilla")
    m.solid(-w / 2, w / 2, d - 0.3, d, 0, h)
    slab(m, -w / 2, w / 2, 0, d, 3.1, 3.7, paint="white a")
    m.box((w + 0.5, d + 0.5, 0.16), (0, d / 2, 3.68), "white a")
    m.box((w + 0.52, d + 0.52, 0.07), (0, d / 2, 3.72), "strawberry")
    m.flat_roof(-w / 2, w / 2, 0, d, 3.846, "membrane", 8, False)
    m.soft((1.6, 1.2, 0.8), (-1.8, 7.5, 3.86), "steel", 0.03)
    m.cyl(0.38, 0.03, (-1.8, 7.5, 4.66), "dark", sides=20)
    m.soft((0.9, 0.7, 0.5), (1.6, 4, 3.86), "steel", 0.03)
    m.cyl(0.09, 0.7, (2.8, 8.5, 3.86), "steel")
    for q in (-1, 1):  # its sides, painted: three scoops for one side, a promise for the other
        with m.turned((0, 0, 90 * q), (q * (w / 2 + 0.016), d / 2, 0)):
            for k, c in enumerate(("strawberry", "vanilla", "pistachio")):
                m.quad(-d / 2 + 0.4, d / 2 - 0.4, 1.0 + k * 0.16, 1.16 + k * 0.16, -0.004, c)
            m.text(
                "GELATO" if q < 0 else "ICE CREAM - COFFEE\nCOLD DRINKS",
                (-1.2, -0.008, 1.85),
                1.15,
                "strawberry",
                "block",
                0.003,
                wide=6.4,
            )
            m.prism([(3.0, 0.75), (3.62, 2.0), (2.38, 2.0)], -0.012, -0.006, "waffle")
            for t in (0.1, 0.4, 0.7, 1.0):
                m.tube([(2.45 + t, -0.013, 1.95), (2.98 + t * 0.1, -0.013, 0.85)], 0.012, "waffle line", 3)
            for x, z, c in ((2.62, 2.25, "strawberry"), (3.38, 2.25, "pistachio"), (3.0, 2.75, "vanilla")):
                m.cyl(0.44, 0.006, (x, -0.016, z), c, axis="y", sides=26)
    with m.turned((0, 0, 180), (0, d, 0)):  # the back of the shop
        for x in (-1.2, -0.7, -0.2):
            m.soft((0.34, 0.16, 0.5), (x, -0.08, 1.2), "steel", 0.02)
            m.cyl(0.12, 0.06, (x, -0.19, 1.52), "glass", axis="y", sides=14)
            m.tube([(x, -0.07, 1.7), (x, -0.07, 3.6)], 0.022, "steel", 5)
        m.soft((1.0, 0.7, 0.8), (2.6, -0.55, 0.1), "white b", 0.03)
        m.cyl(0.3, 0.02, (2.6, -0.91, 0.5), "iron", axis="y", sides=16)
        m.solid(2.1, 3.1, -0.95, 0, 0, 1)
        m.tube([(2.3, -0.2, 0.6), (2.3, -0.06, 1.0), (2.3, -0.06, 2.9)], 0.025, "white b", 5)
        for x in (-3.9, 3.95):
            m.tube([(x, -0.07, 3.6), (x, -0.07, 0.15), (x, -0.3, 0.06)], 0.045, "white a", 8)
        m.quad(-3.2, -1.7, 0.55, 2.5, -0.02, "white b")
        m.quad(0.4, 1.8, 1.9, 2.6, -0.02, "dark")
        for k in range(8):
            m.tube([(0.45 + k * 0.19, -0.05, 1.9), (0.45 + k * 0.19, -0.05, 2.6)], 0.012, "iron", 4)
        for k, (x, z) in enumerate(((0.6, 0), (1.1, 0), (0.85, 0.28))):
            m.soft((0.46, 0.36, 0.28), (x, -0.35, z), "strawberry" if k % 2 else "vanilla", 0.02)
    room(
        m,
        -3.9,
        3.9,
        0.3,
        7.1,
        0,
        3.0,
        "mint",
        ("tiles", "ceramic", "tile white"),
        "white a",
        ("tile white", 1.1),
        None,
        holes={"s": hs, "n": [gap(3.0, "door_wood")]},
        tiles=True,
        size=0.4,
        rail="strawberry",
    )
    wall_x(m, 7.16, -3.9, 3.9, [(3.0, "door_wood", 0)])
    m.put("mat_pink", 0.85, 0.9, 0, 0.025)
    m.put("gelato_case", -2.2, 5.0)
    m.put("till_counter_pink", 0.0, 5.0)
    m.put("register", 0.15, 5.05, 0, 1.0)
    for k in range(6):
        m.cyl(
            0.045, 0.11, (-0.45 + (k % 2) * 0.1, 5.05, 1.0 + (k // 2) * 0.03), "strawberry", 0.055, sides=12
        )
    m.box((3.9, 0.3, 0.9), (-1.7, 6.92, 0), "strawberry")
    m.solid(-3.65, 0.25, 6.7, 7.1, 0, 0.9)
    m.box((3.9, 0.34, 0.04), (-1.7, 6.9, 0.9), "white a")
    m.soft((0.5, 0.28, 0.42), (-3.2, 6.92, 0.94), "steel bright", 0.03)
    m.soft((0.4, 0.28, 0.5), (-2.5, 6.92, 0.94), "red", 0.03)
    for k, c in enumerate(("strawberry", "chocolate", "lemon", "pistachio", "maroon", "sky blue")):
        bottle(m, -1.9 + k * 0.1, 6.92, 0.94, c, 0.26, 0.035)
    for k in range(4):
        m.cyl(0.055, 0.22, (-1.0 + k * 0.13, 6.9, 0.94), "bottle clear", sides=12)
    for k in range(4):
        m.cyl(
            0.05,
            0.15,
            (-1.0 + k * 0.13, 6.9, 0.945),
            ("strawberry", "chocolate", "lemon", "white a")[k],
            sides=12,
        )
    for i, (t, c) in enumerate(
        (("ONE SCOOP 2.50", "strawberry"), ("TWO 4.00", "leaf"), ("THREE 5.25", "chocolate"))
    ):
        m.box((1.2, 0.03, 0.6), (-2.9 + i * 1.3, 7.07, 2.2), "white a")
        m.text(t, (-2.9 + i * 1.3, 7.05, 2.42), 0.2, c, "poster", 0.003, wide=1.05)
    m.put("drinks_cooler", 3.5, 5.0, -90)
    m.put("gondola_snacks", 1.75, 3.2, 90)
    m.put("gondola_sweets", 3.52, 2.6, -90)
    m.put("coffee_station", -3.57, 2.6, 90)
    m.put("table_diner", -2.4, 1.3)
    m.put("chair_teal", -3.0, 1.3, 90)
    m.put("chair_teal", -1.8, 1.4, -80)
    m.cyl(0.04, 0.1, (-2.4, 1.3, 0.74), "strawberry", 0.05, sides=12)
    m.put("table_diner", -0.7, 1.3)
    m.put("chair_teal", -0.7, 2.0, 0)
    papers(m, -0.7, 1.3, 0.74, 2, 8, 0.05, ("newsprint",))
    m.put("magazine_rack", 2.5, 0.72, 180)
    m.put("bin_room", 1.55, 0.75)
    m.put("clock", 1.4, 7.08, 0, 2.3)
    bill(m, "w", -3.89, 4.4, 1.35, 0.7, 0.9, "strawberry", "TRY OUR\nFRESH\nBERRY\nGELATO", "cream")
    m.put("plant_tall", 3.5, 0.8)
    for x, y in ((-1.8, 3.2), (2.0, 4.6)):
        m.lamp(x, y, 3.0, (1, 0.86, 0.66), 46, 7, fixture="light_tray")
    storm_box(m, 2.4, 6.5, 0.02, -20)
    room(
        m,
        -3.9,
        3.9,
        7.22,
        11.1,
        0,
        3.0,
        "white b",
        ("plain", "concrete"),
        "white b",
        None,
        "dark stone",
        holes={"s": [gap(3.0, "door_wood")]},
    )
    m.put("panel", 1.6, 10.92)
    m.put("pipes", 0.8, 11.08)
    m.put("office_desk_small", -0.7, 10.7)
    m.put("office_chair_red", -0.7, 9.85, 190)
    m.put("phone_beige", -0.95, 10.7, 0, 0.75)
    papers(m, -0.5, 10.6, 0.75, 7, 5, 0.1)
    m.put("calendar", -0.9, 11.08, 0, 1.4)
    picture(m, "n", 11.09, -0.3, 1.75, 0.26, 0.2, scene=1)
    against(m, "w", -3.9, 7.9, "metal_shelf_c")
    against(m, "w", -3.9, 9.0, "metal_shelf_f")
    against(m, "w", -3.9, 10.3, "fridge_steel")
    m.put("cartons_a", -2.6, 10.6, 5)
    m.put("cot", 3.4, 9.8, 0)
    m.put("mop", 0.2, 7.6, 180)
    m.put("cartons_c", 1.4, 7.6, 185)
    m.put("cooler_shut", 2.6, 9.0, 90)
    torch(m, 2.65, 10.2, 0, 70)
    shoes(m, 2.7, 10.7, 0, "dark", 40, kind="boot")
    m.put("notice_board_small", 3.88, 8.6, -90, 1.3)
    m.lamp(0.2, 9.2, 3.0, (1, 0.8, 0.5), 26, 6, fixture="light_bulb")
    m.lamp(1.6, 10.2, 2.7, (1, 0.22, 0.10), 5, 3.5, when="Night")
    bill(
        m,
        "n",
        11.1,
        2.6,
        1.35,
        0.6,
        0.55,
        "yellow",
        "PUMPS DOWN\nNO POWER\nSORRY FOR THE\nINCONVENIENCE",
        "dark",
    )
