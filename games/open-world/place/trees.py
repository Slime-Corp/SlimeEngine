"""What grows in a Southern American town: live oaks and their moss, London planes, honey locusts, crape myrtles, palmettos, pines, kudzu."""

from core import *

MATERIALS.update(
    {
        "bark oak": P(0.125, 0.100, 0.080, r=0.95),
        "bark plane": P(0.36, 0.34, 0.26, r=0.85),
        "bark plane b": P(0.20, 0.20, 0.14, r=0.9),
        "bark plane c": P(0.50, 0.47, 0.37, r=0.85),
        "bark locust": P(0.13, 0.105, 0.085, r=0.95),
        "bark myrtle": P(0.42, 0.30, 0.20, r=0.6),
        "bark palm": P(0.27, 0.23, 0.185, r=0.95),
        "bark palm b": P(0.18, 0.145, 0.11, r=0.95),
        "bark pine": P(0.21, 0.115, 0.075, r=0.95),
        "bark pine b": P(0.13, 0.075, 0.055, r=0.95),
        "fresh wood": P(0.62, 0.44, 0.25, r=0.85),
        "oak a": P(0.040, 0.072, 0.022, r=1),
        "oak b": P(0.028, 0.052, 0.018, r=1),
        "oak c": P(0.070, 0.105, 0.032, r=1),
        "moss": P(0.23, 0.245, 0.185, r=1),
        "moss b": P(0.17, 0.185, 0.14, r=1),
        "plane a": P(0.072, 0.128, 0.034, r=1),
        "plane b": P(0.050, 0.096, 0.028, r=1),
        "plane c": P(0.105, 0.165, 0.046, r=1),
        "bark street": P(0.165, 0.145, 0.120, r=0.95),
        "bark street b": P(0.095, 0.082, 0.068, r=0.95),
        "straw a": P(0.33, 0.155, 0.060, r=1),
        "straw b": P(0.25, 0.115, 0.048, r=1),
        "straw c": P(0.40, 0.21, 0.09, r=1),
        "locust a": P(0.155, 0.215, 0.045, r=1),
        "locust b": P(0.115, 0.170, 0.036, r=1),
        "locust c": P(0.225, 0.265, 0.060, r=1),
        "myrtle a": P(0.055, 0.105, 0.034, r=1),
        "myrtle b": P(0.075, 0.130, 0.042, r=1),
        "bloom a": P(0.62, 0.085, 0.235, r=1),
        "bloom b": P(0.72, 0.165, 0.325, r=1),
        "bloom c": P(0.50, 0.050, 0.175, r=1),
        "palm a": P(0.095, 0.150, 0.055, r=1),
        "palm b": P(0.065, 0.112, 0.042, r=1),
        "palm dead": P(0.31, 0.215, 0.115, r=1),
        "needle a": P(0.050, 0.092, 0.034, r=1),
        "needle b": P(0.072, 0.120, 0.040, r=1),
        "needle c": P(0.036, 0.068, 0.028, r=1),
        "kudzu a": P(0.075, 0.165, 0.030, r=1),
        "kudzu b": P(0.052, 0.122, 0.024, r=1),
        "kudzu c": P(0.115, 0.215, 0.045, r=1),
        "kudzu shade": P(0.016, 0.036, 0.010, r=1),
    }
)
UP = Vector((0, 0, 1))


def noise(pick, k=1):
    return Vector((pick.gauss(0, k), pick.gauss(0, k), pick.gauss(0, k)))


def rod(m, pts, radii, paint, sides=6, flare=0):
    """A branch that thins along its points."""
    pts = [Vector(p) for p in pts]
    v = []
    u = None
    for i, p in enumerate(pts):
        d = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        u = (d.cross(Vector((0.3, 1, 0.1))) if u is None else u - d * u.dot(d)).normalized()
        w = d.cross(u)
        for k in range(sides):
            a = math.tau * k / sides
            r = radii[i] * (1 + (flare * (0.5 + 0.5 * math.cos(a * 5)) if i == 0 else 0))
            v.append(tuple(p + (u * math.cos(a) + w * math.sin(a)) * r))
    n = len(pts)
    m.add(
        v,
        [
            (
                sides * i + k,
                sides * i + (k + 1) % sides,
                sides * (i + 1) + (k + 1) % sides,
                sides * (i + 1) + k,
            )
            for i in range(n - 1)
            for k in range(sides)
        ]
        + [tuple(range(sides * (n - 1), sides * n))],
        paint,
    )


