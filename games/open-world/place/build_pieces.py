"""Builds the pieces of the open world's place in Blender, in plain blocks, and exports them.

Run it with Blender 5.3, from the repository root:

    blender --background --factory-startup --python games/open-world/place/build_pieces.py

It writes each piece into a file of its own, `games/open-world/assets/pieces/<name>.glb`, at its true
size in metres. It places nothing: `games/open-world/assets/place.scene` and the scene files beside it
say where each piece stands, by hand or in the editor, and are their own source. A finished piece takes
the place of its block by taking its file, whose metadata file keeps the piece's asset ID. A piece's
origin is the middle of its base, where it meets the ground, unless its line below says otherwise.

Blender's axes: x to the east, y to the north, z up. The export turns them into the engine's, whose z
goes to the south: a front towards Blender's -y is a front towards the engine's +z.

What the script makes is released under CC0 1.0.
"""

import math
import os
import random

import bpy
from mathutils import Vector

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "pieces")

# Each material: its colour, its roughness, its metalness, and how strongly it glows.
MATERIALS = {
    "rock": ((0.36, 0.29, 0.22), 0.95, 0, 0),
    "sand": ((0.40, 0.33, 0.24), 0.95, 0, 0),
    "asphalt": ((0.07, 0.07, 0.07), 0.9, 0, 0),
    "line": ((0.70, 0.68, 0.62), 0.8, 0, 0),
    "concrete": ((0.42, 0.40, 0.36), 0.85, 0, 0),
    "steel": ((0.33, 0.33, 0.34), 0.5, 0.8, 0),
    "dark": ((0.03, 0.03, 0.035), 0.6, 0, 0),
    "paint": ((0.55, 0.32, 0.05), 0.6, 0, 0),
    "teal": ((0.10, 0.20, 0.19), 0.5, 0, 0),
    "red": ((0.45, 0.05, 0.03), 0.5, 0, 0),
    "wood": ((0.28, 0.18, 0.10), 0.8, 0, 0),
    "cloth": ((0.16, 0.18, 0.22), 0.9, 0, 0),
    "skin": ((0.50, 0.38, 0.30), 0.7, 0, 0),
    "warm light": ((1.0, 0.66, 0.32), 0.5, 0, 40),
    "green light": ((0.1, 1.0, 0.25), 0.5, 0, 12),
    "red light": ((1.0, 0.08, 0.04), 0.5, 0, 12),
}


def material(name):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    color, roughness, metalness, glow = MATERIALS[name]
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    shader = made.node_tree.nodes["Principled BSDF"].inputs
    shader["Base Color"].default_value = (*color, 1)
    shader["Roughness"].default_value = roughness
    shader["Metallic"].default_value = metalness
    if glow:
        shader["Emission Color"].default_value = (*color, 1)
        shader["Emission Strength"].default_value = glow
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
    middle = Vector(at) + {"z": Vector((0, 0, 1)), "x": Vector((1, 0, 0)), "y": Vector((0, -1, 0))}[axis] * height / 2
    bpy.ops.mesh.primitive_cone_add(vertices=sides, radius1=radius, radius2=radius if top is None else top,
                                    depth=height, location=middle, rotation=turn)
    made = bpy.context.object
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    made.data.materials.append(material(paint))
    bpy.ops.object.shade_auto_smooth(angle=math.radians(40))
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


def rock(size, seed, base=0.0):
    """A rough block of `size`, its faces broken by `seed`, its base at the height `base`."""
    pick = random.Random(seed)
    bpy.ops.mesh.primitive_cube_add(size=1)
    made = bpy.context.object
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.subdivide(number_cuts=3)
    bpy.ops.object.mode_set(mode="OBJECT")
    for corner in made.data.vertices:
        at = corner.co
        # Broken inwards, never outwards: the piece stays within its size.
        inwards = [1 - 0.16 * pick.random() for _ in range(3)]
        at.x, at.y = at.x * size[0] * inwards[0], at.y * size[1] * inwards[1]
        at.z = base + (at.z + 0.5) * size[2] * (inwards[2] if at.z > 0 else 1)
    made.data.materials.append(material("rock"))
    return made


def road():
    """The road's line, x and y: straight past the station, it bends into the gorge at both ends."""
    def x(y):
        return -15 + max(0, y - 42) ** 2 / 46 - max(0, -30 - y) ** 2 / 46
    return [(x(y), y) for y in range(-76, 101, 2)]


