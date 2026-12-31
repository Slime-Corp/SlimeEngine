"""Ledger Street: writes the place's scene file. x east, z south; the west row looks east (W), the east side looks west (E)."""

import random

import relief
from scene_files import *
from wood_plan import lay

# Where each building stands, the middle of its front, and where it looks.
W, E = 90, -90
LOTS = {
    "club": (-6, -42, W),
    "corner": (-6.012, -30, W),
    "diner": (-6.4, -12.6, W),
    "records": (-6, -1, W),
    "laundry": (-6.004, 7, W),
    "pawn": (-6, 15, W),
    "wings": (-6, 22.488, W),
    "motel": (-6, 38, W),
    "shop": (18.4, 14, E),
    "garage": (16, -23, E),
}


def at(lot, x, y):
    """Where on the ground is what stands at x, y of a building, in its own axes."""
    X, Z, d = LOTS[lot]
    return (X - y, Z - x) if d == W else (X + y, Z + x)


piece_scenes()
s = Scene("place.scene", "Ledger Street, the day after the storm.")
place(s, -32, 85.6, -52, 62.7, relief.ravine(), (-5, 22), -0.7)
pick = random.Random(2)
put = s.put


def add(piece, x, z, deg=0, y=0, col=None, when=None, stretch=None, use=None, name=None, slope=None):
    y += relief.ravine().at(x, z)
    return s.put(piece, x, y, z, deg, when=when, use=use, name=name, stretch=stretch, col=col, slope=slope)


def tubes(piece, x, z, deg=0, y=0):
    add(piece + "_lit", x, z, deg, y, when="LampsOn")
    add(piece + "_out", x, z, deg, y, when="LampsOff")


def block(x0, x1, z0, z1, h, y=0):
    s.solid((x0 + x1) / 2, y, (z0 + z1) / 2, 0, (x1 - x0) / 2, (z1 - z0) / 2, h)


def on(lot, piece, lx, ly, deg=0, y=0, **k):
    x, z = at(lot, lx, ly)
    add(piece, x, z, LOTS[lot][2] + deg, y, **k)


# ---- the ground, the city
for p in ("st_ground", "st_yard"):
    add(p, 0, 0)
add("st_street", 0, 0, y=0.02)
add("st_wear", 0, 0, y=0.02)
for layer in ("land", "rim", "lane", "near", "interstate", "low", "downtown"):
    for time in ("Day", "Night"):
        add(f"st_city_{layer}_{time.lower()}", 0, 0, when=time, y=0 if layer != "near" else 0.017)
for k, x, z, d in (
    ("a", -2.0, 17, 90),
    ("c", 1.4, 3.5, 100),
    ("b", -2.1, -13.5, 5),
    ("a", 1.9, -25, 84),
    ("d", 2.55, 30, 0),
    ("d", -2.6, -38, 0),
    ("b", 11.0, 25.5, 70),
    ("a", 12.4, -8, 10),
    ("c", -12, 33, 5),
    ("b", -4.7, 6, 90),
    ("c", 20, 30, 40),
):
    add("st_wet_" + k, x, z, d, y=0.034 if abs(x) < 6 else 0.013)
for x, z in ((2.84, 23.6), (-2.84, 23.6), (2.84, -12), (-2.84, -12), (-2.84, 45)):
    add("st_grate", x, z, 90, y=0.032)
# ---- the buildings
for lot, (x, z, d) in LOTS.items():
    add("st_" + lot, x, z, d)
add("st_guests", -6, 38, W)
for lot in ("corner", "diner", "records", "laundry", "pawn", "wings", "club", "shop", "garage", "motel"):
    add("st_front_" + lot, *LOTS[lot])
