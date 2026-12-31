"""What the station's yard keeps of the place's first version: pieces that make their Blender objects themselves,
each a primitive with its paint. The paints of every module are in `MATERIALS`; the pieces of the street are made
with `core.M`."""

import math
import random

import bpy
from mathutils import Matrix, Vector

# Each material: its colour, its roughness, its metalness, and how strongly it glows.
MATERIALS = {
    "rock": ((0.36, 0.29, 0.22), 0.95, 0, 0),
    "pale rock": ((0.415, 0.34, 0.26), 0.95, 0, 0),
    "dark rock": ((0.295, 0.235, 0.175), 0.95, 0, 0),
    "earth": ((0.21, 0.155, 0.10), 0.95, 0, 0),
    "wet ground": ((0.075, 0.062, 0.05), 0.45, 0, 0),
    "water": ((0.012, 0.015, 0.017), 0.04, 0, 0),
    "oil": ((0.10, 0.095, 0.09), 0.4, 0, 0),
    "new slab": ((0.49, 0.47, 0.42), 0.85, 0, 0),
    "old slab": ((0.33, 0.31, 0.28), 0.85, 0, 0),
    "sand": ((0.40, 0.33, 0.24), 0.95, 0, 0),
    "asphalt": ((0.07, 0.07, 0.07), 0.9, 0, 0),
    "line": ((0.70, 0.68, 0.62), 0.8, 0, 0),
    "concrete": ((0.42, 0.40, 0.36), 0.85, 0, 0),
    "steel": ((0.33, 0.33, 0.34), 0.5, 0.8, 0),
    "dark": ((0.03, 0.03, 0.035), 0.6, 0, 0),
    "paint": ((0.55, 0.32, 0.05), 0.6, 0, 0),
    "teal": ((0.10, 0.20, 0.19), 0.5, 0, 0),
    "red": ((0.45, 0.05, 0.03), 0.5, 0, 0),
    "worn sand": ((0.30, 0.24, 0.17), 0.95, 0, 0),
    "needles": ((0.06, 0.08, 0.042), 0.9, 0, 0),
    "dry leaves": ((0.20, 0.17, 0.07), 0.9, 0, 0),
    "bark": ((0.13, 0.09, 0.06), 0.95, 0, 0),
    "wood": ((0.28, 0.18, 0.10), 0.8, 0, 0),
    "cloth": ((0.16, 0.18, 0.22), 0.9, 0, 0),
    "skin": ((0.50, 0.38, 0.30), 0.7, 0, 0),
    "warm light": ((1.0, 0.66, 0.32), 0.5, 0, 40),
    "green light": ((0.1, 1.0, 0.25), 0.5, 0, 12),
    "red light": ((1.0, 0.08, 0.04), 0.5, 0, 12),
    "amber light": ((1.0, 0.42, 0.06), 0.5, 0, 16),
    "blue light": ((0.12, 0.75, 1.0), 0.5, 0, 10),
    "mint light": ((0.22, 1.0, 0.72), 0.5, 0, 9),
    "grass": ((0.15, 0.16, 0.055), 0.9, 0, 0),
    "rust": ((0.20, 0.085, 0.04), 0.9, 0, 0),
    "patch": ((0.16, 0.155, 0.15), 0.95, 0, 0),
}

# Letters of three columns and five rows, each row's bits from the left: what the signs say in blocks.
LETTERS = {
    "A": "25755",
    "B": "65656",
    "C": "34443",
    "D": "65556",
    "E": "74647",
    "F": "74644",
    "G": "34553",
    "H": "55755",
    "I": "72227",
    "K": "55655",
    "L": "44447",
    "N": "57775",
    "O": "75557",
    "P": "65644",
    "Q": "75573",
    "R": "65655",
    "S": "34216",
    "T": "72222",
    "U": "55557",
    "W": "55775",
    "Y": "55222",
    "0": "75557",
    "1": "26227",
    "2": "61247",
    "4": "55711",
    "5": "74616",
    "7": "71244",
    "8": "75757",
    "9": "75716",
    ".": "00002",
    " ": "00000",
}


def material(name):
    """The Blender material of a paint. Its glow is a strength, in its own colour, or a colour of its own."""
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    color, roughness, metalness, glow = MATERIALS[name]
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    shader = made.node_tree.nodes["Principled BSDF"].inputs
    shader["Base Color"].default_value = (*color, 1)
    shader["Roughness"].default_value = roughness
    shader["Metallic"].default_value = metalness
    if isinstance(glow, tuple):
        strength = max(glow)
        color = tuple(part / strength for part in glow) if strength > 0 else color
    else:
        strength = glow
    if strength > 0:
        shader["Emission Color"].default_value = (*color, 1)
        shader["Emission Strength"].default_value = strength
    return made


def box(size, at, paint, bevel=0.01):
    """A box of `size`, its base's middle at `at`."""
    bpy.ops.mesh.primitive_cube_add(size=1, location=(at[0], at[1], at[2] + size[2] / 2))
    made = bpy.context.object
    made.scale = size
    bpy.ops.object.transform_apply(location=True, rotation=False, scale=True)
    made.data.materials.append(material(paint))
    if bevel:
        edge = made.modifiers.new("edge", "BEVEL")
        edge.width = min(bevel, min(size) / 4)
        edge.segments = 1
        bpy.ops.object.modifier_apply(modifier="edge")
    return made


