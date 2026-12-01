"""The rest of the building set, in tile units (1 tile = 1 unit), origin at the footprint
centre, front door toward the camera (-y / +x in Blender).
blender -b -P tools/blender/buildings.py -- [--only=treasury,granary,...] [--no-render]

treasury (Gold storage, 3x3), granary (Grain storage, 3x3), barracks (3x3),
muster (Muster Ground / army camp, 4x4), ballista (3x3), watchtower (3x3), lodge (Mason's Lodge, 2x2)."""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402


# ------------------------------------------------------------------ shared pieces

def hip_roof(w, d, h, loc, rows=3, overhang=0.14, material="roof"):
    """Hip roof as stacked tile courses: each course a frustum, alternating two terracottas,
    with a lip, so it reads as rows of chunky tiles like the reference sheets."""
    x, y, z = loc
    W, D = w + 2 * overhang, d + 2 * overhang
    sh.box((W + 0.02, D + 0.02, 0.05), (x, y, z - 0.02), "roof_dark", bevel=0.02)
    step = h / rows
    for i in range(rows):
        k = 1 - (i + 1) / (rows + 0.35)
        top_w, top_d = max(0.08, w * k), max(0.08, d * k * 0.9)
        frust(W, D, top_w + 0.04, top_d + 0.04, step * 1.05, (x, y, z + i * step * 0.98),
              material if i % 2 == 0 else "roof_dark")
        W, D = top_w + 0.1, top_d + 0.1
    sh.box((max(0.1, w * 0.25), 0.12, 0.08), (x, y, z + h - 0.02), "roof_dark", bevel=0.03)


def bpyobj_delete(ob):
    import bpy
    bpy.data.objects.remove(ob, do_unlink=True)


def frust(w0, d0, w1, d1, h, loc, material, bevel=0.025):
    import bmesh
    from mathutils import Vector  # noqa: F401
    bm = bmesh.new()
    b = [bm.verts.new(v) for v in ((-w0 / 2, -d0 / 2, 0), (w0 / 2, -d0 / 2, 0), (w0 / 2, d0 / 2, 0), (-w0 / 2, d0 / 2, 0))]
    t = [bm.verts.new(v) for v in ((-w1 / 2, -d1 / 2, h), (w1 / 2, -d1 / 2, h), (w1 / 2, d1 / 2, h), (-w1 / 2, d1 / 2, h))]
    for i in range(4):
        bm.faces.new((b[i], b[(i + 1) % 4], t[(i + 1) % 4], t[i]))
    bm.faces.new(t)
    bm.faces.new(list(reversed(b)))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = sh._obj_from_bm(bm, "frust", material)
    sh._bevel(ob, bevel, 1, angle=20)
    return sh.place(ob, loc)


def gable_roof(L, D, h, loc, courses=3, overhang=0.12, thick=0.07):
    """Gable roof, ridge along x, built from overlapping tile courses (alternate colours)
    so the slopes show rows of shingles; gable-end triangles in plaster are left to the caller."""
    x, y, z = loc
    half = D / 2 + overhang
    slope = math.hypot(half, h)
    ang = math.degrees(math.atan2(h, half))
    for s in (-1, 1):
        for i in range(courses):
            t0 = i / courses
            seg = slope / courses + 0.05
            # centre of this course along the slope, measured from the eave
            u = (t0 + 0.5 / courses) * slope
            cy = y - s * (half - u * math.cos(math.radians(ang)))
            cz = z + u * math.sin(math.radians(ang)) - thick * 0.5 + i * 0.012
            ob = sh.box((L + 2 * overhang, seg, thick), (x, cy, cz - thick / 2), "roof" if i % 2 == 0 else "roof_dark",
                        bevel=0.025)
            ob.rotation_euler = (math.radians(ang * s), 0, 0)
    sh.box((L + 2 * overhang + 0.04, 0.12, 0.1), (x, y, z + h - 0.06), "roof_dark", bevel=0.03)


def gable_end(L, D, h, loc, material="plaster"):
    """Triangular gable wall at both x ends of a house."""
    x, y, z = loc
    for s in (-1, 1):
        sh.prism([(-D / 2, 0), (D / 2, 0), (0, h)], 0.06, (x + s * (L / 2 - 0.03), y, z), material, bevel=0.01,
                 rot=(0, 0, 90))


def timber_frame(cx, cy, z0, w, d, h, faces=("-y", "+x"), braces=True):
    """Corner posts, a sill and a top beam, plus mid posts and X braces on the visible faces."""
    for (x, y) in ((cx - w / 2, cy - d / 2), (cx + w / 2, cy - d / 2), (cx + w / 2, cy + d / 2), (cx - w / 2, cy + d / 2)):
        sh.box((0.07, 0.07, h), (x, y, z0), "wood", bevel=0.015)
    for f in faces:
        if f == "-y":
            o, L, rot = (cx, cy - d / 2 - 0.01), w, 0
        else:
            o, L, rot = (cx + w / 2 + 0.01, cy), d, 90
        sh.box((L + 0.06, 0.05, 0.06), (o[0], o[1], z0 + h - 0.06), "wood", bevel=0.012, rot=(0, 0, rot))
        sh.box((L + 0.06, 0.05, 0.05), (o[0], o[1], z0), "wood", bevel=0.012, rot=(0, 0, rot))
        if braces and L > 0.7:
            for k in (-1, 1):
                px = k * L * 0.22
                ox = o[0] + (px if rot == 0 else 0)
                oy = o[1] + (px if rot == 90 else 0)
                sh.box((0.05, 0.045, h - 0.08), (ox, oy, z0 + 0.04), "wood", bevel=0.01, rot=(0, 0, rot))


