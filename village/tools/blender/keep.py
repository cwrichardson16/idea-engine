"""Keep (Town Hall) in three tiers: 1 = levels 1-3, 2 = levels 4-6,
3 = levels 7-8. Every tier is the target's squat sand-stone castle (square crenellated corner
towers, terracotta trim bands, arched gates, a central tower under a pointed tiled roof), grown
wider and a storey taller each tier.
blender -b -P tools/blender/keep.py -- [--tier=1|2|3|all] [--no-render]

Built in "design units" (tier 1 curtain ~1.9 wide) and scaled by SCALE into tile units at
export, so the 4-tile footprint is filled ~85% (tier 1) to ~95% (tier 3)."""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402

SCALE = 1.75
BLOCK_K = [1.0]   # stone blocks drawn this much bigger (fewer vertices on the biggest tier)
_blocks = sh.blocks


def _big_blocks(*a, row_h=0.15, bw=(0.2, 0.34), **kw):
    k = BLOCK_K[0]
    return _blocks(*a, row_h=row_h * k, bw=(bw[0] * k, bw[1] * k), **kw)


sh.blocks = _big_blocks
MERLON_BEVEL = [0.035]
_cren = sh.crenellate_line


def _crenellate(*a, **kw):
    kw["bevel"] = MERLON_BEVEL[0]
    return _cren(*a, **kw)


sh.crenellate_line = _crenellate
DENSITY = 1.0   # fraction of non-corner blocks kept on the keep body
FOOT = 4


def banner(x, y, z, h, rot, material="banner", pole=0.5):
    """Pole with a hanging pennant on the outward side (rot: z rotation of the outward normal)."""
    sh.cyl(0.018, pole, (x, y, z), "wood_dark", segments=6, bevel=0.0)
    r = math.radians(rot)
    dx, dy = math.sin(r) * 0.0, -math.cos(r) * 0.0
    sh.box((0.16, 0.02, h), (x + 0.09 * math.cos(r) + dx, y + 0.09 * math.sin(r) + dy, z + pole - h - 0.02),
           material, bevel=0.008, rot=(0, 0, rot))


def flag(x, y, z, material="banner", pole=0.32):
    sh.cyl(0.016, pole, (x, y, z), "wood_dark", segments=6, bevel=0.0)
    sh.prism([(0, 0), (0.2, 0.045), (0, 0.11)], 0.015, (x + 0.012, y, z + pole - 0.12), material, bevel=0.0)
    sh.cyl(0.03, 0.03, (x, y, z + pole), "gold", segments=6, bevel=0.0)


def square_tower(x, y, T, H, sx, sy, tier):
    sh.box((T, T, H), (x, y, 0.04), "mortar", bevel=0.05)
    holes = {"-y": [(T / 2 - 0.06, T / 2 + 0.06, H * 0.42, H * 0.66)], "+x": [(T / 2 - 0.06, T / 2 + 0.06, H * 0.42, H * 0.66)]}
    sh.skin_box(x, y, 0.04, T, T, H - 0.16, holes=holes, row_h=0.15, bw=(0.2, 0.3), density=DENSITY)
    sh.box((T + 0.07, T + 0.07, 0.12), (x, y, 0.03), "stone_dark", bevel=0.03)
    sh.box((T + 0.07, T + 0.07, 0.07), (x, y, H - 0.08), "roof_dark", bevel=0.025)
    sh.box((T + 0.03, T + 0.03, 0.08), (x, y, H - 0.02), "stone", bevel=0.025)
    m = T / 2 - 0.075
    for (px, py) in ((-m, -m), (m, -m), (m, m), (-m, m), (0, -m), (m, 0), (0, m), (-m, 0)):
        sh.box((0.14, 0.14, 0.15 + random.uniform(-0.015, 0.015)), (x + px, y + py, H + 0.05), "stone", bevel=MERLON_BEVEL[0])
    # arrow slits on the two faces the camera sees
    sh.box((0.13, 0.03, 0.25), (x, y - T / 2 + 0.005, H * 0.42), "stone_dark", bevel=0.01)
    sh.box((0.03, 0.13, 0.25), (x + T / 2 - 0.005, y, H * 0.42), "stone_dark", bevel=0.01)
    sh.box((0.07, 0.03, 0.17), (x, y - T / 2 - 0.012, H * 0.45), "window", bevel=0.0)
    sh.box((0.03, 0.07, 0.17), (x + T / 2 + 0.012, y, H * 0.45), "window", bevel=0.0)
    if tier >= 2:
        # a little pointed roof behind the merlons
        sh.pyramid(T * 0.78, T * 0.78, 0.42, (x, y, H + 0.05), "roof", top=0.0, bevel=0.02)
        flag(x, y, H + 0.42, "banner")


