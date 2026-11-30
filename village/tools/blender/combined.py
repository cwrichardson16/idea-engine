"""Place the exported glbs together on one board and render, to judge them as a set.
Run the per-building scripts first. blender -b -P tools/blender/combined.py"""
import math
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402

sh.reset()

# (glb, x, y, z-rotation): Keep in the middle, farms in a row in front, mints to the left
LAYOUT = [
    ("keep", 0.0, 0.6, 0),
    ("farm", -0.9, -2.2, 0), ("farm", 1.3, -2.2, 0),
    ("mint", -2.8, 0.2, 0), ("mint", -2.8, -2.0, 0),
]
for name, x, y, rz in LAYOUT:
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(sh.GLB_DIR, f"{name}.glb"))
    for ob in set(bpy.data.objects) - before:
        if ob.parent is None:
            ob.location = (x, y, 0)
            ob.rotation_euler[2] += math.radians(rz)


def board():
    t = sh.box((7.4, 6.4, 0.2), (-0.6, -0.6, -0.2), "grass", bevel=0.08, name="board")
    e = sh.box((7.3, 6.3, 0.9), (-0.6, -0.6, -1.05), "earth", bevel=0.08, name="board_earth")
    return [t, e]


sh.render_scene(os.path.join(sh.RENDER_DIR, "combined.png"), ground=board, ortho_scale=8.6,
                res=(1600, 1200), look_at=(-0.6, -0.6, 0.3))