def pieces():
    """Each piece's name and what makes it."""
    # The ground, whose origin is the place's.
    yield "ground", lambda: [box((200, 240, 0.5), (4, 14, -0.5), "sand", 0)]
    yield "road", lambda: [
        ribbon(road(), 7, 0.02, "asphalt"),
        ribbon(road(), 0.12, 0.03, "line", 3.2),
        ribbon(road(), 0.12, 0.03, "line", -3.2),
    ]
    yield "yard", lambda: [box((34, 40, 0.3), (0, 0, -0.27), "concrete", 0)]
    # The quarry's walls, whose front is towards Blender's -y.
    for index, name in enumerate(("cliff_a", "cliff_b", "cliff_c")):
        yield name, lambda index=index: [rock((13.5, 10, 8.5 + index * 0.6), 11 + index)]
    for index, name in enumerate(("high_cliff_a", "high_cliff_b")):
        yield name, lambda index=index: [rock((27, 14, 17 + index * 1.5), 21 + index)]
    for index, (name, size) in enumerate((
        ("fallen_rock_a", (2.6, 3.1, 2.2)), ("fallen_rock_b", (3.4, 4.1, 2.9)),
        ("fallen_rock_c", (2.2, 2.6, 1.9)), ("fallen_rock_d", (2.8, 3.4, 2.4)),
        ("fallen_rock_e", (1.2, 1.4, 1.0)),
    )):
        yield name, lambda index=index, size=size: [rock(size, 31 + index, -0.1)]
    yield "road_gate", lambda: [
        cylinder(0.12, 1.3, (-4, 0, 0), "steel"), cylinder(0.12, 1.3, (4, 0, 0), "steel"),
        box((8, 0.08, 0.2), (0, 0, 0.95), "red"), box((8, 0.06, 0.12), (0, 0, 0.5), "line"),
    ]
    yield "ramp", ramp
    # The workshop, open to the south: posts, beams, a roof, a back wall.
    yield "workshop_floor", lambda: [box((15.5, 10, 0.06), (0, 0, -0.01), "concrete", 0)]
    yield "workshop_post", lambda: [box((0.26, 0.26, 5), (0, 0, 0), "steel")]
    yield "workshop_beam", lambda: [box((0.2, 10, 0.3), (0, 0, 0), "steel")]
    yield "workshop_roof", lambda: [box((16, 11, 0.14), (0, 0, 0), "paint")]
    yield "workshop_wall", lambda: [box((15, 0.12, 3.2), (0, 0, 0), "paint")]
    yield "workbench", lambda: [
        box((4, 0.8, 0.08), (0, 0, 0.84), "wood"), box((3.8, 0.6, 0.06), (0, 0, 0.25), "steel"),
        *[box((0.08, 0.08, 0.84), (x, y, 0), "steel") for x in (-1.9, 1.9) for y in (-0.34, 0.34)],
    ]
    yield "shelf", lambda: [
        *[box((3, 0.7, 0.05), (0, 0, z), "steel") for z in (0.1, 0.75, 1.4, 1.95)],
        *[box((0.06, 0.7, 2), (x, 0, 0), "steel") for x in (-1.47, 1.47)],
        box((0.6, 0.5, 0.4), (-0.9, 0, 0.8), "teal"), box((0.8, 0.5, 0.35), (0.5, 0, 0.15), "wood"),
    ]
    # The electric panel, whose door is open to the front, and what it shows.
    yield "panel", lambda: [
        box((0.9, 0.06, 1.3), (0, 0.13, 0.6), "steel"), box((0.06, 0.3, 1.3), (-0.45, 0, 0.6), "steel"),
        box((0.06, 0.3, 1.3), (0.45, 0, 0.6), "steel"), box((0.96, 0.3, 0.06), (0, 0, 0.56), "steel"),
        box((0.96, 0.3, 0.06), (0, 0, 1.88), "steel"), box((0.3, 0.2, 0.56), (0, 0.05, 0), "steel"),
        box((0.36, 0.1, 0.1), (0, 0.07, 1.28), "dark"), box((0.36, 0.1, 0.1), (0, 0.07, 0.92), "dark"),
        box((0.02, 0.45, 1.3), (-0.49, -0.35, 0.6), "steel"),
    ]
    yield "panel_fuse", lambda: fuse((0, 0.02, 1.0))
    yield "panel_light_on", lambda: [ball(0.045, (0.3, 0.08, 1.65), "green light")]
    yield "panel_light_off", lambda: [ball(0.045, (0.3, 0.08, 1.65), "red light")]
    # The fuse, standing on its base, and the tool crate that it fell from.
    yield "fuse", lambda: fuse((0, 0, 0))
    yield "tool_crate", lambda: [
        box((0.7, 0.4, 0.05), (0, 0, 0), "red"), box((0.7, 0.04, 0.3), (0, 0.18, 0), "red"),
        box((0.7, 0.04, 0.3), (0, -0.18, 0), "red"), box((0.04, 0.4, 0.3), (0.33, 0, 0), "red"),
        box((0.04, 0.4, 0.3), (-0.33, 0, 0), "red"),
    ]
    # The gantry: its legs, its beam, whose origin is the middle of its base, the hoist's trolley,
    # the cable, which hangs a metre down from its origin, the hook, whose origin is where the cable
    # ends, and the load, whose origin is the middle of its base.
    yield "gantry_leg", lambda: [
        box((0.3, 0.3, 6.8), (0, 0, 0), "paint"), box((0.5, 4, 0.4), (0, 0, 0), "paint"),
    ]
    yield "gantry_beam", lambda: [box((9, 0.35, 0.5), (0, 0, 0), "paint")]
    yield "hoist_trolley", lambda: [box((0.7, 0.5, 0.45), (0, 0, -0.45), "teal")]
    yield "hoist_cable", lambda: [cylinder(0.025, 1, (0, 0, -1), "dark", sides=8)]
    yield "hoist_hook", lambda: [
        cylinder(0.11, 0.3, (0, 0, -0.3), "red"), cylinder(0.02, 0.35, (0, 0, -0.65), "dark", sides=8),
    ]
    yield "stone_block", lambda: [box((1.9, 1.6, 1.5), (0, 0, 0), "concrete", 0.05)]
    yield "hoist_control", lambda: [
        cylinder(0.05, 1.0, (0, 0, 0), "steel"), box((0.3, 0.16, 0.42), (0, 0, 1.0), "paint"),
        cylinder(0.05, 0.05, (0, -0.08, 1.3), "teal", axis="y"), cylinder(0.05, 0.05, (0, -0.08, 1.13), "red", axis="y"),
    ]
    # The canopy and its pumps.
    yield "canopy_roof", lambda: [box((7, 10, 0.45), (0, 0, 0), "paint", 0.03), box((6.5, 9.5, 0.05), (0, 0, -0.05), "steel")]
    yield "canopy_post", lambda: [box((0.35, 0.35, 4.1), (0, 0, 0), "steel"), box((1.2, 3.6, 0.15), (0, 0.7, 0), "concrete")]
    yield "pump", lambda: [
        box((0.6, 1.0, 1.7), (0, 0, 0.15), "teal", 0.04), box((0.62, 0.6, 0.35), (0, 0, 1.3), "dark"),
        box((0.1, 0.1, 0.4), (0.33, 0.3, 0.8), "dark"),
    ]
    # Lamps: a mast with its arm towards +x, a lamp under a roof, and their bulbs, lit or not. The
    # origin of a lamp's head and of its bulb is where it hangs from.
    yield "lamp_mast", lambda: [cylinder(0.09, 6.5, (0, 0, 0), "steel", 0.06), box((1.5, 0.07, 0.07), (0.7, 0, 6.43), "steel")]
    yield "lamp_head", lambda: [box((0.6, 0.3, 0.12), (0, 0, -0.12), "dark")]
    yield "lamp_bulb_lit", lambda: [box((0.5, 0.22, 0.03), (0, 0, -0.15), "warm light", 0)]
    yield "lamp_bulb_out", lambda: [box((0.5, 0.22, 0.03), (0, 0, -0.15), "line", 0)]
    # What stands around, and the car, in blocks: its outline is not drawn yet.
    yield "drum", lambda: [cylinder(0.3, 0.9, (0, 0, 0), "paint"), *[cylinder(0.315, 0.03, (0, 0, z), "dark") for z in (0.28, 0.6)]]
    yield "bench", lambda: [box((1.8, 0.42, 0.06), (0, 0, 0.42), "wood"), *[box((0.08, 0.38, 0.42), (x, 0, 0), "steel") for x in (-0.75, 0.75)]]
    yield "car", car
    yield "person", figure


