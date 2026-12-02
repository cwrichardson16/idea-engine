"""The troops, built from primitives after the approved design sheets
(artifacts/design-sheets/pack/15-18, 22). Each is a rigid-part toy figure: one mesh per
joint (body, head, arms, legs, props), each parented to an empty at its pivot, and four
node-animation clips (Idle, Walk, Attack, Death) written straight into the glb (no skin:
the engine animates unskinned nodes). Big-head toy proportions, about 1 unit tall at
scale 1, facing glTF +Z (Blender -Y), origin between the feet.

blender -b -P tools/blender/troops.py -- [--only=spearman,bowman] [--no-render]

Output: art/custom/<name>.glb; previews in artifacts/blender/troop_<name>.png.
"""
import json
import math
import os
import struct
import sys

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stonehaven as sh  # noqa: E402

TROOPS = ["spearman", "bowman", "lancer", "cutpurse", "sapper", "balloonist", "wizard"]
CLIPS = ["Idle", "Walk", "Attack", "Death"]

sh.PALETTE.update({
    "skin": "#f2c29d",
    "cheek": "#ef9a8a",
    "eye": "#2f2a2a",
    "hair": "#8a5a34",
    "steel": "#c3c7cc",
    "steel_dark": "#8d939b",
    "gambeson": "#efdcb2",
    "tabard": "#4f7cc4",
    "cloth_blue": "#7d86cf",
    "leather": "#8c5a3a",
    "leather_dark": "#6a4128",
    "boot": "#6e4a33",
    "tunic": "#8f7a4e",
    "trouser": "#6f6646",
    "hood_blue": "#5b80c0",
    "feather": "#e8dcc6",
    "shaft": "#9a6a44",
    "fox": "#b27a52",
    "fox_light": "#e9b58e",
    "sack": "#c9a676",
    "rope": "#d6b27a",
    "coin": "#f8cf45",
    "barrel": "#a8643f",
    "brass": "#d6aa4a",
    "candle": "#f7eccb",
    "robe": "#f2e0bf",
    "rust": "#c9673e",
    "book": "#7b4a2c",
    "patch_cream": "#f1e3c4",
    "patch_blue": "#6f93cf",
    "clay": "#b0603a",
    "sandbag": "#d8c19a",
})

# ---------------------------------------------------------------- shapes

def sphere(r, loc, material, scale=(1, 1, 1), segs=14, rings=9, name="sph", rot=(0, 0, 0)):
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=r)
    bmesh.ops.scale(bm, vec=Vector(scale), verts=bm.verts)
    ob = sh._obj_from_bm(bm, name, material)
    for p in ob.data.polygons:
        p.use_smooth = True
    return sh.place(ob, loc, rot)


def torus(R, r, loc, material, rot=(0, 0, 0), segs=16, csegs=6, name="tor"):
    bm = bmesh.new()
    verts = []
    for i in range(segs):
        a = 2 * math.pi * i / segs
        ring = []
        for j in range(csegs):
            b = 2 * math.pi * j / csegs
            ring.append(bm.verts.new(((R + r * math.cos(b)) * math.cos(a), (R + r * math.cos(b)) * math.sin(a), r * math.sin(b))))
        verts.append(ring)
    for i in range(segs):
        for j in range(csegs):
            a, b = verts[i][j], verts[(i + 1) % segs][j]
            c, d = verts[(i + 1) % segs][(j + 1) % csegs], verts[i][(j + 1) % csegs]
            bm.faces.new((a, b, c, d))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = sh._obj_from_bm(bm, name, material)
    for p in ob.data.polygons:
        p.use_smooth = True
    return sh.place(ob, loc, rot)


def rod(p0, p1, r, material, segs=8, r2=None, name="rod"):
    """A cylinder from point p0 to p1 (Blender coordinates)."""
    p0, p1 = Vector(p0), Vector(p1)
    d = p1 - p0
    ob = sh.cyl(r, d.length, (0, 0, 0), material, segments=segs, bevel=min(0.01, r * 0.3), radius2=r2, name=name, bsegs=1)
    ob.rotation_mode = "QUATERNION"
    ob.rotation_quaternion = Vector((0, 0, 1)).rotation_difference(d.normalized())
    ob.location = p0
    return ob


def smooth_cyl(r, h, loc, material, r2=None, segs=14, rot=(0, 0, 0), name="scyl"):
    ob = sh.cyl(r, h, loc, material, segments=segs, bevel=min(0.04, h * 0.3, r * 0.4), radius2=r2, rot=rot, name=name, harden=False)
    return ob


# ---------------------------------------------------------------- rig

class Rig:
    """Joints (empties) with pivots in Blender coordinates; parts attach to one joint."""

    def __init__(self):
        self.joints = {}   # name -> (parent, pivot)
        self.parts = {}    # name -> [objects]

    def joint(self, name, parent, pivot):
        self.joints[name] = (parent, Vector(pivot))
        self.parts[name] = []

    def add(self, joint, *obs):
        self.parts[joint].extend(obs)
        return obs[0] if len(obs) == 1 else obs

    def build(self):
        empties = {}
        for name, (parent, pivot) in self.joints.items():
            e = bpy.data.objects.new(name, None)
            bpy.context.scene.collection.objects.link(e)
            if parent:
                e.parent = empties[parent]
                e.location = pivot - self.joints[parent][1]
            else:
                e.location = pivot
            empties[name] = e
        bpy.context.view_layer.update()
        for name, obs in self.parts.items():
            if not obs:
                continue
            for o in obs:
                sh.apply_all(o)
                sh.paint(o, ao_h=0.25)
            ob = sh.join(list(obs), name + "_mesh")
            pivot = self.joints[name][1]
            ob.data.transform(Matrix.Translation(-pivot))
            ob.location = (0, 0, 0)
            ob.rotation_euler = (0, 0, 0)
            ob.scale = (1, 1, 1)
            ob.parent = empties[name]
        bpy.context.view_layer.update()
        return empties