tubes("st_club_tubes", -6, -42, W)
add("st_blade", -5.05, -34.9, 0, 3.0)
tubes("st_blade_tubes", -5.05, -34.9, 0, 3.0)
add("st_rope", -6, -42, W)
block(-5.0, -3.4, -44.2, -39.9, 0.9)
add("st_gate", -7.2, -23, W)
block(-7.3, -7.1, -26, -23.6, 2.7)
block(-7.3, -7.1, -21.3, -20, 2.7)
add("st_dumpster", -12.5, -25.1, 0, col=(1.1, 0.7, 1.3))
add("st_meters", -14, -20.06, 0)
tubes("st_diner_tubes", -6.4, -12.6, W)
add("st_records_sign", -4.4, 2.4, 0, 4.6)
tubes("st_records_tubes", -4.4, 2.4, 0, 4.6)
add("st_fire_escape", -6, 7, W)
add("st_laundry_sign", -4.8, 3.6, 0, 4.7)
tubes("st_laundry_tubes", -4.8, 3.6, 0, 4.7)
tubes("st_wings_tubes", -6, 22.5, W)
tubes("st_motel_strip", -6, 38, W)
add("st_motel_sign", -5.3, 34.6, 0, col=(1.7, 0.45, 9))
tubes("st_motel_tubes", -5.3, 34.6, 0)
tubes("st_garage_words", 16, -23, E)
add("st_lane_ground", 0, 0, y=0.003)
for lot, piece in (
    ("corner", "corner"),
    ("records", "records"),
    ("laundry", "laundry"),
    ("pawn", "pawn"),
    ("wings", "wings"),
    ("club", "club"),
):
    add("st_rear_" + piece, *LOTS[lot])
add("st_dumpster", -21.2, -4.6, 90, col=(0.7, 1.1, 1.3))
add("st_dumpster", -21.4, 12.4, 84, col=(0.7, 1.1, 1.3))
add("st_grease_bin", -17.6, 25.0, 90)
add("st_hoop", -32.2, -8.6, 90)
add("st_cart_green", -20.6, 1.6, 80)
add("st_cart_green", -20.5, 2.4, 100)
add("st_cart_blue", -20.7, 9.6, 95)
add("st_cart_fallen", -23.6, 6.4, 40)
add("st_cart_green", -21.6, -27.4, 90)
add("st_cart_blue", -21.6, -28.2, 86)
for z in (-44, -14, 16):
    add("st_pole", -24.6, z, 90, col=(0.17, 0.17, 9.6))
for z in (-44, -14):
    add("power_wires", -24.6, z, 0, 9.2, stretch=(1, 1, 30 / 25))
for z in (-17.5, -14.5, -11.5):
    add("st_chain_link", -32.8, z, 90)
for z in (21.5, 24.5):
    add("st_chain_link", -32.8, z, 90)
add("pallet", -20.2, -7.4, 80)
add("pallet", -20.1, -7.6, 86, 0.14)
add("box_stack", -20.3, 16.6, 90)
add("st_tag_a", -24.12, -46.4, -90, 1.0)
# ---- the station
add("st_canopy", 12, 12)
tubes("st_canopy_tubes", 12, 12)
for z in (7.4, 16.6):
    block(11.35, 12.65, z - 2.2, z + 2.2, 1.9)
add("st_cone", 7.2, 21.6, 0, col=(0.7, 0.7, 4))
tubes("st_cone_tubes", 7.2, 21.6)
add("st_fuel", 7.1, 2.0, 0, col=(1.45, 0.25, 3.9))
tubes("st_fuel_digits", 7.1, 2.0)
add("vending_machine", 17.9, 9.0, E, name="vending machine")
add("bench", 17.7, 20.6, E, col=(0.9, 0.21, 0.48), name="bench", use="Rest")
on("shop", "st_ice", -4.9, 1.2, -90)
on("shop", "st_propane", 5.0, 1.4, 90)
add("air_post", 7.2, 26.5, W, col=(0.21, 0.15, 1.35))
add("toilets", 24.2, 36.5, E, col=(2.2, 1.4, 2.7))
add("water_tank", 27, 44, 12, col=(1.2, 1.2, 6))
add("bin", 9.2, 23.8, col=(0.28, 0.28, 0.9))
add("tank_covers", 15.5, 25.5, 90, y=-0.02)
add("transformer_pole", 31.2, 9.5, E, col=(0.2, 0.2, 9))
add("st_flag", 7.4, 5.4, -20)
add("st_pennants", 9.6, 24, 90, 4.6)
# ---- the garage
for x, z, d in ((22, -23, 90),):
    add("car_lift", x, z, d, col=(1.8, 0.3, 3.2))
