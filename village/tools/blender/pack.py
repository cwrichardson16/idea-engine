"""Pack buildings after the approved design sheets 19-21 (artifacts/design-sheets/pack/), in
tile units, origin at the footprint centre, front toward the camera (-y / +x in Blender).
blender -b -P tools/blender/pack.py -- [--only=skyguard,mage_tower,...] [--no-render]

skyguard (Skyguard / air defence, 3x3): square crenellated paved platform, round stone tower,
  a rack of spare harpoons. Its launcher is skyguard_turret (turns in a raid, so every face kept):
  a planked turntable, two cheeks and three banded harpoon tubes raised toward glTF +z, each with
  a harpoon and a rolled net.
mage_tower (3x3): squat round cream tower, grey band with glowing violet dots, crenellated top,
  a flat stone ring on four posts and one floating violet crystal.
chapel (3x3): cream-stone chapel, terracotta gable roof, bell tower on the front gable, glowing
  rose window, doors open on an altar with a glowing cauldron, two glowing arched side windows."""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402
import buildings as B  # noqa: E402

sh.PALETTE.update({
    "band": "#a9a3a8",
    "bronze": "#c48a3a",
    "cauldron": "#3b3b40",
    "net": "#e6d3a6",
})


def paved(size=2.8, h=0.1, edge=True):
    """A square paved platform: a stone slab with a grid of slightly proud flagstones."""
    sh.box((size, size, h), (0, 0, 0), "stone_dark", bevel=0.03)
    n = 6
    step = (size - 0.12) / n
    for i in range(n):
        for j in range(n):
            x = -size / 2 + 0.06 + (i + 0.5) * step
            y = -size / 2 + 0.06 + (j + 0.5) * step
            ob = sh.box((step - 0.03, step - 0.03, 0.03), (x, y, h - 0.005), "stone_cool", bevel=0.012)
            sh.tint(ob, sh._pick_tint())
    return h + 0.025


def ring_blocks(r, z0, rows, row_h, n, material="stone", depth=0.07, skip=None):
    """A round wall of pillowy stone blocks in running bond (outer skin only)."""
    for k in range(rows):
        off = 0.5 if k % 2 else 0.0
        for i in range(n):
            a = 2 * math.pi * (i + off) / n
            if skip and skip(a, k):
                continue
            w = 2 * math.pi * r / n - 0.025
            ob = sh.box((w, depth, row_h - 0.025), (r * math.cos(a), r * math.sin(a), z0 + k * row_h), material,
                        bevel=0.025, rot=(0, 0, math.degrees(a) + 90))
            sh.tint(ob, sh._pick_tint())


# ---------------------------------------------------------------- Skyguard

def skyguard():
    random.seed(19)
    S = 2.8
    top = paved(S)
    # low parapet of chunky blocks round the platform, taller blocks at the corners
    m = S / 2 - 0.1
    for (x0, y0, x1, y1) in ((-m, -m, m, -m), (m, -m, m, m), (m, m, -m, m), (-m, m, -m, -m)):
        n = 7
        for i in range(n):
            t = (i + 0.5) / n
            x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
            rot = 0 if y0 == y1 else 90
            ob = sh.box((0.36, 0.2, 0.16), (x, y, top), "stone", bevel=0.04, rot=(0, 0, rot))
            sh.tint(ob, sh._pick_tint())
    for (x, y) in ((-m, -m), (m, -m), (m, m), (-m, m)):
        sh.box((0.3, 0.3, 0.34), (x, y, top), "stone", bevel=0.05)
    # the round tower
    R, rows, rh = 0.66, 6, 0.21
    sh.cyl(R - 0.04, rows * rh, (0, 0, top), "mortar", segments=20, bevel=0.0)
    ring_blocks(R, top, rows, rh, 12)
    zt = top + rows * rh
    sh.cyl(R + 0.06, 0.12, (0, 0, zt), "stone_dark", segments=20, bevel=0.04)
    # a rack of spare harpoons at the front corner
    rx, ry = 0.85, -0.85
    for k in (-1, 1):
        sh.box((0.05, 0.05, 0.3), (rx + k * 0.16, ry, top), "wood", bevel=0.01)
    sh.box((0.4, 0.05, 0.05), (rx, ry, top + 0.22), "wood", bevel=0.01)
    for k in (-1, 0, 1):
        sh.cyl(0.015, 0.36, (rx + k * 0.09, ry - 0.03, top), "wood_dark", segments=5, bevel=0.0)
        sh.cone(0.035, 0.08, (rx + k * 0.09, ry - 0.03, top + 0.36), "iron", segments=4)
    return zt + 0.12


