"""The rest of the building set, in tile units (1 tile = 1 unit), origin at the footprint
centre, front door toward the camera (-y / +x in Blender).
blender -b -P tools/blender/buildings.py -- [--only=treasury,granary,...] [--no-render]

treasury (Gold storage, 3x3), granary (Grain storage, 3x3), barracks (3x3),
muster (Muster Ground / army camp, 4x4), ballista (3x3: ballista_base + ballista_top), watchtower (3x3), lodge (Mason's Lodge, 2x2)."""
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


def gable_roof(L, D, h, loc, courses=3, overhang=0.12, thick=0.07, mats=("roof", "roof_dark"), lips=False,
               barge=None):
    """Gable roof, ridge along x, built from overlapping tile courses so the slopes show rows of
    shingles; gable-end triangles are left to the caller. lips: every course in mats[0] (tinted
    a little apart) with a darker lip at its lower edge, stepped proud of the course above, like
    the target's layered tiles. barge: material for boards along the +x gable edge."""
    x, y, z = loc
    half = D / 2 + overhang
    slope = math.hypot(half, h)
    ang = math.degrees(math.atan2(h, half))
    ca, sa = math.cos(math.radians(ang)), math.sin(math.radians(ang))
    rise = 0.03 if lips else 0.012
    for s in (-1, 1):
        for i in range(courses):
            t0 = i / courses
            seg = slope / courses + 0.05
            # centre of this course along the slope, measured from the eave
            u = (t0 + 0.5 / courses) * slope
            cy = y - s * (half - u * ca)
            # lower courses sit proud of the ones above, so each row casts a little step
            cz = z + u * sa - thick * 0.5 + (courses - 1 - i) * rise * (1 if lips else 0) + (0 if lips else i * rise)
            m = mats[0] if lips else mats[i % 2]
            ob = sh.box((L + 2 * overhang, seg, thick), (x, cy, cz - thick / 2), m, bevel=0.025)
            ob.rotation_euler = (math.radians(ang * s), 0, 0)
            if lips:
                sh.tint(ob, (1.0, 1.0, 1.0) if i % 2 == 0 else (0.95, 0.93, 0.92))
                # lip along the lower edge of the course
                ue = t0 * slope + 0.02
                ly = y - s * (half - ue * ca)
                lz = z + ue * sa + (courses - 1 - i) * rise - thick * 0.2
                lip = sh.box((L + 2 * overhang + 0.01, 0.06, thick * 0.75), (x, ly, lz - thick * 0.4), mats[1],
                             bevel=0.02)
                lip.rotation_euler = (math.radians(ang * s), 0, 0)
    sh.box((L + 2 * overhang + 0.04, 0.14, 0.11), (x, y, z + h - 0.05 + (rise * (courses - 1) if lips else 0) * 0.3),
           mats[1], bevel=0.03)
    if barge:
        for s in (-1, 1):
            b = sh.box((0.05, slope + 0.04, 0.1), (x + L / 2 + overhang + 0.01, y - s * half / 2, z + h / 2 - 0.08),
                       barge, bevel=0.012)
            b.rotation_euler = (math.radians(ang * s), 0, 0)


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


# ------------------------------------------------------------------ timber-framed houses (the target's style)

def frame_face(cx, cy, z0, w, d, h, face, posts=2, diag=True, t=0.075):
    """Chunky orange-brown timbers on one visible face of a plastered storey: sill, top beam,
    corner and mid posts and a diagonal brace in each end bay."""
    if face == "-y":
        o, L, rot, ax = (cx, cy - d / 2 - 0.012), w, 0, (1, 0)
    else:
        o, L, rot, ax = (cx + w / 2 + 0.012, cy), d, 90, (0, 1)
    sh.box((L + 0.1, t, t), (o[0], o[1], z0 + h - t), "wood", bevel=0.015, rot=(0, 0, rot))
    sh.box((L + 0.1, t, t), (o[0], o[1], z0), "wood", bevel=0.015, rot=(0, 0, rot))
    xs = [-L / 2 + i * L / (posts + 1) for i in range(posts + 2)]
    for u in xs:
        sh.box((t, t, h), (o[0] + ax[0] * u, o[1] + ax[1] * u, z0), "wood", bevel=0.015, rot=(0, 0, rot))
    if diag and posts >= 1:
        bay = L / (posts + 1)
        Ld = math.hypot(bay, h - t)
        ang = math.degrees(math.atan2(h - t, bay))
        for k in (-1, 1):
            u = k * (L / 2 - bay / 2)
            ob = sh.box((Ld, t * 0.8, t * 0.8), (o[0] + ax[0] * u, o[1] + ax[1] * u, z0 + (h - t) / 2 - t * 0.4), "wood",
                        bevel=0.012)
            ob.rotation_euler = (math.radians(-k * ang) if rot == 90 else 0, math.radians(k * ang) if rot == 0 else 0,
                                 math.radians(rot))


