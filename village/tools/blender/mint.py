"""Mint: piles of gold coins inside a low cream-stone enclosure.
blender -b -P tools/blender/mint.py -- [--no-render]"""
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402

a = sh.args()
sh.reset()

W = 1.98
WALL_T, WALL_H = 0.18, 0.26
COIN_R, COIN_H = 0.18, 0.075

# packed-earth floor with grass tufts (no water, no blue), inside a low cream stone pen with
# chunky square corner posts
floor = sh.box((W - 0.2, W - 0.2, 0.03), (0, 0, 0), "dirt", bevel=0.01)
sh.noao(floor)
for _ in range(9):
    x, y = random.uniform(-0.7, 0.7), random.uniform(-0.7, 0.7)
    ob = sh.blob(0.07, (x, y, 0.03), "leaf", subdiv=1, squash=(1.3, 1.0, 0.45), jitter=0.2)
    sh.noao(ob)
for _ in range(6):
    ob = sh.blob(0.035, (random.uniform(-0.75, 0.75), random.uniform(-0.75, 0.75), 0.03), "rock", subdiv=1, jitter=0.2)
    sh.noao(ob)
s = W / 2 - WALL_T / 2
for (x, y, rot) in ((0, -s, 0), (0, s, 0), (-s, 0, 90), (s, 0, 90)):
    # two slabs per side, slightly different stone, so the low wall reads as cut blocks
    for k in (-1, 1):
        L = (W - 0.38) / 2 - 0.01
        off = k * (L / 2 + 0.005)
        ob = sh.box((L, WALL_T, WALL_H), (x + (off if rot == 0 else 0), y + (off if rot == 90 else 0), 0), "stone",
                    bevel=0.03, rot=(0, 0, rot))
        sh.tint(ob, sh._pick_tint())
for sx in (-1, 1):
    for sy in (-1, 1):
        sh.box((0.3, 0.3, WALL_H + 0.12), (sx * (W / 2 - 0.15), sy * (W / 2 - 0.15), 0), "stone", bevel=0.04)
        sh.box((0.34, 0.34, 0.05), (sx * (W / 2 - 0.15), sy * (W / 2 - 0.15), WALL_H + 0.1), "stone_dark", bevel=0.02)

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
# silver and teal stacks among the gold, like the target's mixed coin piles
for (x, y, n, m) in ((-0.58, 0.56, 6, "silver"), (0.6, 0.56, 5, "teal"), (-0.62, 0.18, 4, "teal"),
                     (0.64, -0.4, 3, "silver")):
    z = 0.03
    for k in range(n):
        sh.cyl(COIN_R * 0.9, COIN_H, (x + random.uniform(-0.015, 0.015), y, z), m, segments=14, bevel=0.025, bsegs=1, harden=False)
        z += COIN_H
# a loose coin leaning on the front stack
sh.cyl(COIN_R, COIN_H, (0.42, -0.5, 0.03), "gold", segments=16, bevel=0.028, bsegs=1, harden=False, rot=(12, 0, 0))

sh.finish("mint", a, scale=1.42, footprint=3, probes=[
    ("coin_top", (tops["f"][0] - 0.01, tops["f"][1], tops["f"][2]), "#f2d97c", "gold"),
    ("coin_side", (0.02, -0.42 - COIN_R, 0.12), "#c6a662"),
    ("wall_top", (0.0, -s, WALL_H), "#ebdec9", "stone"),
    ("wall_face", (0.2, -W / 2, WALL_H * 0.5), "#e2dac5"),
    ("grass", (1.15, -1.15, 0.0), "#a2d7b7", "grass"),
])