SKYGUARD_TILT = 52   # degrees above the horizon


def skyguard_turret():
    """Pivot at the deck centre (z = 0); the tubes aim toward Blender -y (glTF +z)."""
    random.seed(20)
    sh.cyl(0.62, 0.1, (0, 0, 0), "wood_dark", segments=20, bevel=0.03)
    for i in range(5):
        y = -0.48 + i * 0.24
        w = 2 * math.sqrt(max(0.0, 0.6 ** 2 - y ** 2))
        sh.box((w - 0.04, 0.22, 0.04), (0, y, 0.09), "wood", bevel=0.012)
    # two cheeks with an axle
    az = 0.42
    for s in (-1, 1):
        sh.prism([(-0.3, 0), (0.3, 0), (0.12, 0.55), (-0.12, 0.55)], 0.1, (s * 0.52 + (-0.05 if s > 0 else -0.05), 0, 0.12),
                 "wood", bevel=0.02, rot=(0, 0, 90))
        sh.cyl(0.07, 0.04, (s * 0.58, 0, az + 0.12), "iron", segments=10, bevel=0.01, rot=(0, 90 * s, 0))
    t = math.radians(SKYGUARD_TILT)
    d = (0, -math.cos(t), math.sin(t))
    for x in (-0.28, 0.0, 0.28):
        p0 = (x, 0.3 * math.cos(t), az + 0.12 - 0.3 * math.sin(t))
        L = 1.2
        p1 = (x, p0[1] + d[1] * L, p0[2] + d[2] * L)
        ob = sh.cyl(0.12, L, (0, 0, 0), "wood", segments=12, bevel=0.03)
        ob.rotation_euler = (math.radians(90 - SKYGUARD_TILT), 0, 0)
        ob.location = p0
        # iron bands
        for u in (0.1, 0.55, 0.95):
            b = sh.cyl(0.122, 0.06, (0, 0, 0), "iron", segments=12, bevel=0.01)
            b.rotation_euler = ob.rotation_euler
            b.location = (p0[0], p0[1] + d[1] * u, p0[2] + d[2] * u)
        # harpoon shaft and barbed head out of the muzzle
        h0 = (p1[0], p1[1] - d[1] * 0.05, p1[2] - d[2] * 0.05)
        sh_ = sh.cyl(0.025, 0.3, (0, 0, 0), "wood_dark", segments=6, bevel=0.0)
        sh_.rotation_euler = ob.rotation_euler
        sh_.location = h0
        tip = sh.cone(0.09, 0.22, (0, 0, 0), "silver", segments=4)
        tip.rotation_euler = ob.rotation_euler
        tip.location = (h0[0], h0[1] + d[1] * 0.3, h0[2] + d[2] * 0.3)
        # a rolled rope net tied under the muzzle
        n = sh.cyl(0.07, 0.24, (0, 0, 0), "net", segments=8, bevel=0.02, radius2=0.05)
        n.location = (p1[0] + 0.12 * (1 if x >= 0 else -1), p1[1] + 0.05, p1[2] - 0.38)


# ---------------------------------------------------------------- Mage Tower

CRYSTAL_Z = 3.05


