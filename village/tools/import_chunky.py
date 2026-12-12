"""Build Stonehaven's chunky-toy test kit from the CC0 Kenney Castle Kit.

The free Pocket Diorama, GOBA and Antxxn samplers allow commercial use and
edits, and forbid redistributing the model files. This public repo therefore
keeps a CC0 stand-in (Kenney) run through the same steps the paid packs use:
one warm palette, origin on the footprint centre, the ground at y = 0, and a
file well under 150 KB. Drop a purchased GLB in with `--piece` once it is
bought; the fit and the palette are the same.

  python3 tools/import_chunky.py --zip /path/kenney_castle-kit.zip --out art/kit

Then tools/add_outline.py (this script runs it). Needs Pillow for the atlas.
"""
import json, math, os, struct, subprocess, sys, zipfile
from PIL import Image

# Warm toy palette (sRGB), the Blender set's family: sand stone, terracotta,
# orange-brown wood. One material per name, no texture.
PALETTE = {
    "plaster": (0xF4, 0xE6, 0xCC),
    "stone": (0xE7, 0xD3, 0xB0),
    "stone_dark": (0xC4, 0xA8, 0x84),
    "wood": (0xC4, 0x84, 0x3C),
    "wood_dark": (0x8A, 0x54, 0x2C),
    "roof": (0xE0, 0x78, 0x3A),
    "roof_dark": (0xB5, 0x4E, 0x28),
    "leaf": (0x6E, 0xAE, 0x48),
    "iron": (0x5A, 0x5E, 0x68),
    "gold": (0xF0, 0xC0, 0x48),
    "banner": (0xC4, 0x44, 0x38),
    "cloth": (0x6A, 0x86, 0xC4),
    "water": (0x4E, 0x9E, 0xD8),
}
# Nearest-palette lookup, built once from the Kenney atlas.
_SNAP = {}


def read_glb(data):
    magic, version, _ = struct.unpack_from("<4sII", data, 0)
    assert magic == b"glTF" and version == 2
    n, kind = struct.unpack_from("<I4s", data, 12)
    assert kind == b"JSON"
    doc = json.loads(data[20 : 20 + n])
    m, kind2 = struct.unpack_from("<I4s", data, 20 + n)
    assert kind2 == b"BIN\0"
    return doc, data[28 + n : 28 + n + m]


def write_glb(path, doc, binary):
    binary = bytes(binary)
    binary += b"\0" * ((4 - len(binary) % 4) % 4)
    doc["buffers"] = [{"byteLength": len(binary)}]
    j = json.dumps(doc, separators=(",", ":")).encode()
    j += b" " * ((4 - len(j) % 4) % 4)
    out = struct.pack("<I4s", len(j), b"JSON") + j + struct.pack("<I4s", len(binary), b"BIN\0") + binary
    open(path, "wb").write(struct.pack("<4sII", b"glTF", 2, 12 + len(out)) + out)


def accessors(doc, binary, index):
    a = doc["accessors"][index]
    view = doc["bufferViews"][a["bufferView"]]
    start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
    ncomp = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
    ctype = a["componentType"]
    fmt = {5126: "f", 5123: "H", 5121: "B", 5125: "I"}[ctype]
    size = {5126: 4, 5123: 2, 5121: 1, 5125: 4}[ctype]
    stride = view.get("byteStride", size * ncomp)
    out = []
    for i in range(a["count"]):
        out.append(struct.unpack_from("<" + fmt * ncomp, binary, start + i * stride))
    return out


def load_atlas(blob):
    """Recolour Kenney's atlas onto the warm palette and cache the snap."""
    global _SNAP
    im = Image.open(__import__("io").BytesIO(blob)).convert("RGB")
    pix = im.load()
    w, h = im.size
    keys = list(PALETTE)
    cols = [PALETTE[k] for k in keys]

    def nearest(rgb):
        if rgb[0] + rgb[1] + rgb[2] < 24:
            return "stone"
        best, bd = "stone", 1e18
        for name, c in zip(keys, cols):
            d = (rgb[0] - c[0]) ** 2 + (rgb[1] - c[1]) ** 2 + (rgb[2] - c[2]) ** 2
            if d < bd:
                best, bd = name, d
        return best

    # Sample a coarse grid once; vertices look up the snapped texel.
    snap = {}
    for y in range(h):
        for x in range(w):
            snap[(x, y)] = nearest(pix[x, y])
    _SNAP = (snap, w, h)