def humanoid(rig, hip=0.27, shoulder=0.52, head_z=0.77, arm=0.24, shoulder_x=0.165, leg_x=0.07, neck=0.56):
    rig.joint("root", None, (0, 0, 0))
    rig.joint("body", "root", (0, 0, hip))
    rig.joint("head", "body", (0, 0, neck))
    rig.joint("arm_l", "body", (shoulder_x, 0, shoulder))
    rig.joint("arm_r", "body", (-shoulder_x, 0, shoulder))
    rig.joint("leg_l", "root", (leg_x, 0, hip))
    rig.joint("leg_r", "root", (-leg_x, 0, hip))
    return dict(hip=hip, shoulder=shoulder, head_z=head_z, arm=arm, sx=shoulder_x, lx=leg_x, neck=neck)


def legs(rig, g, trouser="trouser", boot="boot", r=0.058):
    for side, j in ((1, "leg_l"), (-1, "leg_r")):
        x = side * g["lx"]
        rig.add(j, smooth_cyl(r, g["hip"] - 0.06, (x, 0, 0.06), trouser, name="leg"))
        rig.add(j, sphere(r * 1.05, (x, -0.025, 0.055), boot, scale=(1.0, 1.45, 0.75), name="boot"))


def arms(rig, g, sleeve, cuff=None, hand="skin", r=0.048, skip=()):
    for side, j in ((1, "arm_l"), (-1, "arm_r")):
        if j in skip:
            continue
        x = side * (g["sx"] + 0.02)
        top = g["shoulder"]
        bot = top - g["arm"]
        rig.add(j, sphere(r * 1.25, (x, 0, top - 0.01), sleeve, name="shoulder"))
        rig.add(j, smooth_cyl(r, g["arm"] - 0.04, (x, 0, bot + 0.04), sleeve, r2=r * 1.1, name="arm"))
        if cuff:
            rig.add(j, torus(r * 1.0, 0.016, (x, 0, bot + 0.05), cuff, name="cuff"))
        rig.add(j, sphere(r * 0.95, (x, -0.005, bot + 0.01), hand, name="hand"))


def hand_at(g, side):
    return Vector((side * (g["sx"] + 0.02), -0.005, g["shoulder"] - g["arm"] + 0.01))


def face(rig, g, r=0.2, eyes_y=None, z=None, cheeks=True, nose=True, eye_r=0.026, spread=0.075, mouth=False):
    """Eyes, cheeks and a nose on the -y side of a head sphere of radius r centred at z."""
    z = z if z is not None else g["head_z"]
    fy = -r * 0.93
    for s in (1, -1):
        rig.add("head", sphere(eye_r, (s * spread, fy, z + 0.01), "eye", scale=(0.9, 0.6, 1.15), segs=10, rings=6, name="eye"))
        if cheeks:
            rig.add("head", sphere(0.032, (s * (spread + 0.04), fy + 0.03, z - 0.05), "cheek", scale=(1, 0.5, 0.7), segs=8, rings=5, name="cheek"))
    if nose:
        rig.add("head", sphere(0.03, (0, fy - 0.012, z - 0.03), "skin", scale=(1, 0.9, 0.9), segs=8, rings=5, name="nose"))
    if mouth:
        rig.add("head", sh.box((0.07, 0.02, 0.016), (0, fy + 0.02, z - 0.085), "eye", bevel=0.006, name="mouth"))


# ---------------------------------------------------------------- the troops

def spearman():
    rig = Rig()
    g = humanoid(rig)
    legs(rig, g, "leather", "boot")
    # gambeson body with a blue tabard and belt
    rig.add("body", smooth_cyl(0.15, 0.3, (0, 0, g["hip"] - 0.03), "gambeson", r2=0.13, name="torso"))
    rig.add("body", sh.box((0.2, 0.04, 0.27), (0, -0.13, g["hip"] - 0.05), "tabard", bevel=0.015, name="tabard"))
    rig.add("body", sh.box((0.18, 0.04, 0.2), (0, 0.13, g["hip"]), "tabard", bevel=0.015, name="tabard_b"))
    rig.add("body", torus(0.145, 0.022, (0, 0, g["hip"] + 0.04), "leather", name="belt"))
    rig.add("body", torus(0.115, 0.035, (0, 0, g["neck"] - 0.03), "gambeson", name="collar"))
    arms(rig, g, "gambeson", cuff="leather")
    # head: skin, brown hair under a wide kettle helmet
    z = g["head_z"]
    rig.add("head", sphere(0.2, (0, 0, z), "skin", name="head"))
    rig.add("head", sphere(0.205, (0, 0.025, z + 0.0), "hair", scale=(1.03, 1.0, 0.9), name="hair"))
    face(rig, g, mouth=True)
    rig.add("head", sphere(0.2, (0, 0.01, z + 0.1), "steel", scale=(1.04, 1.04, 0.78), name="helm"))
    rig.add("head", smooth_cyl(0.27, 0.025, (0, 0.01, z + 0.1), "steel", r2=0.24, name="brim"))
    # spear in the right hand, upright
    h = hand_at(g, -1)
    rig.add("arm_r", rod((h.x, h.y, 0.02), (h.x, h.y, 1.12), 0.018, "shaft", name="spear"))
    rig.add("arm_r", sh.cone(0.04, 0.16, (h.x, h.y, 1.1), "steel", segments=6, name="spearhead"))
    # round blue shield with a cream star on the left arm, facing forward
    hl = hand_at(g, 1)
    sx, sy, sz = hl.x + 0.03, hl.y - 0.08, hl.z + 0.1
    rig.add("arm_l", smooth_cyl(0.16, 0.04, (sx, sy + 0.02, sz), "tabard", rot=(90, 0, 0), segs=18, name="shield"))
    rig.add("arm_l", torus(0.16, 0.017, (sx, sy, sz), "steel", rot=(90, 0, 0), segs=18, name="shield_rim"))
    star = []
    for i in range(10):
        a = math.pi / 2 + i * math.pi / 5
        rr = 0.1 if i % 2 == 0 else 0.045
        star.append((rr * math.cos(a), rr * math.sin(a)))
    rig.add("arm_l", sh.prism(star, 0.012, (sx, sy - 0.03, sz), "gambeson", bevel=0.0, name="star"))
    return rig, dict(attack="thrust", height=1.12)