def _torus(R, r, loc, material, segs=24, csegs=8):
    import bmesh
    from mathutils import Vector
    bm = bmesh.new()
    rings = []
    for i in range(segs):
        a = 2 * math.pi * i / segs
        ring = []
        for j in range(csegs):
            b = 2 * math.pi * j / csegs
            ring.append(bm.verts.new(((R + r * math.cos(b)) * math.cos(a), (R + r * math.cos(b)) * math.sin(a),
                                      r * 0.75 * math.sin(b))))
        rings.append(ring)
    for i in range(segs):
        for j in range(csegs):
            bm.faces.new((rings[i][j], rings[(i + 1) % segs][j], rings[(i + 1) % segs][(j + 1) % csegs],
                          rings[i][(j + 1) % csegs]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = sh._obj_from_bm(bm, "torus", material)
    for p in ob.data.polygons:
        p.use_smooth = True
    return sh.place(ob, loc)


def crystal(z, r=0.24, h=0.8):
    sh.cone(r, h * 0.62, (0, 0, z), "glow_violet", segments=6)
    sh.cone(r, h * 0.38, (0, 0, z), "glow_violet", segments=6, rot=(180, 0, 0))


def mage_tower_body():
    random.seed(20)
    top = paved(2.8)
    sh.cyl(1.0, 0.12, (0, 0, top), "stone_dark", segments=24, bevel=0.04)
    sh.cyl(0.95, 0.95, (0, 0, top + 0.1), "stone", segments=24, bevel=0.03, radius2=0.86, harden=False)
    zb = top + 1.0
    sh.cyl(0.9, 0.3, (0, 0, zb), "band", segments=24, bevel=0.05, harden=False)
    for i in range(16):
        a = 2 * math.pi * i / 16
        z = zb + 0.09 + 0.06 * (i % 3)
        sh.cyl(0.035, 0.03, (0.9 * math.cos(a), 0.9 * math.sin(a), z), "glow_violet", segments=6, bevel=0.0,
               rot=(90, 0, math.degrees(a) + 90))
    zu = zb + 0.3
    sh.cyl(0.84, 0.36, (0, 0, zu), "stone", segments=24, bevel=0.03, harden=False)
    zc = zu + 0.36
    sh.cyl(0.98, 0.22, (0, 0, zc), "stone", segments=24, bevel=0.04, harden=False)
    sh.cyl(0.8, 0.02, (0, 0, zc + 0.2), "stone_cool", segments=20, bevel=0.0)
    for i in range(10):
        a = 2 * math.pi * i / 10
        ob = sh.box((0.26, 0.2, 0.2), (0.9 * math.cos(a), 0.9 * math.sin(a), zc + 0.2), "stone", bevel=0.05,
                    rot=(0, 0, math.degrees(a) + 90))
        sh.tint(ob, sh._pick_tint())
    zr = zc + 0.22
    for i in range(4):
        a = math.pi / 4 + i * math.pi / 2
        sh.cyl(0.09, 0.42, (0.48 * math.cos(a), 0.48 * math.sin(a), zr), "band", segments=8, bevel=0.03)
    _torus(0.55, 0.15, (0, 0, zr + 0.48), "band")
    crystal(CRYSTAL_Z)
    # arched door facing the camera's left (-y), with a stone arch frame
    B.door(0, -0.95, 0, w=0.36, h=0.56, frame="stone_dark", leaf="wood", arched=True, bands="iron")


# ---------------------------------------------------------------- Chapel

def chapel():
    random.seed(21)
    top = paved(2.8)
    # the nave: ridge along x, front gable (door, rose window, bell tower) at +x
    L, D, H = 1.9, 1.35, 0.95
    cx = -0.1
    holes = {
        "+x": [(D / 2 - 0.26, D / 2 + 0.26, 0, 0.66)],
        "-y": [(L / 2 - 0.5 - 0.12, L / 2 - 0.5 + 0.12, 0.34, 0.72), (L / 2 + 0.38 - 0.12, L / 2 + 0.38 + 0.12, 0.34, 0.72)],
    }
    B.stone_storey(cx, 0, top, L, D, H, holes=holes, row_h=0.16, bw=(0.22, 0.34))
    zr = top + H
    # gable ends in stone, roof in terracotta courses
    B.gable_end(L, D, 0.62, (cx, 0, zr), material="stone")
    B.gable_roof(L + 0.02, D, 0.62, (cx, 0, zr), courses=4, overhang=0.12, lips=True)
    # doorway: dark interior, an altar with a glowing cauldron, the doors standing open
    fx = cx + L / 2
    sh.prism(sh.arch_outline(0.52, 0.7, 6), 0.03, (fx + 0.012, 0, top), "window", bevel=0.0, rot=(0, 0, 90))
    sh.prism(sh.arch_outline(0.62, 0.76, 6), 0.03, (fx + 0.005, 0, top), "stone_dark", bevel=0.01, rot=(0, 0, 90))
    sh.box((0.16, 0.3, 0.22), (fx + 0.1, 0, top), "stone_cool", bevel=0.02)
    sh.cyl(0.075, 0.08, (fx + 0.1, 0, top + 0.22), "cauldron", segments=10, bevel=0.03, radius2=0.09)
    sh.cyl(0.07, 0.02, (fx + 0.1, 0, top + 0.3), "glow_teal", segments=10, bevel=0.0)
    for k in range(3):
        sh.blob(0.025, (fx + 0.1 + 0.03 * (k - 1), 0.02 * (k - 1), top + 0.36 + 0.05 * k), "glow_teal", jitter=0.0)
    for s in (-1, 1):
        sh.box((0.26, 0.04, 0.64), (fx + 0.14, s * 0.32, top), "wood", bevel=0.012, rot=(0, 0, -s * 60))
    # rose window on the front gable: gold ring, warm glowing glass, a flower of dark leading
    rz = zr + 0.2
    sh.cyl(0.17, 0.04, (fx + 0.02, 0, rz), "gold", segments=16, bevel=0.01, rot=(0, 90, 0))
    sh.cyl(0.13, 0.05, (fx + 0.025, 0, rz), "glow_warm", segments=16, bevel=0.0, rot=(0, 90, 0))
    for k in range(4):
        sh.box((0.012, 0.26, 0.02), (fx + 0.075, 0, rz - 0.01), "roof_blue", bevel=0.0, rot=(math.degrees(k * math.pi / 4), 0, 0))
    # two glowing arched side windows on the long (-y) wall
    for wx in (cx - 0.5, cx + 0.38):
        sh.prism(sh.arch_outline(0.2, 0.36, 5), 0.03, (wx, -D / 2 - 0.012, top + 0.34), "glow_warm", bevel=0.0)
        sh.box((0.28, 0.06, 0.04), (wx, -D / 2 - 0.02, top + 0.31), "stone_dark", bevel=0.01)
    # bell tower on the front gable peak: stone base, four posts, a bronze bell, a pointed cap
    bx = fx - 0.18
    bz = zr + 0.5
    sh.box((0.36, 0.36, 0.32), (bx, 0, bz), "stone", bevel=0.03)
    for (px, py) in ((-0.13, -0.13), (0.13, -0.13), (0.13, 0.13), (-0.13, 0.13)):
        sh.box((0.08, 0.08, 0.3), (bx + px, py, bz + 0.32), "stone", bevel=0.015)
    sh.box((0.42, 0.42, 0.06), (bx, 0, bz + 0.62), "roof_dark", bevel=0.02)
    sh.pyramid(0.38, 0.38, 0.42, (bx, 0, bz + 0.68), "roof", bevel=0.02)
    sh.cone(0.09, 0.14, (bx, 0, bz + 0.38), "bronze", segments=10)
    sh.blob(0.06, (bx, 0, bz + 0.5), "bronze", subdiv=1, jitter=0.0, flat=False)


BUILDS = {
    "skyguard": (skyguard, 3, dict()),
    "skyguard_turret": (skyguard_turret, 2, dict(cull_back=False)),
    "mage_tower": (mage_tower_body, 3, dict()),
    "chapel": (chapel, 3, dict()),
}

if __name__ == "__main__":
    a = sh.args()
    only = None
    for x in sys.argv:
        if x.startswith("--only="):
            only = x.split("=")[1].split(",")
    for name, (fn, foot, kw) in BUILDS.items():
        if only and name not in only:
            continue
        sh.reset()
        fn()
        sh.finish(name, a, footprint=foot, **kw)
