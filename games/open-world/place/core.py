"""What every piece of the street is made with: paints, a mesh builder, and what it notes for the scene files."""

import contextlib, glob, math, os, random

import bpy
from mathutils import Euler, Matrix, Vector

from apart import apart
from yard import MATERIALS, material

PLACE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(PLACE, "..", "assets")


def P(*c, r=0.8, m=0, e=0):
    return ((c[0], c[1], c[2]), r, m, e)


MATERIALS.update(
    {
        "brick a": P(0.29, 0.092, 0.058, r=0.9),
        "brick b": P(0.235, 0.070, 0.046, r=0.9),
        "brick c": P(0.34, 0.125, 0.078, r=0.9),
        "mortar": P(0.20, 0.125, 0.095, r=0.95),
        "tan a": P(0.47, 0.33, 0.20, r=0.9),
        "tan b": P(0.41, 0.28, 0.165, r=0.9),
        "tan c": P(0.53, 0.39, 0.25, r=0.9),
        "tan mortar": P(0.36, 0.27, 0.18, r=0.95),
        "brown a": P(0.155, 0.080, 0.052, r=0.9),
        "brown b": P(0.125, 0.062, 0.042, r=0.9),
        "brown c": P(0.19, 0.10, 0.066, r=0.9),
        "brown mortar": P(0.10, 0.065, 0.05, r=0.95),
        "white a": P(0.60, 0.57, 0.50, r=0.8),
        "white b": P(0.54, 0.51, 0.445, r=0.8),
        "white c": P(0.65, 0.62, 0.55, r=0.8),
        "white mortar": P(0.45, 0.42, 0.36, r=0.9),
        "plum a": P(0.060, 0.022, 0.062, r=0.7),
        "plum b": P(0.048, 0.017, 0.050, r=0.7),
        "plum c": P(0.075, 0.030, 0.075, r=0.7),
        "plum mortar": P(0.035, 0.014, 0.036, r=0.8),
        "stone": P(0.46, 0.42, 0.35, r=0.85),
        "dark stone": P(0.24, 0.22, 0.19, r=0.85),
        "black": P(0.018, 0.017, 0.020, r=0.45),
        "tar": P(0.045, 0.044, 0.046, r=0.95),
        "glass": P(0.010, 0.015, 0.018, r=0.07),
        "display": P(0.055, 0.045, 0.038, r=0.8),
        "chrome": P(0.60, 0.60, 0.62, r=0.2, m=1),
        "brass": P(0.62, 0.38, 0.11, r=0.28, m=1),
        "pink": P(0.68, 0.30, 0.26),
        "pale pink": P(0.72, 0.43, 0.37),
        "turquoise": P(0.05, 0.36, 0.37, r=0.55),
        "cream": P(0.74, 0.64, 0.46),
        "strawberry": P(0.74, 0.17, 0.22, r=0.5),
        "pistachio": P(0.36, 0.56, 0.27, r=0.5),
        "vanilla": P(0.80, 0.68, 0.43, r=0.5),
        "chocolate": P(0.115, 0.048, 0.026, r=0.5),
        "waffle": P(0.56, 0.30, 0.10, r=0.7),
        "waffle line": P(0.34, 0.16, 0.045, r=0.8),
        "velvet": P(0.24, 0.004, 0.020, r=0.95),
        "yellow": P(0.75, 0.47, 0.03, r=0.55),
        "lemon": P(0.85, 0.62, 0.03, r=0.45),
        "orange": P(0.74, 0.20, 0.02, r=0.6),
        "navy": P(0.03, 0.05, 0.13, r=0.6),
        "sky blue": P(0.24, 0.46, 0.62, r=0.6),
        "leaf": P(0.055, 0.115, 0.030, r=0.8),
        "leaf light": P(0.12, 0.19, 0.04, r=0.8),
        "leaf dark": P(0.030, 0.062, 0.020, r=0.8),
        "street": P(0.088, 0.087, 0.088, r=0.78),
        "wet street": P(0.024, 0.025, 0.028, r=0.18),
        "worn street": P(0.125, 0.122, 0.117, r=0.85),
        "gutter": P(0.21, 0.20, 0.185, r=0.8),
        "paving a": P(0.35, 0.335, 0.305, r=0.85),
        "paving b": P(0.315, 0.30, 0.275, r=0.85),
        "paving c": P(0.39, 0.37, 0.335, r=0.85),
        "paving joint": P(0.15, 0.14, 0.125, r=0.95),
        "road yellow": P(0.62, 0.36, 0.03, r=0.75),
        "road white": P(0.62, 0.61, 0.57, r=0.75),
        "court": P(0.17, 0.165, 0.155, r=0.85),
        "tube off": P(0.52, 0.49, 0.46, r=0.35),
        "window glow": P(1, 0.62, 0.30, r=0.5, e=2.2),
        "city warm": P(1, 0.70, 0.38, r=0.5, e=1.5),
        "city cool": P(0.62, 0.80, 1, r=0.5, e=1.3),
        "city red": P(1, 0.05, 0.03, r=0.5, e=5),
        "far a": P(0.19, 0.23, 0.29, r=0.9),
        "far b": P(0.24, 0.28, 0.34, r=0.9),
        "far c": P(0.15, 0.185, 0.24, r=0.9),
        "near far": P(0.085, 0.095, 0.10, r=0.95),
        "pink tube": P(1, 0.06, 0.28, r=0.4, e=11),
        "violet tube": P(0.36, 0.06, 1, r=0.4, e=12),
        "white tube": P(1, 0.82, 0.60, r=0.4, e=9),
        "yellow tube": P(1, 0.56, 0.04, r=0.4, e=10),
        "sea tube": P(0.04, 0.90, 0.78, r=0.4, e=9),
        "red tube": P(1, 0.045, 0.02, r=0.4, e=11),
        "green tube": P(0.10, 1, 0.30, r=0.4, e=8),
        "blue tube": P(0.05, 0.22, 1, r=0.4, e=11),
        "orange tube": P(1, 0.27, 0.02, r=0.4, e=11),
        "poster a": P(0.62, 0.55, 0.42),
        "poster b": P(0.45, 0.10, 0.07),
        "poster c": P(0.08, 0.16, 0.28),
        "tarp": P(0.05, 0.14, 0.32, r=0.6),
        "plywood": P(0.46, 0.32, 0.18, r=0.9),
    }
)
SHELL = {
    "brick": ("brick a", "brick b", "brick c", "mortar"),
    "tan": ("tan a", "tan b", "tan c", "tan mortar"),
    "brown": ("brown a", "brown b", "brown c", "brown mortar"),
    "white": ("white a", "white b", "white c", "white mortar"),
    "plum": ("plum a", "plum b", "plum c", "plum mortar"),
}