def fuse(at):
    x, y, z = at
    return [cylinder(0.055, 0.2, (x, y, z + 0.05), "line"), cylinder(0.065, 0.06, (x, y, z), "paint"),
            cylinder(0.065, 0.06, (x, y, z + 0.24), "paint")]


def ramp():
    """A ramp cut in the quarry, which climbs to the north, 6 m wide, 24 m long, 4 m high."""
    corners = [(-3, -12, 0), (3, -12, 0), (3, 12, 0), (-3, 12, 0), (3, 12, 4), (-3, 12, 4)]
    faces = [(0, 3, 2, 1), (0, 1, 4, 5), (1, 2, 4), (0, 5, 3), (3, 5, 4, 2)]
    mesh = bpy.data.meshes.new("ramp")
    mesh.from_pydata(corners, [], faces)
    made = bpy.data.objects.new("ramp", mesh)
    bpy.context.scene.collection.objects.link(made)
    made.data.materials.append(material("rock"))
    return [made]


def car():
    """A boxy utility car, its front towards Blender's -y."""
    parts = [box((1.85, 4.3, 0.62), (0, 0, 0.54), "teal", 0.07), box((1.7, 2.9, 0.72), (0, 0.55, 1.14), "dark", 0.1),
             box((1.72, 2.95, 0.08), (0, 0.55, 1.82), "teal", 0.04), box((1.5, 4, 0.2), (0, 0, 0.4), "dark")]
    parts += [box((1.9, 0.2, 0.22), (0, y, 0.51), "dark") for y in (-2.2, 2.2)]
    for side in (-1, 1):
        parts += [cylinder(0.4, 0.26, (side * 0.82 - 0.13, y, 0.4), "dark", axis="x") for y in (-1.4, 1.35)]
        parts.append(cylinder(0.12, 0.06, (side * 0.65, -2.14, 0.92), "line", axis="y"))
    return parts


