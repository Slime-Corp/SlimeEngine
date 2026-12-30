"""The wood of the ravine behind the station: its ground and its creek, trees that grew close together, tall and bare below, what grows in their shade, what the town built there."""

import relief
from trees import *

MATERIALS.update(
    {
        "litter": P(0.165, 0.098, 0.052, r=1),
        "trail": P(0.36, 0.165, 0.088, r=1),
        "fern a": P(0.085, 0.165, 0.036, r=1),
        "fern b": P(0.060, 0.125, 0.030, r=1),
        "brown leaf a": P(0.27, 0.135, 0.050, r=1),
        "brown leaf b": P(0.19, 0.092, 0.038, r=1),
        "brown leaf c": P(0.36, 0.215, 0.085, r=1),
        "bark wood a": P(0.245, 0.205, 0.165, r=0.95),
        "bark wood b": P(0.180, 0.148, 0.118, r=0.95),
        "bark wood c": P(0.340, 0.315, 0.265, r=0.95),
        "bark wood d": P(0.275, 0.252, 0.210, r=0.95),
        "bark sycamore": P(0.390, 0.365, 0.300, r=0.95),
        "bark birch": P(0.290, 0.225, 0.175, r=0.95),
        "creek water": P(0.260, 0.122, 0.048, r=0.72),
        "clay bank": P(0.300, 0.118, 0.058, r=1),
        "deck wood": P(0.255, 0.215, 0.165, r=0.9),
        "ivy a": P(0.050, 0.110, 0.030, r=1),
        "ivy b": P(0.075, 0.145, 0.040, r=1),
        "granite pale": P(0.285, 0.272, 0.250, r=0.95),
        "granite dark": P(0.185, 0.180, 0.165, r=0.95),
        "park brown": P(0.105, 0.058, 0.034, r=0.8),
        "park cream": P(0.72, 0.66, 0.50, r=0.8),
        "moss log": P(0.075, 0.115, 0.032, r=1),
    }
)
GREENS = {
    "oak": ("oak a", "oak a", "oak b", "plane b", "oak c"),
    "tulip": ("plane a", "plane a", "plane b", "plane c"),
    "beech": ("plane c", "locust b", "plane a", "locust a"),
}


def tall(m, seed, high, thick, kind, bark, bare=0.45, wide=0.2, limbs=13, per=6, leaf=0.25, ivy=0):
    """A tree of a wood: a long trunk, dead stubs where the shade killed its low limbs, a crown that begins high."""
    pick = random.Random(seed)
    n = 9
    lean = noise(pick, 0.022)
    path = [
        Vector((lean.x * high * t * t + 0.12 * math.sin(3 * t + seed), lean.y * high * t * t, high * t * 0.94 - 0.1))
        for t in (k / n for k in range(n + 1))
    ]
    size = [thick * (1 - 0.80 * (k / n) ** 1.15) for k in range(n + 1)]
    rod(m, path, size, bark, 11, 0.45)

    def on(t):
        i = min(n - 1, int(t * n))
        f = t * n - i
        return path[i].lerp(path[i + 1], f), size[i] + (size[i + 1] - size[i]) * f

    for _ in range(5):
        p, r = on(pick.uniform(0.2, bare))
        a = pick.uniform(0, math.tau)
        d = Vector((math.cos(a), math.sin(a), pick.uniform(-0.1, 0.35)))
        L = pick.uniform(0.25, 1.3)
        rod(m, [p, p + d * L * 0.6, p + d * L + UP * 0.05], [0.035, 0.022, 0.009], bark, 4)
    S = {
        1: (4, 38, 0.60, 0.12, 0.07, 4),
        2: (4, 44, 0.56, 0.17, 0.04, 3),
        3: (0, 0, 0, 0.22, 0.0, 2),
        "bark": bark,
        "flare": 0,
        "lean": 0.0,
        "limbs": [],
        "from": 0.45,
    }
    tips = []
    turn = pick.uniform(0, math.tau)
    for k in range(limbs):
        t = bare + (0.985 - bare) * ((k + 0.5) / limbs) ** 0.85
        p, r = on(t)
        turn += 2.4 + pick.uniform(-0.3, 0.3)
        up = (t - bare) / (1 - bare)
        L = high * wide * (1.1 - 0.62 * up**1.8) * pick.uniform(0.75, 1.15)
        d = Vector((math.cos(turn), math.sin(turn), 0.32 + 1.0 * up))
        grow(m, pick, p, d, L * 0.62, max(0.02, r * 0.42), 1, S, tips)
    leafy(m, pick, tips, per, leaf, GREENS[kind], 0.24, wide=0.62, droop=0.25)
    for k in range(6):  # its roots
        a = k * math.tau / 6 + pick.uniform(-0.3, 0.3)
        d = Vector((math.cos(a), math.sin(a), 0))
        L = thick * pick.uniform(2.0, 3.2)
        rod(m, [d * thick * 0.6 + UP * 0.34 * L, d * (thick * 0.9 + L * 0.3) + UP * 0.07, d * (thick + L * 0.75) - UP * 0.06], [thick * 0.36, thick * 0.27, thick * 0.1], bark, 5)
    c = Crown((0, 0, 0.6), 0.2)
    for _ in range(90):  # moss at its foot
        a, z = pick.gauss(0.6, 0.9), abs(pick.gauss(0, 0.45))
        o = Vector((math.cos(a), math.sin(a), 0))
        s = Vector((-o.y, o.x, 0)) * pick.uniform(0.04, 0.09)
        b = o * (thick * (1.12 if z < 0.3 else 1.02) + 0.02) + UP * z
        c.blade([b - s, b - UP * 0.05, b + s, b + UP * 0.07], pick.choice(("moss log", "moss log", "oak c")), 0.6)
    for _ in range(int(ivy * 330)):  # ivy that climbs it, thinner as it goes
        z = ivy * pick.random() ** 1.5
        p, r = on(min(0.9, z / high))
        a = pick.uniform(0, math.tau) if z < ivy * 0.6 else pick.gauss(1.0, 0.8)
        o = Vector((math.cos(a), math.sin(a), 0))
        q = Vector((p.x, p.y, max(0.03, p.z + 0.1))) + o * (r + pick.uniform(0.02, 0.12))
        w = (noise(pick, 0.6) - UP + o * 0.4).normalized()
        u = w.cross(o + noise(pick, 0.2)).normalized()
        Z = pick.uniform(0.09, 0.16)
        c.blade([q, q + w * Z * 0.45 + u * Z * 0.5, q + w * Z, q + w * Z * 0.45 - u * Z * 0.5], pick.choice(("ivy a", "ivy a", "ivy b")), 0.3)
    c.into(m)
    m.solid(-thick, thick, -thick, thick, 0, 5)