add("st_car_muscle", 22, -23, 90, y=1.5)
add("st_car_cover", 21.5, -16.8, 90)
add("trolley_jack", 18.2, -21.4, 40)
add("tyre_stack", 17.9, -25.4, 10)
add("oil_cans", 19.8, -20.6)
add("engine_stand", 21.2, -29.2, 70, col=(0.4, 0.4, 1))
add("st_motorcycle", 18.6, -28.2, 200)
add("gantry", 10.6, -31, 0, name="gantry")
add("tow_truck", 11.6, -14.6, 100, col=(1.1, 3.2, 2.9))
add("tyre_heap", 14.4, -8.9, 30, col=(1, 0.7, 0.7))
add("loaded_pallet", 14.9, -17.8, 5, col=(0.6, 0.4, 0.75))
for x, z in ((15.3, -19.6), (15.2, -26.9), (14.6, -27.3)):
    add("drum", x, z, col=(0.3, 0.3, 0.9))
add("tool_crate", 14.4, -23.6, 30, col=(0.35, 0.35, 0.3))
add("fuse", 13.9, -23.0, name="fuse", when="FuseLost", use="Fuse")
# ---- the quarry
add("hopper", 20, -44, 10, col=(1.9, 1.9, 5))
add("conveyor", 27.5, -45.5, 8)
add("gravel_heap", 14, -43)
add("gravel_heap", 25.5, -40.4, stretch=(0.8, 0.7, 0.8))
add("excavator", 11.5, -48.4, 60, col=(1.6, 1.9, 3.4))
for z in range(-49, 51, 3):
    if z != 32:  # where the wood is entered
        add("st_chain_link", 32.6, z, 90)
# Too low to be in the camera's way, too high to be stepped over: one sees through a fence, and one stays inside it.
LOW = 0.5
for x0, x1, z0, z1 in (
    (32.4, 32.8, -52, 30.5),
    (32.4, 32.8, 33.5, 52),
    (-32, 32.8, 51.8, 62.7),
):
    block(x0, x1, z0, z1, LOW)
for x0, x1, z0, z1 in ((9, 32.6, -52, -50), (-32, -6, -52, -50)):
    block(x0, x1, z0, z1, 3)
# ---- what closes the street: a goods train stopped across it in the north, one tree in the south
add("st_track", 0, -58)
add("st_level_crossing", 0, -58)
add("st_crossbuck", 4.7, -53.0, 0)
add("st_crossbuck", -4.7, -63.0, 180)
add("st_signal_house", 8.2, -53.9, 0)
x = -103.0
for k in (
    "hopper",
    "hopper_b",
    "tank",
    "tank_b",
    "box_c",
    "box_a",
    "box_b",
    "gondola",
    "well",
    "well_b",
    "tank",
    "box_c",
    "hopper",
):
    long = dict(
        hopper=17.6,
        hopper_b=17.6,
        tank=16.4,
        tank_b=16.4,
        box_a=15.4,
        box_b=15.4,
        box_c=15.4,
        gondola=15.9,
        well=17.5,
        well_b=17.5,
    )[k]
    add("st_rail_" + k, x + long / 2 + 0.7, -58, 0, y=0.24)
    x += long + 1.4
for x in (*range(-31, -6, 3), *range(11, 32, 3)):
    add("st_chain_link", x, -51.4, 0)
add("st_fallen_plane", 4.6, 50.6, 176)
add("st_closed_road", -0.2, 46.2, 178)
add("st_barrel", -2.2, 46.6)
add("st_barrel", 1.9, 46.4)
add("st_barrel", 2.5, 48.0)
add("st_sign_deadend", -3.6, 42.6, 180)
add("st_car_police", 1.5, 42.6, 24)
for x in (-7.4, 7.6, 10.6, 13.6, 16.6, 19.6, 22.6, 25.6, 28.6):
    add("st_chain_link", x, 51.6, 0)
