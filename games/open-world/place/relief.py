"""How the ground of New Slime rises and falls: the ravine behind the station, the hills that the town stands on, the
cut that the interstate runs in. x east, z south, in metres; the street is at 0. What is walked on and what is seen are
made of the same heights: `RAVINE` is the grid that the scene file holds, `height` what the meshes stand on.
"""

import math

# ---- the ravine: what the builders of the street left to a creek, because nothing could stand there
WEST, EAST = 33.0, 85.4  # its rims
RAIL = (-64.5, -51.5)  # the railway's bank crosses it, level with the street,
ROAD = (62.7, 73.3)  # and so does the cross street's
PORTALS = {  # the walls of the two culverts, where the creek goes in and out: their z, which way they look, the top of each wall
    "rail north": (-68.1, -1, -1.8),
    "rail south": (-47.9, 1, -1.8),
    "road north": (58.6, -1, -2.4),
    "road south": (77.4, 1, -2.4),
}
CULVERT = 62.0  # where along x they are
CREEK = (
    (62, -150), (59, -125), (63.5, -104), (60.5, -88), (62, -74), (62, -66), (62, -58), (62, -50), (61.2, -42),
    (59.0, -33), (61.5, -24), (65.6, -14), (65.0, -4), (60.8, 6), (58.6, 16), (61.4, 26), (65.8, 35), (65.0, 45),
    (61.8, 53), (62, 60), (62, 68), (62, 76), (64.5, 88), (60, 101), (63, 116), (62, 150),
)  # fmt: skip


def between(x, a, b):
    """0 below `a`, 1 above `b`, smooth in between."""
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def bend(points, step):
    """The points of a line that bends through `points`, about `step` apart."""
    out = []
    ends = [points[0], *points, points[-1]]
    for a, b, c, d in zip(ends, ends[1:], ends[2:], ends[3:]):
        k = max(1, round(math.dist(b[:2], c[:2]) / step))
        for i in range(k):
            t = i / k
            out.append(
                tuple(
                    0.5 * (2 * q + (r - p) * t + (2 * p - 5 * q + 4 * r - s) * t * t + (3 * q - p - 3 * r + s) * t**3)
                    for p, q, r, s in zip(a, b, c, d)
                )
            )
    return [*out, points[-1]]


BED = bend(CREEK, 1.0)


def creek_bed(z):
    """How deep the creek's bed is: 1 % down to the south."""
    return -4.6 - 1.2 * (z + 54) / 117