def sapling(m, seed, high):
    """What waits for a giant to fall: a stem no thicker than a wrist, its leaves in flat layers."""
    pick = random.Random(seed)
    bend = noise(pick, 0.05)
    path = [Vector((bend.x * high * t * t, bend.y * high * t * t, high * t - 0.05)) for t in (k / 6 for k in range(7))]
    rod(m, path, [0.034 * high / 4 * (1.05 - k / 6.6) for k in range(7)], "bark street", 6)
    c = Crown((bend.x * high * 0.4, bend.y * high * 0.4, high * 0.45), 0.7)
    for k in range(int(5 * high)):
        t = pick.uniform(0.24, 1.0)
        i = min(5, int(t * 6))
        p = path[i].lerp(path[i + 1], t * 6 - i)
        a = k * 2.4 + pick.uniform(-0.4, 0.4)
        L = high * 0.30 * (1.15 - t) * pick.uniform(0.7, 1.15) + 0.18
        d = Vector((math.cos(a), math.sin(a), 0.30))
        q = p + d * L * 0.5
        e = p + d * L - UP * 0.10 * L
        rod(m, [p, q, e], [0.010, 0.007, 0.003], "bark street", 3)
        side = d.cross(UP).normalized()
        for j in range(int(9 + L * 17)):
            f = pick.uniform(0.25, 1.05)
            s = 1 if j % 2 else -1
            b = p.lerp(e, f) + noise(pick, 0.03)
            w = (d * pick.uniform(0.4, 0.9) + side * s * pick.uniform(0.5, 1.0) - UP * pick.uniform(0.02, 0.32)).normalized()
            u = w.cross(UP + noise(pick, 0.28)).normalized()
            Z = pick.uniform(0.11, 0.19)
            c.blade([b, b + w * Z * 0.5 + u * Z * 0.30, b + w * Z, b + w * Z * 0.5 - u * Z * 0.30], pick.choice(GREENS["beech"]))
    c.into(m)


def shrub(m, seed, high=1.3, spread=0.9):
    """A thicket: many stems from the ground, dark leaves to the foot."""
    pick = random.Random(seed)
    c = Crown((0, 0, high * 0.15), 0.9)
    for k in range(15):
        a = k * 2.4 + pick.uniform(-0.4, 0.4)
        out = pick.uniform(0.15, 1) * spread
        b = Vector((math.cos(a) * 0.16, math.sin(a) * 0.16, -0.02))
        e = Vector((math.cos(a) * out, math.sin(a) * out, high * (1.12 - 0.55 * (out / spread) ** 2) * pick.uniform(0.8, 1.1)))
        q = b.lerp(e, 0.5) + noise(pick, 0.05) + UP * 0.08
        rod(m, [b, q, e], [0.013, 0.009, 0.003], "bark oak", 3)
        for _ in range(38):
            f = pick.uniform(0.25, 1.03)
            p = (b.lerp(q, f * 2) if f < 0.5 else q.lerp(e, f * 2 - 1)) + noise(pick, 0.09)
            c.sprig(pick, p, pick.uniform(0.08, 0.13), ("oak a", "oak b", "myrtle a", "plane b"), 2, wide=0.55, droop=0.1)
    c.into(m)


