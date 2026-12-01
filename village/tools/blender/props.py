"""Walls, trees and rocks, in tile units (1 tile = 1 unit), origin at the tile centre.
These are not back-face culled, so the game may yaw them freely.
blender -b -P tools/blender/props.py -- [--only=wall_straight,tree_1,...] [--no-render]

wall_straight: 1 tile along x.  wall_corner: an L with arms toward +x and +y (Blender;
glTF +x and -z), post in the middle.  wall_post: a lone pillar (wall ends, gates)."""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402

WALL_T = 0.3
FOOT_H, BODY_H, BAND_H, TOP_H, MERLON_H = 0.08, 0.22, 0.05, 0.07, 0.1
POST_W, POST_H = 0.4, 0.66
# the reference's compound walls are paler and cooler than the castle stone
COOL = (1.0, 1.01, 1.05)
WALL_TINTS = [((0.99, 1.0, 1.03), 4), ((0.95, 0.96, 1.0), 2), ((1.0, 0.99, 0.97), 2), ((0.91, 0.92, 0.96), 1)]


def _slab(x0, x1, z0, h, t, material, chamfer=0.02, tint=None):
    """Bar along x from x0 to x1 with a chamfered cross-section and flat, un-bevelled ends,
    so two tiles laid end to end meet with no groove (the old per-tile bevel showed a seam)."""
    c = min(chamfer, h * 0.4, t * 0.3)
    hw = t / 2
    prof = [(-hw, 0), (hw, 0), (hw, h - c), (hw - c, h), (-hw + c, h), (-hw, h - c)]
    ob = sh.prism(prof, x1 - x0, (x1, 0, z0), material, bevel=0.0, rot=(0, 0, 90))
    if tint:
        sh.tint(ob, tint)
    return ob


def _row_pattern(rng, period=1.0, bw=(0.22, 0.36)):
    ws = []
    while sum(ws) < period:
        ws.append(rng.uniform(*bw))
    k = period / sum(ws)
    ws = [w * k for w in ws]
    o = rng.uniform(-0.5, 0.5)
    out = []
    s = o
    for w in ws:
        out.append((s, w))
        s += w
    return out