def sample(uv):
    snap, w, h = _SNAP
    u = min(w - 1, max(0, int(uv[0] * w)))
    v = min(h - 1, max(0, int((1.0 - uv[1]) * h)))
    return snap[(u, v)]


def rot_y(p, yaw):
    c, s = math.cos(yaw), math.sin(yaw)
    return (c * p[0] + s * p[2], p[1], -s * p[0] + c * p[2])


def mesh_triangles(doc, binary):
    """Triangles as (material-name, [3 xyz], [3 normals]) in the node's frame."""
    # One node, one mesh: Kenney's kit.
    node = doc["nodes"][0]
    mesh = doc["meshes"][node["mesh"]]
    scale = node.get("scale", [1, 1, 1])
    pos0 = node.get("translation", [0, 0, 0])
    tris = []
    for prim in mesh["primitives"]:
        at = prim["attributes"]
        pos = accessors(doc, binary, at["POSITION"])
        nor = accessors(doc, binary, at["NORMAL"]) if "NORMAL" in at else [(0, 1, 0)] * len(pos)
        uv = accessors(doc, binary, at["TEXCOORD_0"]) if "TEXCOORD_0" in at else [(0, 0)] * len(pos)
        if "indices" in prim:
            idx = accessors(doc, binary, prim["indices"])
            faces = [i[0] for i in idx]
        else:
            faces = list(range(len(pos)))
        for t in range(0, len(faces) - 2, 3):
            vs, ns, uvs = [], [], []
            for k in range(3):
                i = faces[t + k]
                p = pos[i]
                p = (p[0] * scale[0] + pos0[0], p[1] * scale[1] + pos0[1], p[2] * scale[2] + pos0[2])
                n = nor[i]
                vs.append(p)
                ns.append(n)
                uvs.append(uv[min(i, len(uv) - 1)])
            name = sample(uvs[0])
            tris.append((name, vs, ns))
    return tris


def place(tris, x, y, z, yaw, sx, sy, sz):
    """Scale the mesh's own box to (sx, sy, sz), then sit that box on y and centre it on x/z."""
    x0, x1, y0, y1, z0, z1 = bounds(tris)
    dx, dy, dz = (x1 - x0) or 1.0, (y1 - y0) or 1.0, (z1 - z0) or 1.0
    cx, cz = (x0 + x1) / 2.0, (z0 + z1) / 2.0
    out = []
    for name, vs, ns in tris:
        nvs, nns = [], []
        for p, n in zip(vs, ns):
            q = ((p[0] - cx) / dx * sx, (p[1] - y0) / dy * sy, (p[2] - cz) / dz * sz)
            q = rot_y(q, yaw)
            nvs.append((q[0] + x, q[1] + y, q[2] + z))
            n = rot_y((n[0] / sx, n[1] / sy, n[2] / sz), yaw)
            length = math.sqrt(sum(c * c for c in n)) or 1.0
            nns.append(tuple(c / length for c in n))
        out.append((name, nvs, nns))
    return out


def bounds(tris):
    xs, ys, zs = [], [], []
    for _, vs, _ in tris:
        for p in vs:
            xs.append(p[0])
            ys.append(p[1])
            zs.append(p[2])
    return min(xs), max(xs), min(ys), max(ys), min(zs), max(zs)