def cylinder(radius, height, at, paint, top=None, axis="z", sides=24):
    """A cylinder, or a cone cut at the radius `top`, its base's middle at `at` along `axis`."""
    turn = {"z": (0, 0, 0), "x": (0, math.pi / 2, 0), "y": (math.pi / 2, 0, 0)}[axis]
    middle = (
        Vector(at)
        + {"z": Vector((0, 0, 1)), "x": Vector((1, 0, 0)), "y": Vector((0, -1, 0))}[axis] * height / 2
    )
    bpy.ops.mesh.primitive_cone_add(
        vertices=sides,
        radius1=radius,
        radius2=radius if top is None else top,
        depth=height,
        location=middle,
        rotation=turn,
    )
    made = bpy.context.object
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    made.data.materials.append(material(paint))
    # Written in the mesh itself: a modifier would be lost once the parts are joined.
    bpy.ops.object.shade_smooth_by_angle(angle=math.radians(40))
    return made


def ball(radius, at, paint):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=radius, location=at, segments=20, ring_count=12)
    made = bpy.context.object
    bpy.ops.object.transform_apply(location=True, rotation=False, scale=True)
    made.data.materials.append(material(paint))
    bpy.ops.object.shade_smooth()
    return made


def ribbon(points, width, height, paint, aside=0.0):
    """A strip on the ground, `width` wide, along `points`, shifted by `aside` to their left."""
    corners, faces = [], []
    for index, point in enumerate(points):
        before = Vector(points[max(index - 1, 0)])
        after = Vector(points[min(index + 1, len(points) - 1)])
        along = (after - before).normalized()
        left = Vector((-along.y, along.x))
        for side in (aside + width / 2, aside - width / 2):
            corner = Vector(point) + left * side
            corners.append((corner.x, corner.y, height))
        if index:
            last = 2 * index
            faces.append((last - 2, last - 1, last + 1, last))
    mesh = bpy.data.meshes.new("strip")
    mesh.from_pydata(corners, [], faces)
    made = bpy.data.objects.new("strip", mesh)
    bpy.context.scene.collection.objects.link(made)
    made.data.materials.append(material(paint))
    return made


def moved(parts, to):
    """`parts`, each shifted by `to`."""
    for part in parts:
        part.data.transform(Matrix.Translation(to))
    return parts


def ruffled(part, by, pick):
    """`part`, each of its corners moved by up to `by` metres."""
    for corner in part.data.vertices:
        corner.co += Vector([pick.uniform(-by, by) for _ in range(3)])
    return part


def pine(height, seed):
    pick = random.Random(seed)
    parts = [cylinder(0.018 * height, height * 0.9 + 2, (0, 0, -2), "bark", top=0.03, sides=7)]
    tiers = 6
    for tier in range(tiers):
        share = tier / tiers
        low = height * (0.17 + 0.8 * share)
        parts.append(
            ruffled(
                cylinder(
                    height * 0.21 * (1 - share) + 0.25,
                    height * 0.27,
                    (pick.uniform(-0.1, 0.1), pick.uniform(-0.1, 0.1), low),
                    "needles",
                    top=0.05,
                    sides=11,
                ),
                0.022 * height,
                pick,
            )
        )
    return parts


def bush(seed, paint):
    pick = random.Random(seed)
    parts = []
    for _ in range(6):
        wide = pick.uniform(0.28, 0.5)
        bpy.ops.mesh.primitive_ico_sphere_add(
            subdivisions=2,
            radius=wide,
            location=(pick.uniform(-0.5, 0.5), pick.uniform(-0.45, 0.45), wide * 0.5),
        )
        made = bpy.context.object
        bpy.ops.object.transform_apply(location=True, rotation=False, scale=True)
        made.data.materials.append(material(paint))
        parts.append(ruffled(made, 0.07, pick))
    return parts


def road():
    """The road's line, x and y: straight past the station, it bends into the gorge at both ends."""

    def x(y):
        return -15 + max(0, y - 42) ** 2 / 46 - max(0, -30 - y) ** 2 / 46

    return [(x(y), y) for y in range(-76, 101, 2)]