def wall_blocks(x0, x1, z0, rows, row_h, material="stone", seed=0, depth=0.018, tints=None):
    """Running-bond blocks on both long faces of a 1-tile wall (x from -0.5 to 0.5), clipped to
    [x0, x1]. The pattern wraps at the tile ends (a block cut at x=+-0.5 continues on the next
    tile, with no chamfer at the cut) so a run of tiles reads as one wall. The +y face is the -y
    face turned 180 degrees, so yawing a piece by 180 gives the same mesh."""
    import bmesh
    from mathutils import Vector
    rng = random.Random(seed)
    bm = bmesh.new()
    col = bm.loops.layers.color.new("Col")
    gap = 0.02
    for r in range(rows):
        za, zb = z0 + r * row_h, z0 + (r + 1) * row_h
        for (s, w) in _row_pattern(rng):
            t = sh._pick_tint(tints)
            dd = depth * rng.uniform(0.75, 1.15)
            pieces = []
            a, b = s, s + w
            # wrap into [-0.5, 0.5)
            while a >= 0.5:
                a, b = a - 1, b - 1
            while a < -0.5:
                a, b = a + 1, b + 1
            if b > 0.5:
                pieces += [(a, 0.5, True, False), (-0.5, b - 1, False, True)]  # (u0,u1,chamfer left,chamfer right)
            else:
                pieces.append((a, b, True, True))
            for (u0, u1, cl0, cr0) in pieces:
                for side in (-1, 1):
                    lo, hi = (x0, x1) if side < 0 else (-x1, -x0)
                    u0c, u1c = max(u0, lo), min(u1, hi)
                    if u1c - u0c < 0.012:
                        continue
                    cl = cl0 and u0c == u0
                    cr = cr0 and u1c == u1
                    g0 = gap / 2 if cl else 0.0
                    g1 = gap / 2 if cr else 0.0
                    c = min(dd * 0.9, row_h * 0.25, (u1c - u0c) * 0.3)
                    # side -1: face at y=-T/2 seen from -y; side +1: the same pattern mirrored in x
                    def P(u, v, d):
                        x = u if side < 0 else -u
                        return Vector((x, side * (WALL_T / 2 + d), v))
                    ou = [(u0c + g0, za + gap / 2), (u1c - g1, za + gap / 2), (u1c - g1, zb - gap / 2), (u0c + g0, zb - gap / 2)]
                    iu = [(u0c + g0 + (c if cl else 0), za + gap / 2 + c), (u1c - g1 - (c if cr else 0), za + gap / 2 + c),
                          (u1c - g1 - (c if cr else 0), zb - gap / 2 - c), (u0c + g0 + (c if cl else 0), zb - gap / 2 - c)]
                    vo = [bm.verts.new(P(u, v, 0.001)) for u, v in ou]
                    vi = [bm.verts.new(P(u, v, dd)) for u, v in iu]
                    quads = [vi] + [[vo[i], vo[(i + 1) % 4], vi[(i + 1) % 4], vi[i]] for i in range(4)]
                    for q in quads:
                        # outward = -y for side -1; mirrored x flips winding back for side +1
                        f = bm.faces.new(q)
                        f.normal_update()
                        want = Vector((0, side, 0))
                        if q is vi and f.normal.dot(want) < 0:
                            f.normal_flip()
                        elif q is not vi:
                            ctr = f.calc_center_median()
                            mid = Vector(((u0c + u1c) / 2 * (1 if side < 0 else -1), side * WALL_T / 2, (za + zb) / 2))
                            if f.normal.dot(ctr - mid) < 0:
                                f.normal_flip()
                        for lp in f.loops:
                            lp[col] = (*t, 1.0)
    import bpy
    me = bpy.data.meshes.new("wblocks")
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new("wblocks", me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(sh.mat(material))
    for p in me.polygons:
        p.use_smooth = False
    return ob


MERLONS = (-0.25, 0.25)   # period 1/2: the gap at the tile ends matches the gap between
MERLON_W = 0.32


def wall_piece(x0=-0.5, x1=0.5, seed=21):
    """One tile of compound wall after design sheet 13: a grey-violet foot course, two courses of
    cream blocks, a timber rail, a cream top course and low rounded merlons."""
    _slab(x0, x1, 0.0, FOOT_H, WALL_T + 0.05, "stone_dark", 0.02)
    _slab(x0, x1, FOOT_H, BODY_H, WALL_T, "mortar", 0.0)
    wall_blocks(x0, x1, FOOT_H, 2, BODY_H / 2, "stone", seed=seed, tints=WALL_TINTS)
    z = FOOT_H + BODY_H
    _slab(x0, x1, z, BAND_H, WALL_T + 0.06, "wood", 0.015)
    z += BAND_H
    _slab(x0, x1, z, TOP_H, WALL_T + 0.02, "stone", 0.02, tint=COOL)
    z += TOP_H
    for m in MERLONS:
        if m - MERLON_W / 2 >= x0 - 1e-6 and m + MERLON_W / 2 <= x1 + 1e-6:
            sh.tint(sh.box((MERLON_W, WALL_T - 0.02, MERLON_H), (m, 0, z - 0.02), "stone", bevel=0.045, segments=2), COOL)


def post(x, y):
    """Pillar after sheet 13: a grey-violet plinth, a cream shaft, an overhanging cream cap and a
    terracotta tile on top."""
    sh.box((POST_W + 0.08, POST_W + 0.08, 0.14), (x, y, 0), "stone_dark", bevel=0.03)
    sh.tint(sh.box((POST_W, POST_W, POST_H - 0.2), (x, y, 0.12), "stone", bevel=0.035), COOL)
    sh.tint(sh.box((POST_W + 0.1, POST_W + 0.1, 0.09), (x, y, POST_H - 0.1), "stone", bevel=0.03), COOL)
    sh.box((POST_W - 0.04, POST_W - 0.04, 0.05), (x, y, POST_H - 0.02), "roof", bevel=0.02)


def wall_straight():
    random.seed(21)
    wall_piece(-0.5, 0.5)


def _turn_new(before, deg):
    import bpy
    from mathutils import Matrix
    bpy.context.view_layer.update()
    for ob in set(bpy.data.objects) - before:
        ob.matrix_world = Matrix.Rotation(math.radians(deg), 4, "Z") @ ob.matrix_world


def wall_corner():
    """An L with arms toward +x and +y (Blender; glTF +x and -z) and a post in the middle. Each
    arm is the straight piece clipped to the post's edge, so it joins the next tile seamlessly."""
    import bpy
    random.seed(22)
    a = POST_W / 2 - 0.02
    wall_piece(a, 0.5)
    before = set(bpy.data.objects)
    wall_piece(a, 0.5)
    _turn_new(before, 90)
    post(0, 0)


def wall_post():
    random.seed(23)
    post(0, 0)


def _gradient(ob, low=0.84, high=1.0, axis_z=True, warm=(1.0, 1.0, 1.0)):
    """Vertex colour from the normal: darker and cooler underneath, light on top (sheet 14's
    soft clay look without a texture)."""
    me = ob.data
    attr = me.color_attributes.new("Col", "BYTE_COLOR", "CORNER")
    for li, lp in enumerate(me.loops):
        n = me.vertices[lp.vertex_index].normal
        k = (n.z + 1) / 2
        v = low + (high - low) * k
        attr.data[li].color = (min(1, v * warm[0]), min(1, v * warm[1]), min(1, v * warm[2] * (1.04 - 0.04 * k)), 1.0)
    return ob


def trunk(x, y, h=0.3, r=0.075):
    """Short tapered trunk with a flared foot (sheet 14)."""
    sh.cyl(r * 1.3, 0.06, (x, y, 0), "trunk", segments=8, bevel=0.0, radius2=r, harden=False)
    sh.cyl(r, h - 0.06, (x, y, 0.06), "trunk", segments=8, bevel=0.0, radius2=r * 0.78, harden=False)


def canopy(x, y, z, r, squash=(1, 1, 1.1), shade="leaf", subdiv=3, jitter=0.03):
    ob = sh.blob(r, (x, y, z), shade, subdiv=subdiv, squash=squash, jitter=jitter, flat=False)
    sh.noao(ob)
    _gradient(ob, 0.8, 1.0)
    return ob


def lumps(x, y, z, r, n, rng, shade="leaf"):
    """Small soft lumps over the upper half of a canopy, for the bumpy bush of sheet 14."""
    for _ in range(n):
        th = rng.uniform(0, 2 * math.pi)
        ph = rng.uniform(-0.35, 1.1)
        px = x + math.cos(th) * math.cos(ph) * r * 0.86
        py = y + math.sin(th) * math.cos(ph) * r * 0.86
        pz = z + math.sin(ph) * r * 0.86
        canopy(px, py, pz, r * rng.uniform(0.2, 0.27), (1, 1, 0.85), shade, subdiv=2, jitter=0.03)


def tree_1():
    """Big round canopy on a short trunk, sheet 14 left."""
    random.seed(31)
    trunk(0, 0, 0.3)
    canopy(0, 0, 0.62, 0.38, (1.0, 1.0, 1.08))


def tree_2():
    """Two stacked canopies, the top one smaller, sheet 14 middle."""
    random.seed(32)
    trunk(0, 0, 0.26)
    canopy(0, 0, 0.5, 0.34, (1.0, 1.0, 0.72))
    canopy(0.01, 0.0, 0.82, 0.24, (1.0, 1.0, 0.9))


def tree_3():
    """A round bumpy bush-tree on a stub trunk, sheet 14 right."""
    random.seed(33)
    rng = random.Random(33)
    trunk(0, 0, 0.16, 0.06)
    canopy(0, 0, 0.42, 0.3, (1, 1, 1.0))
    lumps(0, 0, 0.42, 0.3, 16, rng)


def boulder(x, y, r, squash, material="rock", seed=0, n=16, flat_top=0.0):
    """Chunky low-poly boulder (sheet 14): the convex hull of random points on a squashed
    ellipsoid, the bottom cut flat, every edge softly bevelled, lighter on top."""
    import bmesh
    from mathutils import Vector
    rng = random.Random(seed)
    bm = bmesh.new()
    pts = []
    for i in range(n):
        u = rng.uniform(-0.25, 1.0)
        th = 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / n * 2.618
        rr = math.sqrt(max(0.0, 1 - u * u))
        p = Vector((math.cos(th) * rr * squash[0], math.sin(th) * rr * squash[1], u * squash[2])) * r * rng.uniform(0.9, 1.08)
        if flat_top and p.z > r * squash[2] * (1 - flat_top):
            p.z = r * squash[2] * (1 - flat_top) + (p.z - r * squash[2] * (1 - flat_top)) * 0.2
        pts.append(p)
    for k in range(6):
        a = 2 * math.pi * k / 6 + rng.uniform(0, 0.5)
        pts.append(Vector((math.cos(a) * r * squash[0] * 0.95, math.sin(a) * r * squash[1] * 0.95, -0.25 * r * squash[2])))
    vs = [bm.verts.new(p) for p in pts]
    bmesh.ops.convex_hull(bm, input=vs)
    bmesh.ops.dissolve_limit(bm, angle_limit=math.radians(6), verts=bm.verts, edges=bm.edges)
    lo = min(v.co.z for v in bm.verts)
    for v in bm.verts:
        v.co.z -= lo
    ob = sh._obj_from_bm(bm, "rock", material)
    sh._bevel(ob, r * 0.07, 2, angle=12)
    sh.apply_all(ob)
    _gradient(ob, 0.82, 1.0, warm=(1.0, 0.99, 0.97))
    return sh.place(ob, (x, y, 0))


def rock_1():
    """Big round boulder, sheet 14 left."""
    boulder(0, 0, 0.4, (1.05, 0.95, 0.82), seed=41, n=18)


def rock_2():
    """Wide flat-topped slab rock, sheet 14 middle."""
    boulder(0, 0, 0.42, (1.15, 1.0, 0.5), seed=42, n=18, flat_top=0.35)


def rock_3():
    """A cluster: one rock and two pebbles, sheet 14 right."""
    boulder(-0.06, 0.06, 0.26, (1.05, 0.95, 0.8), seed=45, n=14)
    boulder(0.24, -0.06, 0.15, (1.0, 1.0, 0.85), "rock_dark", seed=46, n=12)
    boulder(0.12, -0.24, 0.1, (1.0, 1.0, 0.8), seed=47, n=10)


PROPS = {
    "wall_straight": (wall_straight, 1, True),
    "wall_corner": (wall_corner, 1, True),
    "wall_post": (wall_post, 1, True),
    "tree_1": (tree_1, 1, False),
    "tree_2": (tree_2, 1, False),
    "tree_3": (tree_3, 1, False),
    "rock_1": (rock_1, 1, False),
    "rock_2": (rock_2, 1, False),
    "rock_3": (rock_3, 1, False),
}

if __name__ == "__main__":
    a = sh.args()
    only = None
    for x in sys.argv:
        if x.startswith("--only="):
            only = x.split("=")[1].split(",")
    for name, (fn, foot, _) in PROPS.items():
        if only and name not in only:
            continue
        sh.reset()
        fn()
        sh.finish(name, a, footprint=foot + 0.4, cull_back=False, ao_h=0.3)