def door(x, y, rot, w=0.26, h=0.42, frame="wood", leaf="wood_dark", arched=True, bands=None):
    r = math.radians(rot)
    dx, dy = math.sin(r), -math.cos(r)
    if arched:
        sh.prism(sh.arch_outline(w + 0.08, h + 0.05, 4), 0.03, (x + dx * 0.005, y + dy * 0.005, 0.0), frame, bevel=0.01,
                 rot=(0, 0, rot))
        sh.prism(sh.arch_outline(w, h, 4), 0.03, (x + dx * 0.02, y + dy * 0.02, 0.0), leaf, bevel=0.0, rot=(0, 0, rot))
    else:
        sh.box((w + 0.08, 0.03, h + 0.05), (x + dx * 0.005, y + dy * 0.005, 0.0), frame, bevel=0.01, rot=(0, 0, rot))
        sh.box((w, 0.03, h), (x + dx * 0.02, y + dy * 0.02, 0.0), leaf, bevel=0.0, rot=(0, 0, rot))
    if bands:
        for zz in (h * 0.25, h * 0.62):
            sh.box((w + 0.02, 0.02, 0.045), (x + dx * 0.035, y + dy * 0.035, zz), bands, bevel=0.0, rot=(0, 0, rot))


def window(x, y, z, rot, w=0.14, h=0.18, frame="wood"):
    r = math.radians(rot)
    dx, dy = math.sin(r), -math.cos(r)
    sh.box((w + 0.06, 0.03, h + 0.06), (x + dx * 0.005, y + dy * 0.005, z - 0.03), frame, bevel=0.008, rot=(0, 0, rot))
    sh.box((w, 0.03, h), (x + dx * 0.02, y + dy * 0.02, z), "window", bevel=0.0, rot=(0, 0, rot))


def coins(x, y, n=5, spread=0.12, z=0.0):
    for _ in range(n):
        sh.cyl(0.05, 0.02, (x + random.uniform(-spread, spread), y + random.uniform(-spread, spread), z), "gold",
               segments=8, bevel=0.0, rot=(random.uniform(-15, 15), random.uniform(-15, 15), 0))


def chest(x, y, rot=0, open_=True, s=1.0):
    r = math.radians(rot)
    sh.box((0.34 * s, 0.24 * s, 0.18 * s), (x, y, 0), "wood", bevel=0.02, rot=(0, 0, rot))
    for k in (-1, 1):
        ox, oy = math.cos(r) * k * 0.11 * s, math.sin(r) * k * 0.11 * s
        sh.box((0.04 * s, 0.26 * s, 0.19 * s), (x + ox, y + oy, 0), "gold", bevel=0.008, rot=(0, 0, rot))
    if open_:
        # heaped gold and a lid tipped back
        sh.blob(0.14 * s, (x, y, 0.17 * s), "gold", subdiv=1, squash=(1.1, 0.8, 0.45), jitter=0.08, flat=False)
        lid = sh.box((0.34 * s, 0.05 * s, 0.2 * s), (x - math.sin(r) * -0.13 * s, y + math.cos(r) * 0.13 * s, 0.17 * s),
                     "wood", bevel=0.015, rot=(-20, 0, rot))
        lid.rotation_euler = (math.radians(-20), 0, r)
    else:
        sh.box((0.36 * s, 0.26 * s, 0.07 * s), (x, y, 0.18 * s), "wood_dark", bevel=0.02, rot=(0, 0, rot))


def barrel(x, y, s=1.0):
    sh.cyl(0.1 * s, 0.24 * s, (x, y, 0), "wood", segments=10, bevel=0.02, bsegs=1)
    for zz in (0.04, 0.17):
        sh.cyl(0.105 * s, 0.03 * s, (x, y, zz * s), "wood_dark", segments=10, bevel=0.0)


def crate(x, y, rot=0, s=1.0):
    sh.box((0.22 * s, 0.22 * s, 0.2 * s), (x, y, 0), "wood", bevel=0.02, rot=(0, 0, rot))
    sh.box((0.235 * s, 0.235 * s, 0.03 * s), (x, y, 0.085 * s), "wood_dark", bevel=0.0, rot=(0, 0, rot))


def sack(x, y, s=1.0):
    sh.blob(0.11 * s, (x, y, 0.09 * s), "sand", subdiv=1, squash=(1, 0.9, 1.0), jitter=0.06, flat=False)
    sh.cyl(0.035 * s, 0.05 * s, (x, y, 0.18 * s), "sand", segments=6, bevel=0.0)


def ground(w, d, material="stone_cool", h=0.04, tint=None):
    if material == "grass":
        return None  # the game's own board is the grass; a slab only adds a visible square
    ob = sh.box((w, d, h), (0, 0, 0), material, bevel=0.03)
    sh.noao(ob)
    if tint:
        sh.tint(ob, tint)
    return ob


def plinth(cx, cy, w, d, h=0.1):
    return sh.box((w, d, h), (cx, cy, 0), "stone_dark", bevel=0.03)


# ------------------------------------------------------------------ buildings

def treasury():
    """Gold storage, after design sheet 06: a stone strongroom with a tiled hip roof, an
    iron-and-gold banded door, open chests of gold and loose coins."""
    random.seed(51)
    ground(2.4, 2.4, "grass")
    sh.box((1.9, 1.0, 0.05), (0.1, -0.75, 0), "stone_cool", bevel=0.03)
    bx, by, bw, bd, bh = 0.1, 0.15, 1.45, 1.3, 1.0
    plinth(bx, by, bw + 0.1, bd + 0.1, 0.12)
    sh.box((bw, bd, bh), (bx, by, 0.05), "mortar", bevel=0.05)
    dw = 0.42
    sh.skin_box(bx, by, 0.05, bw, bd, bh - 0.06, holes={"-y": [(bw / 2 - dw / 2 - 0.08, bw / 2 + dw / 2 + 0.08, 0, 0.72)]},
                row_h=0.17, bw=(0.24, 0.4))
    sh.box((bw + 0.06, bd + 0.06, 0.08), (bx, by, 0.05 + bh - 0.06), "stone", bevel=0.03)
    hip_roof(bw, bd, 0.62, (bx, by, 0.05 + bh), rows=3)
    # door
    door(bx, by - bd / 2, 0, w=dw, h=0.62, frame="stone_dark", leaf="wood_dark", bands="gold")
    sh.cyl(0.05, 0.015, (bx + 0.1, by - bd / 2 - 0.05, 0.3), "gold", segments=8, bevel=0.0, rot=(90, 0, 0))
    # side window with bars
    window(bx + bw / 2, by + 0.1, 0.55, 90, w=0.16, h=0.18, frame="stone_dark")
    # gold
    chest(bx + 0.62, by - bd / 2 - 0.32, rot=-15)
    chest(bx + bw / 2 + 0.3, by - 0.15, rot=80, open_=False)
    chest(bx - 0.6, by - bd / 2 - 0.3, rot=12, s=0.85)
    coins(bx + 0.35, by - bd / 2 - 0.45, 7, 0.16, z=0.03)
    coins(bx - 0.25, by - bd / 2 - 0.4, 5, 0.1, z=0.03)
    sack(bx + bw / 2 + 0.28, by + 0.45)


