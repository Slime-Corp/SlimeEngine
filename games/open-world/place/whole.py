"""Puts the whole place in one Blender file, each piece where the scene files say: what a part of it is redone in. See
`make.sh`, which runs it.

    blender --background --factory-startup --python whole.py -- <file.blend>

It holds the place by day, its lamps out. The pieces are instances, sorted in four collections; the file finds the
pictures of the matters where they are, in `assets/matter`. Nothing is read back from it.
"""

import os
import sys
import tomllib

import bpy
from mathutils import Matrix, Quaternion, Vector

ASSETS = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "assets")
HIDDEN = ("Night", "LampsOn", "PowerOff")
# What far things glow with, their painted air (`city.AIR`), is in candelas a square metre, as the game's sky: here the
# sky is about 1.
SKY = 8900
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


def pieces_of(path, at):
    """Every piece that a scene file places, however deep, and where."""
    if path.endswith(".glb"):
        yield path, at
        return
    held = scene(path)
    entities = held.get("entities", {})

    def where(name):
        entity = entities[name]
        own = entity.get("components", {}).get("Transform") or entity.get("changed", {}).get(".", {}).get("Transform", {})
        parent = entity.get("parent")
        return (where(parent) if parent else at) @ placed(own)

    for name, entity in entities.items():
        when = {**entity.get("components", {}), **entity.get("added", {}).get(".", {})}.get("open_world::ShownWhen")
        if "prefab" in entity and when not in HIDDEN:
            yield from pieces_of(held["assets"][entity["prefab"]]["path"], where(name))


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
        known = {}
        for image in list(bpy.data.images):  # each piece brings its own copy of a matter
            first = known.setdefault(os.path.realpath(bpy.path.abspath(image.filepath)), image)
            if first is not image:
                image.user_remap(first)
                bpy.data.images.remove(image)
    return _pieces[path]


def part(name, path):
    """The collection that an entity of the place goes in."""
    if "garage" in name:
        return "garage"
    if path.startswith("pieces/st_city_"):
        return "town"
    return "wood" if path.startswith(("pieces/st_wood_", "st_wood_")) else "street"


def main():
    target = os.path.abspath(sys.argv[sys.argv.index("--") + 1])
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
        path = held["assets"][entity["prefab"]]["path"]
        at = placed(entity.get("changed", {}).get(".", {}).get("Transform", {}))
        for file, there in pieces_of(path, at):
            item = bpy.data.objects.new(name, None)
            item.instance_type, item.instance_collection = "COLLECTION", piece(file)
            item.matrix_world = there
            item.empty_display_size = 0.2
            parts[part(name, path)].objects.link(item)
            count += 1
    for material in bpy.data.materials:
        if " day " in material.name and material.node_tree:
            for node in material.node_tree.nodes:
                if node.type == "BSDF_PRINCIPLED":
                    node.inputs["Emission Strength"].default_value /= SKY
    bpy.ops.wm.save_as_mainfile(filepath=target, compress=True)
    print(f"WHOLE {count} pieces placed, {len(_pieces)} different, {os.path.getsize(target) >> 20} MB")


main()
