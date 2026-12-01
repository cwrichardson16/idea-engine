"""Decorative cottages that fill the yards, like the ~20 small houses in
village/reference/chosen-look.png: cream stone or plaster walls, orange (or straw) roofs, timber
beams, chimneys and small sheds. Scenery only: no game kind uses them.
blender -b -P tools/blender/cottages.py -- [--only=cottage_1,...] [--no-render]

cottage_1 (1x1) plaster and timber, gable roof, chimney
cottage_2 (1x1) stone, hip roof, plank lean-to shed
cottage_3 (2x2) two storeys: stone below, jettied timber-frame above, gable roof, a shed with barrels
cottage_4 (2x2) long straw-roofed cottage and a small stone shed, a woodpile

Every face is kept (cull_back=False), so the game may yaw them freely, like trees and rocks."""
import math
import os
import random
import sys

import bpy
from mathutils import Matrix

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402
import buildings as bd  # noqa: E402

_box = sh.box


def _lean_box(size, loc=(0, 0, 0), material="stone", bevel=0.04, rot=(0, 0, 0), segments=None, name="box"):
    """Cottages are small on screen: one bevel segment, and none on slivers, keeps each <= 40 KB."""
    if min(size) < 0.08:
        bevel = 0.0
    return _box(size, loc, material, bevel, rot, 1, name)


sh.box = _lean_box


class group:
    """Collect the objects made inside the block, then move them all: with group(loc, yaw): ..."""

    def __init__(self, loc=(0, 0, 0), yaw=0.0):
        self.loc, self.yaw = loc, yaw

    def __enter__(self):
        self.before = set(bpy.data.objects)
        return self

    def __exit__(self, *a):
        bpy.context.view_layer.update()
        m = Matrix.Translation(self.loc) @ Matrix.Rotation(math.radians(self.yaw), 4, "Z")
        for ob in set(bpy.data.objects) - self.before:
            ob.matrix_world = m @ ob.matrix_world


def recolour(before, mapping, tint=None):
    for ob in set(bpy.data.objects) - before:
        if ob.data and ob.data.materials and ob.data.materials[0].name in mapping:
            old = ob.data.materials[0].name
            ob.data.materials[0] = sh.mat(mapping[old])
            if tint and old in tint:
                sh.tint(ob, tint[old])


def house(L, D, wall_h, roof_h, walls="plaster", beams=True, roof="roof", base_h=0.08, courses=2, overhang=0.08,
          door_x=0.0, chimney=None, windows=1):
    """A one-storey house centred on the origin, ridge along x, door on -y. Windows on all four
    sides (the cottages may be turned)."""
    sh.box((L + 0.06, D + 0.06, base_h), (0, 0, 0), "stone_dark", bevel=0.02)
    sh.box((L, D, wall_h), (0, 0, base_h - 0.01), walls, bevel=0.025)
    z1 = base_h - 0.01 + wall_h
    if beams:
        bd.timber_frame(0, 0, base_h - 0.01, L, D, wall_h, faces=("-y", "+x"), braces=False)
        for (cx, cy, rot, ln) in ((0, D / 2 + 0.01, 0, L), (-L / 2 - 0.01, 0, 90, D)):
            sh.box((ln + 0.06, 0.05, 0.06), (cx, cy, z1 - 0.06), "wood", bevel=0.012, rot=(0, 0, rot))
    bd.gable_end(L, D, roof_h * 0.92, (0, 0, z1), material="plaster" if walls != "plaster" else "wood")
    before = set(bpy.data.objects)
    bd.gable_roof(L, D, roof_h, (0, 0, z1), courses=courses, overhang=overhang)
    if roof != "roof":
        recolour(before, {"roof": roof, "roof_dark": roof}, tint={"roof_dark": (0.92, 0.88, 0.82)})
    if chimney:
        x, y = chimney
        sh.box((0.13, 0.13, roof_h + 0.22), (x, y, z1), "stone", bevel=0.02)
        sh.box((0.16, 0.16, 0.04), (x, y, z1 + roof_h + 0.2), "stone_dark", bevel=0.012)
    bd.door(door_x, -D / 2 - 0.005, 0, w=0.17, h=min(0.3, wall_h * 0.7), frame="wood", leaf="wood_dark", arched=False)
    wz = base_h + wall_h * 0.38
    for (x, y, rot) in ((L / 2 + 0.005, 0, 90), (-L / 2 - 0.005, 0, 270), (0, D / 2 + 0.005, 180)):
        bd.window(x, y, wz, rot, w=0.1, h=0.11)
    if windows > 1 or L > 0.7:
        bd.window(door_x + (0.24 if door_x <= 0 else -0.24), -D / 2 - 0.005, wz, 0, w=0.1, h=0.11)
    return z1