def tint(name, k):
    """`name`, lighter or darker."""
    made = f"{name} x{k:g}"
    if made not in MATERIALS:
        (r, h, b), *rest = MATERIALS[name]
        MATERIALS[made] = ((min(1, r * k), min(1, h * k), min(1, b * k)), *rest)
    return made


# What a wall is made of, by its kind: its bricks or its blocks are in the picture of its paint (`wear.py`).
WALLS = {
    "brick": P(0.27, 0.092, 0.060, r=0.9),
    "tan": P(0.46, 0.325, 0.20, r=0.9),
    "brown": P(0.160, 0.084, 0.055, r=0.9),
    "white": P(0.60, 0.57, 0.50, r=0.85),
    "plum": P(0.060, 0.022, 0.062, r=0.7),
    "cinder": P(0.36, 0.35, 0.33, r=0.95),
}
MATERIALS.update({f"wall {k}": p for k, p in WALLS.items()})
MATERIALS.update(
    {f"wall {k}": MATERIALS[k] for k in ("vanilla", "pink", "pale pink", "lemon", "strawberry", "sky blue")}
)
SHELL.update({k: (k,) * 4 for k in ("vanilla", "pink", "pale pink", "lemon", "strawberry", "sky blue")})
MATERIALS.update(
    {
        "roof gravel": P(0.21, 0.195, 0.175, r=0.95),
        "roof felt": P(0.085, 0.083, 0.080, r=0.9),
        "roof felt b": P(0.105, 0.102, 0.098, r=0.9),
        "roof membrane": P(0.43, 0.42, 0.395, r=0.7),
        "roof membrane b": P(0.38, 0.37, 0.345, r=0.7),
        "rubber": P(0.066, 0.065, 0.065, r=0.72),
        "rubber pale": P(0.225, 0.215, 0.195, r=0.8),
        "rubber oil": P(0.054, 0.052, 0.050, r=0.55),
        "ceiling lit": P(0.60, 0.57, 0.50, e=(0.20, 0.175, 0.135)),
        "ceiling bar": P(0.6, 0.58, 0.52, e=(0.27, 0.24, 0.19)),
        "moss": P(0.075, 0.085, 0.035, r=0.95),
    }
)


def dirt(kind, paint, k=0.55):
    """The colour that dirt gives to `paint`: `kind` is grime or runs."""
    name = f"{kind} {paint}"
    if name not in MATERIALS:
        (r, h, b), *_ = MATERIALS[f"wall {paint}" if f"wall {paint}" in MATERIALS else paint]
        e = 1 - k
        MATERIALS[name] = ((r * k + 0.060 * e, h * k + 0.048 * e, b * k + 0.034 * e), 0.95, 0, 0)
    return name


def dull():
    for q in (
        "steel",
        "steel bright",
        "chrome",
        "gunmetal",
        "iron",
        "steam steel",
        "steel mast",
        "rail top",
        "brass",
        "gold",
    ):
        if q in MATERIALS:
            (color, rough, metal, *rest) = MATERIALS[q]
            MATERIALS[q] = (color, rough, min(metal, 0.45), *rest)


FONT = {}
for key, name in dict(
    script="pacifico/Pacifico",
    deco="limelight/Limelight",
    brush="damion/Damion",
    diner="lobster/Lobster",
    block="bungee/Bungee",
    slab="alfaslabone/AlfaSlabOne",
    comic="bangers/Bangers",
    round="chango/Chango",
    groove="shrikhand/Shrikhand",
    poster="anton/Anton",
    plain="oswald/Oswald",
    stencil="staatliches/Staatliches",
    rings="monoton/Monoton",
).items():
    FONT[key] = glob.glob(
        os.path.join(os.environ["FONTS"], glob.escape(name).split("/")[0], name.split("/")[1] + "*.ttf")
    )[0]
LIT = True


def tube(name):
    return name if LIT else "tube off"