def granary():
    """Grain storage, after design sheet 07: a round stone-and-timber silo under a tiered tile cone, with a
    lean-to door, sacks and a hay bale."""
    random.seed(52)
    ground(2.4, 2.4, "grass")
    sh.tint(sh.blob(1.0, (0.0, -0.1, 0.0), "sand", subdiv=2, squash=(1.15, 1.05, 0.05), jitter=0.06), (0.97, 0.95, 0.92))
    cx, cy, R = 0.05, 0.15, 0.68
    seg = 14
    # stone lower drum in tinted courses
    for i in range(3):
        ob = sh.cyl(R + 0.02, 0.14, (cx, cy, 0.04 + i * 0.14), "stone", segments=seg, bevel=0.0, rot=(0, 0, 12 * (i % 2)))
        sh.tint(ob, sh._pick_tint())
    # timber upper drum: planks
    sh.cyl(R - 0.02, 0.62, (cx, cy, 0.46), "wood", segments=seg, bevel=0.0)
    for i in range(seg):
        a = 2 * math.pi * (i + 0.5) / seg
        sh.box((0.04, 0.03, 0.62), (cx + math.cos(a) * (R - 0.01), cy + math.sin(a) * (R - 0.01), 0.46), "wood_dark",
               bevel=0.0, rot=(0, 0, math.degrees(a) + 90))
    sh.cyl(R + 0.03, 0.06, (cx, cy, 0.46), "wood_dark", segments=seg, bevel=0.0)
    sh.cyl(R + 0.03, 0.06, (cx, cy, 1.02), "wood_dark", segments=seg, bevel=0.0)
    # thatch: three tiers
    z = 1.06
    r = R + 0.22
    for i, (h, k) in enumerate(((0.32, 0.66), (0.3, 0.55), (0.32, 0.0))):
        # tiled cone like design sheet 07, in the set's terracottas
        sh.cyl(r, h, (cx, cy, z), "roof" if i % 2 == 0 else "roof_dark", segments=seg, bevel=0.03 if k else 0.0,
               bsegs=1, radius2=max(0.0, r * k))
        z += h * 0.8
        r = r * k + 0.08
    sh.cyl(0.05, 0.12, (cx, cy, z + 0.02), "wood_dark", segments=6, bevel=0.0)
    # door
    door(cx, cy - R + 0.03, 0, w=0.3, h=0.42, frame="wood", leaf="wood_dark", arched=False)
    sh.box((0.48, 0.18, 0.05), (cx, cy - R - 0.08, 0.5), "roof", bevel=0.02, rot=(15, 0, 0))
    # hatch on the side
    window(cx + R - 0.02, cy, 0.72, 90, w=0.18, h=0.18)
    # sacks and a bale
    for (x, y) in ((0.6, -0.55), (0.78, -0.4), (0.68, -0.25)):
        sack(x, y)
    sh.box((0.36, 0.24, 0.22), (-0.7, -0.6, 0.0), "thatch", bevel=0.04, rot=(0, 0, 10))
    sh.box((0.37, 0.03, 0.03), (-0.7, -0.6, 0.1), "wood_dark", bevel=0.0, rot=(0, 0, 10))
    barrel(-0.82, -0.2)


def barracks():
    """A long half-timbered hall on a stone footing, tiled gable roof, chimney, banner,
    weapon rack and a training dummy."""
    random.seed(53)
    ground(2.4, 2.4, "grass")
    sh.tint(sh.blob(0.95, (-0.1, -0.35, 0.0), "sand", subdiv=2, squash=(1.25, 0.75, 0.05), jitter=0.06), (0.97, 0.95, 0.92))
    L, D = 1.85, 1.15
    cx, cy = 0.0, 0.25
    base_h, wall_h = 0.34, 0.58
    sh.box((L + 0.06, D + 0.06, base_h), (cx, cy, 0.03), "mortar", bevel=0.04)
    sh.skin_box(cx, cy, 0.03, L + 0.06, D + 0.06, base_h, row_h=0.17, bw=(0.22, 0.36),
                holes={"-y": [(L / 2 - 0.2, L / 2 + 0.2, 0, base_h)]})
    z1 = 0.03 + base_h
    sh.box((L, D, wall_h), (cx, cy, z1), "plaster", bevel=0.03)
    timber_frame(cx, cy, z1, L, D, wall_h)
    gable_end(L, D, 0.5, (cx, cy, z1 + wall_h))
    gable_roof(L, D, 0.55, (cx, cy, z1 + wall_h), courses=3)
    # chimney
    sh.box((0.22, 0.22, 0.75), (cx + 0.55, cy + 0.2, z1 + wall_h), "stone", bevel=0.03)
    sh.box((0.27, 0.27, 0.06), (cx + 0.55, cy + 0.2, z1 + wall_h + 0.72), "stone_dark", bevel=0.02)
    # door with steps
    door(cx, cy - D / 2 - 0.03, 0, w=0.3, h=0.55, frame="wood", leaf="wood_dark")
    sh.box((0.5, 0.2, 0.05), (cx, cy - D / 2 - 0.15, 0.03), "stone", bevel=0.015)
    for x in (-0.55, 0.55):
        window(cx + x, cy - D / 2 - 0.01, z1 + 0.18, 0, w=0.18, h=0.2)
    window(cx + L / 2 + 0.01, cy, z1 + 0.18, 90, w=0.18, h=0.2)
    # banner over the door: shield on red
    sh.box((0.26, 0.025, 0.4), (cx + 0.27, cy - D / 2 - 0.04, z1 + 0.06), "banner", bevel=0.008)
    sh.cyl(0.07, 0.02, (cx + 0.27, cy - D / 2 - 0.06, z1 + 0.28), "silver", segments=8, bevel=0.0, rot=(90, 0, 0))
    # weapon rack with spears and a dummy
    rx, ry = -0.75, -0.62
    for k in (-1, 1):
        sh.box((0.05, 0.05, 0.36), (rx + k * 0.22, ry, 0.03), "wood_dark", bevel=0.01)
    sh.box((0.52, 0.05, 0.05), (rx, ry, 0.3), "wood", bevel=0.01)
    for k in range(4):
        x = rx - 0.15 + k * 0.1
        sh.cyl(0.012, 0.5, (x, ry - 0.03, 0.03), "wood", segments=5, bevel=0.0, rot=(-8, 0, 0))
        sh.cone(0.03, 0.08, (x, ry - 0.1, 0.52), "iron", segments=4)
    dx, dy = 0.72, -0.7
    sh.cyl(0.03, 0.5, (dx, dy, 0.03), "wood_dark", segments=6, bevel=0.0)
    sh.blob(0.12, (dx, dy, 0.38), "sand", subdiv=1, squash=(1, 0.9, 1.25), jitter=0.05, flat=False)
    sh.box((0.4, 0.04, 0.04), (dx, dy, 0.38), "wood_dark", bevel=0.0)
    sh.blob(0.07, (dx, dy, 0.6), "sand", subdiv=1, jitter=0.05, flat=False)
    barrel(0.95, -0.3)