def cottage_1():
    """1x1: cream plaster with timber posts and beams, orange gable roof, stone chimney."""
    random.seed(61)
    house(0.64, 0.5, 0.36, 0.28, chimney=(0.18, 0.1), door_x=-0.1)
    bd.barrel(0.36, -0.3, 0.7)


def cottage_2():
    """1x1: a little stone house under an orange hip roof, with a plank lean-to on its side."""
    random.seed(62)
    L, D, H = 0.52, 0.5, 0.36
    sh.box((L + 0.06, D + 0.06, 0.07), (-0.08, 0.02, 0), "stone_dark", bevel=0.02)
    sh.box((L, D, H), (-0.08, 0.02, 0.06), "mortar", bevel=0.025)
    sh.skin_box(-0.08, 0.02, 0.06, L, D, H - 0.02, faces=("-y", "+x", "+y", "-x"), row_h=0.12, bw=(0.14, 0.22),
                holes={"-y": [(0.16, 0.36, 0, 0.26)]}, density=0.55)
    bd.hip_roof(L, D, 0.3, (-0.08, 0.02, 0.06 + H), rows=2, overhang=0.08)
    sh.box((0.12, 0.12, 0.34), (-0.2, 0.12, 0.06 + H), "stone", bevel=0.02)
    bd.door(-0.08, 0.02 - D / 2 - 0.01, 0, w=0.16, h=0.26, frame="wood", leaf="wood_dark", arched=True)
    for (x, y, rot) in ((-0.08 - L / 2 - 0.01, 0.02, 270), (-0.08, 0.02 + D / 2 + 0.01, 180)):
        bd.window(x, y, 0.2, rot, w=0.1, h=0.11)
    # lean-to: posts, plank back wall, a sloping plank roof, logs inside
    x0 = -0.08 + L / 2
    for (x, y) in ((x0 + 0.24, -0.16), (x0 + 0.24, 0.2)):
        sh.box((0.04, 0.04, 0.24), (x, y, 0), "wood_dark", bevel=0.008)
    sh.box((0.28, 0.42, 0.035), (x0 + 0.13, 0.02, 0.27), "wood", bevel=0.01, rot=(0, 14, 0))
    for k in range(4):
        sh.cyl(0.04, 0.3, (x0 + 0.08 + (k % 2) * 0.08, -0.13, 0.04 + (k // 2) * 0.075), "trunk", segments=6, bevel=0.0,
               rot=(-90, 0, 0))


def cottage_3():
    """2x2: a two-storey house, stone ground floor and a jettied plaster-and-timber upper floor,
    orange gable roof with a chimney; a small orange-roofed shed, barrels, crates and a fence."""
    random.seed(63)
    L, D = 1.0, 0.72
    cx, cy = -0.12, 0.16
    with group((cx, cy, 0)):
        sh.box((L + 0.08, D + 0.08, 0.08), (0, 0, 0), "stone_dark", bevel=0.025)
        sh.box((L, D, 0.4), (0, 0, 0.07), "mortar", bevel=0.025)
        sh.skin_box(0, 0, 0.07, L, D, 0.38, faces=("-y", "+x"), row_h=0.13, bw=(0.2, 0.3),
                    holes={"-y": [(0.18, 0.42, 0, 0.36)]}, density=0.3)
        z1 = 0.47
        sh.box((L + 0.1, D + 0.1, 0.05), (0, 0, z1), "wood", bevel=0.012)
        sh.box((L + 0.06, D + 0.06, 0.36), (0, 0, z1 + 0.04), "plaster", bevel=0.025)
        bd.timber_frame(0, 0, z1 + 0.04, L + 0.06, D + 0.06, 0.36, faces=("-y", "+x"), braces=False)
        for (x, y, rot, ln) in ((0, D / 2 + 0.04, 0, L + 0.06), (-L / 2 - 0.04, 0, 90, D + 0.06)):
            sh.box((ln, 0.05, 0.05), (x, y, z1 + 0.34), "wood", bevel=0.01, rot=(0, 0, rot))
        z2 = z1 + 0.4
        bd.gable_end(L + 0.06, D + 0.06, 0.38, (0, 0, z2), material="plaster")
        bd.gable_roof(L + 0.06, D + 0.06, 0.42, (0, 0, z2), courses=2, overhang=0.1)
        sh.box((0.15, 0.15, 0.6), (0.3, 0.12, z2), "stone", bevel=0.02)
        sh.box((0.18, 0.18, 0.045), (0.3, 0.12, z2 + 0.58), "stone_dark", bevel=0.012)
        bd.door(-0.2, -D / 2 - 0.005, 0, w=0.2, h=0.32, frame="wood", leaf="wood_dark", arched=True)
        for (x, z) in ((0.2, 0.2), (-0.26, z1 + 0.14), (0.24, z1 + 0.14)):
            bd.window(x, -D / 2 - 0.005 - (0.03 if z > z1 else 0), z, 0, w=0.12, h=0.13)
        for (x, y, rot, z) in ((L / 2 + 0.005, 0, 90, 0.2), (L / 2 + 0.035, 0, 90, z1 + 0.14),
                               (-L / 2 - 0.035, 0, 270, z1 + 0.14), (0, D / 2 + 0.035, 180, z1 + 0.14)):
            bd.window(x, y, z, rot, w=0.12, h=0.13)
    # shed at the front right
    with group((0.6, -0.5, 0), 0):
        sh.box((0.4, 0.34, 0.06), (0, 0, 0), "stone_dark", bevel=0.015)
        sh.box((0.36, 0.3, 0.26), (0, 0, 0.05), "wood", bevel=0.015)
        for k in range(5):
            sh.box((0.012, 0.012, 0.24), (-0.14 + k * 0.07, -0.155, 0.06), "wood_dark", bevel=0.0)
        bd.gable_end(0.36, 0.3, 0.16, (0, 0, 0.31), material="wood")
        bd.gable_roof(0.36, 0.3, 0.18, (0, 0, 0.31), courses=2, overhang=0.06, thick=0.05)
        bd.door(0.0, -0.155, 0, w=0.14, h=0.2, frame="wood_dark", leaf="wood_dark", arched=False)
    bd.barrel(0.15, -0.55, 0.85)
    bd.crate(-0.72, -0.55, 12, 0.8)


def cottage_4():
    """2x2: a long plaster-and-timber cottage under a straw roof (ridge along y), a stone shed with
    an orange roof, a woodpile and a bench."""
    random.seed(64)
    with group((0.18, 0.12, 0), 90):
        house(1.15, 0.66, 0.42, 0.42, roof="thatch", courses=2, overhang=0.1, door_x=0.15, chimney=(-0.3, -0.12),
              base_h=0.09)
    # stone shed, front left
    with group((-0.55, -0.45, 0)):
        sh.box((0.5, 0.4, 0.06), (0, 0, 0), "stone_dark", bevel=0.015)
        sh.box((0.46, 0.36, 0.3), (0, 0, 0.05), "mortar", bevel=0.02)
        sh.skin_box(0, 0, 0.05, 0.46, 0.36, 0.3, faces=("-y", "+x"), row_h=0.1, bw=(0.14, 0.22),
                    holes={"-y": [(0.15, 0.31, 0, 0.24)]}, density=0.3)
        bd.gable_end(0.46, 0.36, 0.18, (0, 0, 0.35), material="stone")
        bd.gable_roof(0.46, 0.36, 0.2, (0, 0, 0.35), courses=2, overhang=0.06, thick=0.05)
        bd.door(0.0, -0.185, 0, w=0.14, h=0.22, frame="wood", leaf="wood_dark", arched=False)
    # woodpile under a little plank roof
    for k in range(5):
        sh.cyl(0.045, 0.34, (-0.78 + 0.0, 0.25 + (k % 3) * 0.09, 0.045 + (k // 3) * 0.08), "trunk", segments=7,
               bevel=0.0, rot=(0, 90, 0))
    sh.box((0.44, 0.38, 0.03), (-0.78, 0.34, 0.25), "wood", bevel=0.008, rot=(10, 0, 0))
    for (x, y) in ((-0.94, 0.17), (-0.62, 0.17), (-0.94, 0.51), (-0.62, 0.51)):
        sh.box((0.035, 0.035, 0.26), (x, y, 0), "wood_dark", bevel=0.006)
    bd.barrel(0.75, -0.62, 0.7)


COTTAGES = {
    "cottage_1": (cottage_1, 1),
    "cottage_2": (cottage_2, 1),
    "cottage_3": (cottage_3, 2),
    "cottage_4": (cottage_4, 2),
}

if __name__ == "__main__":
    a = sh.args()
    only = None
    for x in sys.argv:
        if x.startswith("--only="):
            only = x.split("=")[1].split(",")
    for name, (fn, foot) in COTTAGES.items():
        if only and name not in only:
            continue
        sh.reset()
        fn()
        sh.finish(name, a, footprint=foot + 0.3, cull_back=False, ao_h=0.4)
