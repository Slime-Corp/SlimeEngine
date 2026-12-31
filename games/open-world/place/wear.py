"""Which matter each paint is, and how its picture lies on a piece: the picture multiplies the paint, so a paint keeps its colour."""

import json
import os
import re
import struct

import numpy as np

PLACE = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(PLACE, "matters.json")) as file:
    KNOWN = json.load(file)  # what `matter.py` says of each picture
# A name may end with *; "a / b" is a on what stands upright and b on what lies flat.
MATTERS = {
    "brick_red": "wall brick*; city brick; mortar",
    "brick_brown": "wall brown*; city brown; brown mortar",
    "brick_tan": "wall tan*; city buff; tan mortar",
    "brick_painted": "plum ?; wall white*; wall plum*; wall lemon*; wall sky*; wall teal*; wall faded*; wall strawberry*; white mortar; plum mortar",
    "block_painted": "wall vanilla*; wall pink*; wall pale*; wall cinder*; wall block*",
    "asphalt": "asphalt*; roof felt*; street; worn street; wet street; road ends; tar; city roof; roof grey; patch; sealant; court",
    "road_paint": "road yellow; road white",
    "road_paint_worn": "white worn; yellow worn",
    "concrete": "concrete; ballast ?; roof membrane*; city concrete; city stone; city white; stone; dark stone; paving *; walk *; hex *; gutter; granite *; cinder*; new slab; old slab; tactile; brick ?; brick walk *; tan ?; brown ?",
    "stucco": "stucco*; city pink",
    "litter": "litter",
    "furrows": "bark wood a; bark wood b",
    "dirt": "trail*; earth; clay*; mud*; sand; worn sand; land; red clay*; grit; wet ground; stain; oil*",
    "gravel": "gravel*; roof gravel",
    "lawn": "lawn",
    "wood": "wood*; fresh wood; tie*; plywood; fence *",
    "cloth": "cloth; dark cloth; grey cloth; rust cloth; mustard; olive; sheet; denim; drape*; velvet; tarp; burgundy; flag *; strap*",
    "wood_painted": "trim; clap *",
    "leaves": "card oak ?; card plane ?",
    "needles": "card needle ?",
    "grime": "grime *",
    "runs": "runs *",
    "rubber": "rubber*",
    "moss": "moss*",
    "canopy": "tree far",
    "carpet": "carpet*; club carpet; fur*",
    "leather": "vinyl*; chocolate",
    "paper": "paper; faded cream; card; card dark; newsprint; poster *; skin paper",
    "steel_painted": "box *; tank *; hopper *; work white; plate steel; school bus; delivery brown; violet paint; gunmetal; sign *; door grey; red; navy; turquoise; yellow; orange; forest; cart *; steel mast; primer; hi vis; cream; strawberry; pistachio; black; dark; iron; cast iron*; stage black; white c; maroon; lilac; paint; line; mint light",
    "steel_bare": "steel",
    "brushed": "steel bright; steam steel; rail top",
    "rust": "rust; rust dark; rust streak; rail side",
    "ribs": "siding*",
    "shingles": "shingle *",
    "clapboard": "",
    "plaster": "white a; white b; ceiling lit; ceiling bar; peach*; mint; sage; pink; pale pink; vanilla; sky blue; lemon; teal; ceiling black",
    "glazed": "quarry; quarry b",
    "panelling": "panel *",
    "tiles": "tile *",
    "speckled": "lino*; vct *",
    "bark": "bark*",
    "smudges": "ceramic; plastic *; chrome; brass; screen; glass; mirror",
}
# What a paint is on one piece only: the same red covers a seat, a wall and a lorry.
HERE_IT_IS = {
    "gravel_heap": {"sand": "gravel"},
    "hopper": {"*": "steel_painted"},
    "conveyor": {"*": "steel_painted"},
    "st_city_*": {
        "oak ?": "canopy",
        "plane b": "canopy",
        "needle b": "canopy",
        "clap *": "clapboard",
        "white b": "steel_painted",
    },
    "st_city_lane_*": {"white b": "steel_painted", "clap *": "wood_painted"},
    "st_guests": {"cream": "plaster"},
    "st_diner": {"cream": "plaster", "red": "leather", "white b": "plaster"},
    "st_wings": {"lemon": "plaster"},
    "st_corner": {
        "leaf dark": "wood_painted",
        "cream": "plaster",
        "mustard": "plaster",
        "white c": "plaster",
    },
    "st_pawn": {"navy": "plaster", "black": "wood"},
    "st_records": {"black": "plaster", "lilac": "plaster", "dark": "plaster"},
    "st_garage": {"cream": "plaster", "mustard": "plaster", "navy": "plaster"},
    "st_club": {"velvet": "cloth", "black": "plaster", "burgundy": "cloth", "tile pink": "tiles"},
    "door_shop*": {"*": "steel_painted"},
    "door_*": {
        "white a": "wood_painted",
        "white b": "wood_painted",
        "cream": "wood_painted",
        "teal": "wood_painted",
        "turquoise": "wood_painted",
        "orange": "wood_painted",
        "yellow": "wood_painted",
        "navy": "wood_painted",
        "maroon": "wood_painted",
        "velvet": "leather",
    },
    "bed*": {"*": "cloth", "wood*": "wood"},
    "sofa*": {"cream": "cloth", "teal": "cloth"},
    "armchair*": {"teal": "cloth", "cream": "cloth", "maroon": "cloth"},
    "curtain*": {"*": "cloth"},
    "rug*": {"*": "carpet"},
    "rack*": {"steel": "steel_bare", "*": "cloth"},
    "towel*": {"*": "cloth"},
    "stool*": {"red": "leather"},
    "booth*": {"red": "leather", "black": "leather"},
    "chair*": {"red": "leather", "cream": "leather"},
    "club_chair*": {"*": "leather"},
    "club_booth*": {"velvet": "leather", "burgundy": "leather"},
    "person": {"*": "cloth"},
    "st_billboard": {"yellow": "paper", "dark": "steel_painted"},
}
BARE = re.compile(r" (day|night) [\d.]+$| x[\d.]+$")