def beam(p0, p1, z, w, h, material, bevel=0.015):
    """A bar of width w and height h from (x, y) p0 to p1, its base at height z."""
    L = math.hypot(p1[0] - p0[0], p1[1] - p0[1])
    ang = math.degrees(math.atan2(p1[1] - p0[1], p1[0] - p0[0]))
    return sh.box((L + w * 0.5, w, h), ((p0[0] + p1[0]) / 2, (p0[1] + p1[1]) / 2, z), material, bevel=bevel,
                  rot=(0, 0, ang))


def fence_run(x0, y0, x1, y1, posts):
    L = math.hypot(x1 - x0, y1 - y0)
    ang = math.degrees(math.atan2(y1 - y0, x1 - x0))
    for i in range(posts):
        t = i / (posts - 1)
        sh.box((0.07, 0.07, 0.34), (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, 0.02), "wood_dark", bevel=0.012)
    for z in (0.14, 0.26):
        sh.box((L, 0.04, 0.05), ((x0 + x1) / 2, (y0 + y1) / 2, z), "wood", bevel=0.01, rot=(0, 0, ang))


def campfire(x, y):
    for k in range(8):
        a = 2 * math.pi * k / 8
        ob = sh.blob(0.07, (x + math.cos(a) * 0.2, y + math.sin(a) * 0.2, 0.06), "rock", subdiv=1, jitter=0.15)
        sh.noao(ob)
    for a in (20, 80, 140):
        sh.cyl(0.035, 0.34, (x - math.cos(math.radians(a)) * 0.17, y - math.sin(math.radians(a)) * 0.17, 0.06),
               "trunk", segments=6, bevel=0.0, rot=(0, 75, a))
    for (dx, dy, h, r, m) in ((0, 0, 0.36, 0.11, "fire"), (0.04, -0.03, 0.24, 0.07, "flame"), (-0.06, 0.04, 0.2, 0.06, "fire")):
        ob = sh.cone(r, h, (x + dx, y + dy, 0.06), m, segments=6)
        sh.noao(ob)


def tent(x, y, rot, s=1.0, material="plaster"):
    w, d, h = 0.6 * s, 0.7 * s, 0.5 * s
    sh.prism([(-w / 2, 0), (w / 2, 0), (0, h)], d, (x, y, 0.02), material, bevel=0.02, rot=(0, 0, rot))
    r = math.radians(rot)
    # dark opening on the front
    fx, fy = x + math.sin(r) * -0.01, y - math.cos(r) * 0.01
    sh.prism([(-w * 0.18, 0), (w * 0.18, 0), (0, h * 0.62)], 0.02, (fx, fy, 0.02), "wood_dark", bevel=0.0, rot=(0, 0, rot))
    sh.cyl(0.015, h + 0.12, (x + math.sin(r) * 0, y, 0.02), "wood_dark", segments=5, bevel=0.0)


def banner_pole(x, y, material="banner", h=1.0):
    sh.cyl(0.025, h, (x, y, 0.02), "wood_dark", segments=6, bevel=0.0)
    sh.box((0.26, 0.025, 0.42), (x + 0.15, y, h - 0.45), material, bevel=0.01)
    sh.box((0.32, 0.035, 0.035), (x + 0.15, y, h - 0.04), "wood", bevel=0.0)
    sh.cyl(0.04, 0.04, (x, y, h + 0.02), "gold", segments=6, bevel=0.0)