def bowman():
    rig = Rig()
    g = humanoid(rig)
    legs(rig, g, "trouser", "boot")
    rig.add("body", smooth_cyl(0.14, 0.3, (0, 0, g["hip"] - 0.06), "tunic", r2=0.12, name="torso"))
    rig.add("body", torus(0.135, 0.02, (0, 0, g["hip"] + 0.03), "leather", name="belt"))
    rig.add("body", sh.box((0.035, 0.02, 0.025), (0, -0.155, g["hip"] + 0.02), "steel", bevel=0.005, name="buckle"))
    # strap across the chest and a quiver of arrows on the back
    rig.add("body", rod((0.12, -0.11, g["shoulder"] - 0.01), (-0.12, -0.11, g["hip"] + 0.05), 0.014, "leather", name="strap"))
    rig.add("body", rod((0.08, 0.14, g["hip"] + 0.05), (-0.04, 0.16, g["shoulder"] + 0.12), 0.045, "leather_dark", name="quiver"))
    for dx in (-0.025, 0.0, 0.025):
        p = Vector((-0.04 + dx, 0.16, g["shoulder"] + 0.12))
        rig.add("body", sh.cone(0.03, 0.07, (p.x, p.y, p.z), "feather", segments=4, name="fletch"))
    arms(rig, g, "tunic", cuff="leather")
    z = g["head_z"]
    rig.add("head", sphere(0.19, (0, 0, z), "skin", name="head"))
    face(rig, g, r=0.19, mouth=True)
    # blue hood with a point at the back and a cowl, plus a feather
    rig.add("head", sphere(0.22, (0, 0.03, z + 0.02), "hood_blue", scale=(1.0, 1.0, 1.05), name="hood"))
    rig.add("head", sh.cone(0.09, 0.16, (0, 0.17, z + 0.06), "hood_blue", segments=8, rot=(-110, 0, 0), name="hood_tip"))
    rig.add("head", torus(0.13, 0.05, (0, 0, g["neck"] + 0.01), "hood_blue", name="cowl"))
    rig.add("head", sh.cone(0.03, 0.17, (0.14, 0.04, z + 0.14), "feather", segments=5, rot=(-10, 30, 0), name="feather"))
    # a short curved bow in the left hand, string to the front
    h = hand_at(g, 1)
    pts = []
    for i in range(7):
        t = -1 + i / 3
        pts.append(Vector((h.x + 0.04, h.y - 0.05 + 0.07 * (1 - t * t), h.z + 0.32 * t)))
    for a, b in zip(pts, pts[1:]):
        rig.add("arm_l", rod(a, b, 0.017, "shaft", segs=6, name="bow"))
    rig.add("arm_l", rod(pts[0], pts[-1], 0.004, "feather", segs=4, name="string"))
    return rig, dict(attack="shoot", height=1.0)


def lancer():
    rig = Rig()
    g = humanoid(rig, hip=0.27, shoulder=0.52, shoulder_x=0.19, leg_x=0.08)
    legs(rig, g, "steel_dark", "steel", r=0.066)
    rig.add("body", smooth_cyl(0.18, 0.31, (0, 0, g["hip"] - 0.05), "steel", r2=0.16, name="plate"))
    rig.add("body", torus(0.175, 0.022, (0, 0, g["hip"] + 0.0), "leather", name="belt"))
    rig.add("body", smooth_cyl(0.17, 0.06, (0, 0, g["hip"] - 0.08), "steel_dark", r2=0.18, name="skirt"))
    # blue cape down the back
    rig.add("body", sh.box((0.34, 0.035, 0.42), (0, 0.17, g["hip"] - 0.2), "tabard", bevel=0.015, rot=(-8, 0, 0), name="cape"))
    rig.add("body", torus(0.13, 0.04, (0, 0.03, g["neck"] - 0.02), "tabard", name="cape_collar"))
    arms(rig, g, "steel", cuff="steel_dark", hand="steel_dark", r=0.055)
    for s in (1, -1):
        rig.add("body", sphere(0.08, (s * (g["sx"] + 0.02), 0, g["shoulder"] + 0.01), "steel", scale=(1, 1, 0.7), name="pauldron"))
    z = g["head_z"]
    rig.add("head", sphere(0.2, (0, 0, z), "skin", name="head"))
    face(rig, g, cheeks=True)
    # bushy moustache
    for s in (1, -1):
        rig.add("head", sphere(0.045, (s * 0.045, -0.19, z - 0.07), "hair", scale=(1.3, 0.6, 0.6), segs=8, rings=5, name="tache"))
    # rounded helmet, cheek guards, visor pushed up
    rig.add("head", sphere(0.225, (0, 0.02, z + 0.03), "steel", scale=(1, 1, 1.05), name="helm"))
    rig.add("head", sh.box((0.34, 0.08, 0.09), (0, -0.15, z + 0.17), "steel_dark", bevel=0.03, rot=(-25, 0, 0), name="visor"))
    for s in (1, -1):
        rig.add("head", sh.box((0.05, 0.14, 0.2), (s * 0.19, -0.02, z - 0.12), "steel", bevel=0.02, name="cheekguard"))
    # very long lance with a blue pennant, right hand
    h = hand_at(g, -1)
    rig.add("arm_r", rod((h.x, h.y, 0.02), (h.x, h.y, 0.5), 0.02, "shaft", name="grip"))
    rig.add("arm_r", rod((h.x, h.y, 0.38), (h.x, h.y, 1.45), 0.065, "steel", r2=0.008, segs=10, name="lance"))
    rig.add("arm_r", sh.cone(0.08, 0.1, (h.x, h.y, 0.34), "steel_dark", segments=10, name="vamplate"))
    rig.add("arm_r", sh.prism([(0, 0), (0.22, -0.04), (0.16, -0.08), (0.22, -0.13), (0, -0.13)], 0.01,
                              (h.x, h.y, 1.3), "tabard", bevel=0.0, name="pennant"))
    return rig, dict(attack="thrust", height=1.45)


