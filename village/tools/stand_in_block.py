#!/usr/bin/env python3
"""Writes art/custom/stand_in_block.glb: the plain stand-in a painted building
with no 3D model of its own (Trebuchet, Scholar's Hall, Mage Tower, Chapel; all
3x3) draws until its painting arrives. A packed-earth plot, a stone block and a
roof slab, in the paintings' palette. A real baked model in STREAMED, not a
cosmetic one: a cosmetic model named the tick a building is spawned was asked of
the host before the present registered it (four 404s a load).
Usage (from village/): python3 tools/stand_in_block.py
"""
import json
import struct
from pathlib import Path

S = 3.0
# (centre, size, sRGB colour, name)
BOXES = [
    ((0.0, 0.05, 0.0), (S - 0.25, 0.1, S - 0.25), (0xc9, 0xb4, 0x8c), "plot"),
    ((0.0, 0.7, 0.0), (S - 0.7, 1.2, S - 0.7), (0xcf, 0xc3, 0xae), "stone"),
    ((0.0, 1.5, 0.0), (S - 0.4, 0.4, S - 0.4), (0x7a, 0x5a, 0x48), "roof"),
]


def linear(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def box(centre, size):
    pos, nor, idx = [], [], []
    half = [s / 2 for s in size]
    for axis in range(3):
        for sign in (-1.0, 1.0):
            base = len(pos)
            a, b = (axis + 1) % 3, (axis + 2) % 3
            for da, db in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                p = list(centre)
                p[axis] += sign * half[axis]
                p[a] += da * half[a]
                p[b] += db * half[b]
                pos.append(p)
                n = [0.0, 0.0, 0.0]
                n[axis] = sign
                nor.append(n)
            if sign > 0:
                idx += [base, base + 1, base + 2, base, base + 2, base + 3]
            else:
                idx += [base, base + 2, base + 1, base, base + 3, base + 2]
    return pos, nor, idx


blob = bytearray()
views, accessors, meshes, materials, nodes = [], [], [], [], []


def add_view(data, target):
    while len(blob) % 4:
        blob.append(0)
    views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data), "target": target})
    blob.extend(data)
    return len(views) - 1


for i, (centre, size, rgb, name) in enumerate(BOXES):
    pos, nor, idx = box(centre, size)
    pv = add_view(b"".join(struct.pack("<3f", *p) for p in pos), 34962)
    nv = add_view(b"".join(struct.pack("<3f", *n) for n in nor), 34962)
    iv = add_view(b"".join(struct.pack("<H", k) for k in idx), 34963)
    lo = [min(p[k] for p in pos) for k in range(3)]
    hi = [max(p[k] for p in pos) for k in range(3)]
    accessors.append({"bufferView": pv, "componentType": 5126, "count": len(pos), "type": "VEC3", "min": lo, "max": hi})
    accessors.append({"bufferView": nv, "componentType": 5126, "count": len(nor), "type": "VEC3"})
    accessors.append({"bufferView": iv, "componentType": 5123, "count": len(idx), "type": "SCALAR"})
    materials.append({"name": name, "pbrMetallicRoughness": {"baseColorFactor": [linear(c) for c in rgb] + [1.0], "metallicFactor": 0.0, "roughnessFactor": 0.95}})
    meshes.append({"name": name, "primitives": [{"attributes": {"POSITION": 3 * i, "NORMAL": 3 * i + 1}, "indices": 3 * i + 2, "material": i}]})
    nodes.append({"name": name, "mesh": i})

while len(blob) % 4:
    blob.append(0)
gltf = {
    "asset": {"version": "2.0", "generator": "village/tools/stand_in_block.py"},
    "scene": 0,
    "scenes": [{"nodes": list(range(len(nodes)))}],
    "nodes": nodes,
    "meshes": meshes,
    "materials": materials,
    "accessors": accessors,
    "bufferViews": views,
    "buffers": [{"byteLength": len(blob)}],
}
js = json.dumps(gltf, separators=(",", ":")).encode()
while len(js) % 4:
    js += b" "
out = struct.pack("<III", 0x46546C67, 2, 12 + 8 + len(js) + 8 + len(blob))
out += struct.pack("<II", len(js), 0x4E4F534A) + js
out += struct.pack("<II", len(blob), 0x004E4942) + bytes(blob)
path = Path(__file__).resolve().parent.parent / "art/custom/stand_in_block.glb"
path.write_bytes(out)
print(f"wrote {path} ({len(out)} bytes)")