def fern(c, pick, x, y, size):
    for k in range(9):
        a = k * 2.4 + pick.uniform(-0.3, 0.3)
        d = Vector((math.cos(a), math.sin(a), 0))
        side = Vector((-d.y, d.x, 0))
        L = size * pick.uniform(0.75, 1.1)
        paint = pick.choice(("fern a", "fern a", "fern b"))

        def at(t):
            return Vector((x, y, 0.01)) + d * L * t + UP * L * (1.25 * t - 1.05 * t * t)

        for j in range(1, 11):
            t = j / 10.5
            w = L * 0.24 * math.sin(math.pi * min(1, t * 0.92 + 0.12)) + 0.008
            p = at(t)
            for s in (-1, 1):
                c.blade([p - d * L * 0.04, p + d * L * 0.045, p + side * s * w + d * L * 0.05 - UP * w * 0.25], paint, 0.55)


def floor(m, seed, side=3.2, ferns=3, young=2, twigs=9, leaves=150):
    """A square of the wood's floor: last year's leaves, twigs, ferns, seedlings. Squares lie side by side, each turned."""
    pick = random.Random(seed)
    h = side / 2 + 0.25
    for i in range(leaves):
        x, y = pick.uniform(-h, h), pick.uniform(-h, h)
        s, a = pick.uniform(0.05, 0.105), pick.uniform(0, math.tau)
        z = 0.006 + 0.00004 * i
        lift = pick.uniform(0.008, 0.045)
        u = (math.cos(a) * s, math.sin(a) * s)
        m.add(
            [(x - u[0], y - u[1], z), (x + u[1] * 0.5, y - u[0] * 0.5, z + lift), (x + u[0], y + u[1], z + lift * 0.4), (x - u[1] * 0.5, y + u[0] * 0.5, z)],
            [(0, 1, 2, 3)],
            pick.choice(("brown leaf a", "brown leaf a", "brown leaf b", "brown leaf c", "straw b")),
        )
    for _ in range(90):  # the straw of the pines
        x, y, a, q = pick.uniform(-h, h), pick.uniform(-h, h), pick.uniform(0, math.pi), pick.uniform(0.07, 0.13)
        z = 0.012 + pick.uniform(0, 0.02)
        m.add([(x - math.cos(a) * q, y - math.sin(a) * q, z), (x - math.sin(a) * 0.005, y + math.cos(a) * 0.005, z), (x + math.cos(a) * q, y + math.sin(a) * q, z + 0.004)], [(0, 1, 2)], pick.choice(("straw a", "straw c", "straw c")))
    for _ in range(twigs):
        p = Vector((pick.uniform(-h, h), pick.uniform(-h, h), 0.015))
        a, L = pick.uniform(0, math.tau), pick.uniform(0.25, 0.9)
        d = Vector((math.cos(a), math.sin(a), 0))
        rod(m, [p, p + d * L * 0.5 + noise(pick, 0.02) + UP * 0.02, p + d * L], [0.010, 0.008, 0.004], "bark oak", 3)
    c = Crown((0, 0, -1.2))
    for _ in range(ferns):
        fern(c, pick, pick.uniform(-h, h) * 0.8, pick.uniform(-h, h) * 0.8, pick.uniform(0.38, 0.72))
    for _ in range(young):
        p = Vector((pick.uniform(-h, h) * 0.9, pick.uniform(-h, h) * 0.9, 0))
        top = p + noise(pick, 0.05) + UP * pick.uniform(0.18, 0.5)
        rod(m, [p, top], [0.005, 0.002], "bark street", 3)
        for _ in range(6):
            c.sprig(pick, p.lerp(top, pick.uniform(0.5, 1)), pick.uniform(0.06, 0.1), GREENS["beech"], 2, wide=0.6, droop=0.1)
    if c.v:
        c.into(m)


def log(m, seed, L=6.5, r=0.27):
    """A trunk that fell long ago: its bark goes, moss takes its back."""
    pick = random.Random(seed)
    n = 9
    pts = [Vector((-L / 2 + L * k / n, 0.12 * math.sin(k * 0.8), r * 0.82 + 0.02 * math.sin(k * 1.7))) for k in range(n + 1)]
    rod(m, pts, [r * (1 - 0.38 * k / n) * pick.uniform(0.96, 1.04) for k in range(n + 1)], "bark wood b", 12)
    c = Crown((0, 0, -0.4))
    for _ in range(420):
        t = pick.uniform(0, n - 0.01)
        i = int(t)
        p = pts[i].lerp(pts[i + 1], t - i)
        q = r * (1 - 0.38 * t / n) * 1.0
        a = pick.gauss(math.pi / 2, 0.55)
        o = Vector((0, math.cos(a), math.sin(a)))
        u = Vector((1, 0, 0)) * pick.uniform(0.05, 0.13)
        w = o.cross(Vector((1, 0, 0))) * pick.uniform(0.04, 0.10)
        b = p + o * (q + 0.012)
        c.blade([b - u, b - w, b + u, b + w], pick.choice(("moss log", "moss log", "oak c")), 0.5)
    for k in range(5):
        fern(c, pick, pick.uniform(-L / 2, L / 2), pick.choice((-1, 1)) * pick.uniform(0.35, 0.6), pick.uniform(0.3, 0.5))
    c.into(m)
    for k in range(4):
        p = pts[2 + k * 2 - (k == 3)]
        a = pick.uniform(0.3, 2.7)
        d = Vector((0.4, math.cos(a), math.sin(a))).normalized()
        rod(m, [p, p + d * pick.uniform(0.4, 0.9)], [0.05, 0.03], "bark wood b", 6)
    m.solid(-L / 2, L / 2, -r, r, 0, 0.55)