def cutpurse():
    rig = Rig()
    g = humanoid(rig, hip=0.22, shoulder=0.44, head_z=0.68, neck=0.48, arm=0.2, shoulder_x=0.15)
    legs(rig, g, "fox", "leather_dark", r=0.06)
    rig.add("body", smooth_cyl(0.15, 0.27, (0, 0, g["hip"] - 0.06), "fox", r2=0.12, name="cloak"))
    rig.add("body", torus(0.14, 0.03, (0, 0, g["hip"] + 0.03), "cloth_blue", name="sash"))
    rig.add("body", sh.box((0.08, 0.02, 0.14), (0.04, -0.15, g["hip"] - 0.1), "cloth_blue", bevel=0.01, rot=(0, 10, 0), name="sash_tail"))
    arms(rig, g, "fox", hand="skin")
    z = g["head_z"]
    rig.add("head", sphere(0.19, (0, 0, z), "skin", name="head"))
    face(rig, g, r=0.19, z=z, eye_r=0.034, spread=0.07, cheeks=False)
    # blue bandit mask across the eyes
    rig.add("head", sphere(0.19, (0, -0.005, z + 0.01), "cloth_blue", scale=(1.02, 1.0, 0.33), name="mask"))
    # brown hood with fox ears
    rig.add("head", sphere(0.215, (0, 0.035, z + 0.03), "fox", scale=(1.0, 1.0, 1.02), name="hood"))
    rig.add("head", torus(0.12, 0.05, (0, 0, g["neck"] + 0.01), "fox", name="cowl"))
    for s in (1, -1):
        rig.add("head", sh.cone(0.09, 0.2, (s * 0.12, 0.04, z + 0.13), "fox", segments=4, rot=(0, -s * 18, 45), name="ear"))
        rig.add("head", sh.cone(0.05, 0.13, (s * 0.115, 0.0, z + 0.15), "fox_light", segments=4, rot=(0, -s * 18, 45), name="ear_in"))
    # huge burlap loot sack over the left shoulder, coins on top, rope held in both hands
    rig.add("body", sphere(0.23, (0.06, 0.2, g["shoulder"] - 0.05), "sack", scale=(1.0, 0.9, 1.05), name="sack"))
    rig.add("body", torus(0.1, 0.025, (0.06, 0.2, g["shoulder"] + 0.15), "rope", name="sack_neck"))
    for (dx, dy, dz) in ((0, 0, 0.19), (0.05, 0.02, 0.2), (-0.04, -0.02, 0.21), (0.0, 0.05, 0.22)):
        rig.add("body", smooth_cyl(0.04, 0.012, (0.06 + dx, 0.2 + dy, g["shoulder"] + dz), "coin", rot=(25, 10, 0), name="coin"))
    rig.add("body", rod((0.06, 0.12, g["shoulder"] + 0.12), (0.0, -0.13, g["hip"] + 0.08), 0.018, "rope", name="sack_rope"))
    return rig, dict(attack="swipe", height=0.9, run=True)


def sapper():
    rig = Rig()
    g = humanoid(rig, hip=0.24, shoulder=0.48, head_z=0.7, neck=0.52, arm=0.3, shoulder_x=0.17)
    legs(rig, g, "leather", "boot", r=0.065)
    rig.add("body", smooth_cyl(0.165, 0.3, (0, 0, g["hip"] - 0.05), "leather", r2=0.14, name="vest"))
    rig.add("body", torus(0.16, 0.024, (0, 0, g["hip"] + 0.02), "cloth_blue", name="belt"))
    rig.add("body", sh.box((0.06, 0.02, 0.05), (0, -0.17, g["hip"] + 0.0), "brass", bevel=0.008, name="buckle"))
    rig.add("body", torus(0.11, 0.045, (0, -0.01, g["neck"] - 0.02), "cloth_blue", name="scarf"))
    arms(rig, g, "gambeson", cuff="leather", r=0.05)
    z = g["head_z"]
    rig.add("head", sphere(0.2, (0, 0, z), "skin", name="head"))
    face(rig, g, eye_r=0.0001, mouth=True)
    # brass goggles, leather helmet with a lit candle on top
    for s in (1, -1):
        rig.add("head", torus(0.045, 0.014, (s * 0.075, -0.18, z + 0.02), "brass", rot=(90, 0, 0), segs=12, name="goggle"))
        rig.add("head", smooth_cyl(0.04, 0.02, (s * 0.075, -0.17, z + 0.02), "eye", rot=(90, 0, 0), segs=10, name="lens"))
    rig.add("head", sphere(0.21, (0, 0.01, z + 0.05), "leather", scale=(1.02, 1.02, 0.85), name="helm"))
    rig.add("head", torus(0.2, 0.02, (0, 0.0, z + 0.06), "steel_dark", name="helm_band"))
    rig.add("head", smooth_cyl(0.03, 0.07, (0, -0.1, z + 0.17), "candle", segs=8, name="candle"))
    rig.add("head", sphere(0.022, (0, -0.1, z + 0.27), "glow_flame", scale=(1, 1, 1.6), segs=8, rings=5, name="flame"))
    # the barrel held overhead (on the body, between the raised hands)
    bz = 1.0
    rig.add("body", smooth_cyl(0.16, 0.4, (-0.2, 0.05, bz), "barrel", r2=0.16, rot=(0, 90, 0), segs=14, name="barrel"))
    rig.add("body", sphere(0.17, (0, 0.05, bz), "barrel", scale=(1.25, 1.0, 1.0), name="barrel_belly"))
    for x in (-0.12, 0.12):
        rig.add("body", torus(0.168, 0.016, (x, 0.05, bz), "steel_dark", rot=(0, 90, 0), name="hoop"))
    rig.add("body", rod((0.05, 0.05, bz + 0.15), (0.08, 0.05, bz + 0.24), 0.012, "rope", segs=5, name="fuse"))
    rig.add("body", sphere(0.03, (0.08, 0.05, bz + 0.25), "glow_spark", segs=8, rings=5, name="spark"))
    return rig, dict(attack="slam", height=1.1, run=True, arms_up=True)