def from_creek(x, z):
    """How far a place is from the middle of the creek, and on which side: -1 to the west."""
    best, side = 1e9, 1
    for a, b in zip(BED, BED[1:]):
        if abs(a[1] - z) > 40:
            continue
        dx, dz = b[0] - a[0], b[1] - a[1]
        t = max(0.0, min(1.0, ((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz)))
        far = math.hypot(a[0] + dx * t - x, a[1] + dz * t - z)
        if far < best:
            best, side = far, 1 if x > a[0] + dx * t else -1
    return best, side


def upper(*heights, soft=0.5):
    """The highest of several slopes, which meet in a curve and not in an edge."""
    top = max(heights)
    return top + soft * math.log(sum(math.exp((h - top) / soft) for h in heights))


def wild(x, z):
    """The ravine before anyone walked in it."""
    west, east = (WEST, EAST) if -64.5 < z < 73.3 else (46.0, 80.0)
    if not west < x < east or not -139 < z < 139 or RAIL[0] < z < RAIL[1] or ROAD[0] < z < ROAD[1]:
        return 0.0
    far, side = from_creek(x, z)
    waves = 0.5 * math.sin(x * 0.29 + z * 0.13) + 0.5 * math.sin(x * 0.11 - z * 0.21 + 1.3)
    # The creek has cut its bed into the floor; on the outside of each bend its bank is a small cliff.
    floor = creek_bed(z) + 0.95 * between(far, 0.9, 2.5) + 0.05 * max(0.0, far - 2.5) + 0.28 * waves * between(far, 3, 7)
    # To the west lies what was tipped to make the station's yard level; to the east the hill as it was.
    fill = -(x - west - 0.4 * (1 + math.sin(z / 7.0) * math.sin(z / 3.1))) / 1.75
    hill = -(east - 0.6 - x) / (2.9 + 0.7 * math.sin(z / 13.0 + 1))
    slopes = [floor, fill, hill]
    for name, (at, looks, _) in PORTALS.items():
        bank = {"rail north": RAIL[0], "rail south": RAIL[1], "road north": ROAD[0], "road south": ROAD[1]}[name]
        before = (z - at) * looks  # how far one stands in front of the wall
        if (z - bank) * looks <= 0 or before > 40 or before < -8:
            continue
        # Between the culvert's wings the bank is held back; behind its wall it is whole.
        if before >= 0 and abs(x - CULVERT) < 2.6 + 0.9 * before:
            continue
        slopes.append(-(z - bank) * looks / (2.0 if "rail" in name else 1.75))
    fade = 1 - between(abs(z), 112, 138)
    return min(0.0, upper(*slopes)) * fade


# ---- the paths: x, z, and the height where it is chosen
ENTRY = [(32.4, 32.0, 0.0), (34.2, 31.6, -0.15), (36.0, 27.9, -0.75), (37.4, 21.5, -1.55), (39.0, 14.5, -2.35), (42.0, 8.5, -3.0), (45.2, 5.0, None)]  # fmt: skip
LOOP = [(45.2, 5.0, None), (46.0, 14.0, None), (48.4, 21.5, None), (53.2, 25.6, None), (57.9, 26.0, -4.15), (61.4, 26.0, -4.15), (65.0, 26.0, -4.15), (69.6, 22.4, None), (72.0, 14.0, None), (72.8, 3.0, None), (71.4, -9.0, None), (68.6, -20.0, None), (63.6, -28.0, -3.95), (60.2, -28.4, -3.95), (56.6, -28.2, -3.9), (51.6, -23.5, None), (48.0, -14.0, None), (45.6, -4.0, None), (45.2, 5.0, None)]  # fmt: skip
SOUTH = [(48.4, 21.5, None), (46.8, 31.0, None), (47.2, 41.0, None), (48.6, 48.5, -3.45), (46.4, 54.0, -2.2), (43.6, 58.2, -1.15), (47.0, 61.9, -0.12)]  # fmt: skip
SPUR = [(48.6, 48.5, -3.45), (53.0, 53.0, None), (57.6, 56.4, None)]
BRIDGES = ((61.4, 26.0), (60.6, -28.3))  # where the paths cross the water


def trodden(points):
    """A path, its height where none was chosen: the ground's, evened over some steps."""
    line = bend([p[:2] for p in points], 0.8)
    chosen = {min(range(len(line)), key=lambda i: math.dist(line[i], p[:2])): p[2] for p in points if p[2] is not None}
    raw = [wild(*p) for p in line]
    n = len(raw)
    even = [sum(raw[max(0, i - 6) : i + 7]) / len(raw[max(0, i - 6) : i + 7]) for i in range(n)]
    marks = sorted(chosen)
    out = []
    for i, y in enumerate(even):
        a = max((k for k in marks if k <= i), default=None)
        b = min((k for k in marks if k >= i), default=None)
        if a is not None and b is not None and b - a < 16:
            y = chosen[a] if a == b else chosen[a] + (chosen[b] - chosen[a]) * (i - a) / (b - a)
        else:
            for k in (a, b):
                if k is not None and abs(k - i) < 10:
                    y += (chosen[k] - y) * (1 - between(abs(k - i), 0, 10))
        out.append((*line[i], y))
    return out


PATHS = {name: trodden(points) for name, points in dict(entry=ENTRY, loop=LOOP, south=SOUTH, spur=SPUR).items()}


def nearest_path(x, z):
    """How far the nearest path is, and how high it runs there."""
    best = (1e9, 0.0)
    for line in PATHS.values():
        for a, b in zip(line, line[1:]):
            if abs(a[0] - x) > 6 or abs(a[1] - z) > 6:
                continue
            dx, dz = b[0] - a[0], b[1] - a[1]
            t = max(0.0, min(1.0, ((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz + 1e-9)))
            far = math.hypot(a[0] + dx * t - x, a[1] + dz * t - z)
            if far < best[0]:
                best = (far, a[2] + (b[2] - a[2]) * t)
    return best


def ravine_at(x, z):
    """The ravine, the paths trodden into its slopes."""
    h = wild(x, z)
    if h == 0.0:
        return h
    far, y = nearest_path(x, z)
    if far < 2.4 and all(math.dist((x, z), at) > 3.3 for at in BRIDGES):
        h += (y - h) * (1 - between(far, 0.75, 2.4))
    return h


class Grid:
    """Heights at every metre, and what is between them, as the rules of the game read it (`Relief`)."""

    def __init__(self, x0, x1, z0, z1, high=ravine_at):
        self.x0, self.z0, self.columns, self.rows = x0, z0, x1 - x0 + 1, z1 - z0 + 1
        self.heights = [round(high(x, z), 3) + 0.0 for z in range(z0, z1 + 1) for x in range(x0, x1 + 1)]

    def at(self, x, z):
        u, w = x - self.x0, z - self.z0
        if not (0 <= u <= self.columns - 1 and 0 <= w <= self.rows - 1):
            return 0.0
        i, j = min(int(u), self.columns - 2), min(int(w), self.rows - 2)
        u, w = u - i, w - j
        k = j * self.columns + i
        h = self.heights
        return (h[k] * (1 - u) + h[k + 1] * u) * (1 - w) + (h[k + self.columns] * (1 - u) + h[k + self.columns + 1] * u) * w


_grids = {}


def ravine():
    """The part that is walked, from the railway's bank to the cross street's."""
    return _grids.setdefault("walked", None) or _grids.update(walked=Grid(32, 86, -52, 63)) or _grids["walked"]


def beyond():
    """All of it, with what is only seen, past the two culverts: there the town's hills carry it."""
    return _grids.setdefault("all", None) or _grids.update(all=Grid(32, 88, -140, 140, lambda x, z: ravine_at(x, z) + hills(x, z))) or _grids["all"]


def hills(x, z):
    """How much the town's hills lift the ravine: nothing where one walks."""
    return 0.0 if RAIL[0] < z < 75 else town(x, z)


# ---- the town
def interstate(x):
    """Where the interstate runs, in a cut: its z at `x`."""
    return 372 + 26 * math.sin(x / 330 - 0.4) - x * 0.03


CUT = 6.2


def town(x, z):
    """The hills of the town: level at the street, the railway and the crossing."""
    level_z = between(abs(z + 58), 8, 24)  # the railway keeps its level through all of it
    west = 1.6 * between(-x, 37, 62) + 3.0 * between(-x, 60, 125)
    west *= level_z * (1 - between(z, 150, 260))
    east = 3.6 * between(x, 100, 175) * level_z * (1 - between(z, 190, 280))
    north = 5.5 * between(-z, 74, 190) * (1 - between(abs(x), 200, 420) * 0.5)
    north *= 0.25 + 0.75 * between(abs(x), 6, 40)
    h = west + east + north
    far = math.hypot(x, z)
    open_ = between(far, 190, 460)
    if open_:
        waves = 3.0 * math.sin(x / 96 + 1.1) * math.sin(z / 118 + 0.4) + 1.8 * math.sin(x / 61 - z / 83)
        waves *= 1 - between(-(abs(x) - 60), 0, 40) * between(z, 0, 60) * (1 - between(z, 460, 700))
        h += open_ * waves
        h += 18 * between(z, 620, 1650) + 24 * between(math.hypot(x, z), 1900, 5200)
        h += 14 * between(x, 260, 1100) * between(z, -900, -200)
        h += 12 * between(-x, 700, 2200)
    if z > 250:
        off = abs(z - interstate(x))
        h += (-CUT - h) * (1 - between(off, 25, 37))
    return h


def height(x, z):
    """How high the ground is, anywhere."""
    if 32 <= x <= 88 and -140 <= z <= 140:
        return beyond().at(x, z)
    return town(x, z)
