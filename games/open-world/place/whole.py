"""Puts the whole place in one Blender file, each piece where the scene files say: what a part of it is redone in. See
`make.sh`, which runs it.

    blender --background --factory-startup --python whole.py -- <file.blend>

It holds the place by day, its power on and its lamps out. The pieces are instances, sorted in four collections; the
pictures of the matters are in the file, which stands alone. Nothing is read back from it, and a file that exists is never
written over: someone may have worked in it.
"""

import os
import sys
import tomllib

import bpy
from mathutils import Matrix, Quaternion, Vector

ASSETS = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "assets")
HIDDEN = ("Night", "LampsOn", "PowerOff", "FuseLost")
# What far things glow with, their painted air (`city.AIR`), is in candelas a square metre, as the game's sky: here the
# sky is about 1.
SKY = 8900
WOOD = (33.0, 86.0, -52.0, 63.0)  # where the ravine is walked: x, then z, from and to
_scenes, _pieces = {}, {}


def scene(path):
    if path not in _scenes:
        with open(os.path.join(ASSETS, path), "rb") as file:
            _scenes[path] = tomllib.load(file)
    return _scenes[path]


def placed(transform):
    """A scene file's transform, y up, in Blender's axes, z up."""

    def of(name, axes, default):
        value = transform.get(name, {})
        return [value.get(axis, default) for axis in axes]

    x, y, z = of("translation", "xyz", 0.0)
    a, b, c = of("rotation", "xyz", 0.0)
    w = transform.get("rotation", {}).get("w", 1.0)
    p, q, r = of("stretch", "xyz", 1.0)
    k = transform.get("scale", 1.0)
    return Matrix.LocRotScale(Vector((x, -z, y)), Quaternion((w, a, -c, b)), Vector((p, r, q)) * k)


def pieces_of(path, at, changed):
    """Every piece that a scene file places, however deep, and where; `changed` is what the one that places it changes in it."""
    if path.endswith(".glb"):
        yield path, at
        return
    held = scene(path)
    entities = held.get("entities", {})

    def where(name):
        entity = entities[name]
        own = entity.get("components", {}).get("Transform") or entity.get("changed", {}).get(".", {}).get("Transform", {})
        parent = entity.get("parent")
        door = {**entity.get("components", {}), **changed.get(name, {})}.get("open_world::Door")
        turned = Matrix.Rotation(door.get("turned", 0.0), 4, "Z") if door else Matrix()
        return (where(parent) if parent else at) @ placed(own) @ turned

    for name, entity in entities.items():
        components = {**entity.get("components", {}), **entity.get("added", {}).get(".", {})}
        if components.get("open_world::ShownWhen") in HIDDEN:
            continue
        for asset in [entity["prefab"]] if "prefab" in entity else components.get("Meshes", {}).get("ids", []):
            yield from pieces_of(held["assets"][asset]["path"], where(name), entity.get("changed", {}))


def piece(path):
    """The collection that holds a piece once, for its instances."""
    if path not in _pieces:
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=os.path.join(ASSETS, path))
        held = bpy.data.collections.new(os.path.basename(path)[:-4])
        for item in set(bpy.data.objects) - before:
            for home in item.users_collection:
                home.objects.unlink(item)
            held.objects.link(item)
        _pieces[path] = held
    return _pieces[path]


def part(name, path, at):
    """The collection that an entity of the place goes in."""
    if path.startswith("pieces/st_city_"):
        return "town"
    if "garage" in name:
        return "garage"
    x, y, _ = at.translation
    x0, x1, z0, z1 = WOOD
    in_wood = x0 < x < x1 and z0 < -y < z1
    return "wood" if in_wood or path.startswith(("pieces/st_wood_", "st_wood_")) else "street"


def main():
    target = os.path.abspath(sys.argv[sys.argv.index("--") + 1])
    if os.path.exists(target):
        sys.exit(f"{target} exists, and may hold someone's work: name another file")
    bpy.ops.wm.read_factory_settings(use_empty=True)
    parts = {}
    for name in ("street", "garage", "wood", "town"):
        parts[name] = bpy.data.collections.new(name)
        bpy.context.scene.collection.children.link(parts[name])
    held = scene("place.scene")
    count = 0
    for name, entity in held["entities"].items():
        when = entity.get("added", {}).get(".", {}).get("open_world::ShownWhen")
        if "prefab" not in entity or when in HIDDEN:
            continue
        path, changed = held["assets"][entity["prefab"]]["path"], entity.get("changed", {})
        at = placed(changed.get(".", {}).get("Transform", {}))
        for file, there in pieces_of(path, at, changed):
            item = bpy.data.objects.new(name, None)
            item.instance_type, item.instance_collection = "COLLECTION", piece(file)
            item.matrix_world = there
            item.empty_display_size = 0.2
            parts[part(name, path, at)].objects.link(item)
            count += 1
    for material in bpy.data.materials:
        if " day " in material.name and material.node_tree:
            for node in material.node_tree.nodes:
                if node.type == "BSDF_PRINCIPLED":
                    node.inputs["Emission Strength"].default_value /= SKY
    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=target, compress=True)
    print(f"WHOLE {count} pieces placed, {len(_pieces)} different, {len(bpy.data.images)} pictures, {os.path.getsize(target) >> 20} MB")


main()