def pieces():
    """Each piece's name and what makes it."""
    # The electric panel, whose door is open to the front, and what it shows.
    yield (
        "panel",
        lambda: [
            box((0.9, 0.06, 1.3), (0, 0.13, 0.6), "steel"),
            box((0.06, 0.3, 1.3), (-0.45, 0, 0.6), "steel"),
            box((0.06, 0.3, 1.3), (0.45, 0, 0.6), "steel"),
            box((0.96, 0.3, 0.06), (0, 0, 0.56), "steel"),
            box((0.96, 0.3, 0.06), (0, 0, 1.88), "steel"),
            box((0.3, 0.2, 0.56), (0, 0.05, 0), "steel"),
            box((0.36, 0.1, 0.1), (0, 0.07, 1.28), "dark"),
            box((0.36, 0.1, 0.1), (0, 0.07, 0.92), "dark"),
            box((0.02, 0.45, 1.3), (-0.49, -0.35, 0.6), "steel"),
        ],
    )
    yield "panel_fuse", lambda: fuse((0, 0.02, 1.0))
    yield "panel_light_on", lambda: [ball(0.045, (0.3, 0.08, 1.65), "green light")]
    yield "panel_light_off", lambda: [ball(0.045, (0.3, 0.08, 1.65), "red light")]
    # The fuse, standing on its base, and the tool crate that it fell from.
    yield "fuse", lambda: fuse((0, 0, 0))
    yield (
        "tool_crate",
        lambda: [
            box((0.7, 0.4, 0.05), (0, 0, 0), "red"),
            box((0.7, 0.04, 0.3), (0, 0.18, 0), "red"),
            box((0.7, 0.04, 0.3), (0, -0.18, 0), "red"),
            box((0.04, 0.4, 0.3), (0.33, 0, 0), "red"),
            box((0.04, 0.4, 0.3), (-0.33, 0, 0), "red"),
        ],
    )
    # The gantry: its legs, its beam, whose origin is the middle of its base, the hoist's trolley,
    # the cable, which hangs a metre down from its origin, the hook, whose origin is where the cable
    # ends, and the load, whose origin is the middle of its base.
    yield (
        "gantry_leg",
        lambda: [
            box((0.3, 0.3, 6.8), (0, 0, 0), "paint"),
            box((0.5, 4, 0.4), (0, 0, 0), "paint"),
        ],
    )
    yield "gantry_beam", lambda: [box((9, 0.35, 0.5), (0, 0, 0), "paint")]
    yield "hoist_trolley", lambda: [box((0.7, 0.5, 0.45), (0, 0, -0.45), "teal")]
    yield "hoist_cable", lambda: [cylinder(0.025, 1, (0, 0, -1), "dark", sides=8)]
    yield (
        "hoist_hook",
        lambda: [
            cylinder(0.11, 0.3, (0, 0, -0.3), "red"),
            cylinder(0.02, 0.35, (0, 0, -0.65), "dark", sides=8),
        ],
    )
    yield "stone_block", lambda: [box((1.9, 1.6, 1.5), (0, 0, 0), "concrete", 0.05)]
    yield (
        "hoist_control",
        lambda: [
            cylinder(0.05, 1.0, (0, 0, 0), "steel"),
            box((0.3, 0.16, 0.42), (0, 0, 1.0), "paint"),
            cylinder(0.05, 0.05, (0, -0.08, 1.3), "teal", axis="y"),
            cylinder(0.05, 0.05, (0, -0.08, 1.13), "red", axis="y"),
        ],
    )
    yield "lamp_head", lambda: [box((0.6, 0.3, 0.12), (0, 0, -0.12), "dark")]
    yield "lamp_bulb_lit", lambda: [box((0.5, 0.22, 0.03), (0, 0, -0.15), "warm light", 0)]
    yield "lamp_bulb_out", lambda: [box((0.5, 0.22, 0.03), (0, 0, -0.15), "line", 0)]
    yield "power_wires", lambda: [part for x in (-0.8, 0, 0.8) for part in wire(x, 25, 0.9)]
    yield (
        "transformer_pole",
        lambda: [
            *power_pole(),
            cylinder(0.32, 1, (0, -0.5, 6.6), "steel"),
            box((0.5, 0.2, 0.7), (0, -0.25, 1.2), "steel"),
            cylinder(0.03, 5.2, (0.1, -0.17, 1.8), "dark", sides=8),
        ],
    )
    # The workshop's: a lift of two posts, the car broken down on it, tyres, tools.
    yield (
        "car_lift",
        lambda: [
            *[box((0.35, 0.45, 3.2), (x, 0, 0), "teal") for x in (-1.6, 1.6)],
            *[box((0.9, 0.14, 0.12), (x, y, 1.42), "dark") for x in (-1.1, 1.1) for y in (-0.8, 0.8)],
            *[box((0.14, 1.7, 0.12), (x, 0, 1.42), "dark") for x in (-1.45, 1.45)],
        ],
    )
    yield (
        "tyre_stack",
        lambda: [
            cylinder(0.33 - 0.01 * (z % 2), 0.2, (0.03 * (z % 3), 0.02 * (z % 2), 0.22 * z), "dark")
            for z in range(4)
        ],
    )
    yield "tow_truck", tow_truck
    # What is left of the quarry.
    yield "excavator", excavator
    yield (
        "hopper",
        lambda: [
            *[box((0.3, 0.3, 3), (x, y, 0), "steel") for x in (-1.7, 1.7) for y in (-1.7, 1.7)],
            turned(cylinder(1, 2.2, (0, 0, 3), "steel", 2.7, sides=4), (0, 0, 45), (0, 0, 0)),
            box((3.9, 3.9, 0.7), (0, 0, 5.2), "paint"),
        ],
    )
    yield (
        "conveyor",
        lambda: [
            turned(box((14, 1.1, 0.3), (0, 0, 0), "dark"), (0, -19, 0), (0, 0, 2.6)),
            *[
                turned(box((14, 0.08, 0.5), (0, y, -0.1), "paint"), (0, -19, 0), (0, 0, 2.6))
                for y in (-0.6, 0.6)
            ],
            *[
                box((0.16, 0.16, h), (x, y, 0), "steel")
                for x, h in ((-2, 1.8), (4.6, 4.05))
                for y in (-0.6, 0.6)
            ],
        ],
    )
    yield "gravel_heap", lambda: [cylinder(4.2, 2.8, (0, 0, -0.05), "sand", 0.35, sides=11)]
    yield "container", lambda: container("teal")
    # The signs of life.
    yield (
        "toilets",
        lambda: [
            box((4.4, 2.8, 2.7), (0, 0, 0), "line"),
            box((4.8, 3.2, 0.18), (0, 0, 2.7), "teal"),
            *[box((0.9, 0.06, 2), (x, -1.4, 0.04), "steel") for x in (-1, 1)],
            box((0.7, 0.04, 0.44), (0, -1.41, 1.7), "teal"),
            *words("WC", (0, -1.43, 1.79), 0.26, "line"),
        ],
    )
    yield (
        "vending_machine",
        lambda: [box((1, 0.8, 1.85), (0, 0, 0), "red"), box((0.2, 0.03, 0.5), (0.34, -0.41, 0.9), "dark")],
    )
    yield "vending_front_lit", lambda: [box((0.6, 0.03, 1.1), (-0.12, -0.41, 0.6), "warm light", 0)]
    yield "vending_front_out", lambda: [box((0.6, 0.03, 1.1), (-0.12, -0.41, 0.6), "dark", 0)]
    yield (
        "bin",
        lambda: [cylinder(0.26, 0.85, (0, 0, 0), "teal", 0.29), cylinder(0.31, 0.08, (0, 0, 0.85), "dark")],
    )
    yield (
        "picnic_table",
        lambda: [
            box((1.8, 0.75, 0.06), (0, 0, 0.7), "wood"),
            *[box((1.8, 0.28, 0.05), (0, y, 0.42), "wood") for y in (-0.75, 0.75)],
            *[box((0.08, 1.6, 0.08), (x, 0, 0.34), "steel") for x in (-0.6, 0.6)],
            *[box((0.08, 0.5, 0.7), (x, 0, 0), "steel") for x in (-0.6, 0.6)],
        ],
    )
    yield (
        "water_tank",
        lambda: [
            *[box((0.18, 0.18, 4), (x, y, 0), "steel") for x in (-0.95, 0.95) for y in (-0.95, 0.95)],
            box((2.4, 2.4, 0.15), (0, 0, 4), "steel"),
            cylinder(1.25, 2.1, (0, 0, 4.15), "line"),
            cylinder(1.35, 0.5, (0, 0, 6.25), "teal", 0.1),
        ],
    )
    # What stands around, and the car, in blocks: its outline is not drawn yet.
    yield (
        "drum",
        lambda: [
            cylinder(0.3, 0.9, (0, 0, 0), "paint"),
            *[cylinder(0.315, 0.03, (0, 0, z), "dark") for z in (0.28, 0.6)],
        ],
    )
    for index, name in enumerate(("bush_a", "bush_b", "bush_c")):
        yield name, lambda index=index: bush(81 + index, "needles" if index == 1 else "dry leaves")
    yield (
        "tank_covers",
        lambda: [
            part
            for x, paint in ((-1.8, "red"), (0, "teal"), (1.8, "line"))
            for part in (
                cylinder(0.5, 0.02, (x, 0, 0.03), paint),
                cylinder(0.4, 0.035, (x, 0, 0.03), "steel"),
            )
        ],
    )
    yield (
        "cone",
        lambda: [
            box((0.36, 0.36, 0.04), (0, 0, 0), "dark"),
            cylinder(0.14, 0.62, (0, 0, 0.04), "red", top=0.03),
            cylinder(0.105, 0.12, (0, 0, 0.28), "line", top=0.083),
        ],
    )
    yield (
        "air_post",
        lambda: [
            box((0.42, 0.3, 1.35), (0, 0, 0), "red", 0.04),
            box((0.3, 0.02, 0.22), (0, -0.16, 0.98), "line"),
            *tube(
                [
                    (
                        0.2 * math.sin(math.radians(40 * n)),
                        -0.17 - 0.004 * n,
                        0.55 + 0.2 * math.cos(math.radians(40 * n)),
                    )
                    for n in range(17)
                ],
                0.016,
                "dark",
            ),
        ],
    )
    yield (
        "engine_stand",
        lambda: [
            box((0.08, 1, 0.08), (-0.3, 0, 0.05), "red"),
            box((0.08, 1, 0.08), (0.3, 0, 0.05), "red"),
            box((0.7, 0.08, 0.08), (0, 0.4, 0.05), "red"),
            box((0.1, 0.1, 0.9), (0, 0.42, 0.05), "red"),
            box((0.46, 0.6, 0.42), (0, 0, 0.7), "steel", 0.05),
            box((0.3, 0.5, 0.18), (0, 0, 1.1), "dark", 0.03),
            *[cylinder(0.035, 0.24, (0.2, y, 0.95), "wood", axis="x") for y in (-0.2, -0.07, 0.07, 0.2)],
            cylinder(0.12, 0.05, (0, -0.3, 0.85), "dark", axis="y"),
        ],
    )
    yield (
        "trolley_jack",
        lambda: [
            box((0.3, 0.8, 0.12), (0, 0, 0.05), "red"),
            box((0.08, 0.4, 0.06), (0, -0.2, 0.2), "steel"),
            turned(cylinder(0.02, 1.1, (0, 0, 0), "steel"), (-38, 0, 0), (0, 0.36, 0.14)),
            *wheels(0.16, (-0.3, 0.3), 0.06, 0.05),
        ],
    )
    yield (
        "oil_cans",
        lambda: [
            box(size, at, paint, 0.02)
            for size, at, paint in (
                ((0.24, 0.16, 0.34), (0, 0, 0), "red"),
                ((0.24, 0.16, 0.34), (0.3, 0.06, 0), "teal"),
                ((0.2, 0.2, 0.24), (-0.32, -0.04, 0), "paint"),
                ((0.5, 0.36, 0.08), (0.02, -0.42, 0), "dark"),
            )
        ],
    )
    yield (
        "pallet",
        lambda: [
            *[box((1.2, 0.12, 0.025), (0, y, 0.12), "wood", 0) for y in (-0.34, -0.17, 0, 0.17, 0.34)],
            *[box((0.1, 0.8, 0.12), (x, 0, 0), "wood", 0) for x in (-0.55, 0, 0.55)],
        ],
    )
    yield (
        "loaded_pallet",
        lambda: [
            *[box((0.1, 0.8, 0.12), (x, 0, 0), "wood", 0) for x in (-0.55, 0, 0.55)],
            box((1.2, 0.8, 0.03), (0, 0, 0.12), "wood", 0),
            *[
                box((0.56, 0.36, 0.3), (x, y, z), paint)
                for x, y, z, paint in (
                    (-0.29, -0.19, 0.15, "wood"),
                    (0.29, -0.19, 0.15, "wood"),
                    (-0.29, 0.19, 0.15, "wood"),
                    (0.29, 0.19, 0.15, "teal"),
                    (-0.27, 0.0, 0.45, "wood"),
                    (0.31, 0.15, 0.45, "wood"),
                )
            ],
        ],
    )
    for name, paint in ():
        yield (
            name,
            lambda paint=paint: [
                *wire(0, 8, 0.45),
                *[
                    ball(0.05, (0, -8 * at, -1.8 * at * (1 - at) - 0.08), paint)
                    for at in (n / 12 for n in range(1, 12))
                ],
            ],
        )
    yield (
        "planter",
        lambda: [
            box((1.7, 0.55, 0.45), (0, 0, 0), "concrete", 0.03),
            box((1.56, 0.42, 0.02), (0, 0, 0.44), "worn sand"),
            *[
                turned(part, (0, 0, 0), (x, 0, 0.45))
                for x, seed in ((-0.5, 111), (0, 112), (0.5, 113))
                for part in grass(seed, 14, 0.12, 0.5)
            ],
        ],
    )
    yield (
        "utility_cabinet",
        lambda: [
            box((1.5, 0.8, 0.12), (0, 0, 0), "concrete"),
            box((0.7, 0.5, 1.25), (-0.36, 0, 0.12), "teal", 0.02),
            box((0.6, 0.45, 0.95), (0.36, 0, 0.12), "steel", 0.02),
            box((0.3, 0.02, 0.2), (-0.36, -0.26, 0.9), "paint"),
            *[box((0.4, 0.02, 0.02), (0.36, -0.23, 0.8 + 0.05 * n), "dark", 0) for n in range(4)],
        ],
    )
    yield (
        "phone_post",
        lambda: [
            box((0.1, 0.1, 2.1), (0, 0.1, 0), "steel"),
            box((0.62, 0.42, 0.9), (0, 0, 1.15), "teal", 0.03),
            box((0.5, 0.04, 0.76), (0, -0.2, 1.22), "steel"),
            box((0.1, 0.09, 0.26), (-0.14, -0.25, 1.5), "dark", 0.02),
            *tube(
                [(-0.14, -0.27, 1.5), (-0.1, -0.33, 1.25), (0.04, -0.3, 1.2), (0.08, -0.24, 1.4)],
                0.01,
                "dark",
            ),
            box((0.16, 0.02, 0.2), (0.1, -0.23, 1.5), "dark"),
        ],
    )
    yield "service_wire", lambda: wire(0, 12, 0.5)
    # What lies on the ground, and what grows through it.
    for index, name in enumerate(("litter_a", "litter_b", "litter_c")):
        yield name, lambda index=index: litter(121 + index)
    for index, (name, count, spread, height) in enumerate(
        (("grass_a", 16, 0.13, 0.42), ("grass_b", 26, 0.28, 0.6), ("grass_c", 14, 0.2, 0.24))
    ):
        yield (
            name,
            lambda index=index, count=count, spread=spread, height=height: grass(
                141 + index, count, spread, height
            ),
        )
    yield "tyre_heap", lambda: tyre_heap(182)
    yield (
        "box_stack",
        lambda: [
            turned(box(size, (0, 0, 0), paint, 0.01), (0, 0, turn), at)
            for size, turn, at, paint in (
                ((0.6, 0.45, 0.4), 4, (0, 0, 0), "wood"),
                ((0.55, 0.4, 0.35), -9, (0.05, 0.02, 0.4), "wood"),
                ((0.4, 0.3, 0.26), 17, (-0.02, 0, 0.75), "line"),
                ((0.5, 0.5, 0.3), 12, (0.68, 0.05, 0), "teal"),
            )
        ],
    )
    yield (
        "bench",
        lambda: [
            box((1.8, 0.42, 0.06), (0, 0, 0.42), "wood"),
            *[box((0.08, 0.38, 0.42), (x, 0, 0), "steel") for x in (-0.75, 0.75)],
        ],
    )
    yield "person", figure