# ---- what stands on the walks
for z in (-45, -31.2, 0, 14.0, 31.2, 45.5):
    add("st_lamp_post", -3.55, z, 0, col=(0.12, 0.12, 6.5))
    add("lamp_head", -2.15, z, y=6.75)
    add("lamp_bulb_lit", -2.15, z, y=6.75, when="LampsOn")
    add("lamp_bulb_out", -2.15, z, y=6.75, when="LampsOff")
for z in (-13, 26.8):
    add("st_lamp_post", 3.55, z, 180, col=(0.12, 0.12, 6.5))
    add("lamp_head", 2.15, z, y=6.75)
    add("lamp_bulb_lit", 2.15, z, y=6.75, when="LampsOn")
    add("lamp_bulb_out", 2.15, z, y=6.75, when="LampsOff")
for z in (0, 31.2):
    add("st_banner", -3.7, z, 0, 3.0)
# Trees: planes and honey locusts in pits, crape myrtles before the motel, palmettos at the station, oaks and pines behind.
for x, z, k, d, h in (
    (-3.9, -26.4, "locust_a", 0, 1),
    (-3.9, -6.2, "locust_b", 70, 1),
    (-3.9, 10.6, "plane_b", 140, 0.82),
    (-3.9, 19.6, "locust_c", 200, 0.95),
    (4.3, -8.6, "plane_a", 30, 0.86),
    (4.3, 33.6, "plane_b", 250, 0.95),
    (4.3, 41.0, "locust_a", 160, 1.0),
    (4.3, -24.6, "locust_c", 300, 0.92),
):
    add("st_tree_pit", x, z, y=0.03)
    add("st_" + k, x, z, d, stretch=(h, h, h))
for x, z, k, d in (
    (-7.6, 33.2, "myrtle_b", 0),
    (-7.4, 43.0, "myrtle_a", 90),
    (-9.4, 47.9, "myrtle_c", 30),
    (20.6, 23.4, "myrtle_b", 200),
):
    add("st_" + k, x, z, d)
for x, z, k, d in (
    (8.8, 30.4, "myrtle_a", 20),
    (17.0, 1.2, "myrtle_c", 180),
    (9.0, -4.2, "myrtle_b", 250),
    (-14.4, 27.6, "myrtle_a", 60),
):
    add("st_" + k, x, z, d)
for x, z, k, d, h in (
    (25.4, 28.8, "oak_a", 0, 1),
    (12.6, 42.6, "oak_c", 120, 1),
    (28.6, -2.6, "oak_b", 200, 1),
    (-28.6, -40, "oak_b", 40, 1),
    (-30.6, -4, "oak_a", 100, 1),
    (-31, 23, "oak_c", 10, 0.9),
    (-14, 57, "oak_a", 70, 1.1),
    (12, 57, "oak_b", 160, 1.1),
):
    add("st_" + k, x, z, d, stretch=(h, h, h))
for x, z, k, d in (
    (31.0, -14, "pine_a", 0),
    (30.2, 17.6, "pine_b", 80),
    (31.4, 39.6, "pine_c", 40),
    (33.2, 28, "pine_a", 200),
    (-10, -57, "pine_c", 0),
    (-16, -55, "pine_b", 90),
    (-23, -58, "pine_a", 150),
    (12, -57, "pine_b", 20),
    (20, -56, "pine_c", 300),
    (36, 58, "pine_c", 0),
    (30, 62, "pine_a", 50),
    (-34, -22, "pine_b", 0),
    (-40, 14, "pine_c", 0),
):
    add("st_" + k, x, z, d)
P = (-47.2, -16.2, -5, 4.6, 24.4, 37.6)
for z in P:
    add("st_pole", 4.9, z, 90, col=(0.17, 0.17, 9.6))
for z, d in zip(P[1:], (-90, -70, -110, -90, -100)):
    add("st_flyers", 4.9, z, d)