def stump(m, seed):
    pick = random.Random(seed)
    rod(m, [(0, 0, -0.05), (0, 0, 0.18), (0.01, 0, 0.44)], [0.40, 0.33, 0.31], "bark wood b", 13, 0.5)
    m.cyl(0.29, 0.012, (0.01, 0, 0.44), "fresh wood", sides=13)
    m.solid(-0.33, 0.33, -0.33, 0.33, 0, 0.45)


def gate(m, shut=False):
    """Where the fence opens: two posts, a leaf of wire, left open against it or `shut`."""
    for x in (-0.95, 0.95):
        m.cyl(0.045, 2.0, (x, 0, 0), "steel", sides=10)
        m.ball(0.052, (x, 0, 2.0), "steel", sides=8)
    m.tube([(-0.95, 0, 1.94), (0.95, 0, 1.94)], 0.022, "steel", 6)
    for s in (-1, 1):
        m.tube([(s * 1.5, 0, 1.8), (s * 0.95, 0, 1.8)], 0.02, "steel", 6)
        for k in range(1, 5):
            m.tube([(s * (0.95 + k * 0.11), 0, 0.05), (s * (0.95 + k * 0.11), 0, 1.8)], 0.004, "steel", 3)
        m.cyl(0.03, 1.86, (s * 1.5, 0, 0), "steel", sides=8)
        m.solid(min(s * 0.92, s * 1.5), max(s * 0.92, s * 1.5), -0.05, 0.05, 0, 1.8)
    with m.turned((0, 0, 90 if shut else 0), (0.95, 0, 0)):  # the leaf turns about the right post
        for z in (0.12, 1.0, 1.75):
            m.tube([(0, 0, z), (0.03, -1.75, z)] if not shut else [(0, 0, z), (0, 1.86, z)], 0.017, "steel", 6)
        far = 1.86 if shut else -1.75
        m.tube([(0, far, 0.12), (0, far, 1.75)], 0.017, "steel", 6)
        for k in range(1, 16):
            m.tube([(0, far * k / 16, 0.12), (0, far * k / 16, 1.75)], 0.004, "steel", 3)
    if shut:
        m.solid(-0.95, 0.95, -0.05, 0.05, 0, 1.75)
    else:
        m.solid(0.92, 1.02, -1.78, -0.05, 0, 1.75)


def kudzu(m, seed, wide=4.6, deep=2.6, high=2.0, count=1150):
    """The vine that ate the edge of every wood here: a green blanket thrown over whatever stood below."""
    pick = random.Random(seed)
    bumps = [(pick.uniform(-wide / 2.4, wide / 2.4), pick.uniform(-deep / 3.4, deep / 3.4), pick.uniform(0.55, 1.0), pick.uniform(0.5, 1.0)) for _ in range(7)]

    def top(x, y):
        z = max(b[2] * math.exp(-((x - b[0]) ** 2 + (y - b[1]) ** 2) / (2 * b[3] ** 2)) for b in bumps)
        rim_ = max(0, 1 - (2 * x / wide) ** 4) * max(0, 1 - (2 * y / deep) ** 4)
        return high * z * rim_

    n, k = 14, 9
    v = [(x, y, max(0, top(x, y) - 0.14)) for j in range(k + 1) for i in range(n + 1) for x, y in ((-wide / 2 + wide * i / n, -deep / 2 + deep * j / k),)]
    m.add(v, [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(k) for i in range(n)], "kudzu shade")
    c = Crown((0, 0, -high * 0.3), 0.8)
    for _ in range(count):
        x, y = pick.uniform(-wide / 2, wide / 2) * 1.03, pick.uniform(-deep / 2, deep / 2) * 1.05
        z = top(x, y)
        e = 0.05
        o = Vector((top(x - e, y) - top(x + e, y), top(x, y - e) - top(x, y + e), 2 * e)).normalized()
        vine_leaves(c, pick, Vector((x, y, z + pick.uniform(-0.03, 0.07))), o, pick.uniform(0.13, 0.23))
    c.into(m)
    m.solid(-wide * 0.42, wide * 0.42, -deep * 0.34, deep * 0.34, 0, 1.3)