def stone_storey(cx, cy, z0, L, D, h, holes=None, row_h=0.16, bw=(0.22, 0.36), density=1.0):
    sh.box((L, D, h), (cx, cy, z0), "mortar", bevel=0.04)
    sh.skin_box(cx, cy, z0, L, D, h, holes=holes or {}, row_h=row_h, bw=bw, density=density)
    sh.box((L + 0.08, D + 0.08, 0.1), (cx, cy, z0 - 0.02), "stone_dark", bevel=0.03)


def plaster_storey(cx, cy, z0, L, D, h, posts=(2, 1)):
    sh.box((L, D, h), (cx, cy, z0), "plaster", bevel=0.03)
    frame_face(cx, cy, z0, L, D, h, "-y", posts=posts[0])
    frame_face(cx, cy, z0, L, D, h, "+x", posts=posts[1])


def gable_timbers(cx, cy, z0, L, D, h, x_end=True):
    """Plaster gable triangle at the +x end with a king post and a collar beam in timber."""
    x = cx + L / 2 + 0.012
    sh.box((0.07, 0.07, h * 0.85), (x, cy, z0), "wood", bevel=0.012)
    sh.box((0.07, D * 0.55, 0.07), (x, cy, z0 + h * 0.42), "wood", bevel=0.012)


def chimney(x, y, z, h):
    sh.box((0.24, 0.24, h), (x, y, z), "stone", bevel=0.03)
    sh.box((0.29, 0.29, 0.07), (x, y, z + h - 0.02), "stone_dark", bevel=0.02)
    sh.box((0.14, 0.14, 0.04), (x, y, z + h + 0.04), "window", bevel=0.0)


def awning(x, y, z, w, rot=0, colour="awning_y", depth=0.26, n=5):
    """Striped cloth awning sloping out from a wall (a few stripes in colour and cream)."""
    r = math.radians(rot)
    dx, dy = math.sin(r), -math.cos(r)
    sw = w / n
    for i in range(n):
        u = -w / 2 + (i + 0.5) * sw
        px = x + math.cos(r) * u + dx * depth * 0.45
        py = y + math.sin(r) * u + dy * depth * 0.45
        sh.box((sw + 0.004, depth, 0.035), (px, py, z), colour if i % 2 == 0 else "plaster", bevel=0.008,
               rot=(-28, 0, rot))
    # scalloped front edge
    for i in range(n):
        u = -w / 2 + (i + 0.5) * sw
        sh.box((sw * 0.9, 0.025, 0.06), (x + math.cos(r) * u + dx * depth * 0.88, y + math.sin(r) * u + dy * depth * 0.88,
                                          z - 0.11), colour if i % 2 == 0 else "plaster", bevel=0.008, rot=(0, 0, rot))


def coin_stack(x, y, n, material="gold", r=0.085, z=0.0):
    h = 0.032
    for k in range(n):
        sh.cyl(r, h, (x + random.uniform(-0.008, 0.008), y + random.uniform(-0.008, 0.008), z + k * h), material,
               segments=12, bevel=0.012, bsegs=1, harden=False)


def hay_bale(x, y, rot=0, s=1.0):
    sh.box((0.34 * s, 0.24 * s, 0.2 * s), (x, y, 0), "thatch", bevel=0.04, rot=(0, 0, rot))
    r = math.radians(rot)
    for k in (-1, 1):
        sh.box((0.025, 0.25 * s, 0.205 * s), (x + math.cos(r) * k * 0.09 * s, y + math.sin(r) * k * 0.09 * s, 0), "wood_dark",
               bevel=0.0, rot=(0, 0, rot))


def shield(x, y, z, rot, colour):
    sh.cyl(0.11, 0.03, (x, y, z), colour, segments=12, bevel=0.012, bsegs=1, rot=(90, 0, rot))
    r = math.radians(rot)
    dx, dy = math.sin(r), -math.cos(r)
    sh.cyl(0.035, 0.03, (x + dx * 0.02, y + dy * 0.02, z), "silver", segments=8, bevel=0.008, bsegs=1, rot=(90, 0, rot))
    sh.box((0.2, 0.012, 0.025), (x + dx * 0.012, y + dy * 0.012, z - 0.012), "gold", bevel=0.0, rot=(0, 0, rot))


# ------------------------------------------------------------------ buildings

