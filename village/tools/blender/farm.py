"""Farm (wheat field): two plots side by side, each a chunky brown board frame round a bed
of tall, bright, fluffy wheat. 3x3 tiles.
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
W = 2.8                  # each plot, along x
PD = 1.3                 # each plot, across (y); two plots side by side
GAP = 0.1
RIM = 0.15
TRAY_H = 0.16


def blades(cx, cy, L, B, n_long, n_across, h=(0.44, 0.56), r=0.055, name="wheat"):
    """One bed: a packed field of soft 4-sided spikes, all in one object; colour runs from a
    deeper gold at the base (#f3cf55) to pale tips (#fbe27a) through COLOR_0, so the bed reads
    as fluffy, bright wheat."""
    bm = bmesh.new()
    col = bm.loops.layers.color.new("Col")
    base_c = (0.9, 0.78, 0.55)   # deeper gold at the foot of each ear
    for i in range(n_long):
        for j in range(n_across):
            edge = j in (0, n_across - 1) or i in (0, n_long - 1)
            x = cx - L / 2 + (i + 0.5) * L / n_long + random.uniform(-0.015, 0.015)
            y = cy - B / 2 + (j + 0.5) * B / n_across + random.uniform(-0.015, 0.015)
            hh = random.uniform(*h) * (0.85 if edge else 1.0)
            rr = r * random.uniform(0.85, 1.2)
            a0 = random.uniform(0, math.tau)
            lean = Vector((random.uniform(-0.04, 0.04), random.uniform(-0.04, 0.04), 0))
            z0 = TRAY_H
            base = [bm.verts.new((x + rr * math.cos(a0 + k * math.tau / 4), y + rr * math.sin(a0 + k * math.tau / 4), z0))
                    for k in range(4)]
            # a fat ear: widest two-thirds up, then a soft point
            mid = [bm.verts.new((x + lean.x * 0.6 + rr * 1.25 * math.cos(a0 + k * math.tau / 4),
                                 y + lean.y * 0.6 + rr * 1.25 * math.sin(a0 + k * math.tau / 4), z0 + hh * 0.68))
                   for k in range(4)]
            tip = bm.verts.new((x + lean.x, y + lean.y, z0 + hh))
            dark = random.random() < 0.2
            cb = tuple(c * (0.94 if dark else 1.0) for c in base_c)
            ct = (0.97, 0.95, 0.9) if dark else (1.0, 1.0, 1.0)
            for k in range(4):
                f = bm.faces.new((base[k], base[(k + 1) % 4], mid[(k + 1) % 4], mid[k]))
                for lp in f.loops:
                    lp[col] = (*(cb if lp.vert in base else ct), 1.0)
                f = bm.faces.new((mid[k], mid[(k + 1) % 4], tip))
                for lp in f.loops:
                    lp[col] = (*ct, 1.0)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(sh.mat("field_wheat"))
    for p in me.polygons:
        p.use_smooth = True
    return ob


PALETTE_BASE = "#f3cf55"


def plot(cy):
    """One plot: a chunky brown board frame (thick planks, corner posts) round a soil bed of
    tall wheat."""
    D = PD
    sh.box((W, D, 0.06), (0, cy, 0), "soil", bevel=0.02)
    for (x, y, w, d) in ((0, cy - D / 2 + RIM / 2, W, RIM), (0, cy + D / 2 - RIM / 2, W, RIM),
                         (-W / 2 + RIM / 2, cy, RIM, D - 2 * RIM), (W / 2 - RIM / 2, cy, RIM, D - 2 * RIM)):
        ob = sh.box((w, d, TRAY_H), (x, y, 0), "field_frame", bevel=0.035)
        sh.tint(ob, (0.92, 0.9, 0.9))
        # plank seam along the board
        sh.box((w + 0.004 if w > d else 0.02, d + 0.004 if d > w else 0.02, 0.018), (x, y, TRAY_H * 0.45), "wood_dark",
               bevel=0.0)
    for sx in (-1, 1):
        for sy in (-1, 1):
            sh.box((RIM + 0.04, RIM + 0.04, TRAY_H + 0.05), (sx * (W / 2 - RIM / 2), cy + sy * (D / 2 - RIM / 2), 0),
                   "wood_dark", bevel=0.03)
    L = W - 2 * RIM - 0.06
    B = D - 2 * RIM - 0.06
    core = sh.box((L - 0.08, B - 0.08, 0.36), (0, cy, TRAY_H - 0.04), "field_wheat", bevel=0.06)
    sh.tint(core, (0.96, 0.92, 0.86))
    blades(0, cy, L, B, 28, 11)


def build():
    random.seed(11)
    for s in (-1, 1):
        plot(s * (PD / 2 + GAP / 2))


if __name__ == "__main__":
    a = sh.args()
    sh.reset()
    build()
    sh.finish("farm", a, footprint=FOOT, ao_h=0.3)