def muster():
    """Muster Ground (army camp), 4x4: a sandy yard ringed by a rail fence with a gate,
    banners, a campfire, tents, a weapon rack and training dummies."""
    random.seed(54)
    S = 3.6
    sh.box((S, S, 0.04), (0, 0, 0), "grass_dark", bevel=0.03)
    yard = sh.box((S - 0.4, S - 0.4, 0.05), (0, 0, 0), "sand", bevel=0.04)
    sh.tint(yard, (1.0, 0.98, 0.95))
    e = S / 2 - 0.12
    fence_run(-e, e, e, e, 9)
    fence_run(-e, -e, -e, e, 9)
    fence_run(e, -e, e, e, 9)
    fence_run(-e, -e, -0.4, -e, 4)
    fence_run(0.4, -e, e, -e, 4)
    banner_pole(-0.48, -e - 0.02, "banner", 1.05)
    banner_pole(0.48, -e - 0.02, "banner_blue", 1.05)
    campfire(0.1, -0.2)
    # logs to sit on
    for (x, y, a) in ((-0.45, -0.35, 70), (0.6, -0.05, -20)):
        sh.cyl(0.06, 0.4, (x, y, 0.08), "trunk", segments=7, bevel=0.0, rot=(0, 90, a))
    tent(-0.9, 0.75, 0, 1.15)
    tent(0.05, 1.0, 0, 1.0, "banner")
    tent(0.95, 0.7, 0, 1.1)
    # weapon rack on the right
    rx, ry = 1.15, -0.65
    for k in (-1, 1):
        sh.box((0.05, 0.05, 0.36), (rx, ry + k * 0.22, 0.03), "wood_dark", bevel=0.01)
    sh.box((0.05, 0.52, 0.05), (rx, ry, 0.3), "wood", bevel=0.01)
    for k in range(4):
        yy = ry - 0.15 + k * 0.1
        sh.cyl(0.012, 0.5, (rx + 0.03, yy, 0.03), "wood", segments=5, bevel=0.0, rot=(0, 8, 0))
        sh.cone(0.03, 0.08, (rx + 0.1, yy, 0.52), "iron", segments=4)
    # dummies with a target
    for (dx, dy) in ((-1.0, -0.5), (-1.15, -1.05)):
        sh.cyl(0.03, 0.5, (dx, dy, 0.03), "wood_dark", segments=6, bevel=0.0)
        sh.blob(0.12, (dx, dy, 0.38), "sand", subdiv=1, squash=(1, 0.9, 1.25), jitter=0.05, flat=False)
        sh.box((0.4, 0.04, 0.04), (dx, dy, 0.38), "wood_dark", bevel=0.0)
        sh.blob(0.07, (dx, dy, 0.6), "sand", subdiv=1, jitter=0.05, flat=False)
    tx, ty = 1.1, 0.0
    for i, (r, m) in enumerate(((0.22, "plaster"), (0.15, "banner"), (0.08, "plaster"), (0.035, "banner"))):
        sh.cyl(r, 0.04, (tx - 0.02 * i, ty, 0.38), m, segments=12, bevel=0.0, rot=(0, 75, 0))
    sh.box((0.05, 0.05, 0.4), (tx + 0.06, ty, 0.03), "wood_dark", bevel=0.0, rot=(0, -12, 0))
    crate(-1.2, 0.0, 15)
    crate(-1.25, 0.25, -10, 0.8)
    barrel(1.3, 1.1)


def ballista():
    """Ballista (defence): a crenellated stone platform with a big wooden crossbow on a
    turntable, bolts stacked beside it."""
    random.seed(55)
    ground(2.4, 2.4, "grass")
    P, PH = 1.7, 0.5
    sh.box((P, P, PH), (0, 0, 0.03), "mortar", bevel=0.05)
    sh.skin_box(0, 0, 0.03, P, P, PH - 0.04, row_h=0.16, bw=(0.22, 0.36))
    sh.box((P + 0.08, P + 0.08, 0.1), (0, 0, 0.02), "stone_dark", bevel=0.03)
    sh.box((P + 0.06, P + 0.06, 0.06), (0, 0, PH - 0.02), "roof_dark", bevel=0.02)
    sh.box((P + 0.02, P + 0.02, 0.06), (0, 0, PH + 0.03), "stone", bevel=0.025)
    m = P / 2 - 0.09
    for (px, py) in ((-m, -m), (m, -m), (m, m), (-m, m), (0, -m), (m, 0), (-m, 0), (0, m)):
        sh.box((0.2, 0.2, 0.18), (px, py, PH + 0.08), "stone", bevel=0.04)
    top = PH + 0.09
    # turntable and frame
    sh.cyl(0.42, 0.08, (0, 0, top), "wood_dark", segments=14, bevel=0.02, bsegs=1)
    sh.cyl(0.36, 0.05, (0, 0, top + 0.08), "wood", segments=14, bevel=0.015, bsegs=1)
    for k in (-1, 1):
        sh.box((0.08, 0.3, 0.32), (k * 0.14, 0.05, top + 0.12), "wood", bevel=0.02)
    yaw = -45  # aims at the camera's left, across the village
    import bpy
    before = set(bpy.data.objects)
    # stock
    sh.box((0.14, 1.05, 0.1), (0, 0, top + 0.38), "wood", bevel=0.02, rot=(-8, 0, 0))
    sh.box((0.08, 0.95, 0.03), (0, 0, top + 0.48), "wood_dark", bevel=0.0, rot=(-8, 0, 0))
    # bow: each limb is two straight segments that sweep back from the front of the stock to
    # an iron-capped tip; the string runs from both tips to the nut on the stock
    zb = top + 0.45
    fy = -0.44
    for k in (-1, 1):
        pts = [(0.0, fy), (k * 0.26, fy + 0.03), (k * 0.5, fy + 0.13)]
        for (p0, p1), w in zip(zip(pts, pts[1:]), (0.085, 0.07)):
            beam(p0, p1, zb, w, w, "wood_dark")
        sh.box((0.07, 0.07, 0.09), (pts[-1][0], pts[-1][1], zb - 0.01), "iron", bevel=0.012,
               rot=(0, 0, math.degrees(math.atan2(0.1, 0.24)) * k))
        beam(pts[-1], (0.0, 0.12), zb + 0.02, 0.016, 0.016, "plaster", bevel=0.0)
    sh.box((0.16, 0.12, 0.12), (0.0, fy, zb - 0.02), "iron", bevel=0.015)
    # loaded bolt with an iron head
    sh.cyl(0.022, 0.9, (0, 0.25, top + 0.52), "wood", segments=6, bevel=0.0, rot=(90, 0, 0))
    sh.cone(0.05, 0.14, (0, -0.65, top + 0.52), "iron", segments=4, rot=(90, 0, 0))
    for k in (-1, 1):
        sh.box((0.07, 0.01, 0.06), (k * 0.03, 0.3, top + 0.52), "banner", bevel=0.0, rot=(0, k * 30, 0))
    bpy.context.view_layer.update()
    for ob in set(bpy.data.objects) - before:
        # turn the weapon about the turntable centre
        from mathutils import Matrix
        # turn toward the village and enlarge the weapon so it reads from the game camera
        pivot = Matrix.Translation((0, 0, top + 0.1))
        ob.matrix_world = (pivot @ Matrix.Rotation(math.radians(yaw), 4, "Z") @ Matrix.Scale(1.45, 4)
                           @ pivot.inverted() @ ob.matrix_world)
    # spare bolts
    for k in range(3):
        sh.cyl(0.02, 0.6, (-0.55 + k * 0.05, 0.45, top + 0.02 + k * 0.0), "wood", segments=5, bevel=0.0, rot=(90, 0, 10))
    crate(0.52, 0.52, 10, 0.9)