def granite(m, seed, wide, deep, high):
    """The rock under the whole city, where it comes up: pale, rounded, split, moss in its hollows."""
    pick = random.Random(seed)
    n, k = 20, 8
    o = [pick.uniform(0, 6) for _ in range(6)]
    cuts = [(pick.uniform(0, math.tau), pick.uniform(0.62, 0.86)) for _ in range(5)]
    v = []

    def at(i, j):
        a = math.tau * i / n
        b = math.pi / 2 * j / k
        r = 1 + 0.10 * math.sin(2 * a + o[0]) + 0.07 * math.sin(3 * a + o[1] + b) + 0.045 * math.sin(7 * a + o[2] + 3 * b)
        f = math.cos(b) ** 0.55 * r
        x, y = math.cos(a) * f, math.sin(a) * f
        for c_, far_ in cuts:  # it splits along flat faces
            over = x * math.cos(c_) + y * math.sin(c_) - far_
            if over > 0:
                x, y = x - math.cos(c_) * over * 0.9, y - math.sin(c_) * over * 0.9
        z = math.sin(b) ** 0.9 * (1 + 0.16 * math.sin(2 * a + o[3]) * math.cos(b)) + 0.05 * math.sin(5 * x + o[4]) * math.sin(6 * y + o[5])
        return Vector((x * wide / 2, y * deep / 2, high * z - 0.10))

    for j in range(k):
        v += [tuple(at(i, j)) for i in range(n)]
    v.append((0.05, 0.02, high * 0.98 - 0.06))
    faces = [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for j in range(k - 1) for i in range(n)]
    crown = [((k - 1) * n + i, (k - 1) * n + (i + 1) % n, k * n) for i in range(n)]
    m.add(v, faces + crown, "granite pale")
    for _ in range(20):  # lichen, and where the rain runs
        i, j = pick.uniform(0, n), pick.uniform(0.3, k - 1.6)
        q = [at(i + a, j + b) for a, b in ((-0.5, -0.3), (0.35, -0.25), (0.5, 0.5), (-0.3, 0.6))]
        m.add([tuple(p + Vector((p.x, p.y, 0.8)).normalized() * 0.012) for p in q], [(0, 1, 2, 3)], "granite dark")
    c = Crown((0, 0, -0.6))
    for _ in range(520):
        i, j = pick.gauss(n * 0.3, 3.2), abs(pick.gauss(k * 0.75, 1.6))
        p = at(i, min(j, k - 0.3))
        u = noise(pick)
        u.z *= 0.25
        w = u.cross(UP).normalized() * pick.uniform(0.03, 0.07)
        u = u.normalized() * pick.uniform(0.04, 0.09)
        p = p + UP * 0.015
        c.blade([p - u, p - w, p + u, p + w], pick.choice(("moss log", "moss log", "oak c")), 0.5)
    c.into(m)
    m.solid(-wide * 0.46, wide * 0.46, -deep * 0.44, deep * 0.44, 0, high)


def park_sign(m):
    """The board of a city park: brown planks between two posts, cream letters, the hours."""
    for x in (-0.98, 0.98):
        m.box((0.13, 0.13, 1.75), (x, 0, 0), "park brown")
        m.box((0.17, 0.17, 0.05), (x, 0, 1.75), "park brown")
    m.box((1.84, 0.06, 0.92), (0, 0, 0.66), "park brown")
    m.box((1.74, 0.012, 0.012), (0, -0.036, 1.50), "park cream")
    m.box((1.74, 0.012, 0.012), (0, -0.036, 0.72), "park cream")
    m.text("LEDGER WOODS", (0, -0.036, 1.18), 0.19, "park cream", "plain", 0.012, wide=1.6)
    m.text("CITY OF NEW SLIME  PARKS & RECREATION", (0, -0.036, 1.05), 0.062, "park cream", "plain", 0.010, wide=1.6)
    m.text("OPEN 6 AM TO 11 PM", (0, -0.036, 0.90), 0.068, "park cream", "plain", 0.010, wide=1.6)
    m.text("DOGS ON LEASH   NO DUMPING", (0, -0.036, 0.79), 0.050, "park cream", "plain", 0.010, wide=1.6)
    m.solid(-1.05, 1.05, -0.08, 0.08, 0, 1.75)


# ---- the ravine: its ground, its water, what the town built in it
def ravine_ground(m):
    """The slopes and the floor, at the heights that one walks on; leaves cover all but the creek's banks and the paths."""
    grid = relief.beyond()

    def paint(x, z, steep):
        if x < 32.9:
            return "earth"
        wander = 0.35 * math.sin(x * 2.1 + z * 0.9) + 0.35 * math.sin(z * 2.7 - x * 1.3)
        far, _ = relief.from_creek(x, z)
        if far < 2.3 + 0.5 * wander:
            return "clay bank"
        return "clay bank" if steep > 0.52 + 0.12 * wander else "litter"

    def patch(z0, z1, side):
        nx, nz = round((88 - 32) / side), round((z1 - z0) / side)
        at = [(32 + i * side, z0 + j * side) for j in range(nz + 1) for i in range(nx + 1)]
        tops = [grid.at(x, z) for x, z in at]
        faces = {}
        for j in range(nz):
            for i in range(nx):
                k = j * (nx + 1) + i
                four = (k, k + 1, k + nx + 2, k + nx + 1)
                x, z = at[k][0] + side / 2, at[k][1] + side / 2
                if in_culvert(x, z) or all(tops[c] == 0 for c in four) and x > 33 and z > 70:
                    continue
                low, high = min(tops[c] for c in four), max(tops[c] for c in four)
                faces.setdefault(paint(x, z, (high - low) / side), []).append(four[::-1])
        for name, some in faces.items():
            used = sorted({c for f in some for c in f})
            new = {c: i for i, c in enumerate(used)}
            m.add([(at[c][0], -at[c][1], tops[c]) for c in used], [tuple(new[c] for c in f) for f in some], name)

    patch(-140, -64, 2)
    patch(-52, 63, 0.5)
    patch(73, 141, 2)
    for k, line in enumerate(relief.PATHS.values()):
        trail(m, line, k)