def emit(path, tris):
    # Group by material, weld nothing (the meshes are small).
    groups = {}
    for name, vs, ns in tris:
        groups.setdefault(name, []).append((vs, ns))
    names = sorted(groups)
    buf = bytearray()
    views, accs, prims = [], [], []

    def add(values, kind, target):
        while len(buf) % 4:
            buf.append(0)
        off = len(buf)
        extra = {}
        if kind == "VEC3":
            raw = b"".join(struct.pack("<3f", *v) for v in values)
            ctype, k = 5126, "VEC3"
            cols = list(zip(*values))
            extra = {"min": [min(c) for c in cols], "max": [max(c) for c in cols]}
        else:
            raw = b"".join(struct.pack("<H", v) for v in values)
            ctype, k = 5123, "SCALAR"
        buf.extend(raw)
        views.append({"buffer": 0, "byteOffset": off, "byteLength": len(raw), "target": target})
        accs.append({"bufferView": len(views) - 1, "componentType": ctype, "count": len(values), "type": k, **extra})
        return len(accs) - 1

    for name in names:
        pos, nor, idx = [], [], []
        for vs, ns in groups[name]:
            base = len(pos)
            pos.extend(vs)
            nor.extend(ns)
            idx.extend((base, base + 1, base + 2))
        ip = add(pos, "VEC3", 34962)
        inn = add(nor, "VEC3", 34962)
        ii = add(idx, "SCALAR", 34963)
        prims.append({"attributes": {"POSITION": ip, "NORMAL": inn}, "indices": ii, "material": names.index(name)})
    mats = []
    for name in names:
        r, g, b = PALETTE[name]
        mats.append({
            "name": name,
            "pbrMetallicRoughness": {
                "baseColorFactor": [r / 255, g / 255, b / 255, 1],
                "metallicFactor": 0,
                "roughnessFactor": 0.86,
            },
        })
    doc = {
        "asset": {"version": "2.0", "generator": "import_chunky.py"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0, "name": os.path.splitext(os.path.basename(path))[0]}],
        "meshes": [{"primitives": prims}],
        "materials": mats,
        "buffers": [{"byteLength": 0}],
        "bufferViews": views,
        "accessors": accs,
    }
    write_glb(path, doc, buf)
    x0, x1, y0, y1, z0, z1 = bounds(tris)
    tris_n = sum(len(v) for v in groups.values())
    print(f"{os.path.basename(path):22} {os.path.getsize(path):7} B  tris {tris_n:5}  "
          f"xz {x1-x0:.2f}x{z1-z0:.2f}  h {y1-y0:.2f}")
    return y1 - y0


def load_named(zf, name):
    data = zf.read(f"Models/GLB format/{name}.glb")
    doc, binary = read_glb(data)
    return mesh_triangles(doc, binary)