def turned(part, degrees, to):
    """`part`, turned about the origin by `degrees` around x, y and z, then moved to `to`."""
    part.rotation_euler = [math.radians(angle) for angle in degrees]
    part.location = to
    bpy.ops.object.select_all(action="DESELECT")
    part.select_set(True)
    bpy.context.view_layer.objects.active = part
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    return part


def words(text, at, height, paint, deep=0.05):
    """`text` in blocks, `height` metres high, its base's middle at `at`, read from Blender's -y; `deep` centres it in a board read from both sides."""
    cell = height / 5
    left = -(len(text) * 4 - 1) * cell / 2
    parts = []
    for index, letter in enumerate(text):
        for row, bits in enumerate(LETTERS[letter]):
            for start, long in {
                "1": ((2, 1),),
                "2": ((1, 1),),
                "3": ((1, 2),),
                "4": ((0, 1),),
                "5": ((0, 1), (2, 1)),
                "6": ((0, 2),),
                "7": ((0, 3),),
                "0": (),
            }[bits]:
                x = left + (index * 4 + start + long / 2) * cell
                parts.append(
                    box((long * cell, deep, cell), (at[0] + x, at[1], at[2] + (4 - row) * cell), paint, 0)
                )
    return parts


def tube(points, radius, paint, sides=6):
    """A pipe, a cable or a hose through `points`."""
    parts = []
    for start, end in zip(points, points[1:]):
        start, end = Vector(start), Vector(end)
        part = cylinder(radius, (end - start).length + radius, (0, 0, 0), paint, sides=sides)
        part.rotation_euler = (end - start).to_track_quat("Z", "Y").to_euler()
        part.location = start
        bpy.ops.object.select_all(action="DESELECT")
        part.select_set(True)
        bpy.context.view_layer.objects.active = part
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        parts.append(part)
    return parts


