"""Writes scene files from what the pieces noted (their plans): the furniture, the buildings with their rooms, the place."""

import glob
import json
import math
import os
import re
import sys
import uuid

A = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets") + "/"
PLANS_AT = sys.argv[1]  # the folder where `build.py` left what the pieces noted
DOOR = {
    "door_shop": 2.36,
    "door_in": 2.05,
    "door_wood": 2.05,
    "door_black": 2.05,
    "door_steel": 2.08,
    "door_swing": 2.08,
    "door_velvet": 2.6,
    "door_motel": 2.12,
}
WIDE = {"door_shop": 1.0, "door_steel": 0.96, "door_swing": 0.92, "door_velvet": 1.1, "door_motel": 0.92}


def style(kind, of):
    return next((v for k, v in sorted(of.items(), key=lambda q: -len(q[0])) if kind.startswith(k)), None)


def n(q):
    return repr(round(float(q), 5) + 0.0)


def v(x, y, z):
    return f"{{ x = {n(x)}, y = {n(y)}, z = {n(z)} }}"


def q(deg):
    a = math.radians(deg) / 2
    return f"{{ x = 0.0, y = {math.sin(a):.7f}, z = 0.0, w = {math.cos(a):.7f} }}"


def aim(yaw, pitch):
    a, p = math.radians(yaw) / 2, math.radians(pitch) / 2
    return f"{{ x = {math.cos(a) * math.sin(p):.7f}, y = {math.sin(a) * math.cos(p):.7f}, z = {-math.sin(a) * math.sin(p):.7f}, w = {math.cos(a) * math.cos(p):.7f} }}"


def lean(deg, slope):
    """Turned by `deg` about the vertical, then laid on a ground that rises by `slope` along x and along z."""
    x, z = slope
    long = math.sqrt(1 + x * x + z * z)  # the ground's normal is (-x, 1, -z) / long
    half = math.sqrt((1 + 1 / long) / 2)
    a, c = -z / long / 2 / half, x / long / 2 / half  # from the vertical to it, about (a, 0, c)
    s_, c_ = math.sin(math.radians(deg) / 2), math.cos(math.radians(deg) / 2)
    return f"{{ x = {a * c_ - c * s_:.7f}, y = {half * s_:.7f}, z = {c * c_ + a * s_:.7f}, w = {half * c_:.7f} }}"


def key(k):
    return k if re.fullmatch(r"\w+", k) else f'"{k}"'


def collider(hx, hz, h):
    return f'"open_world::Collider" = {{ Box = {{ half_x = {n(hx)}, half_z = {n(hz)}, height = {n(h)} }} }}\n'


PLANS = {}


def plan(piece):
    if piece not in PLANS:
        p = os.path.join(PLANS_AT, piece + ".json")
        PLANS[piece] = json.load(open(p)) if os.path.exists(p) else {}
    return PLANS[piece]


def single(p):
    """The one solid of a piece, if it stands around its origin: it then goes on the piece itself."""
    s = p.get("solids", ())
    if (
        len(s) == 1
        and not (p.get("placed") or p.get("doors") or p.get("lamps"))
        and all(abs(c) < 0.02 for c in s[0][:3])
        and s[0][3] == 0
    ):
        return s[0]


def own(piece):
    p = plan(piece)
    return bool(p) and not single(p)