add("st_kudzu_pole", 4.9, -47.2)
add("st_hydrant", 3.8, -10.6, 90)
add("st_hydrant", -3.8, 25.0, 90)
add("st_mailbox", -3.7, -21.4, W, col=(0.25, 0.25, 1.2))
add("st_news", -3.75, -24.2, W, col=(0.25, 0.8, 1.1))
add("st_shelter", 4.75, 38.6, E)
block(5.6, 5.95, 36.8, 40.4, 2.4)
for z in (-3.2, 2.6, 7.0, 13.0):
    add("st_meter", -3.45, z, W, col=(0.08, 0.08, 1.3))
add("st_signal_lit", 0, 21, when="LampsOn")
add("st_signal_out", 0, 21, when="LampsOff")
add("st_name", -3.5, -20.3, 0)
add("st_billboard", 9.6, 46.2, 208, col=(4, 0.4, 6))
add("phone_post", -5.6, 25.4, W, col=(0.31, 0.22, 2.1))
add("st_lawyer", 24.6, 47.6, 200)
for piece, x, z, d in (
    ("st_sign_stop", -6.3, 34.0 + 2.6, W),
    ("st_sign_tow", -3.45, -34.2, W),
    ("st_sign_hour", -3.45, 5.0, W),
    ("st_sign_hour", -3.45, 16.4, W),
    ("st_sign_speed", 3.4, -38.0, 0),
    ("st_sign_route", 3.4, 30.2, 0),
    ("st_sign_route", -3.4, -17.2, 180),
    ("st_sign_oneway", -6.8, -19.7, W),
    ("st_sign_stop", 6.2, -8.6, E),
    ("st_sign_tow", 5.8, -28.4, E),
):
    add(piece, x, z, d)
for z in (-4.6, 22.4, 28.8):
    add("st_bollard", 6.3, z, col=(0.08, 0.08, 0.9))
add("st_bench_sal", 4.9, 35.4, E)
add("st_bench_loan", 5.0, 10.6, E)
add("st_cash", -5.6, -26.9, W)
add("st_wire_bin", -3.75, 1.4)
add("st_wire_bin", 3.75, 36.8)
add("st_wire_bin_tipped", -3.9, -29.4, 20)
add("st_cart_tipped", 9.6, 35.4, 35)
add("st_cart", 19.6, 26.4, 110, col=(0.4, 0.4, 0.9))
add("st_steam_stack", 1.7, -30.6, y=0.006)
add("st_board_diner", -5.2, -16.6, W, col=(0.3, 0.25, 1))
add("st_board_wings", -4.9, 20.4, W + 12, col=(0.3, 0.25, 1))
add("st_sandbags", -5.6, 8.7, W, col=(1.2, 0.2, 0.4))
add("st_sandbags", 17.8, 17.0, E, col=(1.2, 0.2, 0.4))
add("picnic_table", 21.5, 29.6, 18, col=(0.9, 0.95, 0.75))
add("planter", 17.9, 24.9, E)
add("utility_cabinet", 5.4, -7.2, E, col=(0.75, 0.4, 1.4))
add("cone", 8.3, -11.6)
add("cone", 9.6, -18.3)
add("pallet", -10.4, -20.9, 5)
add("box_stack", -10.6, -24.9, 90)
add("box_stack", -16, -25.2, 70)
add("tyre_stack", 13.4, -36.4, 0)
add("container", 26, -37, 88)
for i, z in enumerate((-36.5, -39.5, -42.5, -45.5, -48.5)):
    add("st_chain_link", 6.5, z, 90)
for i, z in enumerate((-9.6, -6.6)):
    add("st_chain_link", 30.4, z + 18, 90)