def flat(outline, height, paint):
    """A sheet on the ground, `outline` its corners."""
    mesh = bpy.data.meshes.new("flat")
    mesh.from_pydata([(x, y, height) for x, y in outline], [], [tuple(range(len(outline)))])
    made = bpy.data.objects.new("flat", mesh)
    bpy.context.scene.collection.objects.link(made)
    made.data.materials.append(material(paint))
    return made


def blot(seed, size, height, paint, step=30):
    """A sheet on the ground with a broken outline, within `size`."""
    pick = random.Random(seed)
    return flat(
        [
            (
                math.cos(math.radians(at)) * size[0] * pick.uniform(0.36, 0.5),
                math.sin(math.radians(at)) * size[1] * pick.uniform(0.36, 0.5),
            )
            for at in range(0, 360, step)
        ],
        height,
        paint,
    )


def slabs():
    """What sets the yard's slabs apart, within its joints: some poured again, some stained, some cracked, their corners broken."""
    pick = random.Random(161)
    across, along = (-17, -12, -7, -2, 3, 8, 13, 17), (-20, -15, -10, -5, 0, 5, 10, 15, 20)
    parts = []
    for left, right in zip(across, across[1:]):
        for low, top in zip(along, along[1:]):
            chance = pick.random()
            if chance < 0.62:
                parts.append(
                    box(
                        (right - left - 0.04, top - low - 0.04, 0.0012),
                        ((left + right) / 2, (low + top) / 2, 0.03),
                        "new slab" if chance < 0.24 else "old slab",
                        0,
                    )
                )
            if pick.random() < 0.38:
                x, points = pick.uniform(left + 1, right - 1), []
                for step in range(9):
                    points.append((x, low + (top - low) * step / 8))
                    x += pick.uniform(-0.4, 0.4)
                parts.append(ribbon(points, 0.022, 0.0325, "dark"))
            if pick.random() < 0.3:
                parts.append(moved([blot(pick.random(), (0.9, 0.8), 0.0343, "earth", 40)], (left, low, 0))[0])
    return parts