def balloonist():
    rig = Rig()
    # the pilot stands in a half-barrel gondola; the root is the gondola's floor
    rig.joint("root", None, (0, 0, 0))
    rig.joint("body", "root", (0, 0, 0.2))
    rig.joint("head", "body", (0, 0, 0.42))
    rig.joint("arm_l", "body", (0.15, 0, 0.42))
    rig.joint("arm_r", "body", (-0.15, 0, 0.42))
    rig.joint("balloon", "root", (0, 0, 0.75))
    g = dict(hip=0.2, shoulder=0.42, head_z=0.6, arm=0.2, sx=0.15, lx=0.07, neck=0.44)
    # gondola: staves, two iron hoops, two sandbags
    rig.add("root", smooth_cyl(0.3, 0.34, (0, 0, 0.0), "barrel", r2=0.33, segs=16, name="gondola"))
    rig.add("root", smooth_cyl(0.27, 0.02, (0, 0, 0.32), "leather_dark", segs=16, name="gondola_in"))
    for zz, rr in ((0.06, 0.305), (0.27, 0.325)):
        rig.add("root", torus(rr, 0.018, (0, 0, zz), "steel_dark", segs=18, name="hoop"))
    for s in (1, -1):
        rig.add("root", sphere(0.07, (s * 0.31, -0.08, 0.14), "sandbag", scale=(0.8, 0.8, 1.15), segs=10, rings=6, name="sandbag"))
        rig.add("root", sh.cone(0.03, 0.06, (s * 0.31, -0.08, 0.2), "rope", segments=6, name="bag_tie"))
    # pilot
    rig.add("body", smooth_cyl(0.13, 0.24, (0, 0, 0.18), "leather", r2=0.12, name="torso"))
    rig.add("body", torus(0.1, 0.04, (0, -0.01, g["neck"] - 0.02), "cloth_blue", name="scarf"))
    arms(rig, g, "leather", hand="leather_dark")
    z = g["head_z"]
    rig.add("head", sphere(0.17, (0, 0, z), "skin", name="head"))
    face(rig, g, r=0.17, z=z, mouth=True, spread=0.065)
    rig.add("head", sphere(0.18, (0, 0.015, z + 0.03), "leather", scale=(1.02, 1.02, 0.95), name="cap"))
    for s in (1, -1):
        rig.add("head", sphere(0.05, (s * 0.16, 0.0, z - 0.06), "leather", scale=(0.6, 1, 1.2), segs=8, rings=5, name="flap"))
        rig.add("head", torus(0.04, 0.013, (s * 0.065, -0.12, z + 0.13), "brass", rot=(55, 0, 0), segs=12, name="goggle"))
        rig.add("head", smooth_cyl(0.035, 0.02, (s * 0.065, -0.11, z + 0.125), "steel_dark", rot=(55, 0, 0), segs=10, name="lens"))
    # clay fire-pot in the right hand with a spark
    h = hand_at(g, -1)
    rig.add("arm_r", sphere(0.07, (h.x, h.y - 0.03, h.z - 0.02), "clay", segs=10, rings=7, name="pot"))
    rig.add("arm_r", sphere(0.025, (h.x, h.y - 0.03, h.z + 0.07), "glow_spark", segs=6, rings=4, name="pot_spark"))
    # balloon: patchwork sphere (cream and blue patches), rope net, burner ring, four ropes
    bz = 1.55
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=16, v_segments=10, radius=0.72)
    for v in bm.verts:
        v.co.z *= 1.08
        if v.co.z < -0.3:
            v.co.x *= 0.85 + 0.15 * (v.co.z + 0.78) / 0.48
            v.co.y *= 0.85 + 0.15 * (v.co.z + 0.78) / 0.48
    bmesh.ops.translate(bm, vec=Vector((0, 0, bz)), verts=bm.verts)
    ball = sh._obj_from_bm(bm, "balloon", "patch_cream")
    ball.data.materials.append(sh.mat("patch_blue"))
    for p in ball.data.polygons:
        p.use_smooth = True
        c = p.center - Vector((0, 0, bz))
        a = math.atan2(c.y, c.x)
        band = int((c.z + 0.8) / 0.4)
        sector = int((a + math.pi) / (math.pi / 4))
        p.material_index = (band + sector) % 2
    rig.add("balloon", ball)
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        # meridian ropes of the net
        rig.add("balloon", torus(0.735, 0.012, (0, 0, bz), "rope", rot=(90, 0, math.degrees(a)), segs=20, csegs=4, name="net"))
    rig.add("balloon", torus(0.62, 0.014, (0, 0, bz + 0.38), "rope", segs=20, csegs=4, name="net_ring"))
    rig.add("balloon", torus(0.7, 0.014, (0, 0, bz - 0.2), "rope", segs=20, csegs=4, name="net_ring2"))
    rig.add("balloon", smooth_cyl(0.2, 0.06, (0, 0, bz - 0.86), "steel_dark", segs=12, name="mouth"))
    rig.add("root", smooth_cyl(0.07, 0.06, (0.12, 0.12, 0.32), "steel_dark", segs=8, name="brazier"))
    rig.add("root", sphere(0.05, (0.12, 0.12, 0.4), "glow_flame", scale=(1, 1, 1.3), segs=8, rings=5, name="brazier_fire"))
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        p0 = Vector((0.3 * math.cos(a), 0.3 * math.sin(a), 0.32))
        p1 = Vector((0.5 * math.cos(a), 0.5 * math.sin(a), bz - 0.45))
        rig.add("root", rod(p0, p1, 0.013, "rope", segs=5, name="rope"))
    return rig, dict(attack="throw", height=2.3, flyer=True)