class M:
    """A mesh built from boxes, prisms and cylinders, each with its paint; `turned` places what is made inside it."""

    def __init__(self):
        self.v, self.f, self.p, self.at, self.extra = [], [], [], Matrix(), []
        self.solids, self.placed, self.doors, self.lamps, self.ceilings = [], [], [], [], []

    @contextlib.contextmanager
    def turned(self, degrees, to=(0, 0, 0)):
        kept = self.at
        self.at = (
            kept @ Matrix.Translation(to) @ Euler([math.radians(d) for d in degrees]).to_matrix().to_4x4()
        )
        yield
        self.at = kept

    def add(self, verts, faces, paint):
        first = len(self.v)
        self.v += [self.at @ Vector(v) for v in verts]
        self.f += [tuple(first + i for i in f) for f in faces]
        self.p += [paint] * len(faces)

    def box(self, size, at, paint):
        x, y, z = size[0] / 2, size[1] / 2, size[2]
        a, b, c = at
        self.add(
            [
                (a + i * x, b + j * y, c + k * z)
                for k in (0, 1)
                for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))
            ],
            [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7), (3, 2, 1, 0)],
            paint,
        )

    def soft(self, size, at, paint, edge=0.03):
        """A box whose edges are cut, to catch the light."""
        x, y, z = size[0] / 2, size[1] / 2, size[2]
        e = min(edge, x * 0.6, y * 0.6, z * 0.3)
        a, b, c = at
        rings = [(e, 0), (0, e), (0, z - e), (e, z)]
        verts = []
        for cut, h in rings:
            X, Y = x - cut, y - cut
            verts += [
                (a + p, b + q, c + h)
                for p, q in (
                    (-X + e, -Y),
                    (X - e, -Y),
                    (X, -Y + e),
                    (X, Y - e),
                    (X - e, Y),
                    (-X + e, Y),
                    (-X, Y - e),
                    (-X, -Y + e),
                )
            ]
        faces = [
            (8 * r + i, 8 * r + (i + 1) % 8, 8 * r + 8 + (i + 1) % 8, 8 * r + 8 + i)
            for r in range(3)
            for i in range(8)
        ]
        self.add(verts, faces + [tuple(range(24, 32)), tuple(reversed(range(8)))], paint)

    def cyl(self, r, h, at, paint, top=None, axis="z", sides=16):
        top = r if top is None else top
        verts = []
        for k, q in ((0, r), (h, top)):
            for i in range(sides):
                c, s = math.cos(math.tau * i / sides) * q, math.sin(math.tau * i / sides) * q
                verts.append({"z": (c, s, k), "x": (k, c, s), "y": (s, k, c)}[axis])
        verts = [(at[0] + v[0], at[1] + v[1], at[2] + v[2]) for v in verts]
        self.add(
            verts,
            [(i, (i + 1) % sides, sides + (i + 1) % sides, sides + i) for i in range(sides)]
            + [tuple(range(sides, 2 * sides)), tuple(reversed(range(sides)))],
            paint,
        )

    def lathe(self, profile, at, paint, sides=20):
        verts = [
            (
                at[0] + math.cos(math.tau * i / sides) * r,
                at[1] + math.sin(math.tau * i / sides) * r,
                at[2] + z,
            )
            for r, z in profile
            for i in range(sides)
        ]
        self.add(
            verts,
            [
                (
                    sides * k + i,
                    sides * k + (i + 1) % sides,
                    sides * (k + 1) + (i + 1) % sides,
                    sides * (k + 1) + i,
                )
                for k in range(len(profile) - 1)
                for i in range(sides)
            ],
            paint,
        )

    def ball(self, r, at, paint, squash=1.0, sides=16):
        self.lathe(
            [
                (max(0.001, r * math.sin(math.pi * k / 10)), -r * squash * math.cos(math.pi * k / 10))
                for k in range(11)
            ],
            at,
            paint,
            sides,
        )

    def prism(self, outline, y0, y1, paint, side=None):
        """`outline` in x and z, anticlockwise seen from the front, pushed from y0 to y1."""
        n = len(outline)
        verts = [(x, y0, z) for x, z in outline] + [(x, y1, z) for x, z in outline]
        self.add(verts, [tuple(range(n))], paint)
        self.add(verts, [tuple(reversed(range(n, 2 * n)))], paint)
        self.add(verts, [(i, n + i, n + (i + 1) % n, (i + 1) % n) for i in range(n)], side or paint)

    def tube(self, points, r, paint, sides=6):
        points = [Vector(p) for p in points]
        verts = []
        for i, p in enumerate(points):
            along = (points[min(i + 1, len(points) - 1)] - points[max(i - 1, 0)]).normalized()
            u = along.cross(Vector((0, 0, 1)) if abs(along.z) < 0.9 else Vector((1, 0, 0))).normalized()
            w = along.cross(u)
            verts += [
                tuple(p + (u * math.cos(math.tau * k / sides) + w * math.sin(math.tau * k / sides)) * r)
                for k in range(sides)
            ]
        n = len(points)
        self.add(
            verts,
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
            + [tuple(reversed(range(sides))), tuple(range(sides * (n - 1), sides * n))],
            paint,
        )

    def quad(self, x0, x1, z0, z1, y, paint):
        self.add([(x0, y, z0), (x1, y, z0), (x1, y, z1), (x0, y, z1)], [(0, 1, 2, 3)], paint)

    def flat(self, x0, x1, y0, y1, z, paint):
        self.add([(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], [(0, 1, 2, 3)], paint)

    def text(
        self,
        body,
        at,
        high,
        paint,
        font="plain",
        deep=0.04,
        wide=None,
        neon=0,
        slant=0,
        align="CENTER",
        spacing=1.0,
    ):
        """`body` in letters `high` tall over all, their foot's middle at `at`; as a tube `neon` thick if asked."""
        c = bpy.data.curves.new("t", "FONT")
        c.body = body
        c.font = bpy.data.fonts.load(FONT[font], check_existing=True)
        c.align_x = align
        c.space_character = spacing
        c.resolution_u = 2 if neon else 1 if deep == 0 and high < 0.5 else 3
        c.space_line = 0.85
        o = bpy.data.objects.new("t", c)
        bpy.context.scene.collection.objects.link(o)
        bpy.context.view_layer.update()
        ys = [q[1] for q in o.bound_box]
        xs = [q[0] for q in o.bound_box]
        k = high / max(max(ys) - min(ys), 1e-6)
        if wide and (max(xs) - min(xs)) * k > wide:
            k = wide / (max(xs) - min(xs))
        low = min(ys)
        if neon:
            c.fill_mode = "NONE"
            c.bevel_depth = neon / k
            c.bevel_resolution = 1
        else:
            c.extrude = deep / 2 / k
        bpy.context.view_layer.update()
        mesh = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
        verts = [
            (at[0] + v.co.x * k + slant * (v.co.y - low) * k, at[1] - v.co.z * k, at[2] + (v.co.y - low) * k)
            for v in mesh.vertices
        ]
        self.add(verts, [tuple(q.vertices) for q in mesh.polygons], paint)
        bpy.data.objects.remove(o)
        return (max(xs) - min(xs)) * k

    def parts(self):
        self.v = apart(self.v, self.f, self.p)
        mesh = bpy.data.meshes.new("m")
        mesh.from_pydata([tuple(v) for v in self.v], [], self.f)
        paints = sorted(set(self.p))
        for p in paints:
            mesh.materials.append(material(p))
        index = {p: i for i, p in enumerate(paints)}
        mesh.polygons.foreach_set("material_index", [index[p] for p in self.p])
        mesh.polygons.foreach_set("use_smooth", [True] * len(self.f))
        mesh.update()
        mesh.set_sharp_from_angle(angle=math.radians(38))
        o = bpy.data.objects.new("m", mesh)
        bpy.context.scene.collection.objects.link(o)
        return [o] + self.extra

    # ---- walls
    def wall(self, x0, x1, z0, z1, holes, kind, seed=1, thick=0.3, solid_=True):
        """A wall whose face is at y = 0, with `holes`: x0, x1, z0, z1 each. `kind` says of what, or is a paint."""
        paint = f"wall {kind}" if f"wall {kind}" in MATERIALS else kind
        for l, r, a, b in cut(x0, x1, z0, z1, holes):
            self.box((r - l, thick, b - a), ((l + r) / 2, thick / 2, a), paint)
        if paint.startswith("wall "):
            self.soil(x0, x1, z0, z1, holes, kind, seed)
        if solid_:
            if z0 >= 3.2:
                self.solid(x0, x1, 0, thick, z0, z1)
            else:
                for p, q, r, t in cut(x0, x1, z0, z1, holes):
                    self.solid(p, q, 0, thick, r, t)

    def window(
        self, x, z, w, h, frame="cream", sill="stone", seed=0, lintel=True, ac=False, ply=False, lit=False
    ):
        """What fills a hole of a wall: `x` its middle, `z` its foot."""
        pick = random.Random(seed * 7 + int(x * 10) + int(z * 100))
        f = 0.07
        self.quad(x - w / 2, x + w / 2, z, z + h, 0.19, "glass")
        for s in (-1, 1):
            self.box((f, 0.1, h), (x + s * (w / 2 - f / 2), 0.15, z), frame)
        for q in (0, h - f, h * 0.5):
            self.box((w, 0.1 if q != h * 0.5 else 0.12, f), (x, 0.15, z + q), frame)
        blind = pick.choice((0, 0, 0.25, 0.45, 0.45, 0.8))
        if blind:
            self.quad(
                x - w / 2 + f,
                x + w / 2 - f,
                z + h - f - (h - 2 * f) * blind,
                z + h - f,
                0.185,
                pick.choice(("cream", "poster a", "white b")),
            )
        self.box((w + 0.24, 0.34, 0.11), (x, 0.06, z - 0.11), sill)
        if lintel:
            self.box((w + 0.3, 0.34, 0.2), (x, 0.11, z + h), sill)
            self.box((0.2, 0.36, 0.28), (x, 0.09, z + h), sill)
        if ac:
            self.soft((0.62, 0.5, 0.42), (x, -0.05, z + 0.02), "white b")
            self.box((0.5, 0.01, 0.3), (x, -0.305, z + 0.08), "dark")
        if ply:
            for n in range(3):
                self.box(
                    (w + 0.1, 0.03, h / 3 - 0.02),
                    (x + pick.uniform(-0.03, 0.03), 0.02, z + n * h / 3),
                    "plywood",
                )

    def cornice(self, x0, x1, z, paint, out=0.45, step=0.5):
        w = x1 - x0
        m = (x0 + x1) / 2
        self.box((w, 0.18, 0.22), (m, -0.06, z - 0.62), paint)
        self.box((w + 0.1, out * 0.7 + 0.1, 0.12), (m, -out * 0.35 + 0.1, z - 0.12), paint)
        self.box((w + 0.2, out + 0.1, 0.16), (m, -out / 2 + 0.1, z), paint)
        self.box((w + 0.26, out + 0.18, 0.06), (m, -out / 2 + 0.1, z + 0.16), paint)
        n = int(w / step)
        for i in range(n):
            self.box((0.16, out * 0.62, 0.34), (x0 + (i + 0.5) * w / n, -out * 0.28, z - 0.46), paint)

    def soil(self, x0, x1, z0, z1, holes, kind, seed=1):
        """What rain leaves on a wall: splashes at its foot, runs under its top and under its sills."""
        pick = random.Random(seed * 31 + int(x0 * 7))
        y = -0.0035

        def strip(a, b, low, high, what):
            for l, r, p, q in cut(a, b, low, high, [h for h in holes if h[2] < high and h[3] > low]):
                if q - p > (high - low) * 0.9 and r - l > 0.05:
                    self.quad(l, r, p, q, y, what)

        if z0 < 0.1 and z1 > 0.8:
            strip(x0, x1, z0, z0 + 0.55, dirt("grime", kind))
        if z1 - z0 > 2.6:
            strip(x0, x1, z1 - 1.9, z1 - 0.02, dirt("runs", kind, 0.86))
        for l, r, p, q in holes:
            if q - p > 0.8 and p - z0 > 1.1 and pick.random() < 0.7:
                self.quad(l - 0.06, r + 0.06, p - 1.05, p - 0.10, y - 0.001, dirt("runs", kind, 0.76))

    def flat_roof(self, x0, x1, y0, y1, z, kind, seed=1, foot=True):
        """What covers a flat roof at height z: gravel, felt or a pale sheet, with its seams, its repairs, what stands and what lies on it."""
        pick = random.Random(seed)
        two = {
            "gravel": ("roof gravel", "roof gravel"),
            "felt": ("roof felt", "roof felt b"),
            "membrane": ("roof membrane", "roof membrane b"),
        }[kind]
        self.flat(x0, x1, y0, y1, z, two[0])
        w, d = x1 - x0, y1 - y0

        def patch(cx, cy, a, b, paint, up, n=26, rough=0.07):
            self.add(
                [
                    (
                        min(
                            x1,
                            max(x0, cx + math.cos(math.tau * i / n) * a * (1 + pick.uniform(-rough, rough))),
                        ),
                        min(
                            y1,
                            max(y0, cy + math.sin(math.tau * i / n) * b * (1 + pick.uniform(-rough, rough))),
                        ),
                        z + up,
                    )
                    for i in range(n)
                ],
                [tuple(range(n))],
                paint,
            )

        if kind != "gravel":
            k, x = 0, x0
            while x < x1 - 0.1:
                e = min(x + 1.0, x1)
                if k % 2:
                    self.flat(x, e, y0, y1, z + 0.003, two[1])
                self.flat(e - 0.05, e, y0, y1, z + 0.005, tint(two[0], 0.8))
                x = e
                k += 1
            for _ in range(int(w * d / 26) + 1):
                cx, cy, a, b = (
                    pick.uniform(x0 + 0.8, x1 - 0.8),
                    pick.uniform(y0 + 0.8, y1 - 0.8),
                    pick.uniform(0.3, 0.9),
                    pick.uniform(0.3, 0.8),
                )
                self.flat(
                    cx - a, cx + a, cy - b, cy + b, z + 0.008, "roof felt b" if kind == "membrane" else "tar"
                )
        for _ in range(int(w * d / 34) + 1):
            cx, cy, a = pick.uniform(x0 + 1, x1 - 1), pick.uniform(y0 + 1, y1 - 1), pick.uniform(0.5, 1.5)
            patch(cx, cy, a * 1.25, a, "wet ground" if kind != "membrane" else "roof felt b", 0.011)
            if pick.random() < 0.6:
                patch(cx, cy, a, a * 0.75, "water", 0.014)
        for a, b, c, e in (
            (x0, x1, y0, y0 + 0.14),
            (x0, x1, y1 - 0.14, y1),
            (x0, x0 + 0.14, y0, y1),
            (x1 - 0.14, x1, y0, y1),
        ):
            if foot:
                self.box((b - a, e - c, 0.16), ((a + b) / 2, (c + e) / 2, z), "roof felt")
        for _ in range(3):
            cx, cy = pick.uniform(x0 + 0.8, x1 - 0.8), pick.uniform(y0 + 0.8, y1 - 0.8)
            self.cyl(0.17, 0.02, (cx, cy, z + 0.015), "tar", sides=14)
            self.cyl(0.05, pick.uniform(0.3, 0.7), (cx, cy, z), "steel", sides=10)
        cx, cy = pick.uniform(x0 + 1.2, x1 - 1.2), pick.uniform(y0 + d * 0.6, y1 - 1.0)
        self.soft((0.95, 0.95, 0.32), (cx, cy, z), "steel", 0.02)
        self.soft((1.05, 1.05, 0.07), (cx, cy, z + 0.32), "roof membrane", 0.02)  # the hatch
        cy = pick.uniform(y0 + 1, y1 - 1)
        self.tube([(x0 + 0.5, cy, z + 0.13), (x1 - 0.5, cy, z + 0.13)], 0.028, "steel", 6)
        for i in range(int((w - 1.4) / 1.6) + 1):
            self.box((0.1, 0.22, 0.1), (x0 + 0.7 + i * 1.6, cy, z), "wood dark")
        gx, gy = pick.choice((x0 + 0.45, x1 - 0.45)), pick.uniform(y0 + 1, y1 - 1)
        patch(gx, gy, 0.3, 0.3, "tar", 0.016, 10, 0.1)
        self.lathe([(0.12, 0), (0.11, 0.08), (0.04, 0.12), (0.001, 0.12)], (gx, gy, z + 0.016), "iron", 12)

    def side(self, face, w, d, h, kind, seed=1, z0=0, out=0.01):
        """Clothes one face of a box w by d whose front's middle is at the origin: "e", "w" or "n", its back."""
        long, turn, at = {
            "e": (d, 90, (w / 2 + out, d / 2, 0)),
            "w": (d, -90, (-w / 2 - out, d / 2, 0)),
            "n": (w, 180, (0, d + out, 0)),
        }[face]
        with self.turned((0, 0, turn), at):
            self.wall(-long / 2 + 0.012, long / 2 - 0.012, z0, h, [], kind, seed, thick=0.03, solid_=False)

    def painted(self, x0, x1, z0, z1, y, paint):
        """A sign painted on a wall: the bricks show through it."""
        if f"wall {paint}" not in MATERIALS:
            MATERIALS[f"wall {paint}"] = MATERIALS[paint]
        self.quad(x0, x1, z0, z1, y, f"wall {paint}")

    def shell(self, w, d, h, paint, roof=None, parapet=0.7):
        """The sides, the back and the roof of a building whose front is made apart."""
        for s in (-1, 1):
            self.box((0.3, d - 0.3, h), (s * (w / 2 - 0.15), d / 2 + 0.15, 0), paint)
        for s in (-1, 1):
            self.solid(s * w / 2 - (0.3 if s > 0 else 0), s * w / 2 + (0.3 if s < 0 else 0), 0.3, d, 0, h)
        self.solid(-w / 2, w / 2, d - 0.3, d, 0, h)
        self.solid(-w / 2, w / 2, 0.3, d - 0.3, h - parapet - 0.2, h - parapet)
        self.box((w - 0.6, 0.3, h), (0, d - 0.15, 0), paint)
        self.box((w - 0.6, d - 0.6, 0.2), (0, d / 2, h - parapet - 0.2), "roof felt")
        self.flat_roof(
            -w / 2 + 0.3,
            w / 2 - 0.3,
            0.3,
            d - 0.3,
            h - parapet + 0.003,
            roof or ("felt", "gravel", "membrane")[int(w * 7 + d * 3 + h * 11) % 3],
            int(w * 10 + h * 100),
        )
        for s in (-1, 1):
            self.box((0.42, d, 0.08), (s * (w / 2 - 0.15), d / 2, h), "stone")
        self.box((w, 0.42, 0.08), (0, d - 0.15, h), "stone")

    def shutter(self, x0, x1, z0, z1, y, paint="steel"):
        n = int((z1 - z0) / 0.11)
        for i in range(n):
            a = z0 + i * (z1 - z0) / n
            b = a + (z1 - z0) / n
            self.add(
                [
                    (x0, y, a),
                    (x1, y, a),
                    (x1, y - 0.035, (a + b) / 2),
                    (x0, y - 0.035, (a + b) / 2),
                    (x1, y, b),
                    (x0, y, b),
                ],
                [(0, 1, 2, 3), (3, 2, 4, 5)],
                paint,
            )
        self.box((x1 - x0, 0.06, 0.1), ((x0 + x1) / 2, y - 0.02, z0), "dark")

    def awning(self, x0, x1, z, out, drop, colours, stripes=None):
        n = stripes or max(4, int((x1 - x0) / 0.45))
        w = (x1 - x0) / n
        for i in range(n):
            a, b = x0 + i * w, x0 + (i + 1) * w
            c = colours[i % len(colours)]
            e = z - drop
            self.add(
                [
                    (a, 0, z),
                    (b, 0, z),
                    (b, -out, e),
                    (a, -out, e),
                    (a, 0, z - 0.03),
                    (b, 0, z - 0.03),
                    (b, -out, e - 0.03),
                    (a, -out, e - 0.03),
                ],
                [(3, 2, 1, 0), (4, 5, 6, 7)],
                c,
            )
            self.prism(
                [(a, e - 0.24), ((a + b) / 2, e - 0.33), (b, e - 0.24), (b, e), (a, e)],
                -out - 0.012,
                -out + 0.012,
                c,
            )
        for x in (x0 + 0.05, x1 - 0.05):
            self.tube([(x, 0, z - drop - 0.1), (x, -out, z - drop)], 0.018, "steel")

    def door(self, x, w, h, y, paint, glazed=True):
        self.box((w, 0.06, h), (x, y, 0), paint)
        if glazed:
            self.box((w - 0.28, 0.02, h * 0.55), (x, y - 0.035, h * 0.36), "glass")
        self.box((0.03, 0.06, 0.4), (x + w / 2 - 0.12, y - 0.06, h * 0.42), "brass")

    def poster(self, x, z, w, h, y, seed):
        pick = random.Random(seed)
        tone = pick.choice(("poster a", "poster b", "poster c", "yellow", "line"))
        with self.turned((0, pick.uniform(-2.5, 2.5), 0), (x, y, z)):
            self.quad(-w / 2, w / 2, 0, h, 0, tone)
            ink = "dark" if tone in ("poster a", "yellow", "line") else "cream"
            self.quad(-w * 0.38, w * 0.38, h * 0.72, h * 0.86, -0.003, ink)
            self.quad(-w * 0.38, w * 0.1, h * 0.58, h * 0.65, -0.003, ink)
            self.cyl(w * 0.2, 0.004, (w * 0.08, -0.005, h * 0.3), ink, axis="y", sides=12)


def arc(cx, cz, r, a0, a1, n=12):
    return [
        (
            cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
            cz + r * math.sin(math.radians(a0 + (a1 - a0) * i / n)),
        )
        for i in range(n + 1)
    ]


def make(build, *args, **kw):
    m = M()
    build(m, *args, **kw)
    return m.parts()


# ------------------------------------------------ what a piece notes for the scene files, beside its mesh
def _place(m, x, y, z, turn):
    p = m.at @ Vector((x, y, z))
    d = m.at.to_3x3() @ Vector((1, 0, 0))
    return [round(p.x, 4), round(p.y, 4), round(p.z, 4), round(math.degrees(math.atan2(d.y, d.x)) + turn, 3)]


def solid(m, x0, x1, y0, y1, z0, z1):
    """What nobody walks through: a box, along the axes of where it is made."""
    if x1 - x0 < 0.01 or y1 - y0 < 0.005 or z1 - z0 < 0.01:
        return
    m.solids.append(
        _place(m, (x0 + x1) / 2, (y0 + y1) / 2, z0, 0)
        + [round(abs(x1 - x0) / 2, 4), round(abs(y1 - y0) / 2, 4), round(z1 - z0, 4)]
    )


def put(m, piece, x, y, turn=0, z=0, when=None, use=None, name=None):
    """Places another piece, its front turned by `turn` degrees."""
    m.placed.append(dict(piece=piece, at=_place(m, x, y, z, turn), when=when, use=use, name=name))


def hang(m, kind, x, y, turn=0, z=0, opened=0, one_way=False):
    """A door in a doorway whose middle is at x, y; `opened` in degrees, its sign says which way. With
    `one_way`, it opens to that side alone: on the other, its leaf would bar the way."""
    m.doors.append(dict(kind=kind, at=_place(m, x, y, z, turn), opened=opened, one_way=one_way))


def lamp(
    m, x, y, z, color=(1, 0.74, 0.46), power=30, reach=6, when="LampsOn", fixture=None, turn=0, spot=None
):
    """A lamp of the scene, with its fixture: `_lit` and `_out` pieces of that name."""
    if fixture:
        put(m, fixture + "_lit", x, y, turn, z, when="LampsOn")
        put(m, fixture + "_out", x, y, turn, z, when="LampsOff")
    if spot is None and z > 2.2:
        spot = (0, -90, 1.25, 1.55, False)
        power *= 1.15  # hung from a ceiling, it lights the room, not the one above nor the street behind
    m.lamps.append(
        dict(at=_place(m, x, y, z - 0.12, turn), color=color, power=power, reach=reach, when=when, spot=spot)
    )


for f in (solid, put, hang, lamp):
    setattr(M, f.__name__, f)


def lit_ceiling(m, x0, x1, y0, y1, z):
    """Notes a ceiling that `room` did not make."""
    m.ceilings.append(
        (
            [m.at @ Vector(q) for q in ((x0, y1, z), (x1, y1, z), (x1, y0, z), (x0, y0, z))],
            False,
            x1 - x0,
            y1 - y0,
        )
    )


M.lit_ceiling = lit_ceiling


def cut(a, b, c, d, holes):
    """The rectangle a..b, c..d without `holes`, in rectangles."""
    xs = sorted({a, b, *[min(b, max(a, q)) for h in holes for q in h[:2]]})
    zs = sorted({c, d, *[min(d, max(c, q)) for h in holes for q in h[2:4]]})
    out = []
    for e, f in zip(zs, zs[1:]):
        run = None
        for l, r in [*zip(xs, xs[1:]), (b, None)]:
            open_ = r is None or any(
                h[0] <= l + 1e-6 and r <= h[1] + 1e-6 and h[2] <= e + 1e-6 and f <= h[3] + 1e-6 for h in holes
            )
            if open_:
                if run is not None:
                    out.append((run, l, e, f))
                    run = None
            elif run is None:
                run = l
    return out


def pane(m, side, at, a, b, c, d, paint):
    """A face of a room: n and s look along y, e and w along x, each into the room."""
    q = {
        "n": [(a, at, c), (b, at, c), (b, at, d), (a, at, d)],
        "s": [(b, at, c), (a, at, c), (a, at, d), (b, at, d)],
        "w": [(at, a, c), (at, b, c), (at, b, d), (at, a, d)],
        "e": [(at, b, c), (at, a, c), (at, a, d), (at, b, d)],
    }[side]
    m.add(q, [(0, 1, 2, 3)], paint)


def floor(m, x0, x1, y0, y1, z, kind, a, b=None, size=None, seed=3):
    pick = random.Random(seed)
    if kind == "plain":
        m.flat(x0, x1, y0, y1, z, a)
        return
    if kind == "boards":  # planks along y, their ends staggered
        size = size or 0.14
        m.flat(x0, x1, y0, y1, z - 0.004, "dark")
        n = max(1, int((x1 - x0) / size))
        w = (x1 - x0) / n
        for i in range(n):
            y = y0 - pick.uniform(0, 1.6)
            while y < y1:
                e = y + pick.uniform(1.2, 2.4)
                p, q = max(y, y0), min(e, y1)
                if q - p > 0.02:
                    m.flat(
                        x0 + i * w + 0.002,
                        x0 + (i + 1) * w - 0.002,
                        p + 0.002,
                        q - 0.002,
                        z,
                        pick.choice((a, a, b or a)),
                    )
                y = e
        return
    size = size or 0.4
    nx, ny = max(1, round((x1 - x0) / size)), max(1, round((y1 - y0) / size))
    w, d = (x1 - x0) / nx, (y1 - y0) / ny
    if kind == "tiles":
        m.flat(x0, x1, y0, y1, z - 0.003, "paving joint")
    for i in range(nx):
        for j in range(ny):
            c = (a if (i + j) % 2 else b) if kind == "checks" else pick.choice((a, a, a, b or a))
            g_ = 0.004 if kind == "tiles" else 0
            m.flat(x0 + i * w + g_, x0 + (i + 1) * w - g_, y0 + j * d + g_, y0 + (j + 1) * d - g_, z, c)


def room(
    m,
    x0,
    x1,
    y0,
    y1,
    z=0,
    h=2.9,
    wall="cream",
    ground=("boards", "wood", "wood dark"),
    ceiling="white a",
    dado=None,
    skirt="wood dark",
    rail=None,
    holes=None,
    tiles=False,
    sockets=True,
    cornice=None,
    seed=1,
    size=None,
):
    """The skin of a room, seen from inside: its floor, its walls with their openings, its ceiling."""
    if dado and dado[0].startswith("wood"):
        MATERIALS.setdefault("panel " + dado[0], MATERIALS[dado[0]])
        dado = ("panel " + dado[0], dado[1])
    holes = holes or {}
    pick = random.Random(seed)
    o = 0.006
    X0, X1, Y0, Y1 = x0 + o, x1 - o, y0 + o, y1 - o
    if ground:
        floor(m, x0, x1, y0, y1, z + 0.02, *ground, size=size, seed=seed)
    if ceiling:
        if ceiling in ("white a", "white b", "cream") and h > 2.5:
            self_ = [
                m.at @ Vector(q)
                for q in (
                    (x0, y1, z + h - 0.0125),
                    (x1, y1, z + h - 0.0125),
                    (x1, y0, z + h - 0.0125),
                    (x0, y0, z + h - 0.0125),
                )
            ]
            m.ceilings.append((self_, tiles, x1 - x0, y1 - y0))
        m.add([(x0, y1, z + h), (x1, y1, z + h), (x1, y0, z + h), (x0, y0, z + h)], [(0, 1, 2, 3)], ceiling)
        if tiles:
            for i in range(1, round((x1 - x0) / 0.6)):
                x = x0 + i * 0.6
                if x < x1:
                    m.box((0.02, y1 - y0, 0.012), (x, (y0 + y1) / 2, z + h - 0.012), "white b")
            for i in range(1, round((y1 - y0) / 0.6)):
                y = y0 + i * 0.6
                if y < y1:
                    m.box((x1 - x0, 0.02, 0.012), ((x0 + x1) / 2, y, z + h - 0.012), "white b")
    for side, at, a, b in (("s", Y0, x0, x1), ("n", Y1, x0, x1), ("w", X0, y0, y1), ("e", X1, y0, y1)):
        gaps = [(p, q, r + z, s + z) for p, q, r, s in holes.get(side, ())]
        for p, q, r, s in cut(a, b, z, z + h, gaps):
            if dado and r < z + dado[1] < s:
                pane(m, side, at, p, q, r, z + dado[1], dado[0])
                pane(m, side, at, p, q, z + dado[1], s, wall)
            else:
                pane(m, side, at, p, q, r, s, dado[0] if dado and s <= z + dado[1] + 0.001 else wall)
        inward = {"s": (0, 1), "n": (0, -1), "w": (1, 0), "e": (-1, 0)}[side]

        def strip(p, q, low, high, out, paint):
            c = (p + q) / 2
            k = at
            if side in "sn":
                m.box((q - p, out, high), (c, k + inward[1] * out / 2, low), paint)
            else:
                m.box((out, q - p, high), (k + inward[0] * out / 2, c, low), paint)

        if skirt:
            for p, q, r, s in cut(a, b, z, z + 0.1, gaps):
                strip(p, q, z, 0.1, 0.018, skirt)
        if rail or dado:
            for p, q, r, s in cut(
                a, b, z + (dado[1] if dado else 0.9), z + (dado[1] if dado else 0.9) + 0.04, gaps
            ):
                strip(p, q, r, 0.045, 0.022, rail or skirt or "wood")
        if cornice:
            strip(a, b, z + h - 0.07, 0.07, 0.05, cornice)
        for p, q, r, s in gaps:  # the architrave of each opening
            if skirt and s - z > 1.9:
                strip(p - 0.07, p, r, s - r + 0.07, 0.02, skirt)
                strip(q, q + 0.07, r, s - r + 0.07, 0.02, skirt)
                strip(p, q, s, 0.07, 0.02, skirt)
                if q + 0.25 < b:
                    strip(q + 0.16, q + 0.24, z + 1.15, 0.12, 0.012, "white a")  # a switch
        if sockets:
            t = a + pick.uniform(0.5, 1.2)
            while t < b - 0.4:
                if all(t + 0.1 < p or t > q + 0.1 for p, q, r, s in gaps):
                    strip(t, t + 0.075, z + 0.3, 0.115, 0.01, "white a")
                t += pick.uniform(1.6, 2.6)


def partition(m, a, b, holes, h=2.9, z=0, thick=0.12, paint="white b"):
    """A wall inside a building, along x from a to b at y = 0, with its solids; its faces wear the rooms' skins."""
    for p, q, r, s in cut(a, b, z, z + h, [(p, q, r + z, s + z) for p, q, r, s in holes]):
        m.box((q - p, thick - 0.014, s - r), ((p + q) / 2, 0, r), paint)
        m.solid(p, q, -thick / 2, thick / 2, r, s)


for f in (pane, floor, room, partition):
    setattr(M, f.__name__, f)
MATERIALS.update(
    {
        "wood dark": P(0.14, 0.072, 0.036, r=0.65),
        "wood pale": P(0.50, 0.33, 0.18, r=0.7),
        "wood red": P(0.24, 0.085, 0.040, r=0.55),
        "wood grey": P(0.27, 0.235, 0.195, r=0.85),
        "mustard": P(0.55, 0.34, 0.05, r=0.9),
        "olive": P(0.16, 0.17, 0.055, r=0.9),
        "sage": P(0.33, 0.40, 0.28, r=0.9),
        "peach": P(0.74, 0.46, 0.30, r=0.9),
        "mint": P(0.42, 0.60, 0.48, r=0.85),
        "teal": P(0.035, 0.19, 0.20, r=0.8),
        "rust cloth": P(0.42, 0.13, 0.045, r=0.95),
        "maroon": P(0.17, 0.025, 0.030, r=0.8),
        "burgundy": P(0.10, 0.010, 0.018, r=0.9),
        "lilac": P(0.42, 0.34, 0.52, r=0.9),
        "denim": P(0.085, 0.13, 0.24, r=0.95),
        "grey cloth": P(0.24, 0.24, 0.25, r=0.95),
        "dark cloth": P(0.055, 0.055, 0.065, r=0.95),
        "sheet": P(0.72, 0.70, 0.66, r=0.95),
        "skin paper": P(0.66, 0.55, 0.40, r=0.9),
        "paper": P(0.76, 0.74, 0.68, r=0.9),
        "card": P(0.42, 0.27, 0.145, r=0.9),
        "card dark": P(0.32, 0.20, 0.10, r=0.9),
        "newsprint": P(0.52, 0.50, 0.45, r=0.95),
        "carpet": P(0.20, 0.095, 0.075, r=1),
        "carpet b": P(0.155, 0.075, 0.062, r=1),
        "carpet teal": P(0.045, 0.13, 0.13, r=1),
        "carpet teal b": P(0.035, 0.105, 0.11, r=1),
        "lino": P(0.42, 0.37, 0.27, r=0.45),
        "lino b": P(0.38, 0.33, 0.235, r=0.45),
        "tile white": P(0.70, 0.70, 0.66, r=0.25),
        "tile mint": P(0.34, 0.55, 0.46, r=0.25),
        "tile pink": P(0.68, 0.36, 0.34, r=0.25),
        "tile black": P(0.03, 0.03, 0.034, r=0.25),
        "ceramic": P(0.80, 0.79, 0.75, r=0.15),
        "steel bright": P(0.52, 0.53, 0.54, r=0.32, m=1),
        "iron": P(0.10, 0.10, 0.11, r=0.55, m=0.6),
        "plastic white": P(0.70, 0.69, 0.65, r=0.45),
        "plastic grey": P(0.22, 0.22, 0.225, r=0.5),
        "plastic beige": P(0.55, 0.48, 0.36, r=0.5),
        "screen": P(0.012, 0.014, 0.016, r=0.12),
        "mirror": P(0.72, 0.75, 0.76, r=0.04, m=1),
        "bottle green": P(0.02, 0.11, 0.045, r=0.15),
        "bottle brown": P(0.13, 0.045, 0.010, r=0.15),
        "bottle clear": P(0.42, 0.50, 0.50, r=0.12),
        "whisky": P(0.44, 0.15, 0.012, r=0.15),
        "fur": P(0.36, 0.17, 0.055, r=1),
        "fur white": P(0.72, 0.66, 0.56, r=1),
        "bulb lit": P(1, 0.74, 0.42, r=0.4, e=9),
        "bulb cool": P(0.86, 0.95, 1, r=0.4, e=7),
        "neon pink": P(1, 0.10, 0.34, r=0.4, e=8),
        "screen lit": P(0.20, 0.52, 0.92, r=0.4, e=2.2),
        "led green": P(0.1, 1, 0.25, r=0.4, e=5),
        "led red": P(1, 0.06, 0.03, r=0.4, e=5),
        "torch": P(1, 0.92, 0.74, r=0.4, e=12),
        "school bus": P(0.80, 0.36, 0.01, r=0.42),
        "cab yellow": P(0.84, 0.47, 0.008, r=0.38),
        "police navy": P(0.012, 0.022, 0.06, r=0.35),
        "gunmetal": P(0.09, 0.10, 0.115, r=0.32, m=0.5),
        "candy red": P(0.40, 0.012, 0.014, r=0.25),
        "champagne": P(0.48, 0.41, 0.31, r=0.3, m=0.4),
        "seafoam": P(0.27, 0.50, 0.42, r=0.35),
        "delivery brown": P(0.13, 0.062, 0.024, r=0.5),
        "work white": P(0.66, 0.66, 0.63, r=0.4),
        "forest": P(0.022, 0.072, 0.040, r=0.35),
        "sunset": P(0.62, 0.16, 0.03, r=0.3),
        "primer": P(0.21, 0.20, 0.19, r=0.95),
        "sign green": P(0.012, 0.16, 0.085, r=0.5),
        "sign blue": P(0.012, 0.075, 0.28, r=0.5),
        "sign red": P(0.52, 0.012, 0.016, r=0.5),
        "hi vis": P(0.86, 0.24, 0.008, r=0.6),
        "mud": P(0.27, 0.105, 0.052, r=0.95),
        "mud dry": P(0.36, 0.160, 0.085, r=1),
        "wet": P(0.035, 0.034, 0.035, r=0.10),
    }
)
MATERIALS.update(
    {
        "vct pale": P(0.56, 0.57, 0.55, r=0.4),
        "vct pale b": P(0.50, 0.51, 0.50, r=0.4),
        "vct grey": P(0.30, 0.30, 0.295, r=0.45),
        "vct grey b": P(0.265, 0.265, 0.265, r=0.45),
        "quarry": P(0.27, 0.085, 0.050, r=0.55),
        "quarry b": P(0.23, 0.070, 0.042, r=0.55),
        "peach pale": P(0.55, 0.42, 0.29, r=0.4),
    }
)