def grass(seed, count, spread, height):
    """A tuft of blades."""
    pick = random.Random(seed)
    parts = []
    for _ in range(count):
        long = height * pick.uniform(0.5, 1)
        parts.append(
            turned(
                cylinder(
                    0.02, long, (0, 0, 0), pick.choice(("grass", "grass", "dry leaves")), top=0.002, sides=3
                ),
                (pick.uniform(-28, 28), pick.uniform(-28, 28), pick.uniform(0, 360)),
                (pick.gauss(0, spread), pick.gauss(0, spread), 0),
            )
        )
    return parts


def litter(seed):
    """What people drop: cans, cups, papers, a flat box."""
    pick = random.Random(seed)
    parts = []
    for number in range(13):
        at, turn = (pick.gauss(0, 0.8), pick.gauss(0, 0.6), 0.035), pick.uniform(0, 360)
        kind = number % 4
        if kind == 0:
            parts.append(
                turned(
                    cylinder(0.033, 0.12, (0, 0, 0), pick.choice(("red", "steel", "teal"))),
                    (90, 0, turn),
                    (at[0], at[1], 0.065),
                )
            )
        elif kind == 1:
            parts.append(
                turned(box((0.2, 0.28, 0.006), (0, 0, 0), "line", 0), (pick.uniform(-6, 6), 0, turn), at)
            )
        elif kind == 2:
            parts.append(
                turned(
                    cylinder(0.03, 0.1, (0, 0, 0), "line", top=0.04, sides=10),
                    (90, 0, turn),
                    (at[0], at[1], 0.07),
                )
            )
        else:
            parts.append(turned(box((0.42, 0.3, 0.012), (0, 0, 0), "wood", 0), (0, 0, turn), at))
    return parts