def wizard():
    rig = Rig()
    g = humanoid(rig, hip=0.25, shoulder=0.5, head_z=0.73, neck=0.53, arm=0.23, shoulder_x=0.16)
    legs(rig, g, "leather", "boot", r=0.05)
    # long cream robe with rust trim down the front and at the hem, blue sash
    rig.add("root", smooth_cyl(0.2, 0.2, (0, 0, 0.03), "robe", r2=0.16, segs=16, name="robe_skirt"))
    rig.add("root", torus(0.195, 0.022, (0, 0, 0.045), "rust", segs=16, name="hem"))
    rig.add("body", smooth_cyl(0.16, 0.3, (0, 0, g["hip"] - 0.06), "robe", r2=0.13, name="robe"))
    rig.add("body", sh.box((0.07, 0.03, 0.33), (0, -0.15, g["hip"] - 0.08), "rust", bevel=0.012, name="trim"))
    rig.add("body", torus(0.152, 0.03, (0, 0, g["hip"] + 0.04), "cloth_blue", name="sash"))
    rig.add("body", sh.box((0.05, 0.03, 0.14), (0.03, -0.16, g["hip"] - 0.08), "cloth_blue", bevel=0.01, name="sash_tail"))
    # spellbook strapped on the back
    rig.add("body", sh.box((0.2, 0.07, 0.24), (0.0, 0.16, g["hip"] + 0.05), "book", bevel=0.02, rot=(0, 0, 8), name="book"))
    rig.add("body", sh.box((0.035, 0.08, 0.04), (0.0, 0.165, g["hip"] + 0.15), "steel", bevel=0.006, name="clasp"))
    arms(rig, g, "robe", cuff="cloth_blue")
    z = g["head_z"]
    rig.add("head", sphere(0.19, (0, 0, z), "skin", name="head"))
    face(rig, g, r=0.19, z=z, eye_r=0.022, mouth=True)
    for s in (1, -1):
        rig.add("head", torus(0.045, 0.01, (s * 0.075, -0.185, z + 0.01), "steel_dark", rot=(90, 0, 0), segs=12, csegs=4, name="spectacles"))
    # cream hood with rust lining, a soft point at the back
    rig.add("head", sphere(0.225, (0, 0.035, z + 0.03), "robe", scale=(1.0, 1.0, 1.08), name="hood"))
    rig.add("head", torus(0.2, 0.03, (0, -0.06, z), "rust", rot=(75, 0, 0), segs=16, name="hood_rim"))
    rig.add("head", sh.cone(0.13, 0.17, (0, 0.13, z + 0.14), "robe", segments=10, rot=(-60, 0, 0), name="hood_tip"))
    rig.add("head", torus(0.13, 0.05, (0, 0, g["neck"] + 0.01), "rust", name="cowl"))
    # crooked staff in the right hand, an iron lantern with a flame sprite hanging from its hook
    h = hand_at(g, -1)
    top = Vector((h.x - 0.02, h.y, 1.08))
    rig.add("arm_r", rod((h.x, h.y, 0.02), top, 0.022, "shaft", name="staff"))
    hook = Vector((top.x - 0.12, top.y, top.z + 0.03))
    rig.add("arm_r", rod(top, hook, 0.02, "shaft", name="crook"))
    lz = hook.z - 0.2
    rig.add("arm_r", rod(hook, (hook.x, hook.y, lz + 0.12), 0.006, "steel_dark", segs=4, name="chain"))
    rig.add("arm_r", sh.box((0.11, 0.11, 0.025), (hook.x, hook.y, lz), "steel_dark", bevel=0.008, name="lantern_base"))
    rig.add("arm_r", sh.pyramid(0.13, 0.13, 0.05, (hook.x, hook.y, lz + 0.12), "steel_dark", top=0.3, name="lantern_cap"))
    for dx in (-0.045, 0.045):
        for dy in (-0.045, 0.045):
            rig.add("arm_r", sh.box((0.014, 0.014, 0.1), (hook.x + dx, hook.y + dy, lz + 0.02), "steel_dark", bevel=0.0, name="lantern_bar"))
    rig.add("arm_r", sphere(0.04, (hook.x, hook.y, lz + 0.065), "glow_flame", scale=(1, 1, 1.25), segs=8, rings=6, name="sprite"))
    # a swirl of orange flame over the open left hand
    hl = hand_at(g, 1)
    rig.add("arm_l", sphere(0.055, (hl.x, hl.y - 0.03, hl.z - 0.06), "glow_flame", scale=(1, 1, 1.5), segs=8, rings=6, name="handflame"))
    rig.add("arm_l", sh.cone(0.04, 0.09, (hl.x, hl.y - 0.03, hl.z - 0.03 - 0.09), "glow_spark", segments=6, rot=(180, 0, 0), name="handflame_tip"))
    return rig, dict(attack="cast", height=1.15, left_palm=True)