class Crown:
    """The leaves of a tree: their normals look out of the crown, so that it takes the light as one mass."""

    def __init__(self, centre, squash=1):
        self.v, self.f, self.p, self.n, self.c, self.s = [], [], [], [], Vector(centre), squash

    def blade(self, pts, paint, own=0.35):
        i = len(self.v)
        self.v += [tuple(q) for q in pts]
        self.f.append(tuple(range(i, i + len(pts))))
        self.p.append(paint)
        mid = sum((Vector(q) for q in pts), Vector()) / len(pts)
        out = mid - self.c
        out.z *= self.s
        face = (Vector(pts[1]) - Vector(pts[0])).cross(Vector(pts[2]) - Vector(pts[0])).normalized()
        if face.dot(out) < 0:
            self.f[-1] = tuple(reversed(self.f[-1]))
            face = -face
        self.n.append(tuple((out.normalized() * (1 - own) + face * own + UP * 0.18).normalized()))

    def sprig(self, pick, at, size, paints, leaves=3, long=1.0, wide=0.5, droop=0.2):
        d = (noise(pick) - UP * droop).normalized()
        side = d.cross(noise(pick)).normalized()
        for k in range(leaves):
            a = (k - (leaves - 1) / 2) * 1.0
            w = d * math.cos(a) + side * math.sin(a)
            u = w.cross(d.cross(side) + noise(pick, 0.35)).normalized()
            L = size * long * pick.uniform(0.8, 1.15)
            b = size * wide * 0.5
            self.blade(
                [at, at + w * L * 0.5 + u * b, at + w * L, at + w * L * 0.5 - u * b], pick.choice(paints)
            )

    def into(self, m):
        mesh = bpy.data.meshes.new("leaves")
        at = m.at
        mesh.from_pydata([tuple(at @ Vector(q)) for q in self.v], [], self.f)
        paints = sorted(set(self.p))
        index = {p: i for i, p in enumerate(paints)}
        for p in paints:
            mesh.materials.append(material(p))
        mesh.polygons.foreach_set("material_index", [index[p] for p in self.p])
        mesh.polygons.foreach_set("use_smooth", [True] * len(self.f))
        mesh.update()
        turn = at.to_3x3()
        mesh.normals_split_custom_set(
            [tuple((turn @ Vector(n)).normalized()) for f, n in zip(self.f, self.n) for _ in f]
        )
        o = bpy.data.objects.new("leaves", mesh)
        bpy.context.scene.collection.objects.link(o)
        m.extra.append(o)


def grow(m, pick, p, d, L, r, level, S, tips, keep=None):
    """A limb, then those that leave it. S: one row of settings per level: how many children, their angle, their length, wander, rise, steps."""
    kids, angle, ratio, wander, rise, steps = S[level]
    pts, radii = [p], [r]
    end = r * (0.72 if kids else 0.35)
    d = d.normalized()
    at = [(p, d, r)]
    for i in range(steps):
        d = (d + noise(pick, wander) + UP * rise + Vector((S["lean"], 0, 0))).normalized()
        p = p + d * L / steps
        q = r + (end - r) * (i + 1) / steps
        pts.append(p)
        radii.append(q)
        at.append((p, d, q))
    if not keep or keep(pts[-1]):
        rod(
            m,
            pts,
            radii,
            S["bark"],
            9 if r > 0.16 else 6 if r > 0.05 else 4 if r > 0.018 else 3,
            S["flare"] if level == 0 else 0,
        )
    S["limbs"].append((level, pts, radii))
    if level + 1 not in S:
        tips += [(q, e) for q, e, _ in at[1:]]
        return
    turn = pick.uniform(0, math.tau)
    for k in range(kids):
        t = 1 if k < 2 else pick.uniform(S.get("from", 0.35), 0.95)
        i = min(len(at) - 2, int(t * steps - 1e-6))
        f = t * steps - i
        q = at[i][0].lerp(at[i + 1][0], f)
        e = at[i + 1][1]
        rr = at[i + 1][2]
        turn += 2.4 + pick.uniform(-0.35, 0.35)
        u = e.cross(Vector((0.2, 0.9, 0.3))).normalized()
        w = e.cross(u)
        a = math.radians(angle * pick.uniform(0.7, 1.25))
        aside = u * math.cos(turn) + w * math.sin(turn)
        grow(
            m,
            pick,
            q,
            e * math.cos(a) + aside * math.sin(a),
            L * ratio * pick.uniform(0.78, 1.2) * (1 if k < 2 else 1.15 - 0.3 * t),
            rr * (0.78 if kids < 4 else 0.62),
            level + 1,
            S,
            tips,
            keep,
        )