def tile_hip(w, h, loc, rows=4, overhang=0.16):
    """Pyramid roof of overlapping tile courses with a lip on every course and a ridge cap at
    each hip, as on design sheet 11."""
    x, y, z = loc
    W = w + 2 * overhang
    step = h / rows
    for i in range(rows):
        top = W * (1 - 1 / (rows - i + 0.15))
        frust(W, W, max(0.06, top), max(0.06, top), step * 1.12, (x, y, z + i * step),
              "roof" if i % 2 == 0 else "roof_dark", bevel=0.03)
        W = top + 0.07
    return z + h


def watchtower():
    """Watchtower (archer tower) after design sheet 11: a tall square stone base with a plank
    door, four timber legs with X braces, a railed plank deck, corner posts holding a tiled
    pyramid roof with a pennant, and a ladder up the right side."""
    random.seed(56)
    ground(2.4, 2.4, "grass")
    sh.tint(sh.blob(1.0, (0.0, -0.05, 0.0), "sand", subdiv=2, squash=(1.0, 1.0, 0.05), jitter=0.08), (0.97, 0.95, 0.92))
    # stone base, a third of the height
    B, BH = 1.05, 1.0
    sh.box((B + 0.1, B + 0.1, 0.14), (0, 0, 0.02), "stone_dark", bevel=0.035)
    sh.box((B, B, BH), (0, 0, 0.1), "mortar", bevel=0.04)
    dw = 0.3
    sh.skin_box(0, 0, 0.1, B, B, BH - 0.02, holes={"-y": [(B / 2 - dw / 2 - 0.06, B / 2 + dw / 2 + 0.06, 0, 0.56)]},
                row_h=0.165, bw=(0.22, 0.34))
    # merlon rim round the top of the base (the legs stand inside it)
    zt = 0.1 + BH
    m = B / 2 - 0.07
    for (x0, y0, x1, y1) in ((-m, -m, m, -m), (m, -m + 0.2, m, m - 0.2), (-m, m, m, m), (-m, -m + 0.2, -m, m - 0.2)):
        sh.crenellate_line(x0, y0, x1, y1, zt - 0.02, mw=0.17, mh=0.13, gap=0.1, depth=0.14)
    # plank door with a stone lintel
    sh.box((dw + 0.14, 0.05, 0.08), (0, -B / 2 - 0.02, 0.6), "stone", bevel=0.02)
    door(0, -B / 2 - 0.01, 0, w=dw, h=0.5, frame="wood", leaf="wood", arched=False)
    for k in (-1, 0, 1):
        sh.box((0.012, 0.012, 0.44), (k * 0.08, -B / 2 - 0.05, 0.12), "wood_dark", bevel=0.0)
    sh.cyl(0.02, 0.012, (0.09, -B / 2 - 0.06, 0.32), "gold", segments=6, bevel=0.0, rot=(90, 0, 0))
    # timber legs, raked in slightly
    z0 = zt - 0.04
    H = 0.95
    bot, topw = 0.4, 0.34
    for sx in (-1, 1):
        for sy in (-1, 1):
            dx, dy = (topw - bot) * sx, (topw - bot) * sy
            sh.box((0.11, 0.11, H + 0.05), (bot * sx, bot * sy, z0), "wood", bevel=0.022,
                   rot=(math.degrees(math.atan2(-dy, H)), math.degrees(math.atan2(dx, H)), 0))
    # X braces on all four sides
    half = (bot + topw) / 2
    L = math.hypot(2 * half, H * 0.8)
    a = math.degrees(math.atan2(H * 0.8, 2 * half))
    for (x, y, rot) in ((0, -half - 0.05, 0), (half + 0.05, 0, 90), (0, half + 0.05, 0), (-half - 0.05, 0, 90)):
        for k in (-1, 1):
            sh.box((L, 0.06, 0.08), (x, y, z0 + H * 0.12), "wood", bevel=0.015, rot=(0, k * a, rot))
    # deck: a deep timber beam frame with planks
    zp = z0 + H
    PW = 1.12
    sh.box((PW + 0.06, PW + 0.06, 0.14), (0, 0, zp), "wood", bevel=0.03)
    sh.box((PW + 0.08, PW + 0.08, 0.04), (0, 0, zp + 0.04), "wood_dark", bevel=0.01)
    for i in range(6):
        sh.box((PW - 0.02, PW / 6 - 0.025, 0.03), (0, -PW / 2 + (i + 0.5) * PW / 6, zp + 0.13), "wood", bevel=0.008)
    # corner posts, rails and balusters
    m = PW / 2 - 0.05
    for (px, py) in ((-m, -m), (m, -m), (m, m), (-m, m)):
        sh.box((0.1, 0.1, 0.72), (px, py, zp + 0.12), "wood", bevel=0.02)
    for (x, y, rot) in ((0, -m, 0), (m, 0, 90), (0, m, 0), (-m, 0, 90)):
        for zz in (0.27, 0.4):
            sh.box((PW - 0.06, 0.05, 0.05), (x, y, zp + zz), "wood", bevel=0.012, rot=(0, 0, rot))
        for k in (-1, 1):
            off = k * 0.22
            sh.box((0.05, 0.05, 0.28), (x + (off if rot == 0 else 0), y + (off if rot == 90 else 0), zp + 0.15), "wood",
                   bevel=0.01, rot=(0, 0, rot))
    # tiled pyramid roof on the posts, a finial and a pennant
    zr = zp + 0.82
    sh.box((PW + 0.02, PW + 0.02, 0.08), (0, 0, zr - 0.06), "wood", bevel=0.02)
    ztop = tile_hip(PW - 0.08, 0.62, (0, 0, zr), rows=4, overhang=0.17)
    sh.cone(0.06, 0.14, (0, 0, ztop - 0.04), "roof_dark", segments=6)
    sh.cyl(0.018, 0.42, (0, 0, ztop), "wood_dark", segments=6, bevel=0.0)
    sh.cone(0.03, 0.08, (0, 0, ztop + 0.42), "gold", segments=6)
    sh.prism([(0, 0), (0.3, 0.0), (0.24, 0.07), (0.3, 0.14), (0, 0.14)], 0.015, (0.015, 0, ztop + 0.24), "banner", bevel=0.0)
    sh.box((0.06, 0.02, 0.14), (0.09, -0.003, ztop + 0.24), "gold", bevel=0.0)
    # ladder up the right (+x) side, from the ground to the deck
    lx = B / 2 + 0.12
    lean = math.degrees(math.atan2(0.1, zp))
    for k in (-1, 1):
        sh.box((0.05, 0.05, zp + 0.25), (lx, 0.2 + k * 0.13, 0.0), "wood", bevel=0.01, rot=(0, -lean, 0))
    n = 9
    for i in range(n):
        zz = 0.16 + i * (zp - 0.05) / n
        sh.box((0.04, 0.3, 0.04), (lx - 0.1 * zz / zp + 0.01, 0.2, zz), "wood", bevel=0.008)
    barrel(0.72, -0.72)
    crate(-0.7, -0.7, 15, 0.9)