BUILDERS = dict(spearman=spearman, bowman=bowman, lancer=lancer, cutpurse=cutpurse, sapper=sapper,
                balloonist=balloonist, wizard=wizard)


# ---------------------------------------------------------------- animation

def q(x=0.0, y=0.0, z=0.0):
    """Quaternion (glTF x, y, z, w) from Euler degrees about glTF axes, applied X then Y then Z."""
    e = Euler((math.radians(x), math.radians(y), math.radians(z)), "XYZ").to_quaternion()
    return [e.x, e.y, e.z, e.w]


def pose_fn(clip, opts):
    """f(phase 0..1) -> {node: {"r": (x, y, z) degrees, "t": (dx, dy, dz)}} in glTF axes.
    Character faces +Z; a negative X turn swings a limb forward; the right side is -X."""
    run = opts.get("run")
    up = opts.get("arms_up")
    flyer = opts.get("flyer")
    attack = opts["attack"]
    s = lambda p, k=1.0: math.sin(2 * math.pi * p * k)  # noqa: E731

    def base_arms(p):
        if up:
            return {"arm_l": (-168, 0, 8), "arm_r": (-168, 0, -8)}
        if opts.get("left_palm"):
            return {"arm_l": (-55, 0, 12), "arm_r": (-10, 0, -4)}
        return {"arm_l": (0, 0, 6), "arm_r": (0, 0, -6)}

    def f(p):
        out = {}
        ar = base_arms(p)
        r = {k: list(v) for k, v in ar.items()}
        t = {}
        if clip == "Idle":
            b = s(p)
            t["body"] = (0, 0.008 * b, 0)
            r["head"] = [2 * b, 4 * s(p, 0.5), 0]
            r["arm_l"][0] += 3 * b
            r["arm_r"][0] -= 3 * b
            if flyer:
                t["root"] = (0, 0.05 * b, 0)
                r["root"] = [0, 0, 2.5 * s(p + 0.25)]
                r["balloon"] = [0, 0, -1.5 * s(p + 0.25)]
        elif clip == "Walk":
            amp = 42 if run else 30
            b = s(p)
            if flyer:
                t["root"] = (0, 0.05 * s(p, 1), 0)
                r["root"] = [4, 0, 2 * s(p)]
                r["balloon"] = [-4, 0, -2 * s(p)]
            else:
                r["leg_l"] = [-amp * b, 0, 0]
                r["leg_r"] = [amp * b, 0, 0]
                t["body"] = (0, 0.02 * abs(s(p)) - 0.005, 0)
                t["root"] = (0, 0.012 * abs(s(p)), 0)
                r["body"] = [8 if run else 3, 0, 0]
                if not up:
                    r["arm_l"][0] += amp * 0.8 * b
                    r["arm_r"][0] -= amp * 0.8 * b
                r["head"] = [-4 if run else 0, 0, 0]
        elif clip == "Attack":
            # wind-up for the first 40%, strike at 55%, recover after
            w = min(1.0, p / 0.4)
            hit = math.exp(-((p - 0.55) / 0.09) ** 2)
            back = (1 - w) * 0 + w * (1 - hit) * (1 if p < 0.55 else max(0.0, 1 - (p - 0.55) / 0.45))
            if attack == "thrust":
                r["arm_r"] = [-20 * back - 75 * hit, 0, -6]
                r["body"] = [-6 * back + 12 * hit, -15 * back + 10 * hit, 0]
                r["leg_l"] = [-15 * hit, 0, 0]
                r["leg_r"] = [10 * hit, 0, 0]
            elif attack == "shoot":
                r["arm_l"] = [-88, 0, 4]
                r["arm_r"] = [-80 + 25 * back - 10 * hit, 0, 25 * back]
                r["body"] = [0, -20, 0]
                r["head"] = [0, 18, 0]
            elif attack == "swipe":
                r["arm_r"] = [-30 * back - 80 * hit, 0, -30 * back + 10 * hit]
                r["body"] = [10 * hit, 15 * back - 20 * hit, 0]
            elif attack == "slam":
                r["body"] = [-12 * back + 35 * hit, 0, 0]
                t["root"] = (0, 0.06 * back, 0)
                r["leg_l"] = [-20 * back, 0, 0]
                r["leg_r"] = [10 * back, 0, 0]
            elif attack == "throw":
                r["arm_r"] = [60 * back - 110 * hit, 0, -10]
                r["body"] = [15 * hit, -10 * back, 0]
                t["root"] = (0, 0.04 * s(p), 0)
            elif attack == "cast":
                r["arm_l"] = [-55 - 15 * back - 35 * hit, 0, 12 - 8 * hit]
                r["arm_r"] = [-10 - 25 * hit, 0, -4]
                r["body"] = [8 * hit, -10 * back, 0]
        elif clip == "Death":
            k = min(1.0, p / 0.75)
            e = k * k * (3 - 2 * k)
            if flyer:
                r["root"] = [-30 * e, 0, 25 * e]
                r["balloon"] = [20 * e, 0, -10 * e]
                t["balloon"] = (0, -0.5 * e, 0)
                r["arm_l"] = [-150 * e, 0, 20]
                r["arm_r"] = [-150 * e, 0, -20]
            else:
                r["root"] = [-88 * e, 0, 0]
                t["root"] = (0, 0.03 * math.sin(math.pi * k), -0.02 * e)
                r["arm_l"] = [r["arm_l"][0] * (1 - e) - 150 * e, 0, 30 * e]
                r["arm_r"] = [r["arm_r"][0] * (1 - e) - 150 * e, 0, -30 * e]
                r["leg_l"] = [-15 * e, 0, 0]
                r["leg_r"] = [10 * e, 0, 0]
                r["head"] = [-20 * e, 0, 0]
        for k, v in r.items():
            out.setdefault(k, {})["r"] = tuple(v)
        for k, v in t.items():
            out.setdefault(k, {})["t"] = tuple(v)
        return out

    return f