def trail(m, line, k):
    """The bare clay of a path over the leaves: its edges wander, and it lies on the slopes as they are."""
    grid = relief.beyond()
    across = 5
    v = []
    for i, (x, z, _) in enumerate(line):
        a, b = line[max(0, i - 1)], line[min(len(line) - 1, i + 1)]
        long = math.dist(a[:2], b[:2]) or 1
        sx, sz = (b[1] - a[1]) / long, -(b[0] - a[0]) / long
        left = 0.62 + 0.14 * math.sin(i * 0.9 + k) + 0.10 * math.sin(i * 0.37 + 2 * k)
        right = 0.62 + 0.14 * math.sin(i * 0.8 + 3 * k) + 0.10 * math.sin(i * 0.41 + 5)
        for j in range(across):
            t = j / (across - 1)
            u = -left + (left + right) * t
            px, pz = x + sx * u, z + sz * u
            v.append((px, -pz, grid.at(px, pz) + (0.012 if j in (0, across - 1) else 0.035) + 0.002 * k))
    faces = [
        (i * across + j, i * across + j + 1, (i + 1) * across + j + 1, (i + 1) * across + j)
        for i in range(len(line) - 1)
        if all(math.dist(line[i][:2], at) > 3.5 for at in relief.BRIDGES)
        for j in range(across - 1)
    ]
    m.add(v, faces, "trail")


def in_culvert(x, z):
    """Where the ground is open above a culvert's mouth, under the slab that covers it."""
    return abs(x - relief.CULVERT) < 2.6 and any(
        -0.1 < (at - z) * looks < 1.2 or -1.2 < (at - z) * looks <= 0 for at, looks, _ in relief.PORTALS.values()
    )


def creek(m):
    """The water: the clay of the storm still in it, so that one does not see its bed."""
    left, right = [], []
    line = relief.BED
    for i, (x, z) in enumerate(line):
        a, b = line[max(0, i - 1)], line[min(len(line) - 1, i + 1)]
        long = math.dist(a, b)
        sx, sz = (b[1] - a[1]) / long, -(b[0] - a[0]) / long
        y = relief.creek_bed(z) + relief.hills(x, z) + 0.26
        left.append((x - sx * 2.1, -(z - sz * 2.1), y))
        right.append((x + sx * 2.1, -(z + sz * 2.1), y))
    n = len(line)
    m.add(left + right, [(i, i + 1, n + i + 1, n + i) for i in range(n - 1)], "creek water")


def culvert(m, first, last, wide, high, paint, edge, arched):
    """A culvert from one of its walls to the other, seen through; its wings hold the bank back; bars before its mouth."""
    c = relief.CULVERT
    half = wide / 2
    n = 10
    if arched:
        spring = high - half * 0.8
        curve = [(half * math.cos(math.pi * k / n), spring + half * 0.8 * math.sin(math.pi * k / n)) for k in range(n + 1)]
    else:
        curve = [(half - wide * k / n, high) for k in range(n + 1)]
    ring = [(half, 0), *curve, (-half, 0)]
    ends = [relief.PORTALS[name] for name in (first, last)]
    v = []
    for at, _, _ in ends:
        v += [(c + x, -at, relief.creek_bed(at) - 0.05 + y) for x, y in ring]
    k = len(ring)
    m.add(v, [(i, i + 1, k + i + 1, k + i) for i in range(k - 1)] + [(k + i, k + i + 1, i + 1, i) for i in range(k - 1)], paint)
    for at, looks, top in ends:
        foot = relief.creek_bed(at) - 0.5
        up = relief.creek_bed(at) - 0.05
        out = 2.3
        with m.turned((0, 0, 0 if looks > 0 else 180), (c, -at, 0)):  # its front towards -y
            front = [(-out, -0.02, foot), (-half, -0.02, foot), (half, -0.02, foot), (out, -0.02, foot), (-out, -0.02, top + 0.5), (out, -0.02, top + 0.5)]
            m.add([front[0], front[1], (-half, -0.02, top + 0.5), front[4]], [(0, 1, 2, 3)], paint)
            m.add([front[2], front[3], front[5], (half, -0.02, top + 0.5)], [(0, 1, 2, 3)], paint)
            for (x0, y0), (x1, y1) in zip(curve[::-1], curve[::-1][1:]):
                m.add([(x0, -0.02, up + y0), (x1, -0.02, up + y1), (x1, -0.02, top + 0.5), (x0, -0.02, top + 0.5)], [(0, 1, 2, 3)], paint)
                if arched:  # the stones of the arch
                    a, b = Vector((x0, 0, y0)), Vector((x1, 0, y1))
                    o = Vector((0, 0, spring))
                    p, q = a + (a - o).normalized() * 0.34, b + (b - o).normalized() * 0.34
                    m.add([(d.x, -0.05, up + d.z) for d in (a, b, q, p)], [(0, 1, 2, 3)], edge)
            m.box((2 * out + 0.5, 0.55, 0.25), (0, 0.2, top + 0.5), edge)
            m.box((2 * out + 0.4, 1.7, 0.5), (0, 0.85, top - 0.1), edge)
            m.solid(-out, out, -0.75, 0.3, foot, top + 0.6)
            for s in (-1, 1):  # the wings
                for i in range(6):
                    t0, t1 = i * 0.85, (i + 1) * 0.85
                    fall = (top + 0.45) - 0.5 * (t0 + t1) / 2 * 1.02
                    a, b = (s * (out - 0.35 + 0.9 * t0), -t0), (s * (out - 0.35 + 0.9 * t1), -t1)
                    turn = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
                    long = math.dist(a, b)
                    if fall < foot + 0.7:
                        break
                    with m.turned((0, 0, turn), ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 0)):
                        m.box((long + 0.05, 0.34, fall - foot), (0, 0, foot), paint)
                        m.box((long + 0.08, 0.44, 0.12), (0, 0, fall), edge)
                        m.solid(-long / 2, long / 2, -0.17, 0.17, foot, fall + 0.12)
            for i in range(7):  # the bars that stop what a flood carries
                x = -half + wide * (i + 0.5) / 7
                m.tube([(x, -0.62, up - 0.2), (x, -0.10, up + high * 0.94)], 0.022, "rust dark", 5)