# ---- the roofs, the walls
add("st_roof_unit", -13.6, -2.4, 0, 9.3)
add("st_roof_unit", -10.4, 0.8, 90, 9.3)
add("st_roof_unit", -14.5, -30, 90, 9.3)
add("st_roof_unit", -10.6, -31.6, 0, 9.3)
add("st_roof_bits", -13, 7, W, 9.9 - 0.6)
add("st_roof_bits", -12, 15, W, 6.3)
add("st_roof_unit", -11, -14, W, 3.8)
add("st_roof_unit", -11, -8.6, W, 3.8)
add("st_roof_unit", -14, -43, W, 6.4)
add("st_roof_unit", 22, -30, E, 6.9 - 1)
add("st_roof_unit", 22, -17, E, 5.9)
add("st_tarp_roof", -10, 22.6, W, 4.3)
add("st_ghost_sign", -13, -25.90, 0, 4.4)
add("st_tag_a", -17.4, -25.86, 0, 1.0)
add("st_tag_a", 29.86, 12.6, 90, 0.7)
add("st_tag_d", 28, -19.0 + 8.05, 0, 1.4)
add("st_porch_flag", -5.98, 11.8, W, 3.9)
add("st_ads", -5.92, -28.0, W, 0.9)
# ---- the vehicles
for k, x, z, d in (
    ("taxi", -1.72, -5.4, 180),
    ("van", -1.62, 8.8, 180),
    ("finned", -13.2, 40.4, 90),
    ("wagon", -13.2, 45.2, 90),
    ("suv", -13.0, 36.0, 270),
    ("pickup", 14.1, 13.2, 0),
    ("pickup_white", 8.6, -13.6, 12),
    ("muscle_blue", -1.70, -37.6, 180),
    ("sedan", 1.72, 3.6, 0),
    ("power", 1.6, 34.4, 0),
    ("old", 27.2, -14.4 + 6.8, 80),
    ("moving", 23.6, 42.2, 95),
):
    add("st_car_" + k, x, z, d)
add("st_scooter", -5.3, 1.0, 20)
add("st_scooter", -5.2, 1.7, 48)
add("st_car_bus", 9.6, -39.6 + 0.2, 8)
# ---- what the storm left: enough to believe it, no more
for piece, x, z, d in (
    ("torn_a", -1.0, 27.8, 80),
    ("torn_c", 2.0, 14.2, 200),
    ("torn_a", -4.8, -11.4, 300),
    ("torn_b", 22.8, 32.4, 10),
    ("torn_b", 26.0, 1.4, 190),
    ("straw_a", 28.6, -12.0, 0),
    ("straw_a", 29.4, 18.2, 60),
    ("straw_c", 28.2, 38.4, 30),
    ("straw_b", 2.84, 37.5, 90),
    ("straw_b", -2.84, 28.0, 90),
    ("straw_c", 12.2, -34.4, 20),
    ("straw_a", -28.5, -20.6, 80),
    ("straw_b", 2.84, -30.0, 90),
    ("torn_c", 13.4, 39.0, 330),
):
    add("st_" + piece, x, z, d, y=0.02)
for z in range(-46, 48, 8):
    for x in (-2.78, 2.78):
        if pick.random() < 0.8:
            add("st_leaves_gutter", x, z + pick.uniform(-2, 2), 90, y=0.03)
for k, x, z, d in (
    ("a", -4.4, 10.8, 20),
    ("b", 4.6, -9.6, 80),
    ("a", 4.4, 34.6, 0),
    ("c", -0.6, 28.4, 50),
    ("a", 2.2, 13.2, 120),
    ("b", 4.3, 41.4, 30),
    ("c", 12.8, 41, 0),
    ("c", 25, 30, 90),
    ("a", 13.6, 43.4, 200),
    ("b", 0, 48.6, 0),
    ("b", 1.6, -44, 60),
    ("c", -10, -23, 0),
):
    add("st_leaves_" + k, x, z, d, y=0.022)
for x, z in ((-8.2, 34.0), (-7.8, 42.4), (-9.0, 47.2), (20, 24.4)):
    add("st_leaves_bloom", x, z, pick.randrange(360), y=0.02)
add("st_mud_a", -4.4, 19.4, 88, y=0.024)
add("st_mud_b", 14.8, -9.4, 30, y=0.01)
add("st_mud_a", 4.4, -30.4, 92, y=0.024)
for x, z in ((2.84, 23.2), (-2.84, 23.2), (2.84, -12.4)):
    add("st_drift", x, z, 90, y=0.034)
