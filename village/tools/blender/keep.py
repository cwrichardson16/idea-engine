"""Keep (Town Hall) in three tiers: 1 = levels 1-3 (a lone stone tower in a low ring wall),
2 = levels 4-6 (the reference image's castle), 3 = levels 7-8 (round towers, tall spired keep).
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
    sh.skin_box(x, y, 0.04, T, T, H - 0.16, holes=holes, row_h=0.15, bw=(0.2, 0.3))
    sh.box((T + 0.07, T + 0.07, 0.12), (x, y, 0.03), "stone_dark", bevel=0.03)
    sh.box((T + 0.07, T + 0.07, 0.07), (x, y, H - 0.08), "roof_dark", bevel=0.025)
    sh.box((T + 0.03, T + 0.03, 0.08), (x, y, H - 0.02), "stone", bevel=0.025)
    m = T / 2 - 0.075
    for (px, py) in ((-m, -m), (m, -m), (m, m), (-m, m), (0, -m), (m, 0), (0, m), (-m, 0)):
        sh.box((0.14, 0.14, 0.15 + random.uniform(-0.015, 0.015)), (x + px, y + py, H + 0.05), "stone", bevel=0.035)
    # arrow slits on the two faces the camera sees
    sh.box((0.13, 0.03, 0.25), (x, y - T / 2 + 0.005, H * 0.42), "stone_dark", bevel=0.01)
    sh.box((0.03, 0.13, 0.25), (x + T / 2 - 0.005, y, H * 0.42), "stone_dark", bevel=0.01)
    sh.box((0.07, 0.03, 0.17), (x, y - T / 2 - 0.012, H * 0.45), "window", bevel=0.0)
    sh.box((0.03, 0.07, 0.17), (x + T / 2 + 0.012, y, H * 0.45), "window", bevel=0.0)
    if tier >= 2:
        # a little pointed roof behind the merlons
        sh.pyramid(T * 0.78, T * 0.78, 0.42, (x, y, H + 0.05), "roof", top=0.0, bevel=0.02)
        flag(x, y, H + 0.42, "banner")


def round_tower(x, y, R, H, tier):
    seg = 10
    rows = 4
    rh = (H - 0.12) / rows
    for i in range(rows):
        ob = sh.cyl(R - (0.0 if i % 2 else 0.008), rh + 0.004, (x, y, 0.04 + i * rh), "stone", segments=seg, bevel=0.0,
                    bsegs=1, rot=(0, 0, 15 * (i % 2)))
        sh.tint(ob, sh._pick_tint())
    sh.cyl(R + 0.04, 0.12, (x, y, 0.03), "stone_dark", segments=seg, bevel=0.03, bsegs=1)
    sh.cyl(R + 0.05, 0.08, (x, y, H - 0.09), "roof_dark", segments=seg, bevel=0.0)
    sh.cyl(R + 0.03, 0.09, (x, y, H - 0.02), "stone", segments=seg, bevel=0.02, bsegs=1)
    for k in range(6):
        a = 2 * math.pi * k / 6 + 0.3
        sh.box((0.13, 0.11, 0.14), (x + math.cos(a) * (R - 0.04), y + math.sin(a) * (R - 0.04), H + 0.06), "stone",
               bevel=0.03, rot=(0, 0, math.degrees(a) + 90))
    sh.cone(R * 0.95, 0.75, (x, y, H + 0.05), "roof", segments=seg, bevel=0.0)
    sh.cyl(R * 0.98, 0.05, (x, y, H + 0.05), "roof_dark", segments=seg, bevel=0.015, bsegs=1)
    # slit windows facing the camera
    for ang in (-90, 0):
        a = math.radians(ang)
        sh.box((0.065, 0.03, 0.17), (x + math.cos(a) * R, y + math.sin(a) * R, H * 0.5), "window", bevel=0.0,
               rot=(0, 0, ang + 90))
    flag(x, y, H + 0.78, "banner", pole=0.3)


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


def small_keep():
    """Tier 1, after design sheet 01: a square stone tower with timber bands, a banner, a
    crenellated parapet and a shingle hip roof, inside a low cream ring wall."""
    random.seed(101)
    W = 1.95
    sh.box((W - 0.1, W - 0.1, 0.05), (0, 0, 0), "grass_dark", bevel=0.0)
    # paved yard and path
    sh.box((1.3, 1.3, 0.06), (0, 0.05, 0), "stone_cool", bevel=0.02)
    for k in range(2):
        sh.box((0.26, 0.26, 0.05), (random.uniform(-0.05, 0.05), -0.62 - k * 0.27, 0), "stone_cool", bevel=0.02,
               rot=(0, 0, random.uniform(-8, 8)))
    # ring wall with a gap for the gate on the front (-y)
    WT, WH = 0.2, 0.26
    s_ = W / 2 - WT / 2
    for (x, y, rot, L) in ((0, s_, 0, W - 0.3), (-s_, 0, 90, W - 0.3), (s_, 0, 90, W - 0.3)):
        size = (L, WT, WH) if rot == 0 else (WT, L, WH)
        for k in (-1, 1):
            h = (size[0] / 2 - 0.01, size[1], WH) if rot == 0 else (size[0], size[1] / 2 - 0.01, WH)
            ob = sh.box(h, (x + (k * size[0] / 4 if rot == 0 else 0), y + (k * size[1] / 4 if rot == 90 else 0), 0), "stone",
                        bevel=0.04)
            sh.tint(ob, sh._pick_tint())
    gl = (W - 0.3) / 2 - 0.28
    for k in (-1, 1):
        ob = sh.box((gl, WT, WH), (k * (0.28 + gl / 2), -s_, 0), "stone", bevel=0.04)
        sh.tint(ob, sh._pick_tint())
    for (x, y) in ((-s_, -s_), (s_, -s_), (-s_, s_), (s_, s_), (-0.25, -s_), (0.25, -s_)):
        sh.box((0.28, 0.28, WH + 0.1), (x, y, 0), "stone", bevel=0.05)
        sh.box((0.32, 0.32, 0.05), (x, y, WH + 0.1), "stone_dark", bevel=0.02)
    # tower
    TW, TH = 0.95, 1.55
    sh.box((TW, TW, TH), (0, 0, 0.05), "stone", bevel=0.06)
    door = (TW / 2 - 0.15, TW / 2 + 0.15, 0.0, 0.48)
    sh.skin_box(0, 0, 0.05, TW, TW, TH - 0.1, holes={"-y": [door]}, row_h=0.15, bw=(0.2, 0.34), density=0.45)
    sh.box((TW + 0.08, TW + 0.08, 0.12), (0, 0, 0.04), "stone_dark", bevel=0.03)
    # timber bands
    for z in (0.62, 1.12):
        sh.box((TW + 0.05, TW + 0.05, 0.07), (0, 0, z), "wood", bevel=0.02)
    # door with a timber frame
    sh.box((0.34, 0.04, 0.5), (0, -TW / 2 - 0.005, 0.05), "wood", bevel=0.015)
    sh.box((0.26, 0.04, 0.44), (0, -TW / 2 - 0.02, 0.05), "wood_dark", bevel=0.01)
    for k in (-1, 1):
        sh.box((0.012, 0.012, 0.4), (k * 0.065, -TW / 2 - 0.045, 0.06), "wood", bevel=0.0)
    # windows
    for (x, y, z, rot) in ((0, -TW / 2, 0.85, 0), (TW / 2, 0, 0.85, 90), (TW / 2, 0, 0.32, 90)):
        r = math.radians(rot)
        dx, dy = math.sin(r), -math.cos(r)
        sh.prism(sh.arch_outline(0.18, 0.26, 6), 0.03, (x + dx * 0.012, y + dy * 0.012, z - 0.03), "stone_dark",
                 bevel=0.008, rot=(0, 0, rot))
        sh.prism(sh.arch_outline(0.11, 0.19, 6), 0.03, (x + dx * 0.026, y + dy * 0.026, z), "window", bevel=0.0,
                 rot=(0, 0, rot))
    # banner on the front, hanging from the upper band
    sh.box((0.24, 0.025, 0.36), (-0.24, -TW / 2 - 0.02, 0.78), "banner", bevel=0.01)
    sh.box((0.08, 0.03, 0.08), (-0.24, -TW / 2 - 0.035, 0.95), "gold", bevel=0.01, rot=(0, 45, 0))
    sh.box((0.3, 0.04, 0.03), (-0.24, -TW / 2 - 0.02, 1.14), "gold", bevel=0.01)
    # parapet: overhanging band, orange trim, merlons
    top = 0.05 + TH
    sh.box((TW + 0.14, TW + 0.14, 0.08), (0, 0, top - 0.1), "roof_dark", bevel=0.025)
    sh.box((TW + 0.12, TW + 0.12, 0.2), (0, 0, top - 0.03), "stone", bevel=0.04)
    m = (TW + 0.12) / 2 - 0.075
    for (a0, b0, a1, b1) in ((-m, -m, m, -m), (-m, m, m, m), (-m, -m + 0.2, -m, m - 0.2), (m, -m + 0.2, m, m - 0.2)):
        sh.crenellate_line(a0, b0, a1, b1, top + 0.17, mw=0.16, mh=0.15, gap=0.1, depth=0.14)
    z = stepped_roof(top + 0.12, 0.86, ((0.18, 0.78), (0.18, 0.66), (0.2, 0.45), (0.2, 0.05)))
    # roof is centred on y=0; shift: built at origin, so move the tower and roof together below
    sh.box((0.07, 0.07, 0.1), (0, 0, z - 0.06), "stone_dark", bevel=0.02)
    # props: barrels and a crate by the door
    for (x, y) in ((0.38, -0.5), (0.52, -0.38)):
        sh.cyl(0.09, 0.2, (x, y, 0.05), "wood", segments=10, bevel=0.02, bsegs=1)
        sh.cyl(0.095, 0.025, (x, y, 0.15), "wood_dark", segments=10, bevel=0.0)
    sh.box((0.2, 0.2, 0.18), (-0.5, -0.45, 0.05), "wood", bevel=0.02, rot=(0, 0, 20))


def build(tier):
    if tier == 1:
        return small_keep()
    random.seed(100 + tier)
    global DENSITY
    DENSITY = 1.0 if tier == 2 else 0.6
    tier = {2: 1, 3: 3}[tier]   # the castle code below calls the reference castle "1"
    W = {1: 2.0, 2: 2.02, 3: 2.0}[tier]
    T = {1: 0.5, 2: 0.52, 3: 0.27}[tier]      # square tower side, or round tower radius (tier 3)
    WALL_H = {1: 0.6, 2: 0.66, 3: 0.72}[tier]
    TOWER_H = {1: 0.9, 2: 1.02, 3: 1.2}[tier]
    WALL_T = 0.24
    c = W / 2 - (T / 2 if tier < 3 else T * 0.85)

    # plinth + courtyard paving
    sh.box((W + 0.1, W + 0.1, 0.06), (0, 0, 0), "stone_dark", bevel=0.03)
    sh.box((W - 0.2, W - 0.2, 0.075), (0, 0, 0), "stone_cool", bevel=0.02)

    inner = W / 2 - WALL_T / 2
    span = W - (T * 1.15 if tier < 3 else T * 1.6)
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
        trim = (span, WALL_T + 0.05, 0.055) if rot == 0 else (WALL_T + 0.05, span, 0.055)
        sh.box(trim, (x, y, 0.05 + WALL_H - 0.12), "roof_dark", bevel=0.018)
        half = span / 2 - 0.08
        o = WALL_T * 0.28 * (1 if (y > 0 or x > 0) else -1)
        if rot == 0:
            sh.crenellate_line(-half, y + o, half, y + o, 0.05 + WALL_H - 0.02, mw=0.17, mh=0.15, gap=0.14, depth=0.13)
        else:
            sh.crenellate_line(x + o, -half, x + o, half, 0.05 + WALL_H - 0.02, mw=0.17, mh=0.15, gap=0.14, depth=0.13)

    for sx in (-1, 1):
        for sy in (-1, 1):
            if tier < 3:
                square_tower(sx * c, sy * c, T, TOWER_H, sx, sy, tier)
            else:
                round_tower(sx * c, sy * c, T, TOWER_H, tier)

    # the gatehouse's outermost part (its step) is 0.21 beyond its centre line; keep it inside
    # the 4-tile footprint (half = 2 tiles = 2 / SCALE design units)
    out = min(W / 2 + 0.02, FOOT / 2 / SCALE - 0.015 - 0.21)
    gatehouse(out, 0, tall=WALL_H + 0.06)
    gatehouse(out, 90, tall=WALL_H + 0.06)

    if tier == 1:
        top = keep_body(1.08, 0.98, 0.8, 0.66, tier)
        z = stepped_roof(top - 0.03, 0.7, ((0.2, 0.74), (0.2, 0.66), (0.2, 0.5), (0.22, 0.05)))
        sh.box((0.07, 0.07, 0.1), (0, 0, z - 0.06), "stone_dark", bevel=0.02)
    elif tier == 2:
        top = keep_body(1.16, 1.08, 0.86, 0.82, tier)
        z = stepped_roof(top - 0.03, 0.76, ((0.22, 0.76), (0.22, 0.68), (0.22, 0.52), (0.26, 0.05)))
        flag(0, 0, z - 0.1, "banner", pole=0.34)
        for (x, y, rot) in ((-0.3, -0.585, -90), (0.585, 0.3, 0)):
            sh.box((0.2, 0.02, 0.42), (x, y - 0.005 if rot == -90 else y, 0.4), "banner", bevel=0.008,
                   rot=(0, 0, 0 if rot == -90 else 90))
    else:
        top = keep_body(1.24, 1.12, 0.94, 0.86, tier)
        # third storey: a slimmer tower with its own crenels and a tall spire
        sh.box((0.62, 0.62, 0.5), (0, 0, top - 0.02), "mortar", bevel=0.04)
        sh.skin_box(0, 0, top - 0.02, 0.62, 0.62, 0.42, holes={"-y": [(0.24, 0.38, 0.12, 0.34)], "+x": [(0.24, 0.38, 0.12, 0.34)]},
                    row_h=0.16, bw=(0.22, 0.38), density=DENSITY)
        sh.box((0.68, 0.68, 0.06), (0, 0, top + 0.44), "roof_dark", bevel=0.02)
        for ang in (0, 90):
            r = math.radians(ang)
            dx, dy = math.sin(r), -math.cos(r)
            sh.prism(sh.arch_outline(0.12, 0.2, 6), 0.03, (dx * 0.322, dy * 0.322, top + 0.12), "window", bevel=0.0,
                     rot=(0, 0, ang))
        z = stepped_roof(top + 0.48, 0.62, ((0.24, 0.72), (0.24, 0.62), (0.3, 0.05)))
        sh.cyl(0.04, 0.06, (0, 0, z - 0.08), "gold", segments=8, bevel=0.0)
        flag(0, 0, z - 0.04, "banner", pole=0.3)
        for (x, y, rot) in ((-0.32, -0.625, -90), (0.32, -0.625, -90), (0.625, 0.32, 0), (0.625, -0.32, 0)):
            sh.box((0.2, 0.02, 0.46), (x, y, 0.42), "banner", bevel=0.008, rot=(0, 0, 0 if rot == -90 else 90))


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