def box_truck():
    """A delivery truck, its front towards Blender's -y."""
    return [
        box((2.1, 6.4, 0.25), (0, 0, 0.55), "dark"),
        box((2.35, 4.3, 2.35), (0, 1.1, 0.85), "line", 0.03),
        box((2.38, 4.32, 0.3), (0, 1.1, 1.3), "red", 0.01),
        box((2.1, 1.7, 1.0), (0, -2.1, 0.75), "red", 0.08),
        box((2.0, 1.35, 0.8), (0, -1.95, 1.72), "dark", 0.1),
        box((2.05, 1.4, 0.08), (0, -1.95, 2.48), "red", 0.03),
        box((2.2, 0.16, 0.26), (0, -3.0, 0.5), "steel"),
        *[cylinder(0.12, 0.05, (x, -2.93, 1.0), "line", axis="y") for x in (-0.78, 0.78)],
        *[box((0.05, 0.04, 2.1), (x, 3.27, 0.95), "steel") for x in (-0.55, 0, 0.55)],
        *[box((0.1, 0.2, 0.3), (x, -2.75, 1.75), "dark") for x in (-1.17, 1.17)],
        *wheels(0.92, (-2.1, 1.9), 0.44, 0.28),
    ]


def tyre_heap(seed):
    pick = random.Random(seed)
    parts = []
    for x, y, z in (
        (-0.7, 0, 0),
        (0, 0.1, 0),
        (0.72, -0.05, 0),
        (-0.35, 0.62, 0),
        (0.38, 0.66, 0),
        (-0.3, 0.2, 0.24),
        (0.4, 0.25, 0.24),
        (0.02, 0.3, 0.47),
    ):
        turn = (pick.uniform(-10, 10), pick.uniform(-10, 10), 0)
        parts += [
            turned(cylinder(0.33, 0.22, (0, 0, 0), "dark"), turn, (x, y, z + 0.02)),
            turned(cylinder(0.17, 0.23, (0, 0, 0), "patch"), turn, (x, y, z + 0.02)),
        ]
    return parts + [turned(cylinder(0.33, 0.22, (0, 0, 0), "dark"), (62, 0, 20), (1.05, -0.2, 0.16))]


def power_pole():
    return [
        cylinder(0.17, 9.6, (0, 0, 0), "wood", 0.11),
        box((2.1, 0.14, 0.16), (0, 0, 9), "wood"),
        *[cylinder(0.05, 0.16, (x, 0, 9.16), "line", sides=8) for x in (-0.8, 0, 0.8)],
    ]


def wire(x, length, sag):
    """A wire from the origin towards Blender's -y, which hangs `sag` metres lower in its middle."""
    parts, steps = [], 10

    def height(at):
        return -4 * sag * at * (1 - at)

    for step in range(steps):
        start, end = step / steps, (step + 1) / steps
        rise, run = height(end) - height(start), length / steps
        part = box((0.03, math.hypot(run, rise), 0.03), (0, 0, -0.015), "dark", 0)
        middle = (x, -(start + end) / 2 * length, (height(start) + height(end)) / 2)
        parts.append(turned(part, (-math.degrees(math.atan2(rise, run)), 0, 0), middle))
    return parts


def wheels(across, places, radius, wide):
    """A wheel on both sides of a vehicle at each of `places` along it: a tyre, and a hub that stands out of it."""
    return [
        part
        for side in (-1, 1)
        for y in places
        for part in (
            cylinder(radius, wide, (side * across - wide / 2, y, radius), "dark", axis="x"),
            cylinder(
                radius * 0.55, wide + 0.04, (side * across - wide / 2 - 0.02, y, radius), "steel", axis="x"
            ),
        )
    ]


def tow_truck():
    """A truck that carries a crane behind its cab, its front towards Blender's -y."""
    parts = [
        box((2.1, 6, 0.35), (0, 0, 0.6), "dark"),
        box((2.2, 1.9, 1.1), (0, -1.6, 0.95), "paint", 0.08),
        box((2, 1.5, 0.75), (0, -1.45, 2.05), "dark", 0.1),
        box((2.1, 1.6, 0.1), (0, -1.45, 2.8), "paint", 0.04),
        box((2, 1, 0.75), (0, -2.75, 0.8), "paint", 0.08),
        box((2.2, 3.4, 0.45), (0, 1.3, 0.95), "teal", 0.04),
        box((0.25, 0.25, 1.4), (0, 0.4, 1.4), "red"),
        turned(box((0.22, 3.2, 0.22), (0, 1.6, 0), "red"), (28, 0, 0), (0, 0.4, 1.7)),
        box((2.3, 0.2, 0.25), (0, -3.3, 0.55), "steel"),
        box((1.2, 0.2, 0.12), (0, -1.45, 2.9), "red"),
    ]
    return parts + wheels(0.95, (-2.2, 1, 2.1), 0.48, 0.3)


