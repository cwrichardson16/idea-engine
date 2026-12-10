"""Lay the exported glbs out as a walled village like village/reference/chosen-look.png and
render it (artifacts/blender/combined.png); also a catalogue of every asset (lineup.png).
Run the generators first. blender -b -P tools/blender/combined.py -- [--lineup-only|--village-only]"""
import math
import os
import random
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402

_cache = {}


def load(name):
    """Import a glb once, re-skin it with the preview materials (base colour x "Col")."""
    if name in _cache:
        return _cache[name]
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(sh.GLB_DIR, f"{name}.glb"))
    new = [o for o in set(bpy.data.objects) - before]
    mesh_obs = [o for o in new if o.type == "MESH"]
    ob = mesh_obs[0]
    # bake the node transform (quantisation scale) into the mesh
    ob.data.transform(ob.matrix_world)
    ob.parent = None
    ob.matrix_world = ob.matrix_world.Identity(4)
    for o in new:
        if o is not ob:
            bpy.data.objects.remove(o, do_unlink=True)
    me = ob.data
    if me.color_attributes:
        me.color_attributes[0].name = "Col"
    for m in list(me.materials):
        if not m.name.startswith("imp_"):
            m.name = "imp_" + m.name
    for i, m in enumerate(me.materials):
        base = m.name[4:].split(".")[0]
        if base in sh.PALETTE:
            me.materials[i] = sh.mat(base)
    bpy.context.scene.collection.objects.unlink(ob)
    _cache[name] = ob
    return ob


def put(name, x, y, rot=0.0, s=1.0):
    src = load(name)
    ob = src.copy()
    bpy.context.scene.collection.objects.link(ob)
    ob.rotation_mode = "XYZ"
    ob.location = (x, y, 0)
    ob.rotation_euler = (0, 0, math.radians(rot))
    ob.scale = (s, s, s)
    return ob


def wall_line(x0, y0, x1, y1, gaps=()):
    """Straight wall from (x0,y0) to (x1,y1) (axis-aligned), tile segments, posts at the ends.
    gaps: tile indices left open (gates), with posts either side."""
    along_x = y0 == y1
    n = int(round(abs((x1 - x0) if along_x else (y1 - y0))))
    sgn = 1 if (x1 - x0 if along_x else y1 - y0) > 0 else -1
    for i in range(n):
        c = (x0 if along_x else y0) + sgn * (i + 0.5)
        if i in gaps:
            continue
        if along_x:
            put("wall_straight", c, y0)
        else:
            put("wall_straight", x0, c, 90)
    for i in set([0, n]) | {g for g in gaps} | {g + 1 for g in gaps}:
        c = (x0 if along_x else y0) + sgn * i
        put("wall_post", c, y0) if along_x else put("wall_post", x0, c)


def rect_walls(x0, y0, x1, y1, gaps=None):
    gaps = gaps or {}
    wall_line(x0, y0, x1, y0, gaps.get("s", ()))
    wall_line(x0, y1, x1, y1, gaps.get("n", ()))
    wall_line(x0, y0, x0, y1, gaps.get("w", ()))
    wall_line(x1, y0, x1, y1, gaps.get("e", ()))