def stone_block(x, y, z, w, d, h, rot=0):
    ob = sh.box((w, d, h), (x, y, z), "stone", bevel=0.03, rot=(0, 0, rot))
    sh.tint(ob, sh._pick_tint())
    return ob


def plank_stack(x, y, rot=0, n=3):
    r = math.radians(rot)
    for i in range(n):
        sh.box((0.42, 0.24, 0.05), (x, y, 0.03 + i * 0.05), "wood" if i % 2 == 0 else "wood_dark", bevel=0.012,
               rot=(0, 0, rot + random.uniform(-4, 4)))
    for k in (-1, 1):
        ox, oy = math.cos(r) * k * 0.13, math.sin(r) * k * 0.13
        sh.box((0.03, 0.25, 0.155), (x + ox, y + oy, 0.03), "gold", bevel=0.0, rot=(0, 0, rot))


def lodge():
    """Mason's Lodge (builder hut), 2x2, after design sheet 12 but built as a mason's yard so it
    never reads as the Barracks: a small stone-and-plank workshop with a blue tile roof at the
    back, a timber crane hoisting a cut block, stacked blocks, a block on trestles being
    dressed, a bench of tools and a stack of banded planks."""
    random.seed(57)
    yard = sh.box((1.85, 1.85, 0.035), (0, 0, 0), "sand", bevel=0.03)
    sh.tint(yard, (0.98, 0.95, 0.9))
    sh.noao(yard)
    # workshop at the back left
    L, D = 0.92, 0.72
    cx, cy = -0.35, 0.42
    sh.box((L + 0.08, D + 0.08, 0.1), (cx, cy, 0.03), "stone_dark", bevel=0.025)
    sh.box((L, D, 0.42), (cx, cy, 0.1), "mortar", bevel=0.03)
    sh.skin_box(cx, cy, 0.1, L, D, 0.42, row_h=0.14, bw=(0.18, 0.28),
                holes={"-y": [(0.5, 0.82, 0, 0.42)], "+x": [(0.25, 0.47, 0.16, 0.36)]})
    # plank upper storey (sheet 12's wooden gable)
    z1 = 0.52
    sh.box((L + 0.04, D + 0.04, 0.06), (cx, cy, z1), "wood", bevel=0.015)
    sh.box((L, D, 0.26), (cx, cy, z1 + 0.05), "wood", bevel=0.02)
    for i in range(7):
        sh.box((0.012, 0.012, 0.24), (cx - L / 2 + (i + 0.5) * L / 7, cy - D / 2 - 0.005, z1 + 0.06), "wood_dark", bevel=0.0)
    for (x, y) in ((cx - L / 2, cy - D / 2), (cx + L / 2, cy - D / 2), (cx + L / 2, cy + D / 2)):
        sh.box((0.07, 0.07, 0.78), (x, y, 0.08), "wood", bevel=0.015)
    gable_end(L, D, 0.3, (cx, cy, z1 + 0.31), material="wood")
    import bpy
    before = set(bpy.data.objects)
    gable_roof(L, D, 0.36, (cx, cy, z1 + 0.31), courses=2, overhang=0.1)
    for ob in set(bpy.data.objects) - before:
        if ob.data.materials and ob.data.materials[0].name in ("roof", "roof_dark"):
            dark = ob.data.materials[0].name == "roof_dark"
            ob.data.materials[0] = sh.mat("roof_blue")
            if dark:
                sh.tint(ob, (0.88, 0.9, 0.95))
    # chimney
    sh.box((0.16, 0.16, 0.56), (cx - 0.24, cy + 0.14, z1 + 0.3), "stone", bevel=0.025)
    sh.box((0.2, 0.2, 0.05), (cx - 0.24, cy + 0.14, z1 + 0.84), "stone_dark", bevel=0.015)
    # big plank door with a lintel, a window on the side
    sh.box((0.34, 0.05, 0.06), (cx + 0.2, cy - D / 2 - 0.02, 0.44), "wood", bevel=0.012)
    door(cx + 0.2, cy - D / 2 - 0.005, 0, w=0.24, h=0.36, frame="wood", leaf="wood", arched=False)
    for k in (-1, 1):
        sh.box((0.012, 0.012, 0.32), (cx + 0.2 + k * 0.06, cy - D / 2 - 0.045, 0.02), "wood_dark", bevel=0.0)
    window(cx + L / 2 + 0.005, cy - 0.0, 0.28, 90, w=0.14, h=0.15)
    window(cx - 0.18, cy - D / 2 - 0.005, z1 + 0.09, 0, w=0.12, h=0.12)
    # timber crane at the front right: a mast on a cross foot, a raking jib, rope and a block
    mx, my = 0.5, 0.35
    for rot in (0, 90):
        sh.box((0.5, 0.08, 0.07), (mx, my, 0.03), "wood_dark", bevel=0.012, rot=(0, 0, rot))
    sh.box((0.09, 0.09, 1.25), (mx, my, 0.03), "wood", bevel=0.018)
    for (dx, dy) in ((0.18, 0), (0, -0.18)):
        beam((mx + dx, my + dy), (mx + dx * 0.15, my + dy * 0.15), 0.08, 0.05, 0.05, "wood")
    jib_a = 26
    jl = 1.05
    # the jib swings out across the yard toward the camera's left, so it reads side-on
    jib = sh.box((jl, 0.07, 0.07), (mx, my, 1.02), "wood", bevel=0.015, rot=(0, -jib_a, -140))
    # jib tip, computed from the rotation: the box runs +x from its origin side
    import mathutils
    bpy.context.view_layer.update()
    tip = jib.matrix_world @ mathutils.Vector((jl / 2, 0, 0.035))
    sh.box((0.08, 0.08, 0.08), (tip.x, tip.y, tip.z - 0.04), "iron", bevel=0.012)
    tail = jib.matrix_world @ mathutils.Vector((-jl / 2, 0, 0.0))
    sh.box((0.14, 0.14, 0.12), (tail.x, tail.y, tail.z - 0.1), "stone_dark", bevel=0.02)
    # brace from mast to jib
    beam((mx, my), (mx - 0.2, my - 0.17), 0.7, 0.05, 0.05, "wood_dark")
    hang = 0.42
    sh.cyl(0.012, tip.z - hang - 0.12, (tip.x, tip.y, hang + 0.12), "trunk", segments=5, bevel=0.0)
    sh.box((0.16, 0.16, 0.03), (tip.x, tip.y, hang + 0.12), "wood_dark", bevel=0.0)
    stone_block(tip.x, tip.y, hang - 0.08, 0.22, 0.2, 0.17, rot=12)
    # winch drum by the mast
    sh.cyl(0.07, 0.24, (mx - 0.2, my + 0.05, 0.16), "wood_dark", segments=8, bevel=0.0, rot=(0, 90, 0))
    for k in (-1, 1):
        sh.box((0.04, 0.08, 0.22), (mx - 0.2 + k * 0.13, my + 0.05, 0.03), "wood", bevel=0.008)
    # stacked cut blocks (a little pyramid) and loose ones
    for (x, y, z, w, r) in ((-0.62, -0.38, 0.03, 0.2, 4), (-0.4, -0.4, 0.03, 0.2, -3), (-0.18, -0.42, 0.03, 0.2, 6),
                            (-0.51, -0.39, 0.2, 0.2, 2), (-0.29, -0.4, 0.2, 0.2, -6), (-0.4, -0.38, 0.37, 0.19, 10)):
        stone_block(x, y, z, w, w * 0.9, 0.17, r)
    stone_block(0.72, -0.15, 0.03, 0.22, 0.2, 0.16, 25)
    stone_block(0.78, -0.4, 0.03, 0.17, 0.16, 0.14, -15)
    # a big block on trestles, half dressed, with a chisel and mallet on it
    bx, by = 0.22, -0.48
    for k in (-1, 1):
        sh.box((0.05, 0.3, 0.05), (bx + k * 0.15, by, 0.2), "wood", bevel=0.01)
        for j in (-1, 1):
            sh.box((0.04, 0.04, 0.2), (bx + k * 0.15, by + j * 0.1, 0.03), "wood_dark", bevel=0.0, rot=(j * 12, 0, 0))
    stone_block(bx, by, 0.25, 0.42, 0.28, 0.2, 0)
    sh.box((0.13, 0.06, 0.06), (bx - 0.05, by - 0.02, 0.45), "wood_dark", bevel=0.012, rot=(0, 0, 30))
    sh.box((0.15, 0.02, 0.02), (bx + 0.04, by - 0.06, 0.47), "wood", bevel=0.0, rot=(0, 0, 30))
    sh.box((0.1, 0.018, 0.018), (bx + 0.1, by + 0.06, 0.45), "iron", bevel=0.0, rot=(0, 0, -20))
    # chips round the trestle
    for _ in range(5):
        ob = sh.blob(0.03, (bx + random.uniform(-0.3, 0.3), by + random.uniform(-0.25, 0.15), 0.035), "stone", subdiv=1,
                     jitter=0.2)
        sh.noao(ob)
    # tool bench against the workshop with a hammer, a square and a pick
    tx, ty = -0.82, 0.02
    sh.box((0.18, 0.46, 0.04), (tx, ty, 0.25), "wood", bevel=0.01)
    for k in (-1, 1):
        sh.box((0.15, 0.04, 0.24), (tx, ty + k * 0.18, 0.03), "wood_dark", bevel=0.0)
    sh.box((0.07, 0.05, 0.05), (tx, ty - 0.12, 0.29), "iron", bevel=0.01)
    sh.box((0.02, 0.14, 0.02), (tx, ty - 0.05, 0.3), "wood", bevel=0.0)
    sh.box((0.12, 0.02, 0.012), (tx, ty + 0.1, 0.29), "iron", bevel=0.0)
    sh.box((0.02, 0.1, 0.012), (tx + 0.05, ty + 0.14, 0.29), "iron", bevel=0.0)
    # banded planks and a bucket
    plank_stack(0.7, 0.85 - 0.1, rot=90)
    sh.cyl(0.07, 0.12, (-0.2, -0.05, 0.03), "wood", segments=8, bevel=0.0, radius2=0.08)
    sh.cyl(0.072, 0.02, (-0.2, -0.05, 0.1), "iron", segments=8, bevel=0.0)


BUILDINGS = {
    "treasury": (treasury, 3),
    "granary": (granary, 3),
    "barracks": (barracks, 3),
    "muster": (muster, 4),
    "ballista": (ballista, 3),
    "watchtower": (watchtower, 3, 1.18),
    "lodge": (lodge, 2),
}

if __name__ == "__main__":
    a = sh.args()
    only = None
    for x in sys.argv:
        if x.startswith("--only="):
            only = x.split("=")[1].split(",")
    for name, spec in BUILDINGS.items():
        fn, foot = spec[:2]
        scale = spec[2] if len(spec) > 2 else 1.0
        if only and name not in only:
            continue
        sh.reset()
        fn()
        sh.finish(name, a, footprint=foot, scale=scale)