def gatehouse(out, ang, tall=0.64):
    r = math.radians(ang)
    dx, dy = math.sin(r), -math.cos(r)
    ox, oy = dx * out, dy * out
    sh.box((0.56, 0.22, tall), (ox, oy, 0.04), "mortar", bevel=0.05, rot=(0, 0, ang))
    # block skin on the outward face, with the arch left bare
    face = "-y" if ang == 0 else "+x"
    w, d = (0.56, 0.22) if ang == 0 else (0.22, 0.56)
    sh.skin_box(ox, oy, 0.04, w, d, tall - 0.12, faces=(face,), holes={face: [(0.08, 0.48, 0.0, 0.5)]},
                row_h=0.12, bw=(0.15, 0.24))
    sh.box((0.6, 0.26, 0.06), (ox, oy, 0.04 + tall - 0.14), "roof_dark", bevel=0.02, rot=(0, 0, ang))
    for (wd, ht, mat, push) in ((0.38, 0.46, "stone_dark", 0.11), (0.26, 0.36, "wood_dark", 0.13)):
        o = out + push
        sh.prism(sh.arch_outline(wd, ht, 5), 0.04, (dx * o, dy * o, 0.05), mat,
                 bevel=0.012 if mat == "stone_dark" else 0.0, rot=(0, 0, ang))
    # door planks
    o = out + 0.145
    for k in (-1, 1):
        sh.box((0.012, 0.012, 0.3), (dx * o + (k * 0.06 if ang == 0 else 0), dy * o + (0 if ang == 0 else k * 0.06), 0.06),
               "wood", bevel=0.0, rot=(0, 0, ang))
    ex, ey = (0.2, 0) if ang in (0, 180) else (0, 0.2)
    sh.crenellate_line(ox - ex, oy - ey, ox + ex, oy + ey, tall - 0.01, mw=0.14, mh=0.14, gap=0.09, depth=0.13)
    # a stone step out of the gate (kept inside the 4-tile footprint)
    sh.box((0.34, 0.1, 0.03), (dx * (out + 0.16), dy * (out + 0.16), 0.0), "stone_cool", bevel=0.012, rot=(0, 0, ang))