class Scene:
    """The text of a scene file, entity after entity."""

    def __init__(self, file, head):
        self.file, self.head, self.out, self.count, self.used = file, head, [], {}, set()

    def label(self, base):
        base = base.replace("st_", "").replace("_", " ")
        self.count[base] = self.count.get(base, 0) + 1
        return (
            base if self.count[base] == 1 and base in ("station", "person") else f"{base} {self.count[base]}"
        )

    def raw(self, text):
        self.out.append(text.rstrip() + "\n")

    def put(
        self,
        piece,
        x=0,
        y=0,
        z=0,
        deg=0,
        when=None,
        use=None,
        name=None,
        stretch=None,
        col=None,
        parent=None,
        extra="",
        mesh_only=False,
        changed="",
        slope=None,
    ):
        k = key(name or self.label(piece))
        self.used.add((piece, mesh_only))
        t = f'[entities.{k}]\nprefab = "{piece}"\n' + (f'parent = "{parent}"\n' if parent else "") + "\n"
        if x or y or z or deg % 360 or stretch:
            t += (
                f'[entities.{k}.changed.".".Transform]\ntranslation = {v(x, y, z)}\n'
                + (f"rotation = {lean(deg, slope)}\n" if slope else f"rotation = {q(deg)}\n" if deg % 360 else "")
                + (f"stretch = {v(*stretch)}\n" if stretch else "")
                + "\n"
            )
        one = None if mesh_only else single(plan(piece))
        add = collider(*col) if col else collider(*one[4:]) if one else ""
        if when:
            add += f'"open_world::ShownWhen" = "{when}"\n'
        if use:
            add += f'"open_world::Use" = "{use}"\n'
        add += extra
        if add:
            t += f'[entities.{k}.added."."]\n{add}\n'
        self.raw(t + changed.replace("@", k))
        return k

    def solid(self, x, y, z, deg, hx, hz, h, name=None):
        k = key(name or self.label("body"))
        self.raw(
            f"[entities.{k}.components.Transform]\ntranslation = {v(x, y, z)}\n"
            + (f"rotation = {q(deg)}\n" if deg % 180 else "")
            + f"\n[entities.{k}.components]\n{collider(hx, hz, h)}"
        )

    def light(self, x, y, z, color, power, reach, when="LampsOn", spot=None, name=None):
        """`spot`: yaw and pitch in degrees, the inner and outer angles, whether it casts shadows."""
        k = key(name or self.label("light"))
        kind = "Spot" if spot else "Point"
        t = (
            f"[entities.{k}.components.Transform]\ntranslation = {v(x, y, z)}\n"
            + (f"rotation = {aim(*spot[:2])}\n" if spot else "")
            + f'\n[entities.{k}.components]\n"open_world::ShownWhen" = "{when}"\n\n[entities.{k}.components.Light.{kind}]\ncolor = {{ r = {n(color[0])}, g = {n(color[1])}, b = {n(color[2])}, a = 1.0 }}\nintensity = {n(power)}\nrange = {n(reach)}\n'
        )
        if spot:
            t += f"inner_cone_angle = {n(spot[2])}\nouter_cone_angle = {n(spot[3])}\ncasts_shadows = {str(bool(spot[4])).lower()}\n"
        self.raw(t)

    def door(self, kind, x, y, z, deg, opened=0, one_way=False):
        a = math.radians(opened)
        turned = (
            f'[entities.@.changed.hinge."open_world::Door"]\nopen = true\nturned = {n(a)}\nswing = {n(a)}\n'
            + (f'opens = "{"Positive" if a > 0 else "Negative"}"\n' if one_way else "")
            + "\n"
            if opened
            else ""
        )
        self.put(kind, x, y, z, deg, changed=turned)

    def expand(self, p):
        """What a piece noted, in this scene: from Blender's axes to the world's."""
        for x, y, z, deg, hx, hy, h in p.get("solids", ()):
            self.solid(x, z, -y, deg, hx, hy, h)
        for d in p.get("doors", ()):
            x, y, z, deg = d["at"]
            self.door(d["kind"], x, z, -y, deg, d["opened"], d.get("one_way", False))

        def lift(piece):
            return next(
                (
                    h
                    for k, h in dict(light_tray=-0.005, rug_=0.004, suitcase_open=0.003, mat_=0.003).items()
                    if piece.startswith(k)
                ),
                0,
            )  # off the floor or the ceiling that it touches

        for d in p.get("placed", ()):
            x, y, z, deg = d["at"]
            self.put(d["piece"], x, z + lift(d["piece"]), -y, deg, d["when"], d["use"], d["name"])
        for d in p.get("lamps", ()):
            x, y, z, deg = d["at"]
            self.light(
                x,
                z,
                -y,
                d["color"],
                d["power"],
                d["reach"],
                d["when"],
                tuple(d["spot"]) if d["spot"] else None,
            )

    def write(self):
        lines = {}
        for piece, mesh in self.used:
            scene = not mesh and (
                own(piece)
                or piece.startswith("door_")
                and not piece.endswith("_leaf")
                or os.path.exists(A + f"{piece}.scene")
            )  # a scene of that name, written by hand, holds more than its mesh
            f = f"{piece}.scene" if scene else f"pieces/{piece}.glb"
            lines[piece] = f'{piece} = {{ id = "{identity(f)}", path = "{f}" }}\n'
        open(A + self.file, "w").write(
            f"# {self.head}\n\nlayout = 2\n\n[assets]\n"
            + "".join(lines[k] for k in sorted(lines))
            + "\n"
            + "\n".join(self.out).rstrip()
            + "\n"
        )