def like(pattern, name):
    return re.fullmatch(re.escape(pattern).replace(r"\*", ".*").replace(r"\?", "."), name) is not None


def matter_of(piece, paint):
    """The matter of `paint` on `piece`, or None: a light, a leaf, a car's lacquer."""
    while BARE.search(paint):
        paint = BARE.sub("", paint)
    for p, own in sorted(HERE_IT_IS.items(), key=lambda e: -len(e[0])):
        if like(p, piece):
            for q, m in sorted(own.items(), key=lambda e: e[0].count("*")):
                if like(q, paint) and not re.search(
                    r"glass|chrome|glow|lit|light|tube|bulb|brass|steel|mirror|skin",
                    paint if q == "*" else "",
                ):
                    return m
    if piece.startswith("st_car_") and paint not in (
        "rust",
        "tarp",
        "black",
        "dark cloth",
        "rust dark",
        "wood",
        "card",
        "steel bright",
        "vinyl black",
    ):
        return "smudges" if not re.search("glow|light|glass|lit|screen", paint) else None
    if paint.endswith(" floor"):
        return "glazed"
    for m, names in TABLE:
        if any(like(q, paint) for q in names):
            return m


TABLE = [(m, [q.strip() for q in names.split(";") if q.strip()]) for m, names in MATTERS.items()]
ALONG = {"wood", "wood_painted", "rubber", "brushed"}  # their grain follows a piece's length