def keep_body(LB, H1, UB, H2, tier):
    sh.box((LB, LB, H1), (0, 0, 0.05), "mortar", bevel=0.06)
    win = (LB / 2 - 0.115, LB / 2 + 0.115, H1 * 0.4 - 0.02, H1 * 0.4 + 0.3)
    sh.skin_box(0, 0, 0.05, LB, LB, H1 - 0.04, holes={"-y": [win], "+x": [win]}, row_h=0.16, bw=(0.22, 0.38), density=DENSITY)
    sh.pyramid(LB + 0.3, LB + 0.3, 0.22, (0, 0, H1 - 0.04), "roof", top=0.72, bevel=0.03)
    sh.box((LB + 0.3, LB + 0.3, 0.04), (0, 0, H1 - 0.06), "roof_dark", bevel=0.015)
    z2 = H1 + 0.1
    sh.box((UB, UB, H2), (0, 0, z2), "mortar", bevel=0.05)
    win2 = (UB / 2 - 0.105, UB / 2 + 0.105, H2 * 0.32 - 0.04, H2 * 0.32 + 0.26)
    sh.skin_box(0, 0, z2, UB, UB, H2 - 0.1, holes={"-y": [win2], "+x": [win2]}, row_h=0.16, bw=(0.22, 0.38), density=DENSITY)
    top = z2 + H2
    sh.box((UB + 0.09, UB + 0.09, 0.07), (0, 0, top - 0.06), "roof_dark", bevel=0.025)
    sh.box((UB + 0.04, UB + 0.04, 0.07), (0, 0, top), "stone", bevel=0.025)
    m = UB / 2 - 0.07
    for (a, b, c, d) in ((-m, -m, m, -m), (-m, m, m, m), (-m, -m + 0.2, -m, m - 0.2), (m, -m + 0.2, m, m - 0.2)):
        sh.crenellate_line(a, b, c, d, top + 0.06, mw=0.15, mh=0.15, gap=0.08, depth=0.14)
    for ang in (0, 90):
        r = math.radians(ang)
        dx, dy = math.sin(r), -math.cos(r)
        for (bw, zw, ww, hw) in ((LB, 0.05 + H1 * 0.4, 0.16, 0.26), (UB, z2 + H2 * 0.32, 0.14, 0.22)):
            o = bw / 2 + 0.012
            sh.prism(sh.arch_outline(ww + 0.07, hw + 0.06, 4), 0.03, (dx * o, dy * o, zw - 0.03), "stone_dark",
                     bevel=0.008, rot=(0, 0, ang))
            o += 0.014
            sh.prism(sh.arch_outline(ww, hw, 4), 0.03, (dx * o, dy * o, zw), "window", bevel=0.0, rot=(0, 0, ang))
    return top + 0.04


def stepped_roof(z, w, steps):
    for i, (h, topf) in enumerate(steps):
        sh.pyramid(w, w, h, (0, 0, z), "roof" if i % 2 == 0 else "roof_dark", top=topf, bevel=0.02)
        w = w * topf + (0.06 if i < len(steps) - 1 else 0)
        z += h * 0.92
    return z


# per tier: the same squat sand-stone castle as the target (square crenellated corner towers,
# terracotta trim bands, arched gates, a central tower under a pointed tiled roof), grown wider
# and a storey taller each tier
TIERS = {
    #     W     T     wall  tower  LB    H1    UB    H2    storey3
    1: (1.62, 0.44, 0.5, 0.8, 0.9, 0.82, 0.0, 0.0, False),
    2: (1.9, 0.5, 0.6, 0.96, 1.08, 0.96, 0.8, 0.64, False),
    3: (2.0, 0.56, 0.68, 1.1, 1.18, 1.02, 0.9, 0.72, True),
}