def treasury():
    """Gold storage: a sturdy vault house, a stone strongroom storey with a gold-banded arched
    door and barred windows under a jettied timber-framed upper storey and a steep tiled gable
    roof; open chests of gold, coin stacks and money sacks heaped at the door."""
    random.seed(51)
    cx, cy = 0.05, 0.2
    L, D = 2.1, 1.45
    H0, H1, RH = 0.74, 0.52, 0.88
    dw = 0.46
    stone_storey(cx, cy, 0.05, L, D, H0, holes={"-y": [(L / 2 - dw / 2 - 0.1, L / 2 + dw / 2 + 0.1, 0, 0.68)],
                                                 "+x": [(D / 2 - 0.13, D / 2 + 0.13, 0.28, 0.56)]},
                 row_h=0.18, bw=(0.26, 0.42))
    z1 = 0.05 + H0
    sh.box((L + 0.16, D + 0.16, 0.08), (cx, cy, z1 - 0.02), "wood", bevel=0.02)
    plaster_storey(cx, cy, z1 + 0.05, L + 0.08, D + 0.08, H1, posts=(3, 2))
    z2 = z1 + 0.05 + H1
    gable_end(L + 0.08, D + 0.08, RH * 0.92, (cx, cy, z2))
    gable_timbers(cx, cy, z2, L + 0.08, D + 0.08, RH * 0.92)
    gable_roof(L + 0.08, D + 0.08, RH, (cx, cy, z2), courses=5, overhang=0.16, thick=0.08, lips=True)
    chimney(cx - 0.55, cy + 0.3, z2 + 0.1, 0.95)
    # upper windows
    for u in (-0.62, 0.62):
        window(cx + u, cy - (D + 0.08) / 2 - 0.01, z1 + 0.2, 0, w=0.16, h=0.2)
    window(cx + (L + 0.08) / 2 + 0.01, cy, z1 + 0.2, 90, w=0.16, h=0.2)
    # vault door: arched, iron-banded with gold, a coin emblem above
    door(cx, cy - D / 2, 0, w=dw, h=0.62, frame="stone_dark", leaf="wood_dark", bands="gold")
    sh.cyl(0.035, 0.02, (cx + 0.12, cy - D / 2 - 0.05, 0.32), "gold", segments=8, bevel=0.0, rot=(90, 0, 0))
    sh.cyl(0.13, 0.04, (cx, cy - D / 2 - 0.03, 0.82), "gold", segments=14, bevel=0.012, bsegs=1, rot=(90, 0, 0))
    sh.cyl(0.08, 0.04, (cx, cy - D / 2 - 0.05, 0.82), "gold_dark", segments=14, bevel=0.008, bsegs=1, rot=(90, 0, 0))
    # barred window in the strongroom
    xw = cx + L / 2 + 0.01
    sh.box((0.03, 0.3, 0.32), (xw, cy, 0.31), "stone_dark", bevel=0.01)
    sh.box((0.03, 0.2, 0.22), (xw + 0.01, cy, 0.36), "window", bevel=0.0)
    for k in (-1, 0, 1):
        sh.box((0.02, 0.02, 0.24), (xw + 0.025, cy + k * 0.06, 0.35), "iron", bevel=0.0)
    # gold at the door
    fy = cy - D / 2
    chest(cx + 0.62, fy - 0.36, rot=-12)
    chest(cx - 0.62, fy - 0.34, rot=10, s=0.9)
    chest(cx + L / 2 + 0.18, cy - 0.35, rot=80, open_=False, s=0.9)
    coin_stack(cx + 0.28, fy - 0.62, 6)
    coin_stack(cx + 0.45, fy - 0.72, 4)
    coin_stack(cx - 0.3, fy - 0.66, 5)
    coins(cx + 0.05, fy - 0.45, 8, 0.2, z=0.0)
    coins(cx + 0.95, fy - 0.6, 4, 0.08, z=0.0)
    for (x, y) in ((cx - 0.95, fy - 0.15), (cx - 1.0, fy + 0.12)):
        sh.blob(0.11, (x, y, 0.09), "sand", subdiv=1, squash=(1, 0.9, 1.0), jitter=0.06, flat=False)
        sh.cyl(0.04, 0.05, (x, y, 0.18), "gold", segments=6, bevel=0.0)
    barrel(cx + L / 2 + 0.2, cy + 0.25)