def culverts(m):
    culvert(m, "rail north", "rail south", 3.0, 2.4, "city brick", "city stone", True)
    culvert(m, "road north", "road south", 3.8, 2.8, "city concrete", "city stone", False)
    # The parapets of the cross street above, the walks beside it.
    for z, s in ((62.95, 1), (73.05, -1)):
        m.box((26, 0.3, 1.0), (62, -z, 0), "city concrete")
        m.box((26, 0.42, 0.14), (62, -z, 1.0), "city stone")
        for x in range(51, 75, 4):
            m.box((0.5, 0.4, 1.0), (x, -z, 0), "city stone")
        m.box((56, 1.5, 0.14), (61, -(z + s * 1.0), 0), "paving b")


def footbridge(m):
    """The bridge of the path: two beams, planks, a rail on each side. Its deck's top is at 0."""
    long, wide = 7.4, 1.5
    pick = random.Random(5)
    for s in (-1, 1):
        m.box((long, 0.14, 0.32), (0, s * 0.52, -0.38), "deck wood")
        m.box((0.7, 2.2, 0.8), (s * (long / 2 - 0.1), 0, -0.98), "city concrete")
    n = round(long / 0.15)
    for i in range(n):
        x = -long / 2 + (i + 0.5) * long / n
        m.box((0.138, wide + pick.uniform(-0.03, 0.03), 0.05), (x, 0, -0.05 + pick.uniform(-0.003, 0.003)), "deck wood")
    for s in (-1, 1):
        for i in range(5):
            m.box((0.09, 0.09, 1.38), (-long / 2 + 0.1 + i * (long - 0.2) / 4, s * (wide / 2 + 0.02), -0.33), "deck wood")
        m.box((long, 0.14, 0.04), (0, s * (wide / 2 + 0.02), 1.05), "deck wood")
        for z in (0.35, 0.7):
            m.box((long, 0.04, 0.09), (0, s * (wide / 2 - 0.03), z), "deck wood")
        m.solid(-long / 2, long / 2, s * (wide / 2 + 0.02) - 0.05, s * (wide / 2 + 0.02) + 0.05, -0.3, 1.1)
    m.solid(-long / 2, long / 2, -wide / 2, wide / 2, -0.4, 0)


def sewer_cap(m):
    """The town's sewer, which crosses the creek in its sleeve of concrete: the path uses it. Its top is at 0."""
    m.soft((6.6, 1.1, 0.75), (0, 0, -0.75), "city concrete", 0.06)
    for s in (-1, 1):
        m.soft((0.9, 1.5, 0.9), (s * 3.2, 0, -0.92), "city concrete", 0.05)
    m.solid(-3.3, 3.3, -0.55, 0.55, -0.75, 0)


def manhole(m):
    """The chimney of a sewer that runs under the wood, above the floods."""
    m.cyl(0.60, 1.15, (0, 0, -0.1), "city concrete", sides=22)
    m.cyl(0.66, 0.16, (0, 0, 1.0), "city stone", sides=22)
    m.cyl(0.36, 0.04, (0, 0, 1.16), "rust dark", sides=20)
    m.solid(-0.55, 0.55, -0.55, 0.55, 0, 1.15)


def outfall(m):
    """Where the station's yard drains: a pipe out of the bank, the stones under it."""
    pick = random.Random(8)
    m.cyl(0.30, 1.6, (-0.8, 0, 0), "hopper grey b", axis="x", sides=18)
    m.cyl(0.25, 0.02, (0.79, 0, 0), "black", axis="x", sides=18)
    for _ in range(26):
        s = pick.uniform(0.14, 0.36)
        x = pick.uniform(0.6, 3.4)
        m.soft((s * 1.5, s * 1.2, s), (x, pick.gauss(0, 0.45), -0.45 - (x - 0.6) * 0.52), pick.choice(("granite pale", "granite dark", "ballast a")), s * 0.25)


