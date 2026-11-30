"""Mint: piles of gold coins inside a low cream-stone enclosure.
blender -b -P tools/blender/mint.py -- [--no-render]"""
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402

a = sh.args()
sh.reset()

W = 1.8
WALL_T, WALL_H = 0.17, 0.22
COIN_R, COIN_H = 0.18, 0.075

# grass floor inside a low wall with chunky corner posts
sh.box((W - 0.1, W - 0.1, 0.03), (0, 0, 0), "grass_dark", bevel=0.0)
s = W / 2 - WALL_T / 2
for (x, y, rot) in ((0, -s, 0), (0, s, 0), (-s, 0, 90), (s, 0, 90)):
    # two slabs per side, slightly different stone, so the low wall reads as cut blocks
    for k in (-1, 1):
        L = (W - 0.34) / 2 - 0.01
        off = k * (L / 2 + 0.005)
        ob = sh.box((L, WALL_T, WALL_H), (x + (off if rot == 0 else 0), y + (off if rot == 90 else 0), 0), "stone",
                    bevel=0.04, rot=(0, 0, rot))
        sh.tint(ob, sh._pick_tint())
for sx in (-1, 1):
    for sy in (-1, 1):
        sh.box((0.27, 0.27, WALL_H + 0.09), (sx * (W / 2 - 0.135), sy * (W / 2 - 0.135), 0), "stone", bevel=0.06)

tops = {}


def stack(key, x, y, n):
    z = 0.03
    for k in range(n):
        ox, oy = random.uniform(-0.02, 0.02), random.uniform(-0.02, 0.02)
        sh.cyl(COIN_R, COIN_H, (x + ox, y + oy, z), "gold", segments=16, bevel=0.028, bsegs=1, harden=False)
        z += COIN_H
    # embossed ring on the top coin
    sh.cyl(COIN_R * 0.6, 0.014, (x + ox, y + oy, z - 0.004), "gold_dark", segments=16, bevel=0.006, bsegs=1)
    tops[key] = (x + ox + COIN_R * 0.8, y + oy - 0.0, z - 0.004)


# stacks of varying height, tallest at the back
for key, (x, y, n) in {"a": (0.28, 0.3, 9), "b": (-0.2, 0.33, 7), "c": (0.36, -0.12, 6),
                       "d": (-0.04, 0.0, 10), "e": (-0.4, -0.1, 5), "f": (0.02, -0.42, 4),
                       "g": (-0.4, -0.44, 2)}.items():
    stack(key, x, y, n)
# a silver and a teal stack at the back, like the target's mixed coin piles
for (x, y, n, m) in ((-0.48, 0.42, 5, "silver"), (0.5, 0.48, 4, "teal")):
    z = 0.03
    for k in range(n):
        sh.cyl(COIN_R * 0.9, COIN_H, (x + random.uniform(-0.015, 0.015), y, z), m, segments=14, bevel=0.025, bsegs=1, harden=False)
        z += COIN_H
# a loose coin leaning on the front stack
sh.cyl(COIN_R, COIN_H, (0.42, -0.5, 0.03), "gold", segments=16, bevel=0.028, bsegs=1, harden=False, rot=(12, 0, 0))

sh.finish("mint", a, scale=1.45, footprint=3, probes=[
    ("coin_top", (tops["f"][0] - 0.01, tops["f"][1], tops["f"][2]), "#f2d97c", "gold"),
    ("coin_side", (0.02, -0.42 - COIN_R, 0.12), "#c6a662"),
    ("wall_top", (0.0, -s, WALL_H), "#ebdec9", "stone"),
    ("wall_face", (0.2, -W / 2, WALL_H * 0.5), "#e2dac5"),
    ("grass", (1.15, -1.15, 0.0), "#a2d7b7", "grass"),
])
