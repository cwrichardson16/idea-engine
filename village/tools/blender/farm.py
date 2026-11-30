"""Farm: a wooden tray with two dense, bristly bands of golden wheat.
blender -b -P tools/blender/farm.py -- [--no-render]"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402
import bmesh  # noqa: E402

a = sh.args()
sh.reset()

W, D = 1.9, 1.5      # tray outer size (x, y)
RIM = 0.09
TRAY_H = 0.1

# wooden tray: a dark base slab with a lighter rim
sh.box((W, D, TRAY_H), (0, 0, 0), "wood_dark", bevel=0.03)
for (x, y, w, d) in ((0, -D / 2 + RIM / 2, W, RIM), (0, D / 2 - RIM / 2, W, RIM),
                     (-W / 2 + RIM / 2, 0, RIM, D - 2 * RIM), (W / 2 - RIM / 2, 0, RIM, D - 2 * RIM)):
    sh.box((w, d, 0.05), (x, y, TRAY_H - 0.01), "wood", bevel=0.02)

# two wheat bands: a body hidden under densely packed grain ears (spindles), so the top
# reads as a bristly brush and the sides as vertical stalks


def ear(x, y, z, h, r, material):
    """Spindle: point at the bottom, widest at 55%, point on top. 4 sides, 8 triangles."""
    bm = bmesh.new()
    bot = bm.verts.new((0, 0, 0))
    top = bm.verts.new((0, 0, h))
    ring = [bm.verts.new((r * math.cos(math.pi / 4 + i * math.pi / 2), r * math.sin(math.pi / 4 + i * math.pi / 2),
                          h * 0.4)) for i in range(4)]
    for i in range(4):
        bm.faces.new((ring[i], ring[(i + 1) % 4], top))
        bm.faces.new((ring[(i + 1) % 4], ring[i], bot))
    ob = sh._obj_from_bm(bm, "ear", material)
    for p in ob.data.polygons:
        p.use_smooth = True
    return sh.place(ob, (x, y, z), (random.uniform(-6, 6), random.uniform(-6, 6), random.uniform(0, 90)))


band_w = W - 0.26
band_d = (D - 0.46) / 2
BODY = 0.2
for by in (-1, 1):
    cy = by * (band_d / 2 + 0.08)
    sh.box((band_w - 0.1, band_d - 0.1, BODY), (0, cy, TRAY_H), "wheat_dark", bevel=0.04)
    nx, ny = 26, 7
    for i in range(nx):
        for j in range(ny):
            edge = i in (0, nx - 1) or j in (0, ny - 1)
            x = -band_w / 2 + 0.04 + i * (band_w - 0.08) / (nx - 1) + random.uniform(-0.012, 0.012)
            y = cy - band_d / 2 + 0.04 + j * (band_d - 0.08) / (ny - 1) + random.uniform(-0.012, 0.012)
            h = random.uniform(0.27, 0.33) if not edge else random.uniform(0.4, 0.46)
            z0 = TRAY_H + (0.1 if not edge else -0.05)
            ear(x, y, z0, h, 0.04, "wheat_tip" if random.random() < 0.3 else "wheat")

STALK = 0.42
top = TRAY_H + STALK
sh.finish("farm", a, probes=[
    ("wheat_top", (0.2, -band_d / 2 - 0.04, top - 0.1), "#f5d980", "wheat"),
    ("wheat_side", (0.2, -band_d - 0.04, TRAY_H + 0.12), "#f5d980"),
    ("frame_rim", (0.3, -D / 2 + RIM / 2, TRAY_H + 0.04), "#d9ae75", "wood"),
    ("frame_side", (0.3, -D / 2, TRAY_H * 0.5), "#ae926d"),
    ("grass", (1.15, -1.15, 0.0), "#a2d7b7", "grass"),
])
