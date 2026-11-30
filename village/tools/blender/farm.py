"""Farm (wheat field): a dark wooden tray holding two separate brush-like strips of wheat,
running the long way with a soil furrow between them. 3x3 tiles.
blender -b -P tools/blender/farm.py -- [--no-render]"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402
import bmesh  # noqa: E402
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402

FOOT = 3
W, D = 2.7, 2.1          # tray (x along the strips, y across)
RIM = 0.1
TRAY_H = 0.1


def blades(cx, cy, L, B, n_long, n_across, h=(0.33, 0.4), r=0.04, name="wheat"):
    """One strip: a packed bed of thin 3-sided spikes, all in one object with a per-blade
    colour (pale tips, a few darker ears) written to COLOR_0. Reads as a bristly brush."""
    bm = bmesh.new()
    col = bm.loops.layers.color.new("Col")
    for i in range(n_long):
        for j in range(n_across):
            edge = j in (0, n_across - 1) or i in (0, n_long - 1)
            x = cx - L / 2 + (i + 0.5) * L / n_long + random.uniform(-0.012, 0.012)
            y = cy - B / 2 + (j + 0.5) * B / n_across + random.uniform(-0.012, 0.012)
            hh = random.uniform(*h) * (0.88 if edge else 1.0)
            rr = r * random.uniform(0.85, 1.15)
            a0 = random.uniform(0, math.tau)
            lean = Vector((random.uniform(-0.035, 0.035), random.uniform(-0.035, 0.035), 0))
            base = [bm.verts.new((x + rr * math.cos(a0 + k * math.tau / 3), y + rr * math.sin(a0 + k * math.tau / 3),
                                  TRAY_H + 0.04)) for k in range(3)]
            tip = bm.verts.new((x + lean.x, y + lean.y, TRAY_H + hh))
            t = random.random()
            c = (1.0, 1.0, 1.0) if t < 0.75 else (0.93, 0.9, 0.86)
            fs = []
            for k in range(3):
                fs.append(bm.faces.new((base[k], base[(k + 1) % 3], tip)))
            for f in fs:
                for lp in f.loops:
                    lp[col] = (min(1, c[0]), min(1, c[1]), min(1, c[2]), 1.0)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(sh.mat("wheat"))
    for p in me.polygons:
        p.use_smooth = True
    return ob


def build():
    random.seed(11)
    # tray: dark slab, lighter rim boards, soil bed
    sh.box((W, D, TRAY_H), (0, 0, 0), "wood_dark", bevel=0.03)
    for (x, y, w, d) in ((0, -D / 2 + RIM / 2, W, RIM), (0, D / 2 - RIM / 2, W, RIM),
                         (-W / 2 + RIM / 2, 0, RIM, D - 2 * RIM), (W / 2 - RIM / 2, 0, RIM, D - 2 * RIM)):
        sh.box((w, d, 0.05), (x, y, TRAY_H - 0.015), "wood", bevel=0.02)
    sh.box((W - 2 * RIM, D - 2 * RIM, 0.02), (0, 0, TRAY_H - 0.01), "soil", bevel=0.0)
    L = W - 2 * RIM - 0.14
    B = (D - 2 * RIM - 0.34) / 2      # each strip, with a 0.2 furrow between
    for s in (-1, 1):
        cy = s * (B / 2 + 0.1)
        # a hidden core so gaps between blades read as deep wheat, not soil
        core = sh.box((L - 0.1, B - 0.1, 0.27), (0, cy, TRAY_H), "wheat_dark", bevel=0.03)
        sh.tint(core, (0.95, 0.93, 0.9))
        blades(0, cy, L, B, 46, 12)


if __name__ == "__main__":
    a = sh.args()
    sh.reset()
    build()
    sh.finish("farm", a, footprint=FOOT, ao_h=0.3)