def excavator():
    """A digger, its bucket resting on the ground towards Blender's -y."""
    parts = [box((0.6, 4, 0.9), (x, 0, 0), "dark", 0.15) for x in (-1.1, 1.1)]
    parts += [
        box((2.6, 3.2, 1.1), (0, 0.4, 1.05), "paint", 0.06),
        box((1.1, 1.5, 1.3), (-0.7, -0.35, 2.15), "dark", 0.05),
        box((1.2, 1.6, 0.08), (-0.7, -0.35, 3.45), "paint"),
        box((2.4, 0.9, 0.9), (0, 1.6, 1.3), "dark", 0.08),
        turned(box((0.45, 4, 0.5), (0, -2, 0), "paint"), (-40, 0, 0), (0.55, -1, 1.7)),
        turned(box((0.35, 3.6, 0.4), (0, -1.8, 0), "paint"), (52, 0, 0), (0.55, -3.95, 4.3)),
        turned(box((1.1, 1, 0.95), (0, 0, 0), "steel", 0.1), (20, 0, 0), (0.55, -6.0, 0.2)),
        turned(box((0.94, 0.5, 0.7), (0, 0.28, 0.12), "dark"), (20, 0, 0), (0.55, -6.0, 0.2)),
    ]
    parts += [
        cylinder(0.3, 0.64, (x - 0.32, y, 0.45), "steel", axis="x")
        for x in (-1.1, 1.1)
        for y in (-1.45, 1.45)
    ]
    return parts


def container(paint):
    """A shipping container, its doors towards Blender's -y."""
    return [
        box((2.44, 6.06, 2.59), (0, 0, 0), paint, 0.02),
        *[box((2.5, 0.06, 2.4), (0, y / 2, 0.1), paint) for y in range(-5, 6)],
        *[box((0.05, 0.05, 2.3), (x, -3.06, 0.14), "steel") for x in (-0.7, -0.35, 0.35, 0.7)],
    ]


def wall(length, openings, paints):
    """A wall 3.2 m high and 0.2 m thick along x, with `openings`: from and to along x, then in height. `paints` are its
    bands from the ground up, each with the height where it ends."""
    parts = []

    def fill(left, right, bottom, top):
        low = bottom
        for paint, high in paints:
            up = min(high, top)
            if up > low:
                parts.append(box((right - left, 0.2, up - low), ((left + right) / 2, 0, low), paint, 0))
                low = up

    end = -length / 2
    for left, right, bottom, top in openings:
        fill(end, left, 0, 3.2)
        fill(left, right, 0, bottom)
        fill(left, right, top, 3.2)
        end = right
    fill(end, length / 2, 0, 3.2)
    return parts


def fuse(at):
    x, y, z = at
    return [
        cylinder(0.055, 0.2, (x, y, z + 0.05), "line"),
        cylinder(0.065, 0.06, (x, y, z), "paint"),
        cylinder(0.065, 0.06, (x, y, z + 0.24), "paint"),
    ]


def car():
    """A boxy utility car, its front towards Blender's -y."""
    parts = [
        box((1.85, 4.3, 0.62), (0, 0, 0.54), "teal", 0.07),
        box((1.7, 2.9, 0.72), (0, 0.55, 1.14), "dark", 0.1),
        box((1.72, 2.95, 0.08), (0, 0.55, 1.82), "teal", 0.04),
        box((1.5, 4, 0.2), (0, 0, 0.4), "dark"),
    ]
    parts += [box((1.9, 0.2, 0.22), (0, y, 0.51), "dark") for y in (-2.2, 2.2)]
    for side in (-1, 1):
        parts.append(cylinder(0.12, 0.06, (side * 0.65, -2.14, 0.92), "line", axis="y"))
    return parts + wheels(0.82, (-1.4, 1.35), 0.4, 0.26)


def figure():
    """A plain figure, 1.8 m tall, its front towards Blender's -y: the peak of its cap says so."""
    parts = [
        cylinder(0.13, 0.6, (0, 0, 0.88), "cloth", 0.19),
        ball(0.115, (0, 0, 1.63), "skin"),
        cylinder(0.05, 0.08, (0, 0, 1.47), "skin"),
        cylinder(0.12, 0.09, (0, 0, 1.67), "red", 0.1),
        box((0.2, 0.16, 0.02), (0, -0.15, 1.67), "red"),
        box((0.24, 0.05, 0.26), (0, -0.16, 1.15), "paint"),
    ]
    for side in (-1, 1):
        parts += [
            cylinder(0.065, 0.82, (side * 0.1, 0, 0.08), "dark", 0.085),
            box((0.11, 0.28, 0.08), (side * 0.1, -0.05, 0), "dark"),
            cylinder(0.04, 0.6, (side * 0.25, 0, 0.86), "cloth", 0.055),
            ball(0.05, (side * 0.25, 0, 0.83), "skin"),
        ]
    return parts