CLIP_LEN = {"Idle": 1.6, "Walk": 0.7, "Attack": 0.9, "Death": 0.9}
SAMPLES = {"Idle": 12, "Walk": 12, "Attack": 14, "Death": 10}


def add_animations(path, opts):
    raw = open(path, "rb").read()
    jl = struct.unpack_from("<I", raw, 12)[0]
    gl = json.loads(raw[20:20 + jl])
    bl = struct.unpack_from("<I", raw, 20 + jl)[0]
    out = bytearray(raw[28 + jl:28 + jl + bl])
    names = {n.get("name"): i for i, n in enumerate(gl["nodes"])}

    def add(floats, typ, mm=False):
        while len(out) % 4:
            out.append(0)
        data = struct.pack("<%df" % len(floats), *floats)
        gl["bufferViews"].append({"buffer": 0, "byteOffset": len(out), "byteLength": len(data)})
        out.extend(data)
        k = {"SCALAR": 1, "VEC3": 3, "VEC4": 4}[typ]
        acc = {"bufferView": len(gl["bufferViews"]) - 1, "componentType": 5126, "count": len(floats) // k, "type": typ}
        if mm:
            acc["min"] = [min(floats)]
            acc["max"] = [max(floats)]
        gl["accessors"].append(acc)
        return len(gl["accessors"]) - 1

    gl["animations"] = []
    joints = [n for n in ("root", "body", "head", "arm_l", "arm_r", "leg_l", "leg_r", "balloon") if n in names]
    for clip in CLIPS:
        f = pose_fn(clip, opts)
        n = SAMPLES[clip]
        dur = CLIP_LEN[clip]
        loop = clip != "Death"
        # loops end on their first pose; the one-shot ends held
        times = [dur * i / n for i in range(n + 1)]
        poses = [f((i / n) if loop else min(1.0, i / n)) for i in range(n + 1)]
        tin = add(times, "SCALAR", mm=True)
        samplers, channels = [], []
        for j in joints:
            node = gl["nodes"][names[j]]
            rest_t = node.get("translation", [0, 0, 0])
            rots, trs = [], []
            for pz in poses:
                d = pz.get(j, {})
                rots += q(*d.get("r", (0, 0, 0)))
                dt = d.get("t", (0, 0, 0))
                trs += [rest_t[0] + dt[0], rest_t[1] + dt[1], rest_t[2] + dt[2]]
            samplers.append({"input": tin, "output": add(rots, "VEC4"), "interpolation": "LINEAR"})
            channels.append({"sampler": len(samplers) - 1, "target": {"node": names[j], "path": "rotation"}})
            samplers.append({"input": tin, "output": add(trs, "VEC3"), "interpolation": "LINEAR"})
            channels.append({"sampler": len(samplers) - 1, "target": {"node": names[j], "path": "translation"}})
        gl["animations"].append({"name": clip, "samplers": samplers, "channels": channels})
    write_glb(path, gl, out)


def write_glb(path, gl, binb):
    sh.write_glb(path, gl, binb)


def export(name, opts, render=True):
    rig, _ = BUILDERS[name]()
    empties = rig.build()
    # the rest pose is the Idle clip's first frame, so a still render (and any frame
    # before a clip starts) shows the held pose: glTF axis (x, y, z) is Blender (x, -z, y)
    from mathutils import Quaternion
    for j, d in pose_fn("Idle", opts)(0.0).items():
        if j in empties and "r" in d:
            x, y, z, w = q(*d["r"])
            empties[j].rotation_mode = "QUATERNION"
            empties[j].rotation_quaternion = Quaternion((w, x, -z, y))
    bpy.context.view_layer.update()
    tmp_dir = os.path.join(sh.RENDER_DIR, ".tmp")
    os.makedirs(tmp_dir, exist_ok=True)
    tmp = os.path.join(tmp_dir, f"{name}.glb")
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.export_scene.gltf(filepath=tmp, export_format="GLB", use_selection=True,
                              export_apply=True, export_yup=True, export_texcoords=False,
                              export_normals=True, export_materials="EXPORT",
                              export_vertex_color="ACTIVE", export_all_vertex_colors=False,
                              export_extras=False, export_cameras=False, export_lights=False,
                              export_animations=False)
    sh.quantize_glb(tmp)
    sh.glow_glb(tmp)
    add_animations(tmp, opts)
    path = os.path.join(sh.GLB_DIR, f"{name}.glb")
    os.replace(tmp, path)
    tris = sum(sum(len(p.vertices) - 2 for p in o.data.polygons) for o in bpy.context.scene.objects if o.type == "MESH")
    print(f"STAT {name} tris={tris} bytes={os.path.getsize(path)} path={path}")
    if render:
        sh.render_scene(os.path.join(sh.RENDER_DIR, f"troop_{name}.png"), tile_size=1.4 if not opts.get("flyer") else 2.0,
                        ortho_scale=2.0 if not opts.get("flyer") else 3.0, look_at=(0, 0, 0.5 if not opts.get("flyer") else 1.1),
                        res=(600, 600))


def main():
    a = sh.args()
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    only = None
    for x in argv:
        if x.startswith("--only="):
            only = x.split("=", 1)[1].split(",")
    for name in TROOPS:
        if only and name not in only:
            continue
        sh.reset()
        _, opts = BUILDERS[name]()
        sh.reset()
        export(name, opts, a["render"])


main()