def granary():
    """Grain storage: a timber barn on a stone footing, plank walls in a heavy frame, a steep
    golden thatch roof, a big double door, and an open hay loft in the gable with a hoist beam
    and a sack on the rope; sacks, bales, barrels and sheaves round it."""
    random.seed(52)
    cx, cy = 0.0, 0.15
    L, D = 2.15, 1.55
    FH, WH, RH = 0.24, 0.84, 1.05
    stone_storey(cx, cy, 0.04, L, D, FH, row_h=0.12, bw=(0.2, 0.32))
    z1 = 0.04 + FH
    sh.box((L - 0.04, D - 0.04, WH), (cx, cy, z1), "wood", bevel=0.03)
    # vertical planks on the two visible faces
    for i in range(14):
        u = -L / 2 + (i + 0.5) * L / 14
        if abs(u) < 0.3:
            continue
        sh.box((0.018, 0.02, WH - 0.06), (cx + u, cy - D / 2 + 0.01, z1 + 0.03), "wood_dark", bevel=0.0)
    for i in range(10):
        u = -D / 2 + (i + 0.5) * D / 10
        sh.box((0.02, 0.018, WH - 0.06), (cx + L / 2 - 0.01, cy + u, z1 + 0.03), "wood_dark", bevel=0.0)
    # heavy dark frame
    for (x, y) in ((cx - L / 2, cy - D / 2), (cx + L / 2, cy - D / 2), (cx + L / 2, cy + D / 2)):
        sh.box((0.1, 0.1, WH + FH * 0.2), (x, y, z1 - 0.05), "wood_dark", bevel=0.02)
    sh.box((L + 0.12, 0.1, 0.1), (cx, cy - D / 2, z1 + WH - 0.08), "wood_dark", bevel=0.02)
    sh.box((0.1, D + 0.12, 0.1), (cx + L / 2, cy, z1 + WH - 0.08), "wood_dark", bevel=0.02)
    # double barn door with Z braces
    for k in (-1, 1):
        x = cx + k * 0.15
        sh.box((0.29, 0.04, 0.62), (x, cy - D / 2 - 0.02, z1 - 0.02), "wood_dark", bevel=0.012)
        sh.box((0.25, 0.03, 0.05), (x, cy - D / 2 - 0.045, z1 + 0.08), "wood", bevel=0.0)
        sh.box((0.25, 0.03, 0.05), (x, cy - D / 2 - 0.045, z1 + 0.48), "wood", bevel=0.0)
        ob = sh.box((0.42, 0.03, 0.045), (x, cy - D / 2 - 0.045, z1 + 0.27), "wood", bevel=0.0)
        ob.rotation_euler = (0, math.radians(k * 55), 0)
    sh.box((0.72, 0.06, 0.09), (cx, cy - D / 2 - 0.02, z1 + 0.6), "wood", bevel=0.015)
    sh.box((0.5, 0.2, 0.04), (cx, cy - D / 2 - 0.1, 0.0), "stone", bevel=0.015)
    # gable and roof
    z2 = z1 + WH
    gable_end(L, D, RH * 0.92, (cx, cy, z2), material="wood")
    gable_roof(L, D, RH, (cx, cy, z2), courses=5, overhang=0.18, thick=0.1, mats=("thatch", "wheat_dark"), lips=True)
    # hay loft in the +x gable: a dark opening with hay spilling out, a hoist beam, rope, sack
    gx = cx + L / 2 + 0.02
    sh.box((0.04, 0.42, 0.4), (gx, cy, z2 + 0.06), "wood_dark", bevel=0.01)
    sh.box((0.04, 0.34, 0.34), (gx + 0.012, cy, z2 + 0.08), "window", bevel=0.0)
    sh.tint(sh.blob(0.17, (gx + 0.02, cy - 0.05, z2 + 0.1), "thatch", subdiv=1, squash=(0.7, 1.2, 0.55), jitter=0.15), (1, 1, 1))
    sh.box((0.4, 0.08, 0.08), (gx + 0.14, cy, z2 + 0.66), "wood_dark", bevel=0.015)
    sh.cyl(0.012, 0.42, (gx + 0.28, cy, z2 + 0.24), "trunk", segments=5, bevel=0.0)
    sh.blob(0.1, (gx + 0.28, cy, z2 + 0.18), "sand", subdiv=1, squash=(0.9, 0.9, 1.15), jitter=0.06, flat=False)
    # sacks, bales, barrels and sheaves
    fy = cy - D / 2
    for (x, y, z) in ((0.62, fy - 0.28, 0), (0.82, fy - 0.2, 0), (0.72, fy - 0.45, 0), (0.72, fy - 0.3, 0.15)):
        sack(x, y)
        if z:
            sh.blob(0.1, (x, y, 0.24), "sand", subdiv=1, squash=(1, 0.9, 0.9), jitter=0.06, flat=False)
    hay_bale(-0.72, fy - 0.3, 8)
    hay_bale(-0.4, fy - 0.42, -12, 0.9)
    sh.box((0.3, 0.2, 0.18), (-0.66, fy - 0.3, 0.2), "thatch", bevel=0.04, rot=(0, 0, 14))
    barrel(1.25, cy - 0.25)
    barrel(1.25, cy + 0.08, 0.9)
    for (x, y) in ((-1.15, fy - 0.1), (-1.1, fy + 0.25)):
        sh.cone(0.11, 0.42, (x, y, 0.0), "wheat", segments=7)
        sh.cyl(0.07, 0.04, (x, y, 0.14), "wood_dark", segments=7, bevel=0.0)


