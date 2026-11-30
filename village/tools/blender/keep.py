"""Keep, level 1. blender -b -P tools/blender/keep.py -- [--no-render]"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402

a = sh.args()
sh.reset()

W = 2.0          # footprint
T = 0.52         # corner tower width
WALL_H = 0.62
WALL_T = 0.24
TOWER_H = 0.92
c = W / 2 - T / 2  # corner tower centre offset
# gates and windows only on the two faces the fixed game camera sees (-y and +x): saves ~900 tris
GATES = (0, 90)

# plinth + courtyard
sh.box((W + 0.08, W + 0.08, 0.07), (0, 0, 0), "stone_dark", bevel=0.03)
sh.box((W - 0.2, W - 0.2, 0.09), (0, 0, 0), "stone_cool", bevel=0.02)

# curtain walls (between towers) with an orange trim band under the merlons
inner = W / 2 - WALL_T / 2
for (x, y, rot) in ((0, -inner, 0), (0, inner, 0), (-inner, 0, 90), (inner, 0, 90)):
    sh.box((W - T * 1.2, WALL_T, WALL_H), (x, y, 0.06), "stone", bevel=0.05, rot=(0, 0, rot))
    sh.box((W - T * 1.2, WALL_T + 0.06, 0.11), (x, y, 0.05), "stone_dark", bevel=0.03, rot=(0, 0, rot))
    sh.box((W - T * 1.2, WALL_T + 0.05, 0.06), (x, y, 0.06 + WALL_H - 0.12), "roof_dark", bevel=0.02, rot=(0, 0, rot))
    # merlons along the outer edge of the wall top
    ox = 0 if rot == 0 else (WALL_T * 0.28 * (1 if x > 0 else -1))
    oy = 0 if rot == 90 else (WALL_T * 0.28 * (1 if y > 0 else -1))
    half = (W - T * 1.3) / 2
    if rot == 0:
        sh.crenellate_line(-half, y + oy, half, y + oy, 0.06 + WALL_H, mw=0.17, mh=0.15, gap=0.12, depth=0.13)
    else:
        sh.crenellate_line(x + ox, -half, x + ox, half, 0.06 + WALL_H, mw=0.17, mh=0.15, gap=0.12, depth=0.13)
    # a few proud stone blocks for texture
    for _ in range(5):
        u = random.uniform(-0.6, 0.6)
        if abs(u) < 0.3:
            continue
        z = random.uniform(0.2, WALL_H - 0.18)
        if rot == 0:
            sh.box((0.18, 0.04, 0.1), (u, y + (WALL_T / 2) * (1 if y > 0 else -1), z), "stone_dark", bevel=0.0)
        else:
            sh.box((0.04, 0.18, 0.1), (x + (WALL_T / 2) * (1 if x > 0 else -1), u, z), "stone_dark", bevel=0.0)

# corner towers
for sx in (-1, 1):
    for sy in (-1, 1):
        x, y = sx * c, sy * c
        sh.box((T, T, TOWER_H), (x, y, 0.04), "stone", bevel=0.06)
        sh.box((T + 0.06, T + 0.06, 0.13), (x, y, 0.04), "stone_dark", bevel=0.035)
        for _ in range(2):
            zz = random.choice((random.uniform(0.2, 0.3), random.uniform(0.66, 0.72)))
            uu = random.uniform(-0.12, 0.12)
            sh.box((0.16, 0.035, 0.1), (x + uu, y + sy * T / 2, zz), "stone_dark", bevel=0.0)
            sh.box((0.035, 0.16, 0.1), (x + sx * T / 2, y + uu, 0.92 - zz), "stone_dark", bevel=0.0)
        sh.box((T + 0.06, T + 0.06, 0.07), (x, y, TOWER_H - 0.06), "roof_dark", bevel=0.025)
        # four corner merlons + mid merlons
        m = T / 2 - 0.07
        for (px, py) in ((-m, -m), (m, -m), (m, m), (-m, m)):
            sh.box((0.15, 0.15, 0.16), (x + px, y + py, TOWER_H + 0.01), "stone", bevel=0.035)
        # arrow-slit window on the two outward faces
        sh.box((0.07, 0.03, 0.18), (x, y + sy * T / 2, TOWER_H * 0.55), "window", bevel=0.0)
        sh.box((0.03, 0.07, 0.18), (x + sx * T / 2, y, TOWER_H * 0.55), "window", bevel=0.0)

# gatehouses: a proud stone block with a round-topped arch frame and a dark door
for ang in GATES:
    r = math.radians(ang)
    dx, dy = math.sin(r), -math.cos(r)
    out = W / 2 + 0.03
    sh.box((0.52, 0.2, 0.64), (dx * out, dy * out, 0.05), "stone", bevel=0.05, rot=(0, 0, ang))
    sh.box((0.56, 0.24, 0.06), (dx * out, dy * out, 0.05 + 0.5), "roof_dark", bevel=0.02, rot=(0, 0, ang))
    for (wd, ht, mat, push) in ((0.36, 0.44, "stone_dark", 0.13), (0.25, 0.35, "wood_dark", 0.15)):
        # prism front faces -y before rotation; rotate so it faces outward
        o = out + push
        sh.prism(sh.arch_outline(wd, ht, 6), 0.04, (dx * o, dy * o, 0.06), mat,
                 bevel=0.01 if mat == "stone_dark" else 0.0, rot=(0, 0, ang))
    ex, ey = (0.17, 0) if ang in (0, 180) else (0, 0.17)
    sh.crenellate_line(dx * (out + 0.05) - ex, dy * (out + 0.05) - ey, dx * (out + 0.05) + ex,
                       dy * (out + 0.05) + ey, 0.69, mw=0.14, mh=0.13, gap=0.09, depth=0.12)

# central keep: wide lower body, orange skirt, narrower crenellated upper body, stepped roof
LB = 1.12
sh.box((LB, LB, 1.0), (0, 0, 0.05), "stone", bevel=0.06)
sh.pyramid(LB + 0.28, LB + 0.28, 0.22, (0, 0, 0.96), "roof", top=0.72, bevel=0.03)
UB = 0.84
sh.box((UB, UB, 0.72), (0, 0, 1.1), "stone", bevel=0.05)
sh.box((UB + 0.08, UB + 0.08, 0.07), (0, 0, 1.74), "roof_dark", bevel=0.025)
m = UB / 2 - 0.07
sh.crenellate_line(-m, -m, m, -m, 1.80, mw=0.15, mh=0.15, gap=0.08, depth=0.14)
sh.crenellate_line(-m, m, m, m, 1.80, mw=0.15, mh=0.15, gap=0.08, depth=0.14)
sh.crenellate_line(-m, -m + 0.2, -m, m - 0.2, 1.80, mw=0.15, mh=0.15, gap=0.08, depth=0.14)
sh.crenellate_line(m, -m + 0.2, m, m - 0.2, 1.80, mw=0.15, mh=0.15, gap=0.08, depth=0.14)
# windows on the keep
for ang in GATES:
    r = math.radians(ang)
    dx, dy = math.sin(r), -math.cos(r)
    for (bw, zw, ww, hw) in ((LB, 0.5, 0.15, 0.24), (UB, 1.32, 0.13, 0.2)):
        o = bw / 2 + 0.012
        sh.prism(sh.arch_outline(ww + 0.06, hw + 0.05, 6), 0.03, (dx * o, dy * o, zw - 0.03), "stone_dark",
                 bevel=0.008, rot=(0, 0, ang))
        o += 0.012
        sh.prism(sh.arch_outline(ww, hw, 6), 0.03, (dx * o, dy * o, zw), "window", bevel=0.0, rot=(0, 0, ang))
# stepped roof: stacked frustums read as shingle rows
z = 1.78
w = 0.72
for i, (h, top) in enumerate(((0.2, 0.74), (0.2, 0.66), (0.2, 0.5), (0.22, 0.05))):
    sh.pyramid(w, w, h, (0, 0, z), "roof" if i % 2 == 0 else "roof_dark", top=top, bevel=0.02)
    w = w * top + (0.06 if i < 3 else 0)
    z += h * 0.92
sh.box((0.08, 0.08, 0.12), (0, 0, z - 0.06), "stone_dark", bevel=0.02)

sh.finish("keep", a, probes=[
    ("tower_left_face", (-c, -W / 2, 0.45), "#ebdec9", "stone"),
    ("tower_right_face", (W / 2, -c + 0.1, 0.3), "#d5c5af"),
    ("keep_left_face", (-0.25, -LB / 2, 0.75), "#ebdec9"),
    ("skirt_roof", (0.0, -(LB + 0.28) / 2 + 0.12, 1.06), "#efb395", "roof"),
    ("grass", (1.15, -1.15, 0.0), "#a2d7b7", "grass"),
])