add("st_loose_wire", 4.9, -16.2, 200)
for x, z in ((3.4, -14.6), (5.6, -14.0), (3.3, -17.0)):
    add("cone", x, z)
for x, z in ((-5.4, -8), (-9, -21.4), (-13, -24), (17.0, -10.4), (19, 26)):
    add("litter_" + pick.choice("abc"), x, z, pick.randrange(360), y=0.02)


def indoors(x, z):
    return 17.8 < x < 31.4 and 9 < z < 19 or 15.4 < x < 30.6 and -39.4 < z < -6.8 or -28 < x < -5.6


for _ in range(60):
    x, z, kind, turn = (
        pick.choice((pick.uniform(28.6, 33), pick.uniform(8, 29), pick.uniform(-31, -28))),
        pick.uniform(-50, 50) if _ % 2 else pick.uniform(37, 51),
        pick.choice("aabc"),
        pick.randrange(360),
    )
    if not indoors(x, z):
        add("grass_" + kind, x, z, turn, stretch=(1.3, 1.3, 1.3))
for _ in range(14):
    add("bush_" + pick.choice("abc"), pick.uniform(30, 33.5), pick.uniform(-50, 50), pick.randrange(360))
lay(add, block, s, LOW)
# ---- the wires
for a, c in zip(P, P[1:]):
    add("power_wires", 4.9, a, 0, 9.2, stretch=(1, 1, (c - a) / 25))


def span(a, c):
    d = [c[i] - a[i] for i in range(3)]
    run = math.hypot(d[0], d[2])
    L = math.hypot(run, d[1])
    yaw, pitch = math.degrees(math.atan2(d[0], d[2])), -math.degrees(math.atan2(d[1], run))
    k = key(s.label("wire"))
    s.used.add(("service_wire", False))
    s.raw(
        f'[entities.{k}]\nprefab = "service_wire"\n\n[entities.{k}.changed.".".Transform]\ntranslation = {v(*a)}\nrotation = {aim(yaw, pitch)}\nstretch = {v(1, 1, L / 12)}\n'
    )


for a, c in (
    ((4.9, 8.3, -16.2), (-6.2, 9.0, -30)),
    ((4.9, 8.3, -5), (-6.4, 3.6, -10)),
    ((4.9, 8.3, 4.6), (-6.1, 9.4, 1)),
    ((4.9, 8.3, 4.6), (-6.1, 9.6, 8)),
    ((4.9, 8.3, 24.4), (-6.2, 4.3, 24)),
    ((4.9, 8.3, 24.4), (18.4, 3.7, 14)),
    ((4.9, 8.3, -16.2), (16, 6.8, -15)),
    ((4.9, 8.3, 37.6), (-12, 6.2, 36)),
    ((4.9, 8.3, 4.6), (31.2, 8.8, 9.5)),
):
    span(a, c)
# ---- the street's own lights
s.light(15.2, 2.6, -23.0, (1.0, 0.55, 0.18), 20, 9, "PowerOff", name="case lamp")
for i, z in enumerate((6.5, 12, 17.5)):
    s.light(12, 4.25, z, (1.0, 0.93, 0.86), 330, 14, spot=(0, -90, 0.7, 1.35, i == 1))
s.light(6.1, 7.2, 21.0, (1.0, 0.12, 0.30), 170, 15)
for i, z in enumerate((-45, -31.2, 0, 14.0, 31.2, 45.5)):
    s.light(-2.15, 6.55, z, (1.0, 0.56, 0.20), 520, 22, spot=(0, -90, 0.6, 1.2, i in (2, 4)))
for z in (-13, 26.8):
    s.light(2.15, 6.55, z, (1.0, 0.56, 0.20), 520, 22, spot=(0, -90, 0.6, 1.2, False))
s.light(-4.6, 3.3, -42, (0.62, 0.08, 1.0), 190, 15)
s.light(-12.0, 4.2, 40.5, (0.10, 0.85, 0.78), 75, 17)
s.write()
print(len(s.out), "entities")