def crown_of(tips):
    c = sum((t[0] for t in tips), Vector()) / len(tips)
    c.z -= 0.8
    return c


def leafy(m, pick, tips, per, size, paints, spread, **k):
    c = Crown(crown_of(tips))
    for p, d in tips:
        for _ in range(per):
            c.sprig(pick, p + noise(pick, spread), size * pick.uniform(0.75, 1.25), paints, **k)
    c.into(m)
    return c


def water_oak(m, seed, spread=1.0):
    """The old oak of yards and lots: a short thick trunk, a dark crown as wide as it is tall."""
    pick = random.Random(seed)
    S = {
        0: (5, 46, 1.05, 0.05, 0.08, 4),
        1: (5, 36, 0.62, 0.13, 0.07, 5),
        2: (5, 42, 0.54, 0.18, 0.05, 4),
        3: (4, 44, 0.55, 0.22, 0.03, 3),
        4: (0, 0, 0, 0.25, 0.0, 2),
        "bark": "bark oak",
        "flare": 0.45,
        "lean": 0.015,
        "limbs": [],
        "from": 0.6,
    }
    tips = []
    grow(m, pick, Vector((0, 0, -0.1)), Vector((0.05, 0.02, 1)), 3.3 * spread, 0.36 * spread, 0, S, tips)
    leafy(m, pick, tips, 6, 0.21, ("oak a", "oak a", "oak b", "oak b", "oak c"), 0.17, wide=0.5, droop=0.1)
    m.solid(-0.36, 0.36, -0.36, 0.36, 0, 4)


def willow_oak(m, seed, high=1.0):
    """The oak of the walks: a straight grey trunk, fine twigs, leaves as narrow as a willow's."""
    pick = random.Random(seed)
    S = {
        0: (6, 42, 0.62, 0.025, 0.05, 5),
        1: (5, 38, 0.60, 0.10, 0.10, 4),
        2: (5, 42, 0.55, 0.15, 0.06, 3),
        3: (3, 45, 0.55, 0.2, 0.02, 2),
        4: (0, 0, 0, 0.2, -0.04, 2),
        "bark": "bark street",
        "flare": 0.3,
        "lean": 0.01,
        "limbs": [],
        "from": 0.62,
    }
    tips = []
    grow(m, pick, Vector((0, 0, -0.1)), UP, 4.4 * high, 0.20 * high, 0, S, tips)
    for l, pts, rr in S["limbs"]:  # the furrows of its bark
        if l:
            continue
        for a, b, r0, r1 in zip(pts, pts[1:], rr, rr[1:]):
            for _ in range(16):
                t = pick.random()
                c = a.lerp(b, t)
                r = (r0 + (r1 - r0) * t) * 1.015
                f = pick.uniform(0, math.tau)
                L = pick.uniform(0.1, 0.32)
                m.add(
                    [
                        (c.x + math.cos(f + q) * r, c.y + math.sin(f + q) * r, c.z + h)
                        for q, h in ((-0.05, 0), (0.05, -0.02), (0.04, L), (-0.03, L + 0.03))
                    ],
                    [(0, 1, 2, 3)],
                    "bark street b",
                )
    leafy(m, pick, tips, 9, 0.17, ("plane a", "plane a", "plane b", "plane c"), 0.21, wide=0.27, droop=0.45)
    m.solid(-0.2, 0.2, -0.2, 0.2, 0, 5)