def main():
    args = sys.argv[1:]
    zip_path = args[args.index("--zip") + 1]
    out_dir = args[args.index("--out") + 1]
    os.makedirs(out_dir, exist_ok=True)
    zf = zipfile.ZipFile(zip_path)
    atlas = zf.read("Models/GLB format/Textures/colormap.png")
    load_atlas(atlas)
    cache = {}

    def src(name):
        if name not in cache:
            cache[name] = load_named(zf, name)
        return cache[name]

    def save(name, parts):
        tris = []
        for item in parts:
            tris.extend(place(*item))
        return emit(os.path.join(out_dir, name + ".glb"), tris)

    # (mesh, x, y, z, yaw, size x, size y, size z). Sizes are tiles: a Keep is
    # 4 across, a tower and a hall 3, a lodge 2. Storeys stay short of the
    # width so a stack reads chunky instead of as a spire.
    t = src("tower-square")
    base, mid, top, roof = src("tower-square-base"), src("tower-square-mid"), src("tower-square-top"), src("tower-square-top-roof")
    save("kit_keep_1", [(t, 0, 0, 0, 0, 3.4, 2.8, 3.4)])
    save("kit_keep_2", [
        (base, 0, 0, 0, 0, 3.5, 1.35, 3.5),
        (mid, 0, 1.35, 0, 0, 3.1, 1.25, 3.1),
        (roof, 0, 2.6, 0, 0, 3.5, 1.15, 3.5),
    ])
    corner = 1.15
    keep3 = [(t, sx * corner, 0, sz * corner, 0, 1.2, 2.3, 1.2) for sx in (-1, 1) for sz in (-1, 1)]
    keep3 += [
        (base, 0, 0, 0, 0, 1.5, 1.3, 1.5),
        (mid, 0, 1.3, 0, 0, 1.3, 1.15, 1.3),
        (roof, 0, 2.45, 0, 0, 1.55, 1.2, 1.55),
    ]
    save("kit_keep_3", keep3)

    gate = src("gate")
    save("kit_hall_1", [(gate, 0, 0, 0, 0, 2.4, 1.7, 2.6)])
    save("kit_hall_2", [
        (gate, 0, 0, 0, 0, 2.2, 1.7, 2.5),
        (t, -1.05, 0, -0.2, 0, 0.85, 2.2, 0.85),
        (t, 1.05, 0, -0.2, 0, 0.85, 2.2, 0.85),
    ])
    save("kit_hall_3", [
        (gate, 0, 0, 0, 0, 2.2, 1.8, 2.5),
        (base, -1.05, 0, -0.2, 0, 0.9, 1.3, 0.9),
        (roof, -1.05, 1.3, -0.2, 0, 0.95, 1.15, 0.95),
        (base, 1.05, 0, -0.2, 0, 0.9, 1.3, 0.9),
        (roof, 1.05, 1.3, -0.2, 0, 0.95, 1.15, 0.95),
    ])

    save("kit_hut", [(t, 0, 0, 0, 0, 1.55, 1.7, 1.55)])

    # Decks the archer stands on: just under the roof of each band.
    save("kit_tower_1", [(t, 0, 0, 0, 0, 2.4, 2.5, 2.4)])
    save("kit_tower_2", [
        (base, 0, 0, 0, 0, 2.5, 1.2, 2.5),
        (mid, 0, 1.2, 0, 0, 2.2, 1.15, 2.2),
        (roof, 0, 2.35, 0, 0, 2.5, 1.05, 2.5),
    ])
    save("kit_tower_3", [
        (base, 0, 0, 0, 0, 2.55, 1.25, 2.55),
        (mid, 0, 1.25, 0, 0, 2.25, 1.2, 2.25),
        (top, 0, 2.45, 0, 0, 2.55, 0.45, 2.55),
        (roof, 0, 2.9, 0, 0, 2.55, 1.15, 2.55),
    ])

    # The pad stays put; the weapon is the part a raid yaws. Weapons keep
    # their own proportions (same scale on every axis) so a catapult isn't a slab.
    def weapon(name, mesh, wide, lift):
        x0, x1, y0, y1, z0, z1 = bounds(mesh)
        ext = max(x1 - x0, z1 - z0) or 1.0
        s = wide / ext
        save(name, [(mesh, 0, lift, 0, 0, (x1 - x0) * s, (y1 - y0) * s, (z1 - z0) * s)])

    save("kit_cannon_base", [(base, 0, 0, 0, 0, 2.4, 0.28, 2.4)])
    weapon("kit_cannon_1", src("siege-ballista"), 2.2, 0.22)
    weapon("kit_cannon_2", src("siege-catapult"), 2.2, 0.22)
    weapon("kit_cannon_3", src("siege-trebuchet"), 2.2, 0.22)

    # Walls. The run is 1 tile along x (the game places it at the tile edge);
    # the post is a chunky block on the tile centre. Not refit to a square.
    wall = src("wall")
    run = []
    for name, vs, ns in wall:
        nvs = [(p[0], p[1] * (0.82 / 1.31), p[2] * 0.42) for p in vs]
        run.append((name, nvs, ns))
    # Sit on y = 0, keep the 1-tile length (already -0.5..0.5).
    y0 = min(p[1] for _, vs, _ in run for p in vs)
    run = [(n, [(p[0], p[1] - y0, p[2]) for p in vs], ns) for n, vs, ns in run]
    emit(os.path.join(out_dir, "kit_wall_run.glb"), run)
    emit(os.path.join(out_dir, "kit_wall_post.glb"), place(src("wall"), 0, 0, 0, 0, 0.78, 1.05, 0.78))

    # Ink outlines, the same pass as the Kenney and KayKit models.
    here = os.path.dirname(os.path.abspath(__file__))
    glbs = sorted(os.path.join(out_dir, f) for f in os.listdir(out_dir) if f.endswith(".glb"))
    subprocess.check_call([sys.executable, "-I", os.path.join(here, "add_outline.py"), *glbs])
    over = [g for g in glbs if os.path.getsize(g) >= 150_000]
    if over:
        raise SystemExit("over 150 KB: " + ", ".join(over))
    lic = os.path.join(out_dir, "LICENSE-kenney.txt")
    open(lic, "w").write(zf.read("License.txt").decode("utf-8", "replace"))


if __name__ == "__main__":
    main()