def barracks():
    """Barracks: a long timber-framed hall on a stone footing under a long tiled gable roof,
    two chimneys, round shields hung along the front, a striped awning over the door, a
    banner on a pole, a weapon rack, a training dummy, barrels and crates."""
    random.seed(53)
    L, D = 2.5, 1.25
    cx, cy = 0.0, 0.3
    BH, WH, RH = 0.34, 0.72, 0.8
    stone_storey(cx, cy, 0.03, L, D, BH, holes={"-y": [(L / 2 - 0.22, L / 2 + 0.22, 0, BH)]}, row_h=0.17,
                 bw=(0.22, 0.36))
    z1 = 0.03 + BH
    plaster_storey(cx, cy, z1, L, D, WH, posts=(4, 1))
    z2 = z1 + WH
    gable_end(L, D, RH * 0.92, (cx, cy, z2))
    gable_timbers(cx, cy, z2, L, D, RH * 0.92)
    gable_roof(L, D, RH, (cx, cy, z2), courses=5, overhang=0.15, thick=0.08, lips=True)
    chimney(cx - 0.75, cy + 0.25, z2 + 0.1, 0.85)
    chimney(cx + 0.8, cy + 0.25, z2 + 0.1, 0.85)
    # door, awning and steps
    door(cx, cy - D / 2 - 0.03, 0, w=0.32, h=0.6, frame="wood", leaf="wood_dark")
    awning(cx, cy - D / 2 - 0.03, z1 + 0.34, 0.6, colour="banner")
    sh.box((0.56, 0.22, 0.05), (cx, cy - D / 2 - 0.16, 0.0), "stone", bevel=0.015)
    # windows and shields along the front
    for u in (-0.85, 0.85):
        window(cx + u, cy - D / 2 - 0.01, z1 + 0.22, 0, w=0.2, h=0.22)
    for (u, c) in ((-0.42, "banner"), (0.42, "banner_blue"), (-1.08, "banner_blue"), (1.08, "banner")):
        shield(cx + u, cy - D / 2 - 0.05, z1 + 0.36, 0, c)
    window(cx + L / 2 + 0.01, cy, z1 + 0.22, 90, w=0.2, h=0.22)
    shield(cx + L / 2 + 0.05, cy - 0.35, z1 + 0.32, 90, "banner")
    shield(cx + L / 2 + 0.05, cy + 0.35, z1 + 0.32, 90, "banner_blue")
    # banner pole, weapon rack, dummy, barrels, crates
    banner_pole(-0.95, -0.72, "banner", 1.15)
    rx, ry = -0.35, -0.8
    for k in (-1, 1):
        sh.box((0.05, 0.05, 0.36), (rx + k * 0.22, ry, 0.0), "wood_dark", bevel=0.01)
    sh.box((0.52, 0.05, 0.05), (rx, ry, 0.27), "wood", bevel=0.01)
    for k in range(4):
        x = rx - 0.15 + k * 0.1
        sh.cyl(0.012, 0.5, (x, ry - 0.03, 0.0), "wood", segments=5, bevel=0.0, rot=(-8, 0, 0))
        sh.cone(0.03, 0.08, (x, ry - 0.1, 0.49), "iron", segments=4)
    dx, dy = 0.55, -0.85
    sh.cyl(0.03, 0.5, (dx, dy, 0.0), "wood_dark", segments=6, bevel=0.0)
    sh.blob(0.12, (dx, dy, 0.35), "sand", subdiv=1, squash=(1, 0.9, 1.25), jitter=0.05, flat=False)
    sh.box((0.4, 0.04, 0.04), (dx, dy, 0.35), "wood_dark", bevel=0.0)
    sh.blob(0.07, (dx, dy, 0.57), "sand", subdiv=1, jitter=0.05, flat=False)
    barrel(1.0, -0.55)
    barrel(1.18, -0.42, 0.85)
    crate(1.15, -0.8, 15)
    crate(-1.2, -0.25, -10, 0.85)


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
    S = 3.85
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
    crate(-1.22, 0.12, 5, 0.6)
    barrel(1.3, 1.1)
    barrel(1.45, 0.92, 0.9)
    hay_bale(-1.45, 1.35, 10)
    hay_bale(1.4, -1.4, -5)
    # a stand of shields and a second campfire log pile
    for k, c in enumerate(("banner", "banner_blue", "banner")):
        shield(-0.4 + k * 0.26, 1.55, 0.2, 0, c)
    for (x, y) in ((0.7, -1.35), (0.85, -1.3), (0.78, -1.2)):
        sh.cyl(0.05, 0.36, (x - 0.18, y, 0.05), "trunk", segments=7, bevel=0.0, rot=(0, 90, 0))