def honey_locust(m, seed, high=1.0):
    """A light shade: fine leaves in layers, through which the sky shows."""
    pick = random.Random(seed)
    S = {
        0: (5, 38, 0.85, 0.04, 0.04, 4),
        1: (5, 40, 0.60, 0.13, 0.05, 4),
        2: (5, 48, 0.55, 0.16, 0.0, 3),
        3: (3, 50, 0.6, 0.2, -0.02, 2),
        4: (0, 0, 0, 0.2, -0.06, 2),
        "bark": "bark locust",
        "flare": 0.12,
        "lean": 0.02,
        "limbs": [],
        "from": 0.55,
    }
    tips = []
    grow(m, pick, Vector((0, 0, -0.1)), UP, 2.9 * high, 0.125 * high, 0, S, tips)
    c = Crown(crown_of(tips), 0.6)
    for p, d in tips:
        for _ in range(3):
            a = p + noise(pick, 0.20)
            w = d + noise(pick, 0.5)
            w.z = w.z * 0.6 - 0.15
            w.normalize()
            s = w.cross(UP + noise(pick, 0.45)).normalized()
            L = pick.uniform(0.34, 0.52)
            paint = pick.choice(("locust a", "locust a", "locust b", "locust c"))
            for k in range(4):
                q = a + w * L * (k + 0.3) / 4 - UP * 0.02 * k * k
                for j in (-1, 1):
                    c.blade(
                        [
                            q,
                            q + (s * j + w * 0.4) * L * 0.36 + w * 0.05,
                            q + (s * j + w * 0.4) * L * 0.36 - w * 0.05,
                        ],
                        paint,
                    )
    c.into(m)
    m.solid(-0.14, 0.14, -0.14, 0.14, 0, 4)


