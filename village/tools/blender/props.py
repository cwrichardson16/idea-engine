"""Walls, trees and rocks, in tile units (1 tile = 1 unit), origin at the tile centre.
These are not back-face culled, so the game may yaw them freely.
blender -b -P tools/blender/props.py -- [--only=wall_straight,tree_1,...] [--no-render]

wall_straight: 1 tile along x.  wall_corner: an L with arms toward +x and +y (Blender;
glTF +x and -z), post in the middle.  wall_post: a lone pillar (wall ends, gates)."""
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402

WALL_T, WALL_H = 0.3, 0.38
POST_W, POST_H = 0.4, 0.48
# the reference's compound walls are paler and cooler than the castle stone
COOL = (1.0, 1.01, 1.05)
WALL_TINTS = [((0.98, 0.99, 1.03), 3), ((0.95, 0.96, 1.0), 2), ((1.0, 1.0, 1.03), 2)]


def wall_run(x0, x1, y, along_x=True):
    """Low cream wall from x0 to x1 (or y0 to y1): two slabs of slightly different stone,
    a pale cap, a darker foot, and a few proud blocks, like the reference's compound walls."""
    L = x1 - x0
    n = max(1, round(L / 1.0))
    seg = L / n
    for i in range(n):
        c = x0 + seg * (i + 0.5)
        loc = (c, y, 0) if along_x else (y, c, 0)
        size = (seg - 0.012, WALL_T, WALL_H) if along_x else (WALL_T, seg - 0.012, WALL_H)
        t = sh._pick_tint(WALL_TINTS)
        sh.tint(sh.box(size, loc, "stone", bevel=0.022), t)
        cap = (seg + 0.0, WALL_T + 0.04, 0.06) if along_x else (WALL_T + 0.04, seg + 0.0, 0.06)
        sh.tint(sh.box(cap, (loc[0], loc[1], WALL_H - 0.02), "stone", bevel=0.02), COOL)
    foot = (L, WALL_T + 0.05, 0.06) if along_x else (WALL_T + 0.05, L, 0.06)
    mid = (x0 + L / 2, y, 0) if along_x else (y, x0 + L / 2, 0)
    sh.box(foot, mid, "stone_dark", bevel=0.02)
    for s in (-1, 1):
        for _ in range(1):
            u = random.uniform(x0 + 0.12, x1 - 0.12)
            z = random.uniform(0.1, WALL_H - 0.14)
            if along_x:
                ob = sh.box((0.16, 0.025, 0.09), (u, y + s * WALL_T / 2, z), "stone", bevel=0.01)
            else:
                ob = sh.box((0.025, 0.16, 0.09), (y + s * WALL_T / 2, u, z), "stone", bevel=0.01)
            sh.tint(ob, (0.9, 0.9, 0.92))


def post(x, y):
    sh.tint(sh.box((POST_W, POST_W, POST_H), (x, y, 0), "stone", bevel=0.04), COOL)
    sh.tint(sh.box((POST_W + 0.05, POST_W + 0.05, 0.07), (x, y, POST_H - 0.02), "stone", bevel=0.03), COOL)
    sh.box((POST_W + 0.05, POST_W + 0.05, 0.07), (x, y, 0), "stone_dark", bevel=0.02)


def wall_straight():
    random.seed(21)
    wall_run(-0.5, 0.5, 0)


def wall_corner():
    random.seed(22)
    wall_run(POST_W / 2 - 0.02, 0.5, 0)
    wall_run(POST_W / 2 - 0.02, 0.5, 0, along_x=False)
    post(0, 0)


def wall_post():
    random.seed(23)
    post(0, 0)


def trunk(x, y, h=0.3, r=0.075):
    sh.cyl(r, h, (x, y, 0), "trunk", segments=7, bevel=0.015, bsegs=1, radius2=r * 0.8)


def canopy(x, y, z, r, squash=(1, 1, 1.25), shade="leaf", subdiv=2, jitter=0.07):
    ob = sh.blob(r, (x, y, z), shade, subdiv=subdiv, squash=squash, jitter=jitter)
    sh.noao(ob)
    return ob


def tree_1():
    """Tall egg canopy, the reference's most common tree."""
    random.seed(31)
    trunk(0, 0, 0.32)
    canopy(0, 0, 0.62, 0.36)


def tree_2():
    """Two eggs side by side, one taller."""
    random.seed(32)
    trunk(-0.16, 0.05, 0.3)
    trunk(0.2, -0.08, 0.26, 0.065)
    canopy(-0.16, 0.05, 0.62, 0.32)
    canopy(0.2, -0.08, 0.5, 0.26, shade="leaf_dark")


def tree_3():
    """A low round bush-tree with a smaller bush at its foot."""
    random.seed(33)
    trunk(0, 0, 0.2, 0.07)
    canopy(0, 0, 0.45, 0.3, squash=(1.1, 1.1, 1.0))
    canopy(0.27, -0.2, 0.12, 0.14, squash=(1, 1, 0.85), shade="leaf_dark", subdiv=1)


def rock(x, y, r, squash, material="rock", seed=0):
    random.seed(seed)
    ob = sh.blob(r, (x, y, r * squash[2] * 0.55), material, subdiv=1, squash=squash, jitter=0.18)
    return ob


def rock_1():
    rock(0, 0, 0.36, (1.15, 1.0, 0.85), seed=41)


def rock_2():
    rock(-0.1, 0.05, 0.3, (1.1, 1.0, 0.95), seed=42)
    rock(0.22, -0.15, 0.18, (1.0, 1.1, 0.8), "rock_dark", seed=43)
    rock(-0.3, -0.22, 0.1, (1.0, 1.0, 0.8), seed=44)


def rock_3():
    rock(0, 0, 0.3, (1.4, 1.1, 0.55), seed=45)
    rock(0.28, 0.12, 0.13, (1.0, 1.0, 0.9), "rock_dark", seed=46)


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