def lay(mesh, piece):
    """The place of each corner of `mesh` on its picture, in pictures."""
    nv, nl, nf = len(mesh.vertices), len(mesh.loops), len(mesh.polygons)
    v = np.empty(nv * 3)
    mesh.vertices.foreach_get("co", v)
    v = v.reshape(-1, 3)
    corner = np.empty(nl, np.int32)
    mesh.loops.foreach_get("vertex_index", corner)
    start = np.empty(nf, np.int32)
    mesh.polygons.foreach_get("loop_start", start)
    count = np.empty(nf, np.int32)
    mesh.polygons.foreach_get("loop_total", count)
    normal = np.empty(nf * 3)
    mesh.polygons.foreach_get("normal", normal)
    n = normal.reshape(-1, 3)
    paint = np.empty(nf, np.int32)
    mesh.polygons.foreach_get("material_index", paint)
    names = [m.name for m in mesh.materials]
    for i, q in enumerate(names[:]):  # the same tiles lie large on a floor
        lies = (paint == i) & (np.abs(n[:, 2]) > 0.7)
        if q.startswith("tile ") and lies.any():
            made = mesh.materials[i].copy()
            made.name = q + " floor"
            mesh.materials.append(made)
            names.append(made.name)
            paint[lies] = len(names) - 1
            mesh.polygons.foreach_set("material_index", paint)
    kinds = [matter_of(piece, q) for q in names]
    face = np.repeat(np.arange(nf), count)
    p = v[corner]
    np.abs(n[:, 2]) > 0.7
    slope = np.abs(n[:, 2]) > 0.97
    u = np.stack([-n[:, 1], n[:, 0], np.zeros(nf)], 1)
    long = np.linalg.norm(u, axis=1)
    u[long > 1e-6] /= long[long > 1e-6][:, None]
    u[slope] = (1, 0, 0)
    # An upright face keeps one direction for its whole side, so that courses meet from a face to the next.
    w = np.cross(n, u)
    w[slope] = (0, 1, 0)
    if any(k in ALONG for k in kinds):  # along the longest edge
        after = np.arange(nl) + 1
        end = start + count - 1
        after[end] = start
        e = v[corner[after]] - p
        l = np.linalg.norm(e, axis=1)
        order = np.lexsort((-l, face))
        best = order[np.concatenate(([0], np.cumsum(count)[:-1]))]
        d = e[best] / np.maximum(l[best], 1e-9)[:, None]
        d *= np.where((d @ np.array([1, 0.9, 0.8])) < 0, -1, 1)[:, None]
        grain = np.array([k in ALONG for k in kinds])[paint]
        u[grain] = d[grain]
        w[grain] = np.cross(n, d)[grain]
    side = np.array([KNOWN[k]["side"] if k else 1.0 for k in kinds])[paint]
    a = (p * u[face]).sum(1)
    b = (p * w[face]).sum(1)
    if any(k in ALONG for k in kinds):  # no two planks are cut from the same place
        label = np.arange(nv)
        for _ in range(60):
            low = np.minimum.reduceat(label[corner], start)
            new = label.copy()
            np.minimum.at(new, corner, low[face])
            if (new == label).all():
                break
            label = new
        g = grain[face]
        part = label[corner]
        a = a + g * ((part * 7919) % 997) / 997 * 1.2
        b = b + g * ((part * 104729) % 991) / 991 * 1.2
    uv = np.stack([a, b], 1) / side[face][:, None]
    cards = np.array(
        [
            bool(k and KNOWN[k].get("cut") and not KNOWN[k].get("strip") and not KNOWN[k].get("laid"))
            for k in kinds
        ]
    )[paint]
    if cards.any():  # a card shows one whole cluster, turned its own way
        turn = (np.arange(nl) - start[face] + face * 7) % 4
        g = cards[face]
        uv[g] = np.array([(0, 0), (1, 0), (1, 1), (0, 1)], float)[turn][g]
    band = np.array([bool(k and KNOWN[k].get("strip")) for k in kinds])[paint]
    if band.any():  # a strip shows the whole height of its picture, whatever its own
        low, high = np.minimum.reduceat(b, start), np.maximum.reduceat(b, start)
        t = ((b - low[face]) / np.maximum(high - low, 1e-6)[face]).clip(0.01, 0.99)
        g = band[face]
        uv[g, 1] = np.where((w[:, 2] < -0.5)[face], 1 - t, t)[g]
    shift = np.floor(np.minimum.reduceat(uv, start, axis=0))
    uv = uv if np.abs(uv).max() < 400 else uv - shift[face]
    layer = mesh.uv_layers[0] if mesh.uv_layers else mesh.uv_layers.new()
    layer.data.foreach_set("uv", uv.ravel())
    return dict(zip(names, kinds))


def dress(path, kinds):
    """Names in the .glb the pictures that its paints take, which all pieces share."""
    b = open(path, "rb").read()
    n = struct.unpack("<I", b[12:16])[0]
    j = json.loads(b[20 : 20 + n])
    rest = b[20 + n :]
    images, textures = [], []

    def picture(kind, what):
        uri = f"../matter/{kind}_{what}.png"
        if uri not in images:
            images.append(uri)
            textures.append({"source": len(images) - 1, "sampler": 0})
        return images.index(uri)

    for m in j.get("materials", []):
        kind = kinds.get(m["name"])
        if not kind:
            continue
        q = m.setdefault("pbrMetallicRoughness", {})
        known = KNOWN[kind]
        color = q.get("baseColorFactor", [1, 1, 1, 1])
        q["baseColorFactor"] = [min(1.0, c / k) for c, k in zip(color, known["color"])] + [color[3]]
        q["baseColorTexture"] = {"index": picture(kind, "color")}
        m["normalTexture"] = {"index": picture(kind, "normal")}
        q["roughnessFactor"] = min(1.0, q.get("roughnessFactor", 1.0) / known["rough"])
        q["metallicRoughnessTexture"] = {"index": picture(kind, "rough")}
        if known.get("cut"):
            m["alphaMode"] = "MASK"
            m["alphaCutoff"] = 0.35
    if images:
        j["images"] = [{"uri": u, "name": os.path.basename(u)[:-4]} for u in images]
        j["textures"] = textures
        j["samplers"] = [{"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}]
    t = json.dumps(j, separators=(",", ":")).encode()
    t += b" " * (-len(t) % 4)
    open(path, "wb").write(
        b"glTF"
        + struct.pack("<II", 2, 20 + len(t) + len(rest))
        + struct.pack("<I", len(t))
        + b"JSON"
        + t
        + rest
    )