def build(tier):
    random.seed(100 + tier)
    global DENSITY
    DENSITY = {1: 1.0, 2: 1.0, 3: 0.85}[tier]
    # small pieces (merlons) smooth-shaded on the biggest tier, to stay under 150 KB
    sh.SOFT_BELOW = 0.0
    BLOCK_K[0] = 1.2 if tier == 3 else 1.0
    # flat-shaded merlons (a quarter of the vertices) on the biggest tier, to stay under 150 KB
    MERLON_BEVEL[0] = 0.0 if tier == 3 else 0.035
    W, T, WALL_H, TOWER_H, LB, H1, UB, H2, third = TIERS[tier]
    WALL_T = 0.24
    c = W / 2 - T / 2

    # plinth + courtyard paving (stone, no earth pad)
    sh.box((W + 0.1, W + 0.1, 0.06), (0, 0, 0), "stone_dark", bevel=0.03)
    sh.box((W - 0.2, W - 0.2, 0.075), (0, 0, 0), "stone_cool", bevel=0.02)

    inner = W / 2 - WALL_T / 2
    span = W - T * 1.15
    for (x, y, rot) in ((0, -inner, 0), (0, inner, 0), (-inner, 0, 90), (inner, 0, 90)):
        size = (span, WALL_T, WALL_H) if rot == 0 else (WALL_T, span, WALL_H)
        sh.box(size, (x, y, 0.05), "mortar", bevel=0.05)
        front = (rot == 0 and y < 0) or (rot == 90 and x > 0)
        gate_hole = [(span / 2 - 0.32, span / 2 + 0.32, 0, WALL_H)] if front else []
        face = "-y" if rot == 0 else "+x"
        if front:
            sh.skin_box(x, y, 0.05, size[0], size[1], WALL_H - 0.13, faces=(face,), holes={face: gate_hole},
                        row_h=0.15, bw=(0.22, 0.36))
        sh.box((size[0], size[1] + 0.0, 0.1) if rot == 0 else (size[0] + 0.0, size[1], 0.1), (x, y, 0.04),
               "stone_dark", bevel=0.03)
        trim = (span, WALL_T + 0.05, 0.06) if rot == 0 else (WALL_T + 0.05, span, 0.06)
        sh.box(trim, (x, y, 0.05 + WALL_H - 0.12), "roof_dark", bevel=0.018)
        half = span / 2 - 0.08
        o = WALL_T * 0.28 * (1 if (y > 0 or x > 0) else -1)
        if rot == 0:
            sh.crenellate_line(-half, y + o, half, y + o, 0.05 + WALL_H - 0.02, mw=0.17, mh=0.15, gap=0.14, depth=0.13)
        else:
            sh.crenellate_line(x + o, -half, x + o, half, 0.05 + WALL_H - 0.02, mw=0.17, mh=0.15, gap=0.14, depth=0.13)

    for sx in (-1, 1):
        for sy in (-1, 1):
            square_tower(sx * c, sy * c, T, TOWER_H, sx, sy, 1)
    if tier == 3:
        # the grand keep flies a pennant from every corner tower
        for sx in (-1, 1):
            for sy in (-1, 1):
                flag(sx * c, sy * c, TOWER_H + 0.18, "banner" if sx == sy else "banner_blue", pole=0.36)

    out = min(W / 2 + 0.02, FOOT / 2 / SCALE - 0.015 - 0.21)
    gatehouse(out, 0, tall=WALL_H + 0.08)
    gatehouse(out, 90, tall=WALL_H + 0.08)

    if tier == 1:
        # one storey keep, a tiled pyramid roof straight on its parapet
        sh.box((LB, LB, H1), (0, 0, 0.05), "mortar", bevel=0.06)
        win = (LB / 2 - 0.1, LB / 2 + 0.1, H1 * 0.4, H1 * 0.4 + 0.26)
        sh.skin_box(0, 0, 0.05, LB, LB, H1 - 0.04, holes={"-y": [win], "+x": [win]}, row_h=0.16, bw=(0.22, 0.38))
        for ang in (0, 90):
            r = math.radians(ang)
            dx, dy = math.sin(r), -math.cos(r)
            o = LB / 2 + 0.012
            sh.prism(sh.arch_outline(0.2, 0.3, 4), 0.03, (dx * o, dy * o, 0.05 + H1 * 0.4 - 0.03), "stone_dark",
                     bevel=0.008, rot=(0, 0, ang))
            sh.prism(sh.arch_outline(0.13, 0.24, 4), 0.03, (dx * (o + 0.014), dy * (o + 0.014), 0.05 + H1 * 0.4), "window",
                     bevel=0.0, rot=(0, 0, ang))
        top = 0.05 + H1
        sh.box((LB + 0.1, LB + 0.1, 0.07), (0, 0, top - 0.05), "roof_dark", bevel=0.025)
        sh.box((LB + 0.05, LB + 0.05, 0.07), (0, 0, top + 0.01), "stone", bevel=0.025)
        m = LB / 2 - 0.05
        for (a0, b0, a1, b1) in ((-m, -m, m, -m), (-m, m, m, m), (-m, -m + 0.2, -m, m - 0.2), (m, -m + 0.2, m, m - 0.2)):
            sh.crenellate_line(a0, b0, a1, b1, top + 0.07, mw=0.15, mh=0.15, gap=0.08, depth=0.14)
        z = stepped_roof(top + 0.04, LB * 0.78, ((0.2, 0.74), (0.2, 0.62), (0.24, 0.05)))
        flag(0, 0, z - 0.1, "banner", pole=0.3)
        sh.box((0.2, 0.02, 0.36), (-0.24, -LB / 2 - 0.012, 0.3), "banner", bevel=0.008)
    else:
        top = keep_body(LB, H1, UB, H2, tier)
        if third:
            sh.box((0.6, 0.6, 0.46), (0, 0, top - 0.02), "mortar", bevel=0.04)
            sh.skin_box(0, 0, top - 0.02, 0.6, 0.6, 0.4, holes={"-y": [(0.23, 0.37, 0.1, 0.32)], "+x": [(0.23, 0.37, 0.1, 0.32)]},
                        row_h=0.16, bw=(0.22, 0.38))
            sh.box((0.68, 0.68, 0.06), (0, 0, top + 0.4), "roof_dark", bevel=0.02)
            for ang in (0, 90):
                r = math.radians(ang)
                dx, dy = math.sin(r), -math.cos(r)
                sh.prism(sh.arch_outline(0.12, 0.2, 6), 0.03, (dx * 0.312, dy * 0.312, top + 0.1), "window", bevel=0.0,
                         rot=(0, 0, ang))
            z = stepped_roof(top + 0.44, 0.62, ((0.22, 0.74), (0.22, 0.62), (0.28, 0.05)))
            banners = ((-0.32, -LB / 2 - 0.012, -90), (0.32, -LB / 2 - 0.012, -90), (LB / 2 + 0.012, 0.32, 0),
                       (LB / 2 + 0.012, -0.32, 0))
        else:
            z = stepped_roof(top - 0.03, UB * 0.86, ((0.22, 0.76), (0.22, 0.66), (0.22, 0.5), (0.26, 0.05)))
            banners = ((-0.3, -LB / 2 - 0.012, -90), (LB / 2 + 0.012, 0.3, 0))
        flag(0, 0, z - 0.1, "banner", pole=0.34)
        for (x, y, rot) in banners:
            sh.box((0.2, 0.02, 0.42), (x, y, 0.42), "banner", bevel=0.008, rot=(0, 0, 0 if rot == -90 else 90))
            sh.box((0.08, 0.025, 0.08), (x, y - (0.01 if rot == -90 else 0) , 0.66), "gold", bevel=0.01,
                   rot=(0, 45, 0 if rot == -90 else 90))
    # barrels and crates by the gates, like the target's yards
    o = FOOT / 2 / SCALE - 0.12
    for (x, y) in ((0.5, -o), (0.62, -o + 0.05)):
        sh.cyl(0.075, 0.17, (x, y, 0.0), "wood", segments=10, bevel=0.015, bsegs=1)
        sh.cyl(0.08, 0.02, (x, y, 0.12), "wood_dark", segments=10, bevel=0.0)
    sh.box((0.17, 0.17, 0.15), (o - 0.02, -0.55, 0.0), "wood", bevel=0.02, rot=(0, 0, 12))
    sh.box((0.13, 0.13, 0.12), (o - 0.04, -0.38, 0.0), "wood", bevel=0.02, rot=(0, 0, -8))


if __name__ == "__main__":
    a = sh.args()
    tiers = [1, 2, 3]
    for x in sys.argv:
        if x.startswith("--tier=") and x != "--tier=all":
            tiers = [int(x.split("=")[1])]
    for t in tiers:
        sh.reset()
        build(t)
        sh.finish(f"keep_{t}", a, scale=SCALE, footprint=FOOT, ao_h=0.5)