def crape_myrtle(m, seed, high=1.0):
    """Several smooth stems from one foot, and flowers from June to the storms."""
    pick = random.Random(seed)
    S = {
        0: (3, 26, 0.72, 0.05, 0.05, 4),
        1: (4, 30, 0.62, 0.10, 0.07, 3),
        2: (4, 34, 0.6, 0.15, 0.05, 2),
        3: (0, 0, 0, 0.15, 0.0, 2),
        "bark": "bark myrtle",
        "flare": 0.1,
        "lean": 0.01,
        "limbs": [],
        "from": 0.5,
    }
    tips = []
    n = 5
    for k in range(n):
        a = math.tau * k / n + pick.uniform(-0.3, 0.3)
        grow(
            m,
            pick,
            Vector((math.cos(a) * 0.12, math.sin(a) * 0.12, -0.05)),
            Vector((math.cos(a) * 0.36, math.sin(a) * 0.36, 1)),
            1.75 * high,
            0.055 * high,
            0,
            S,
            tips,
        )
    leafy(m, pick, tips, 3, 0.15, ("myrtle a", "myrtle a", "myrtle b"), 0.10, wide=0.6)
    top = sorted(tips, key=lambda t: -(t[0].z + 0.35 * (t[0].xy.length)))[: len(tips) // 4]
    b = Crown(crown_of(tips))
    for p, d in top:
        d = (d + UP * 0.8).normalized()
        for k in range(26):
            t = pick.random()
            b.sprig(
                pick,
                p + d * t * 0.30 + noise(pick, 0.055 * (1.15 - t)),
                0.052,
                ("bloom a", "bloom a", "bloom b", "bloom c"),
                2,
                wide=1.0,
            )
    b.into(m)
    m.solid(-0.2, 0.2, -0.2, 0.2, 0, 2.4)


def pine(m, seed, high=17.0):
    """A loblolly: a long bare trunk in red plates, a small open crown."""
    pick = random.Random(seed)
    lean = pick.uniform(-0.03, 0.05)
    path = [
        Vector((lean * high * t * t, 0.1 * math.sin(4 * t + seed), high * t))
        for t in (k / 9 for k in range(10))
    ]
    rod(m, path, [0.27 * (1 - 0.82 * t) for t in (k / 9 for k in range(10))], "bark pine", 10, 0.25)
    c = Crown((lean * high * 0.6, 0, high * 0.74), 0.7)
    for k in range(90):
        t = pick.uniform(0.01, 0.62)
        i = min(8, int(t * 9))
        p = path[i].lerp(path[i + 1], t * 9 - i)
        r = 0.27 * (1 - 0.82 * t) * 1.015
        f = pick.uniform(0, math.tau)
        W, H = pick.uniform(0.25, 0.5), pick.uniform(0.12, 0.3)
        m.add(
            [
                tuple(p + Vector((math.cos(f + a) * r, math.sin(f + a) * r, h)))
                for a, h in ((-W, -H), (W, -H), (W, H), (-W, H))
            ],
            [(0, 1, 2, 3)],
            "bark pine b",
        )
    for k in range(7):
        z = high * pick.uniform(0.30, 0.55)
        a = pick.uniform(0, math.tau)
        i = int(z / high * 9)
        p = path[i].lerp(path[i + 1], z / high * 9 - i)
        rod(
            m,
            [p, p + Vector((math.cos(a), math.sin(a), 0.1)) * pick.uniform(0.3, 1.1)],
            [0.03, 0.012],
            "bark pine b",
            4,
        )
    for k in range(30):
        t = 0.56 + 0.43 * (k / 30) ** 0.9
        i = min(8, int(t * 9))
        p = path[i].lerp(path[i + 1], t * 9 - i)
        a = k * 2.4 + pick.uniform(-0.3, 0.3)
        L = high * 0.20 * (1.12 - ((t - 0.56) / 0.44) ** 1.6) * pick.uniform(0.7, 1.15) + 0.3
        d = Vector((math.cos(a), math.sin(a), pick.uniform(0.0, 0.35) + (t - 0.56)))
        pts = [p]
        for s in range(4):
            d = d.normalized() + noise(pick, 0.13) + UP * 0.07
            p = p + d.normalized() * L / 4
            pts.append(p)
        rod(
            m,
            pts,
            [0.05 * (1.3 - t), 0.036 * (1.3 - t), 0.028 * (1.3 - t), 0.018 * (1.3 - t), 0.010],
            "bark pine b",
            4,
        )
        for q in (pts[2], pts[3], pts[4], pts[4]) if t < 0.97 else (pts[4],):
            for _ in range(5):
                e = q + noise(pick, 0.38)
                m.tube([tuple(q), tuple(e)], 0.008, "bark pine b", 3)
                paint = pick.choice(("needle a", "needle a", "needle b", "needle c"))
                for _ in range(16):
                    w = (noise(pick) + UP * 0.5 + (e - q)).normalized()
                    s = w.cross(noise(pick)).normalized() * 0.024
                    R = pick.uniform(0.26, 0.40)
                    c.blade([e - s, e + s, e + w * R], paint, 0.15)
    c.into(m)
    m.solid(-0.28, 0.28, -0.28, 0.28, 0, 6)


def vine_leaves(c, pick, at, normal, size):
    """A leaf of kudzu: three broad leaflets that hang."""
    side = normal.cross(UP)
    side = side.normalized() if side.length > 0.05 else Vector((1, 0, 0))
    down = normal.cross(side).normalized()
    down = down if down.z < 0 else -down
    paint = pick.choice(("kudzu a", "kudzu a", "kudzu b", "kudzu c"))
    for a in (-1.25, 0, 1.25):
        w = (down * math.cos(a) + side * math.sin(a) + normal * 0.3).normalized()
        s = normal.cross(w).normalized() * size * 0.42
        c.blade(
            [at, at + w * size * 0.4 + s, at + w * size + normal * 0.03, at + w * size * 0.4 - s], paint, 0.5
        )


def kudzu_pole(m, seed, h=6.0):
    pick = random.Random(seed)
    c = Crown((0, 0, 0), 0.05)
    for _ in range(620):
        t = pick.random() ** 1.5
        a = pick.uniform(0, math.tau)
        r = (0.52 - 0.36 * t) * pick.uniform(0.55, 1.1)
        o = Vector((math.cos(a), math.sin(a), 0))
        c.c = Vector((0, 0, h * t))
        vine_leaves(c, pick, o * r + UP * h * t, o, pick.uniform(0.12, 0.2))
    c.into(m)
    m.cyl(0.36, h * 0.55, (0, 0, 0), "kudzu shade", 0.18, sides=9)


def fallen_plane(m, seed=77):
    """The one tree that the wind took: it lies across the road, its roots in the air, its leaves still green. Its foot is at x = 0, its head towards +x."""
    pick = random.Random(seed)
    S = {
        0: (6, 36, 0.60, 0.025, 0.0, 5),
        1: (5, 38, 0.60, 0.10, 0.0, 4),
        2: (5, 42, 0.55, 0.15, 0.0, 3),
        3: (3, 45, 0.55, 0.2, 0.0, 2),
        4: (0, 0, 0, 0.2, 0, 2),
        "bark": "bark street",
        "flare": 0.2,
        "lean": 0.05,
        "limbs": [],
        "from": 0.5,
    }
    tips = []
    grow(m, pick, Vector((0, 0, 0.75)), Vector((1, 0.03, 0.0)), 5.6, 0.25, 0, S, tips, lambda q: q.z > -0.1)
    low = [(Vector((p.x, p.y, abs(p.z) * 0.5 + 0.08)) if p.z < 0.1 else p, d) for p, d in tips]
    c = Crown((6, 0, 0.4), 0.8)
    for p, d in low:
        if p.z > 3.9:
            continue
        for _ in range(4):
            q = p + noise(pick, 0.2)
            q.z = max(0.05, q.z)
            for _ in range(2):
                c.sprig(
                    pick,
                    q + noise(pick, 0.1),
                    0.17 * pick.uniform(0.75, 1.25),
                    ("plane a", "plane a", "plane b", "plane c"),
                    wide=0.27,
                    droop=0.35,
                )
    c.into(m)
    n = 22
    rim = [
        (1.22 * (1 + 0.14 * math.sin(3 * a + 1) + pick.uniform(-0.10, 0.10)), a)
        for a in (math.tau * k / n for k in range(n))
    ]

    def ring(x, f, j):
        return [
            (x + pick.uniform(-j, j), math.cos(a) * r * f, max(0.0, 0.85 + math.sin(a) * r * f))
            for r, a in rim
        ]  # the plate of earth that came up with the roots

    v = (
        ring(0.22, 0.30, 0.03)
        + ring(0.02, 0.72, 0.06)
        + ring(-0.22, 1.0, 0.05)
        + ring(-0.48, 0.92, 0.08)
        + ring(-0.60, 0.55, 0.09)
        + [(-0.66, 0, 0.85)]
    )
    m.add(
        v,
        [
            (q * n + k, q * n + (k + 1) % n, (q + 1) * n + (k + 1) % n, (q + 1) * n + k)
            for q in range(4)
            for k in range(n)
        ]
        + [(4 * n + k, 4 * n + (k + 1) % n, 5 * n) for k in range(n)],
        "mud",
    )
    for x, y, z in ((-0.55, pick.uniform(-0.8, 0.8), pick.uniform(0.2, 1.6)) for _ in range(26)):
        m.add(
            [
                (x + a * 0.5, y + b, z + c)
                for a, b, c in (
                    (0, -0.09, -0.07),
                    (0.1, 0.08, -0.08),
                    (0.05, 0.09, 0.07),
                    (-0.1, -0.07, 0.09),
                    (-0.6, 0, 0),
                )
            ],
            [(0, 1, 2, 3), (1, 0, 4), (2, 1, 4), (3, 2, 4), (0, 3, 4)],
            "earth",
        )
    for k in range(17):
        a = math.tau * k / 17
        R = pick.uniform(1.0, 1.8)
        rod(
            m,
            [
                Vector((-0.1, math.cos(a) * 0.3, 0.7 + math.sin(a) * 0.3)),
                Vector((-0.3, math.cos(a) * R * 0.6, 0.7 + math.sin(a) * R * 0.6)),
                Vector(
                    (
                        -0.5 - pick.random() * 0.4,
                        math.cos(a + 0.2) * R,
                        max(0.03, 0.7 + math.sin(a + 0.2) * R),
                    )
                ),
            ],
            [0.09, 0.05, 0.015],
            "bark street b",
            5,
        )
    m.flat(-1.9, 0.5, -1.2, 1.2, 0.012, "earth")
    for s in (-1, 1):
        for _ in range(2):
            m.box(
                (pick.uniform(0.4, 0.9), pick.uniform(0.4, 0.8), 0.06),
                (pick.uniform(-1.6, 0.4), s * pick.uniform(0.9, 1.4), pick.uniform(0.0, 0.25)),
                "paving a",
            )
    m.solid(-1.3, 9.5, -1.3, 1.3, 0, 1.6)


def torn_limb(m, seed, kind="plane"):
    """A branch that the wind broke: the break is pale, the leaves are still green."""
    pick = random.Random(seed)
    S = {
        0: (4, 34, 0.60, 0.08, 0.0, 4),
        1: (4, 40, 0.6, 0.14, 0.0, 3),
        2: (0, 0, 0, 0.2, 0.0, 2),
        "bark": "bark street" if kind == "plane" else "bark " + kind,
        "flare": 0,
        "lean": 0,
        "limbs": [],
        "from": 0.4,
    }
    tips = []
    grow(m, pick, Vector((0, 0, 0.10)), Vector((1, 0.1, 0.10)), pick.uniform(1.1, 1.8), 0.05, 0, S, tips)
    c = Crown((1.2, 0, -0.6))
    paints = (kind + " a", kind + " a", kind + " b", kind + " c")
    for p, d in tips:
        for _ in range(4):
            q = p + noise(pick, 0.11)
            q.z = max(0.035, q.z * 0.8)
            c.sprig(pick, q, 0.17, paints, 5, wide=0.3 if kind == "plane" else 0.5)
    c.into(m)
    m.cyl(0.05, 0.16, (-0.15, 0, 0.10), "fresh wood", 0.008, axis="x", sides=6)


def wet_leaves(m, seed, wide, deep, count, kind="plane"):
    """Leaves stuck flat to the ground by the rain, thicker in the middle."""
    pick = random.Random(seed)
    paints = (
        (kind + " a", kind + " b", kind + " c", "dry leaves", "palm dead")
        if kind != "bloom"
        else ("bloom a", "bloom b", "bloom c")
    )
    for i in range(count):
        s = pick.uniform(0.035, 0.07) if kind != "bloom" else pick.uniform(0.012, 0.022)
        a = pick.uniform(0, math.tau)
        x, y = pick.gauss(0, wide / 3.2), pick.gauss(0, deep / 3.2)
        u, w = (
            (math.cos(a) * s, math.sin(a) * s),
            (-math.sin(a) * s * 0.34, math.cos(a) * s * 0.34)
            if kind != "bloom"
            else (-math.sin(a) * s * 0.62, math.cos(a) * s * 0.62),
        )
        z = 0.004 + 0.00002 * i
        m.add(
            [
                (x - u[0], y - u[1], z),
                (x + w[0], y + w[1], z),
                (x + u[0], y + u[1], z),
                (x - w[0], y - w[1], z),
            ],
            [(0, 3, 2, 1)],
            pick.choice(paints),
        )


def pine_straw(m, seed, wide, deep, count):
    """The orange needles that every shower brings down and every gutter gathers."""
    pick = random.Random(seed)
    for i in range(count):
        x, y = pick.gauss(0, wide / 3.2), pick.gauss(0, deep / 3.2)
        a = pick.uniform(0, math.pi)
        L = pick.uniform(0.05, 0.10)
        c, s_ = math.cos(a), math.sin(a)
        z = 0.004 + 0.02 * math.exp(-((x / wide * 3) ** 2) - (y / deep * 3) ** 2) * pick.random()
        m.add(
            [
                (x - c * L - s_ * 0.0025, y - s_ * L + c * 0.0025, z),
                (x - c * L + s_ * 0.0025, y - s_ * L - c * 0.0025, z),
                (x + c * L, y + s_ * L, z + 0.002),
            ],
            [(0, 1, 2)],
            pick.choice(("straw a", "straw a", "straw b", "straw c")),
        )
    for _ in range(count // 160):
        m.lathe(
            [(0.001, 0), (0.022, 0.012), (0.026, 0.03), (0.012, 0.055), (0.001, 0.062)],
            (pick.gauss(0, wide / 4), pick.gauss(0, deep / 4), 0.004),
            "bark pine",
            8,
        )


TREES = dict(
    st_straw_a=(pine_straw, (201, 2.4, 1.5, 620)),
    st_straw_b=(pine_straw, (202, 4.6, 0.42, 620)),
    st_straw_c=(pine_straw, (203, 1.1, 0.8, 260)),
)
for i, k in enumerate("abc"):
    TREES["st_oak_" + k] = (water_oak, (11 + i, (1.0, 0.86, 1.12)[i]))
    TREES["st_locust_" + k] = (honey_locust, (31 + i, (1.0, 0.9, 1.08)[i]))
    TREES["st_myrtle_" + k] = (crape_myrtle, (41 + i, (1.0, 0.88, 1.12)[i]))
    TREES["st_pine_" + k] = (pine, (61 + i, (17, 14.5, 19)[i]))
    TREES["st_torn_" + k] = (torn_limb, (91 + i, ("plane", "oak", "plane")[i]))
    TREES["st_leaves_" + k] = (
        wet_leaves,
        (101 + i, (2.2, 3.4, 1.2)[i], (1.6, 1.0, 1.2)[i], (150, 190, 70)[i], ("plane", "plane", "oak")[i]),
    )
TREES.update(
    st_plane_a=(willow_oak, (21, 1.0)),
    st_plane_b=(willow_oak, (22, 0.9)),
    st_leaves_bloom=(wet_leaves, (111, 2.6, 2.6, 420, "bloom")),
    st_leaves_gutter=(wet_leaves, (112, 5.6, 0.38, 210, "plane")),
    st_fallen_plane=(fallen_plane, ()),
    st_kudzu_pole=(kudzu_pole, (6,)),
)


# ---- trees that stand far enough to be only their mass
def far_tree(m, x, z, r, h, seed, kind="broad", cards=150):
    pick = random.Random(seed)
    paints = {
        "broad": (
            ("oak a", "oak b", "oak c"),
            ("plane a", "plane b", "oak c"),
            ("oak b", "plane b", "oak a"),
        )[seed % 3],
        "pine": ("needle a", "needle b", "needle c"),
    }[kind]
    at = Vector((x, -z, 0))
    lumps = []
    if kind == "pine":
        m.cyl(0.24, h * 0.92, (x, -z, 0), "bark pine", 0.07, sides=6)
        n = 13 if cards > 60 else 6
        for i in range(n):
            t = i / (n - 1)
            a = pick.uniform(0, math.tau)
            q = r * (1 - t * 0.78) * pick.uniform(0.35, 0.85)
            lumps.append(
                (
                    Vector((math.cos(a) * q, math.sin(a) * q, h * (0.46 + 0.52 * t))),
                    r * (0.62 - 0.30 * t),
                    0.55,
                )
            )
    else:
        m.cyl(0.05 * r + 0.1, h * 0.5, (x, -z, 0), "bark oak", 0.03 * r + 0.05, sides=6)
        n = 8 if cards > 60 else 4
        for i in range(n):
            a = i * 2.4 + pick.uniform(-0.4, 0.4)
            t = pick.uniform(0, 1)
            q = r * pick.uniform(0.35, 0.68) * (1 - 0.55 * t)
            lumps.append(
                (
                    Vector((math.cos(a) * q, math.sin(a) * q, h * (0.42 + 0.40 * t))),
                    r * pick.uniform(0.40, 0.56),
                    0.8,
                )
            )
        lumps.append((Vector((0, 0, h * 0.66)), r * 0.62, 0.9))
    c = Crown(at + Vector((0, 0, h * (0.72 if kind == "pine" else 0.52))), 1.0)
    each = max(3, cards // len(lumps))
    for p, R, flat in lumps:
        for _ in range(each):
            d = noise(pick).normalized()
            d.z = abs(d.z) * 0.9 if pick.random() < 0.7 else d.z
            s = R * pick.uniform(0.34, 0.60) * (1 if cards > 90 else 1.5 if cards > 35 else 1.9)
            q = at + p + Vector((d.x * R, d.y * R, d.z * R * flat)) * pick.uniform(0.72, 1.05)
            u = d.cross(noise(pick)).normalized()
            w = d.cross(u)
            n = 4
            s *= 1.35
            o = pick.uniform(0, 6)
            lean = noise(pick, 0.22)
            c.blade(
                [
                    q
                    + (u * math.cos(o + math.tau * k / n) + w * math.sin(o + math.tau * k / n))
                    * s
                    * pick.uniform(0.85, 1.1)
                    + d * pick.uniform(-0.12, 0.12) * s
                    + lean * s * math.cos(k * 2.5)
                    for k in range(n)
                ],
                pick.choice(paints),
                0.25,
            )
    for q in set(c.p):
        MATERIALS.setdefault("card " + q, MATERIALS[q])
    c.p = ["card " + q for q in c.p]
    if hasattr(m, "air"):
        c.p = [m.air(p) for p in c.p]
    c.into(m)


def add_to(T):
    T.update({n: (f, a, {}) for n, (f, a) in TREES.items()})