def village():
    sh.reset()
    _cache.clear()
    random.seed(3)
    # compound, the keep's yard and the cross walls between the other yards
    rect_walls(-7, -7, 7, 7, {"s": (6, 7)})
    rect_walls(-2.5, -2.5, 2.5, 2.5, {"s": (2,)})
    wall_line(-7, -2.9, -2.5, -2.9)
    wall_line(2.5, 0.2, 7, 0.2)
    wall_line(-7, 3.6, -2.5, 3.6)
    wall_line(-0.1, 2.5, -0.1, 7)
    put("keep_2", 0, 0)
    for x in (-4.6, -1.75, 1.75):
        put("farm", x, -5.1)
    put("mint", -4.8, -0.9)
    put("treasury", -4.8, 1.95)
    put("barracks", -5.5, 5.3)
    put("lodge", -3.3, 5.6)
    # decorative cottages in the gaps of every yard, like the target's many small houses
    for (n, x, y, rot) in (("cottage_4", -1.2, 4.75, 0), ("cottage_1", -0.72, 6.35, 0), ("cottage_2", -1.75, 6.4, 0),
                           ("cottage_2", 0.6, 3.05, 90), ("cottage_1", 2.75, 3.1, 0),
                           ("cottage_3", 6.0, 6.0, 0), ("cottage_2", 6.4, 3.95, 0),
                           ("cottage_3", 5.75, -5.75, 0), ("cottage_4", 3.95, -5.9, 270),
                           ("cottage_2", -2.98, -2.25, 0), ("cottage_1", -2.95, 3.0, 90),
                           ("cottage_1", -6.55, -2.3, 0), ("cottage_2", -6.55, 3.0, 90)):
        put(n, x, y, rot)
    put("watchtower", 1.6, 4.9)
    put("granary", 4.8, 5.1)
    put("ballista_base", 4.8, 1.9)
    put("ballista_top", 4.8, 1.9)
    put("muster", 4.9, -2.6)
    # trees and rocks in the band outside the walls, denser at the back like the target
    rng = random.Random(9)
    spots = []
    for i in range(140):
        side = rng.random()
        if side < 0.3:
            x, y = rng.uniform(-8.8, 8.8), rng.uniform(7.6, 8.8)
        elif side < 0.6:
            x, y = rng.uniform(-8.8, -7.6), rng.uniform(-8.8, 8.8)
        elif side < 0.8:
            x, y = rng.uniform(-8.8, 7.3), rng.uniform(-8.8, -7.6)
        else:
            x, y = rng.uniform(7.5, 7.9), rng.uniform(-8.8, 8.8)
        if any((x - a) ** 2 + (y - b) ** 2 < 1.0 for a, b in spots):
            continue
        spots.append((x, y))
        r = rng.random()
        if r < 0.75:
            put(rng.choice(("tree_1", "tree_1", "tree_2", "tree_3")), x, y, rng.uniform(0, 360), rng.uniform(1.25, 1.6))
        else:
            put(rng.choice(("rock_1", "rock_2", "rock_3")), x, y, rng.uniform(0, 360), rng.uniform(1.1, 1.6))

    # sandy paths from the gates, like the target's dirt tracks
    for (x, y, w, d) in ((0.0, -4.8, 0.7, 4.6), (0.0, -7.4, 0.7, 0.8)):
        p = sh.box((w, d, 0.03), (x, y, 0.0), "sand", bevel=0.02, name="path")
        sh.noao(p)
        sh.tint(p, (1.0, 0.97, 0.92))

    def board():
        t = sh.box((18.6, 18.6, 0.3), (0, 0, -0.3), "grass", bevel=0.15, name="board")
        e = sh.box((18.4, 18.4, 1.6), (0, 0, -1.85), "earth", bevel=0.12, name="board_earth")
        # river along the +x edge, render-only
        r = sh.box((0.9, 18.6, 0.05), (8.65, 0, -0.03), "teal", bevel=0.02, name="river")
        sh.tint(r, (0.62, 0.95, 1.2))
        return [t, e, r]

    sh.render_scene(os.path.join(sh.RENDER_DIR, "combined-gamelight.png" if os.environ.get("SH_GAMELIGHT") else "combined.png"), ground=board, ortho_scale=20.5,
                    res=(1600, 900), look_at=(0.3, -0.3, 0.0))


def lineup():
    sh.reset()
    _cache.clear()
    names = ["keep_1", "keep_2", "keep_3", "farm", "mint", "treasury", "granary", "barracks", "muster",
             "ballista_base", "watchtower", "lodge", "wall_straight", "wall_corner", "wall_post",
             "tree_1", "tree_2", "tree_3", "rock_1", "rock_2", "rock_3",
             "cottage_1", "cottage_2", "cottage_3", "cottage_4"]
    # rows along screen-right (+x+y), placed on a diagonal grid
    cols = 7
    for i, n in enumerate(names):
        r, c = divmod(i, cols)
        u = (c - (cols - 1) / 2) * 4.6
        v = -(r - 1) * 5.2
        x, y = (u - v) / math.sqrt(2), (u + v) / math.sqrt(2)
        put(n, x, y)
        if n == "ballista_base":
            put("ballista_top", x, y)

    def board():
        t = sh.box((40, 40, 0.3), (0, 0, -0.3), "grass", bevel=0.1, name="board")
        return [t]

    sh.render_scene(os.path.join(sh.RENDER_DIR, "lineup.png"), ground=board, ortho_scale=34.0,
                    res=(2000, 1200), look_at=(0, 0, 0.5))


if __name__ == "__main__":
    if "--lineup-only" not in sys.argv:
        village()
    if "--village-only" not in sys.argv:
        lineup()