def identity(f):
    """The ID in the metadata file beside a source, made from its path the first time."""
    meta = A + f + ".meta"
    if not os.path.exists(meta):
        sample = open(
            next(iter(glob.glob(A + ("*.scene.meta" if f.endswith(".scene") else "pieces/*.glb.meta"))))
        ).read()
        open(meta, "w").write(re.sub(r'id = "[^"]+"', f'id = "{uuid.uuid4()}"', sample, count=1))
    return re.search(r'id = "([^"]+)"', open(meta).read()).group(1)


def piece_scenes():
    """A scene file for each door, and for each piece that is more than a mesh with one solid."""
    for leaf in sorted(glob.glob(A + "pieces/door_*_leaf.glb")):
        name = os.path.basename(leaf)[:-9]
        w = style(name, WIDE) or 0.86
        s = Scene(name + ".scene", "A door: its hinge turns, its leaf hangs from it.")
        s.raw(
            f'[entities.hinge.components.Transform]\ntranslation = {v(-w / 2, 0, 0)}\n\n[entities.hinge.components]\nDriven = ["Transform"]\n"open_world::Door" = {{ open = false, turned = 0.0, swing = 1.5, opens = "Away" }}\n'
        )
        s.put(
            name + "_leaf",
            w / 2,
            name="leaf",
            parent="hinge",
            use="Door",
            col=(w / 2, 0.03, style(name, DOOR)),
        )
        s.write()
    for p in sorted(glob.glob(os.path.join(PLANS_AT, "*.json"))):
        name = os.path.basename(p)[:-5]
        if own(name):
            s = Scene(
                name + ".scene",
                f"{name.replace('st_', '').replace('_', ' ').capitalize()}: its mesh, what stands in the way, what stands in it.",
            )
            s.put(name, name="mesh", mesh_only=True)
            s.expand(plan(name))
            s.write()


SKY = f"""[entities.sun.components.Transform]
rotation = {aim(180 - 120, -43)}

[entities.sun.components]
"open_world::ShownWhen" = "Day"

[entities.sun.components.Light.Directional]
color = {{ r = 1.0, g = 0.88, b = 0.72, a = 1.0 }}
illuminance = 72000.0
casts_shadows = true
in_sky = true

[entities.moon.components.Transform]
rotation = {aim(30, -42)}

[entities.moon.components]
"open_world::ShownWhen" = "Night"

[entities.moon.components.Light.Directional]
color = {{ r = 0.62, g = 0.74, b = 1.0, a = 1.0 }}
illuminance = 0.8
casts_shadows = true
in_sky = true
"""


def place(s, x0, x1, z0, z1, relief, at, yaw):
    """The ground from `x0` to `x1` and from `z0` to `z1`, the heights of `relief` on it; the person `at` x and z."""
    s.raw(
        '[entities.station.components]\n"open_world::Station" = { time = "Night", power = false, fuse = "Lost" }\n"open_world::Notice" = {}\n'
    )
    s.raw(
        f'[entities.bounds.components.Transform]\ntranslation = {v((x0 + x1) / 2, 0, (z0 + z1) / 2)}\n\n[entities.bounds.components]\n"open_world::Bounds" = {{ half_x = {n((x1 - x0) / 2)}, half_z = {n((z1 - z0) / 2)} }}\n'
    )
    rows = [relief.heights[i : i + relief.columns] for i in range(0, len(relief.heights), relief.columns)]
    heights = "".join("  " + ", ".join(f"{h:.3f}".rstrip("0").rstrip(".") + (".0" if h == int(h) else "") for h in row) + ",\n" for row in rows)
    s.raw(
        f'[entities.relief.components.Transform]\ntranslation = {v(relief.x0, 0, relief.z0)}\n\n[entities.relief.components."open_world::Relief"]\nstep = 1.0\ncolumns = {relief.columns}\nheights = [\n{heights}]\n'
    )
    s.raw(SKY)
    s.put(
        "person",
        at[0],
        0,
        at[1],
        name="person",
        extra=f'"open_world::Person" = {{ speed = 3.2, radius = 0.25, height = 1.8, reach = 1.5 }}\n"open_world::Look" = {{ yaw = {n(yaw)} }}\n',
    )