def figure():
    """A plain figure, 1.8 m tall, its front towards Blender's -y: the peak of its cap says so."""
    parts = [cylinder(0.13, 0.6, (0, 0, 0.88), "cloth", 0.19), ball(0.115, (0, 0, 1.63), "skin"),
             cylinder(0.05, 0.08, (0, 0, 1.47), "skin"), cylinder(0.12, 0.09, (0, 0, 1.67), "red", 0.1),
             box((0.2, 0.16, 0.02), (0, -0.15, 1.67), "red"), box((0.24, 0.05, 0.26), (0, -0.16, 1.15), "paint")]
    for side in (-1, 1):
        parts += [cylinder(0.065, 0.82, (side * 0.1, 0, 0.08), "dark", 0.085), box((0.11, 0.28, 0.08), (side * 0.1, -0.05, 0), "dark"),
                  cylinder(0.04, 0.6, (side * 0.25, 0, 0.86), "cloth", 0.055), ball(0.05, (side * 0.25, 0, 0.83), "skin")]
    return parts


def main():
    os.makedirs(OUT, exist_ok=True)
    count = triangles = 0
    for name, make in pieces():
        # Each piece alone in its file, with the materials that it has.
        bpy.ops.wm.read_factory_settings(use_empty=True)
        parts = make()
        bpy.ops.object.select_all(action="DESELECT")
        for part in parts:
            part.select_set(True)
        bpy.context.view_layer.objects.active = parts[0]
        if len(parts) > 1:
            bpy.ops.object.join()
        joined = bpy.context.object
        joined.name = joined.data.name = name
        if joined.location.length > 0:
            raise SystemExit(f"{name}: the piece is not where it was made")
        # Every piece has texture coordinates, which the engine's materials ask of a mesh.
        if not joined.data.uv_layers:
            joined.data.uv_layers.new()
        bpy.ops.export_scene.gltf(
            filepath=os.path.join(OUT, f"{name}.glb"), export_format="GLB", export_apply=True, export_yup=True,
            export_normals=True, export_tangents=False, export_texcoords=True, export_materials="EXPORT",
            export_animations=False, export_skins=False, export_morph=False, export_cameras=False,
            export_lights=False, use_selection=False,
        )
        count += 1
        triangles += sum(len(face.vertices) - 2 for face in joined.data.polygons)
    print(f"{count} pieces, {triangles} triangles")


main()
