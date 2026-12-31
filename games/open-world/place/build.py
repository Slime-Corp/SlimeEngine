"""Builds the pieces of the place in Blender and exports them: see `make.sh`, which runs it.

    blender --background --factory-startup --python build.py -- <plans> [<piece>, or <start>*]...

`<plans>` is a folder where each piece leaves what it notes for the scene files: what stands in the way, the
pieces, doors and lamps that stand in it. PART=n PARTS=m builds one piece in m, so that several Blenders share
the work. Blender does not write the same bytes twice: build again only the pieces that change, or all the
others are to be published again.
"""

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bmesh
import bpy

import catalogue
import city
import core
import wear
from apart import apart

PIECES = os.path.join(core.ASSETS, "pieces")
# What lies flat has no edge to soften, nor what is seen from the street alone, but for these.
FLAT = ("yard", "power_wires", "service_wire")
SOFTENED = (
    "st_bench",
    "st_mailbox",
    "st_dumpster",
    "st_scooter",
    "st_cash",
    "st_ice",
    "st_jersey",
    "st_news",
)
# Rooms whose ceiling is dark, or lit by its own lamps.
DARK_CEILINGS = ("st_guests", "st_club")


def round_edges(piece, name):
    """Takes the knife's edge off what is seen from near: a car, a piece of furniture."""
    car = name.startswith("st_car_")
    building = name.startswith("st_") and not name.startswith(SOFTENED)
    mesh = piece.data
    if mesh.has_custom_normals or not car and (building or name in FLAT):
        return
    shape = bmesh.new()
    shape.from_mesh(mesh)
    weight = shape.edges.layers.float.new("bevel_weight_edge")
    shortest = 0.22 if car else 0.16
    softened = 0
    for edge in shape.edges:
        if len(edge.link_faces) != 2 or edge.calc_length() <= shortest:
            continue
        if math.radians(28) < edge.calc_face_angle(0) < math.radians(140):
            edge[weight] = 1
            softened += 1
    shape.to_mesh(mesh)
    shape.free()
    if not softened:
        return
    bevel = piece.modifiers.new("edges", "BEVEL")
    bevel.limit_method = "WEIGHT"
    bevel.width = 0.022 if car else 0.007
    bevel.segments = 2 if car else 1
    bevel.use_clamp_overlap = True
    bevel.harden_normals = True
    bevel.miter_outer = "MITER_SHARP"
    bpy.context.view_layer.objects.active = piece
    bpy.ops.object.modifier_apply(modifier=bevel.name)


def ceilings(m):
    """What a lit room gives back to its ceiling, until the renderer lets light bounce: a sheet that glows a
    little, shown with the lamps."""
    sheet = core.M()
    down = core.Vector((0, 0, 0.002))
    face = [(0, 1, 2, 3)]
    for (far_left, far_right, near_right, near_left), tiles, wide, deep in m.ceilings:
        sheet.add([far_left, far_right, near_right, near_left], face, "ceiling lit")
        if not tiles:
            continue

        def at(s, t):
            return near_left.lerp(near_right, s).lerp(far_left.lerp(far_right, s), t) - down

        for i in range(1, round(wide / 0.6)):
            a, b = (i * 0.6 - 0.012) / wide, (i * 0.6 + 0.012) / wide
            if b < 1:
                sheet.add([at(a, 1), at(b, 1), at(b, 0), at(a, 0)], face, "ceiling bar")
        for i in range(1, round(deep / 0.6)):
            a, b = (i * 0.6 - 0.012) / deep, (i * 0.6 + 0.012) / deep
            if b < 1:
                sheet.add([at(0, b), at(1, b), at(1, a), at(0, a)], face, "ceiling bar")
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete()
    return sheet.parts()


def join(objects, name):
    """One object of them all."""
    if any(part.data.has_custom_normals for part in objects):  # joined, all keep the normals they had
        for part in objects:
            if not part.data.has_custom_normals:
                part.data.normals_split_custom_set([tuple(c.vector) for c in part.data.corner_normals])
    bpy.ops.object.select_all(action="DESELECT")
    for part in objects:
        part.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    if len(objects) > 1:
        bpy.ops.object.join()
    piece = bpy.context.view_layer.objects.active
    piece.name = piece.data.name = name
    return piece


def draw_apart(mesh):
    """What `M.parts` does, for a piece that made its objects itself."""
    paints = [mesh.materials[face.material_index].name for face in mesh.polygons]
    if len(set(paints)) > 1:
        moved = apart([v.co for v in mesh.vertices], [tuple(f.vertices) for f in mesh.polygons], paints)
        mesh.vertices.foreach_set("co", [c for corner in moved for c in corner])
        mesh.update()


def export(piece, name):
    """Lays the matters on a piece and writes its file."""
    kinds = wear.lay(piece.data, name)
    path = os.path.join(PIECES, name + ".glb")
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        export_apply=True,
        export_yup=True,
        export_normals=True,
        export_tangents=False,
        export_texcoords=True,
        export_materials="EXPORT",
        export_animations=False,
        export_skins=False,
        export_morph=False,
        export_cameras=False,
        export_lights=False,
        use_selection=False,
    )
    wear.dress(path, kinds)
    print(f"PIECE {name} {sum(len(face.vertices) - 2 for face in piece.data.polygons)}")


def build(name, plans, made_by):
    """Builds the piece `name`, the sheet of its ceilings, and what it notes."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    core.LIT = not name.endswith("_out")
    make, arguments, named = made_by
    named = dict(named)
    m = city.City() if named.pop("city", False) else core.M()
    make(m, *arguments, **named)
    lit = m.ceilings and m.v and name not in DARK_CEILINGS
    if lit:
        m.put(name + "_ceilings", 0, 0, when="LampsOn")
    noted = {key: getattr(m, key) for key in ("solids", "placed", "doors", "lamps") if getattr(m, key)}
    path = os.path.join(plans, name + ".json")
    if noted:
        with open(path, "w") as file:
            json.dump(noted, file)
    elif os.path.exists(path):
        os.remove(path)
    piece = join(m.parts() if m.v else m.extra, name)
    if not m.v:
        draw_apart(piece.data)
    round_edges(piece, name)
    export(piece, name)
    if lit:
        export(join(ceilings(m), name + "_ceilings"), name + "_ceilings")


def main():
    plans, *wanted = sys.argv[sys.argv.index("--") + 1 :]
    part, parts = int(os.environ.get("PART", 0)), int(os.environ.get("PARTS", 1))
    os.makedirs(plans, exist_ok=True)
    os.makedirs(PIECES, exist_ok=True)
    core.dull()
    table = catalogue.pieces()

    def is_wanted(name):
        return any(name == w or w.endswith("*") and name.startswith(w[:-1]) for w in wanted)

    chosen = [name for name in table if not wanted or is_wanted(name)]
    if not chosen:
        raise SystemExit(f"no piece is named {' '.join(wanted)}")
    for name in chosen[part::parts]:
        build(name, plans, table[name])


main()
