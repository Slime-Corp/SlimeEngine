"""Where everything of the wood stands: in the ravine between the station's yard, the railway and the cross street. x east, z south."""

import math
import random

from relief import BRIDGES, CULVERT, PORTALS, from_creek, nearest_path, ravine

WALKED = (33.4, 85.0, -51.0, 62.0)


def scatter(pick, box, gap, tries, taken, free):
    """Points no nearer than `gap` to one another nor to what is `taken` (x, z, how far), where `free` allows."""
    out = []
    for _ in range(tries):
        p = (pick.uniform(*box[:2]), pick.uniform(*box[2:]))
        if not free(p):
            continue
        if any(math.dist(p, q[:2]) < max(gap, q[2]) for q in taken) or any(math.dist(p, q) < gap for q in out):
            continue
        out.append(p)
    return out


def lay(add, block, s, low):
    pick = random.Random(91)
    ground = ravine()

    def turn():
        return pick.randrange(360)

    def slope(x, z, over=1.2):
        """How much the ground rises along x and along z, over a square of twice `over`."""
        return (
            (ground.at(x + over, z) - ground.at(x - over, z)) / 2 / over,
            (ground.at(x, z + over) - ground.at(x, z - over)) / 2 / over,
        )

    def laid(piece, x, z, deg=0, y=0, **more):
        """What lies on the ground, as the ground leans."""
        add(piece, x, z, deg, y, slope=slope(x, z), **more)

    def sunk(piece, x, z, wide, deg=0, y=0):
        """What stands upright on a slope, deep enough that none of its foot, `wide` across, hangs above it."""
        foot = [(x + wide * math.cos(t) / 2, z + wide * math.sin(t) / 2) for t in (math.tau * k / 16 for k in range(16))]
        add(piece, x, z, deg, y + min(0.0, min(ground.at(*p) for p in foot) - ground.at(x, z)))

    path = lambda p: nearest_path(*p)[0]
    creek = lambda p: from_creek(*p)[0]
    mouths = [(CULVERT, at + 3 * looks, 5.5) for at, looks, _ in PORTALS.values()]
    steep = lambda p: math.hypot(*slope(*p, 0.8))

    # ---- the ground, the water, what the town built
    for piece in ("ground", "creek", "culverts", "rim", "far"):
        s.put("st_wood_" + piece, 0, 0, 0)
    (bx, bz), (nx, nz) = BRIDGES
    s.put("st_wood_bridge", bx, -4.15, bz)
    s.put("st_wood_sewer", nx, -3.95, nz)
    sunk("st_wood_manhole", 68.0, -14.6, 1.2)
    sunk("st_wood_manhole", 69.4, 42.0, 1.2)
    add("st_wood_outfall", 35.0, 18.0, y=-0.15)
    add("st_wood_gate", 32.6, 32.0, 90)
    s.put("st_wood_gate_shut", 47.0, 0, 62.55, 0)
    add("st_wood_sign", 49.6, 61.6, 170)
    add("bench", 46.0, 24.0, 118, col=(0.9, 0.21, 0.48))
    add("bin", 34.4, 33.6, col=(0.28, 0.28, 0.9))
    # The fences on the two banks: what closes the wood is seen, never felt alone.
    for x in range(34, 86, 3):
        s.put("st_chain_link", x, 0, -51.6, 0)
        if x < 45 or x > 75:
            s.put("st_chain_link", x, 0, 62.55, 0)
    s.put("st_chain_link", 45, 0, 62.55, 0, stretch=(1 / 3, 1, 1))  # to the gate, and from it to the parapet
    s.put("st_chain_link", 50, 0, 62.55, 0)
    block(32.6, 85.6, -52, -51.4, low, -0.1)
    block(32.6, 85.6, 62.4, 62.7, low, -0.1)

    # ---- the trees: each kind where it grows
    def kind(p):
        x, z = p
        rim = min(x - 33, 85.4 - x, z + 51.5, 62.7 - z)
        if creek(p) < 6.5:
            return pick.choice(("sycamore", "sycamore", "birch", "birch", "tulip_b"))
        if rim < 6:
            return pick.choice(("PINE", "PINE", "oak_b", "oak_a"))
        if x > 70:
            return pick.choice(("beech", "beech", "oak_a", "tulip_a", "oak_b"))
        return pick.choice(("tulip_a", "tulip_a", "tulip_b", "oak_a", "oak_b", "beech"))

    held = [*mouths, (46.0, 24.0, 3.0), (68, -14.6, 2.4), (69.4, 42, 2.4), (35, 18, 3), (47, 61, 4), (33, 32, 3.4)]
    big = scatter(pick, WALKED, 6.8, 6000, held, lambda p: path(p) > 1.5 and creek(p) > 2.7 and steep(p) < 0.75)
    for x, z in big:
        k = kind((x, z))
        h = pick.uniform(0.86, 1.1)
        if k == "PINE":
            q = h * 1.75  # those of a wood grew twice as tall as those of a yard, on a trunk hardly thicker
            add("st_pine_" + pick.choice("abc"), x, z, turn(), y=-0.15, stretch=(h * 1.25, q, h * 1.25))
        else:
            add("st_wood_" + k, x, z, turn(), y=-0.12, stretch=(h, h, h))
    trunks = [(x, z, 0) for x, z in big] + held  # as far from them as from one another
    young = scatter(pick, WALKED, 2.9, 3000, trunks, lambda p: path(p) > 1.7 and creek(p) > 2.6)
    for x, z in young:
        h = pick.uniform(0.75, 1.25)
        add("st_wood_sapling_" + pick.choice("aabcc"), x, z, turn(), y=-0.05, stretch=(h, h, h))

    # ---- what takes the light at the edges, what bears the shade within
    def edge(p):
        return min(p[0] - 33, 85.4 - p[0], p[1] + 51.5, 62.7 - p[1])

    shrubs = scatter(
        pick, WALKED, 1.5, 4200, trunks,
        lambda p: path(p) > 2.5 and creek(p) > 2.4 and (edge(p) < 3.2 or pick.random() < 0.10),
    )  # fmt: skip
    for x, z in shrubs:
        h = pick.uniform(0.7, 1.2)
        add("st_wood_shrub_" + pick.choice("ab"), x, z, turn(), y=-0.08, stretch=(h, h, h))
    count = 0
    for i in range(17):
        for j in range(36):
            x, z = 34.4 + i * 3.1, -50 + j * 3.15
            if creek((x, z)) < 3.4 or path((x, z)) < 1.8 or steep((x, z)) > 0.62:
                continue
            x, z = x + pick.uniform(-0.25, 0.25), z + pick.uniform(-0.25, 0.25)
            laid("st_wood_floor_" + pick.choice("aabbccd"), x, z, pick.choice((0, 90, 180, 270)), y=0.012 + 0.0005 * (count % 7))
            count += 1
    for x, z, k, d in ((41.4, -12, "a", 24), (52, -36, "b", 78), (77, 34, "a", 100), (54.6, 36, "b", 10), (43, 40, "a", 140), (76.6, -34, "b", 60), (57.4, 9.6, "a", 74), (71, 50, "b", 20)):
        laid("st_wood_log_" + k, x, z, d)
    for x, z, d in ((50, 9, 0), (74.4, -22, 40), (42.6, -28, 90), (56.4, 44, 200)):
        add("st_wood_stump", x, z, d)
    for x, z, k, d in ((68.4, 8.4, "a", 20), (78.4, -6, "c", 200), (55.6, -8, "b", 0), (52.6, 14, "a", 60), (76, 22, "c", 130), (40.8, 50, "b", 70), (66.6, -36, "a", 10)):
        laid("st_wood_granite_" + k, x, z, d, y=-0.12)
    # Kudzu takes the banks that have the sun: the railway's, and the corner behind the station.
    for x, z, k, d in ((38, -48.6, "b", 0), (45, -48.4, "a", 0), (51.6, -48.4, "b", 180), (73, -48.6, "a", 0), (79.4, -48.4, "b", 0), (35.6, 46, "a", 90), (35.8, 52, "b", 90), (36.6, 58.6, "a", 40), (35.4, -20, "b", 90), (35.4, -42, "a", 90)):
        laid("st_wood_kudzu_" + k, x, z, d, y=-0.05)
    for x, z in [p for p in big if edge(p) < 5][::4]:
        add("st_wood_kudzu_tree", x, z, turn(), y=-0.1)
    # What the storm left on the paths.
    for x, z, d in ((44.6, 10, 40), (50.6, 24, 10), (71.6, 8, 80), (66, -25, 0), (46.6, -9, 60), (47, 36, 20)):
        laid("st_leaves_" + pick.choice("abc"), x, z, d, y=0.03)
    laid("st_torn_b", 47.4, -13.4, 60, y=0.04)
    laid("st_torn_a", 72.6, 17.0, 20, y=0.04)
    add("st_cart_tipped", 37.8, 40, 35, y=0.05)
    print("wood:", len(big), "trees,", len(young), "young,", len(shrubs), "shrubs,", count, "squares of floor")