def edge_fence(m):
    """What the mills put along their rim: a footing of granite, a fence that rusts."""
    for z0 in range(-50, 61, 3):
        with m.turned((0, 0, 0), (relief.EAST + 0.9, -z0, 0)):
            m.box((0.4, 3.0, 0.75), (0, 0, -0.35), "granite pale")
            m.cyl(0.035, 2.4, (0, 1.5, 0.3), "rust dark", sides=6)
            for k in range(12):
                m.tube([(0, -1.5 + k * 0.25, 0.42), (0, -1.5 + (k + 1) * 0.25, 2.45)], 0.004, "rust dark", 3)
                m.tube([(0, -1.5 + (k + 1) * 0.25, 0.42), (0, -1.5 + k * 0.25, 2.45)], 0.004, "rust dark", 3)
            m.tube([(0, -1.5, 2.5), (0, 1.5, 2.5)], 0.02, "rust dark", 5)


def far_wood(m, seed=371):
    """The wood where one does not go: past the two banks, along the mills' rim."""
    pick = random.Random(seed)
    grid = relief.beyond()

    def stand(x, z, r, h, k, kind, cards):
        with m.turned((0, 0, 0), (0, 0, grid.at(x, z) - 0.1)):
            far_tree(m, x, z, r, h, k, kind, cards)

    for i, (x0, x1, z0, z1, count) in enumerate(((36, 88, 76, 138, 62), (47, 80, -138, -67, 34), (90, 92, -48, 58, 7))):
        for k in range(count):
            x, z = pick.uniform(x0, x1), pick.uniform(z0, z1)
            far, _ = relief.from_creek(x, z)
            if far < 2.6:
                continue
            is_pine = far > 12 and pick.random() < 0.4
            h = pick.uniform(25, 33) if is_pine else pick.uniform(20, 30)
            close = min(abs(z - 74), abs(z + 66)) < 22
            stand(x, z, h * (0.17 if is_pine else 0.25), h, seed + i * 100 + k, "pine" if is_pine else "broad", 340 if close else 170)
        for k in range(count):
            x, z = pick.uniform(x0, x1), pick.uniform(z0, z1)
            stand(x, z, pick.uniform(1.2, 2.4), pick.uniform(1.6, 3.8), seed + 5000 + i * 100 + k, "broad", 60)


WOODS = dict(
    st_wood_oak_a=(tall, (301, 27.0, 0.42, "oak", "bark wood a", 0.44, 0.19, 14, 6, 0.32, 4.4)),
    st_wood_oak_b=(tall, (302, 23.5, 0.33, "oak", "bark wood a", 0.48, 0.19, 12, 6, 0.32)),
    st_wood_tulip_a=(tall, (303, 32.0, 0.44, "tulip", "bark wood c", 0.52, 0.15, 14, 6, 0.34)),
    st_wood_tulip_b=(tall, (304, 27.5, 0.30, "tulip", "bark wood c", 0.55, 0.14, 12, 6, 0.32, 8.0)),
    st_wood_beech=(tall, (305, 21.0, 0.27, "beech", "bark wood c", 0.32, 0.21, 13, 6, 0.28)),
    st_wood_sycamore=(tall, (306, 29.0, 0.40, "tulip", "bark sycamore", 0.42, 0.19, 13, 6, 0.36)),
    st_wood_birch=(tall, (307, 22.0, 0.20, "beech", "bark birch", 0.34, 0.18, 12, 5, 0.26)),
    st_wood_sapling_a=(sapling, (311, 4.4)),
    st_wood_sapling_b=(sapling, (312, 3.0)),
    st_wood_sapling_c=(sapling, (313, 7.2)),
    st_wood_shrub_a=(shrub, (321, 1.35, 0.95)),
    st_wood_shrub_b=(shrub, (322, 1.9, 1.1)),
    st_wood_floor_a=(floor, (331, 3.2, 7, 2)),
    st_wood_floor_b=(floor, (332, 3.2, 4, 5)),
    st_wood_floor_c=(floor, (333, 3.2, 10, 2)),
    st_wood_floor_d=(floor, (334, 3.2, 0, 2)),
    st_wood_log_a=(log, (341,)),
    st_wood_log_b=(log, (342, 4.2, 0.2)),
    st_wood_stump=(stump, (351,)),
    st_wood_gate=(gate, ()),
    st_wood_gate_shut=(gate, (True,)),
    st_wood_sign=(park_sign, ()),
    st_wood_kudzu_a=(kudzu, (381,)),
    st_wood_kudzu_b=(kudzu, (382, 6.2, 3.0, 2.8, 1700)),
    st_wood_kudzu_tree=(kudzu_pole, (383, 10.5)),
    st_wood_granite_a=(granite, (391, 3.0, 2.2, 1.05)),
    st_wood_granite_b=(granite, (392, 1.5, 1.1, 0.55)),
    st_wood_granite_c=(granite, (393, 4.4, 2.6, 0.62)),
    st_wood_ground=(ravine_ground, ()),
    st_wood_creek=(creek, ()),
    st_wood_culverts=(culverts, ()),
    st_wood_bridge=(footbridge, ()),
    st_wood_sewer=(sewer_cap, ()),
    st_wood_manhole=(manhole, ()),
    st_wood_outfall=(outfall, ()),
    st_wood_rim=(edge_fence, ()),
    st_wood_far=(far_wood, ()),
)


def add_to(T):
    T.update({n: (f, a, {}) for n, (f, a) in WOODS.items()})