def ballista():
    """Ballista (defence): a crenellated stone platform with a big wooden crossbow on a
    turntable, bolts stacked beside it."""
    random.seed(55)
    P, PH = 2.05, 0.55
    sh.box((P, P, PH), (0, 0, 0.03), "mortar", bevel=0.05)
    sh.skin_box(0, 0, 0.03, P, P, PH - 0.04, row_h=0.16, bw=(0.22, 0.36))
    sh.box((P + 0.08, P + 0.08, 0.1), (0, 0, 0.02), "stone_dark", bevel=0.03)
    sh.box((P + 0.06, P + 0.06, 0.06), (0, 0, PH - 0.02), "roof_dark", bevel=0.02)
    sh.box((P + 0.02, P + 0.02, 0.06), (0, 0, PH + 0.03), "stone", bevel=0.025)
    m = P / 2 - 0.09
    for (px, py) in ((-m, -m), (m, -m), (m, m), (-m, m), (0, -m), (m, 0), (-m, 0), (0, m)):
        sh.box((0.2, 0.2, 0.18), (px, py, PH + 0.08), "stone", bevel=0.04)
    top = PH + 0.09
    # turntable and frame: the lower ring stays with the platform; everything from the upper
    # disk to the loaded bolt is the turning top (ballista_top.glb), which the game spins about
    # the turntable's vertical axis (x = y = 0) while the platform (ballista_base.glb) stays put
    sh.cyl(0.42, 0.08, (0, 0, top), "wood_dark", segments=14, bevel=0.02, bsegs=1)
    import bpy
    fixed = set(bpy.data.objects)
    sh.cyl(0.36, 0.05, (0, 0, top + 0.08), "wood", segments=14, bevel=0.015, bsegs=1)
    for k in (-1, 1):
        sh.box((0.08, 0.3, 0.32), (k * 0.14, 0.05, top + 0.12), "wood", bevel=0.02)
    yaw = -45  # aims at the camera's left, across the village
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
        ob.matrix_world = (pivot @ Matrix.Rotation(math.radians(yaw), 4, "Z") @ Matrix.Scale(1.7, 4)
                           @ pivot.inverted() @ ob.matrix_world)
    for ob in set(bpy.data.objects) - fixed:
        ob["top"] = 1
    # spare bolts
    for k in range(3):
        sh.cyl(0.02, 0.6, (-0.55 + k * 0.05, 0.45, top + 0.02 + k * 0.0), "wood", segments=5, bevel=0.0, rot=(90, 0, 10))
    crate(0.62, 0.62, 10, 0.9)
    crate(0.66, 0.4, -6, 0.7)
    barrel(-0.62, 0.62, 0.9)
    # crates, a barrel of bolts and cut stone round the foot of the platform
    crate(1.2, -0.95, 12)
    barrel(-0.95, -1.2)
    barrel(-0.72, -1.25, 0.85)
    for k in range(5):
        a = k * math.tau / 5
        sh.cyl(0.012, 0.32, (-0.95 + math.cos(a) * 0.04, -1.2 + math.sin(a) * 0.04, 0.2), "wood", segments=4, bevel=0.0)
        sh.cone(0.025, 0.06, (-0.95 + math.cos(a) * 0.04, -1.2 + math.sin(a) * 0.04, 0.52), "iron", segments=4)
    for (x, y, r) in ((1.25, -0.6, 8), (1.2, -0.38, -10)):
        ob = sh.box((0.2, 0.18, 0.16), (x, y, 0), "stone", bevel=0.03, rot=(0, 0, r))
        sh.tint(ob, sh._pick_tint())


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
    """Watchtower (archer tower), after the target: a wide, squat stone base and a sturdy
    scaffold of chunky orange-brown timbers (raked posts, girts and X braces) carrying a
    planked fighting deck with a plank parapet, corner posts and a tiled hip roof; a ladder up
    the side, crates, a barrel and a bundle of arrows."""
    random.seed(56)
    B, BH = 1.55, 0.6
    sh.box((B + 0.12, B + 0.12, 0.12), (0, 0, 0.0), "stone_dark", bevel=0.035)
    dw = 0.34
    stone_storey(0, 0, 0.08, B, B, BH, holes={"-y": [(B / 2 - dw / 2 - 0.06, B / 2 + dw / 2 + 0.06, 0, 0.5)]},
                 row_h=0.17, bw=(0.24, 0.38))
    zt = 0.08 + BH
    sh.box((B + 0.06, B + 0.06, 0.08), (0, 0, zt - 0.02), "stone", bevel=0.03)
    # plank door with a timber frame
    door(0, -B / 2 - 0.01, 0, w=dw, h=0.46, frame="wood", leaf="wood_dark", arched=False)
    for k in (-1, 1):
        sh.box((0.015, 0.015, 0.4), (k * 0.08, -B / 2 - 0.05, 0.1), "wood", bevel=0.0)
    # scaffold: four chunky raked posts, girts and X braces
    H = 1.02
    bot, top = 0.6, 0.5
    T = 0.17
    for sx in (-1, 1):
        for sy in (-1, 1):
            dx, dy = (top - bot) * sx, (top - bot) * sy
            sh.box((T, T, H + 0.1), (bot * sx, bot * sy, zt - 0.04), "wood", bevel=0.03,
                   rot=(math.degrees(math.atan2(-dy, H)), math.degrees(math.atan2(dx, H)), 0))
            # iron foot plate
            sh.box((T + 0.06, T + 0.06, 0.06), (bot * sx, bot * sy, zt + 0.02), "wood_dark", bevel=0.015)
    for (zz, w) in ((0.42, (bot + top) / 2 + 0.03),):
        for (x, y, rot) in ((0, -w, 0), (w, 0, 90), (0, w, 0), (-w, 0, 90)):
            sh.box((2 * w + 0.12, 0.11, 0.11), (x, y, zt + zz), "wood", bevel=0.02, rot=(0, 0, rot))
    half = (bot + top) / 2
    for (x, y, rot) in ((0, -half - 0.07, 0), (half + 0.07, 0, 90)):
        for (z0, hh) in ((zt + 0.02, 0.42), (zt + 0.48, H - 0.5)):
            Ld = math.hypot(2 * half, hh)
            a = math.degrees(math.atan2(hh, 2 * half))
            for k in (-1, 1):
                ob = sh.box((Ld, 0.08, 0.1), (x, y, z0 + hh / 2 - 0.05), "wood", bevel=0.018)
                ob.rotation_euler = (math.radians(-k * a) if rot == 90 else 0, math.radians(k * a) if rot == 0 else 0,
                                     math.radians(rot))
    # deck
    zp = zt + H
    PW = 1.5
    sh.box((PW + 0.08, PW + 0.08, 0.16), (0, 0, zp), "wood_dark", bevel=0.03)
    for i in range(7):
        sh.box((PW, PW / 7 - 0.02, 0.04), (0, -PW / 2 + (i + 0.5) * PW / 7, zp + 0.15), "wood", bevel=0.01)
    # plank parapet on all sides, corner posts, roof
    m = PW / 2 - 0.04
    for (x, y, rot) in ((0, -m, 0), (m, 0, 90), (0, m, 0), (-m, 0, 90)):
        sh.box((PW - 0.04, 0.07, 0.3), (x, y, zp + 0.17), "wood", bevel=0.015, rot=(0, 0, rot))
        sh.box((PW + 0.02, 0.1, 0.06), (x, y, zp + 0.46), "wood_dark", bevel=0.015, rot=(0, 0, rot))
        for i in range(6):
            u = -PW / 2 + (i + 0.5) * PW / 6
            sh.box((0.012, 0.075, 0.28), (x + (u if rot == 0 else 0) + (0.035 if rot == 90 and x > 0 else 0),
                                           y + (u if rot == 90 else 0) - (0.035 if rot == 0 and y < 0 else 0), zp + 0.18),
                   "wood_dark", bevel=0.0, rot=(0, 0, rot))
    for (px, py) in ((-m, -m), (m, -m), (m, m), (-m, m)):
        sh.box((0.13, 0.13, 0.86), (px, py, zp + 0.12), "wood", bevel=0.025)
    zr = zp + 0.94
    sh.box((PW + 0.06, PW + 0.06, 0.09), (0, 0, zr - 0.07), "wood", bevel=0.02)
    ztop = tile_hip(PW - 0.1, 0.6, (0, 0, zr), rows=4, overhang=0.18)
    sh.cone(0.07, 0.15, (0, 0, ztop - 0.04), "roof_dark", segments=6)
    sh.cyl(0.02, 0.4, (0, 0, ztop), "wood_dark", segments=6, bevel=0.0)
    sh.prism([(0, 0), (0.3, 0.0), (0.24, 0.07), (0.3, 0.14), (0, 0.14)], 0.015, (0.02, 0, ztop + 0.24), "banner", bevel=0.0)
    # ladder up the right (+x) side
    lx = B / 2 + 0.14
    lean = math.degrees(math.atan2(0.12, zp))
    for k in (-1, 1):
        sh.box((0.06, 0.06, zp + 0.3), (lx, -0.25 + k * 0.14, 0.0), "wood", bevel=0.012, rot=(0, -lean, 0))
    n = 10
    for i in range(n):
        zz = 0.14 + i * (zp - 0.05) / n
        sh.box((0.045, 0.32, 0.045), (lx - 0.12 * zz / zp + 0.01, -0.25, zz), "wood", bevel=0.008)
    crate(-0.95, -0.95, 15)
    crate(-0.72, -1.05, -8, 0.8)
    barrel(1.05, -1.05)
    # a bundle of arrows in a barrel
    barrel(-1.1, -0.62, 0.9)
    for k in range(6):
        a = k * math.tau / 6
        sh.cyl(0.01, 0.3, (-1.1 + math.cos(a) * 0.04, -0.62 + math.sin(a) * 0.04, 0.2), "wood", segments=4, bevel=0.0,
               rot=(math.cos(a) * 8, math.sin(a) * 8, 0))
        sh.box((0.03, 0.006, 0.05), (-1.1 + math.cos(a) * 0.05, -0.62 + math.sin(a) * 0.05, 0.48), "plaster", bevel=0.0,
               rot=(0, 0, math.degrees(a)))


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
    never reads as the Barracks: a small stone-and-timber workshop with a blue tile roof at the
    back, a timber crane hoisting a cut block, stacked blocks, a block on trestles being
    dressed, a bench of tools and a stack of banded planks."""
    import bpy
    random.seed(57)
    # a few flagstones where the masons work (no earth pad)
    for (x, y, w, r) in ((0.25, -0.45, 0.5, 4), (-0.45, -0.42, 0.46, -6), (0.62, 0.05, 0.36, 10)):
        ob = sh.box((w, w * 0.8, 0.03), (x, y, 0), "stone_cool", bevel=0.012, rot=(0, 0, r))
        sh.noao(ob)
    # workshop at the back left: stone ground storey, timber-framed plaster loft, blue tile roof
    L, D = 1.0, 0.8
    cx, cy = -0.35, 0.4
    stone_storey(cx, cy, 0.06, L, D, 0.44, row_h=0.14, bw=(0.18, 0.28),
                 holes={"-y": [(0.56, 0.9, 0, 0.42)], "+x": [(0.28, 0.52, 0.16, 0.36)]})
    z1 = 0.5
    sh.box((L + 0.1, D + 0.1, 0.06), (cx, cy, z1), "wood", bevel=0.015)
    plaster_storey(cx, cy, z1 + 0.05, L + 0.04, D + 0.04, 0.3, posts=(2, 1))
    gable_end(L + 0.04, D + 0.04, 0.32, (cx, cy, z1 + 0.35))
    gable_timbers(cx, cy, z1 + 0.35, L + 0.04, D + 0.04, 0.32)
    gable_roof(L + 0.04, D + 0.04, 0.4, (cx, cy, z1 + 0.35), courses=3, overhang=0.11, mats=("roof_blue", "awning_b"),
               lips=True)
    # chimney
    chimney(cx - 0.26, cy + 0.15, z1 + 0.4, 0.55)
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
    sh.box((0.13, 0.13, 1.25), (mx, my, 0.03), "wood", bevel=0.022)
    for (dx, dy) in ((0.18, 0), (0, -0.18)):
        beam((mx + dx, my + dy), (mx + dx * 0.15, my + dy * 0.15), 0.08, 0.05, 0.05, "wood")
    jib_a = 26
    jl = 1.05
    # the jib swings out across the yard toward the camera's left, so it reads side-on
    jib = sh.box((jl, 0.1, 0.1), (mx, my, 1.02), "wood", bevel=0.015, rot=(0, -jib_a, -140))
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
    # a big stepped pile of cut blocks, like the target's mason's yard
    bw_, bh_ = 0.24, 0.17
    for tier, (n, z) in enumerate(((3, 0.0), (2, bh_), (1, 2 * bh_))):
        for i in range(n):
            for j in range(max(1, n - 1)):
                x = -0.57 + (i - (n - 1) / 2) * (bw_ + 0.01) + 0.0
                y = -0.5 + (j - (max(1, n - 1) - 1) / 2) * (bw_ * 0.9 + 0.01)
                stone_block(x + random.uniform(-0.015, 0.015), y, z + 0.0, bw_, bw_ * 0.85, bh_, random.uniform(-6, 6))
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


# Defences that turn in a raid: exported as <name>_base.glb (fixed, back faces culled like any
# building) and <name>_top.glb (the pieces tagged ob["top"], every side kept because it spins).
# Both share the footprint-centre origin, so the top's origin sits on its swivel axis and the
# game draws both at the same transform, then turns only the top.
SPLIT = {"ballista"}


def finish_split(name, a, foot, scale):
    import bpy
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    top = [o for o in meshes if o.get("top")]
    base = [o for o in meshes if not o.get("top")]
    sh.finish(f"{name}_top", dict(a, render=False), obs=top, scale=scale, footprint=foot, cull_back=False)
    # the base's preview shows the top in place too (the whole defence at rest)
    sh.finish(f"{name}_base", a, obs=base, scale=scale, footprint=foot)


BUILDINGS = {
    "treasury": (treasury, 3),
    "granary": (granary, 3),
    "barracks": (barracks, 3),
    "muster": (muster, 4),
    "ballista": (ballista, 3),
    "watchtower": (watchtower, 3),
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
        if name in SPLIT:
            finish_split(name, a, foot, scale)
        else:
            sh.finish(name, a, footprint=foot, scale=scale)
