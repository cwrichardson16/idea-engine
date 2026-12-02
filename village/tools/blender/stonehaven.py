"""Shared helpers for the Stonehaven building generators (Blender 5.x, run headless).

Every building script does:
    import stonehaven as sh
    sh.reset()
    ... sh.box(...), sh.cyl(...), sh.cone(...) ...
    sh.finish("keep", args)      # joins, exports art/custom/<name>.glb, renders a preview

Style rules (from village/reference/chosen-look.png):
- chunky shapes, every hard edge bevelled (2 segments) with hardened normals so big faces
  read flat and edges read soft, like a painted toy;
- one flat colour per material (no textures), palette below;
- warm sun from the front-left, bright pale-blue sky fill, soft shadows, low contrast.
"""
import math
import os
import random
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

# light direction: where the sun comes FROM (world space, z up). Camera sits at +x,-y.
SUN_FROM = (-0.45, -1.0, 1.25)

LIGHT = {"sun": 1.8, "sky": "#e6e6e4", "sky_strength": 0.88}

HERE = os.path.dirname(os.path.abspath(__file__))
VILLAGE = os.path.abspath(os.path.join(HERE, "..", ".."))
GLB_DIR = os.path.join(VILLAGE, "art", "custom")
RENDER_DIR = os.path.join(VILLAGE, "artifacts", "blender")

# Base colours (sRGB hex). Tuned so that the lit render matches samples of the target.
PALETTE = {
    # warm sand-cream stone like the target (#e6d5b8 lit, #d8c3a0 shade), light grey block shading
    "stone": "#ead9bb",       # cut stone
    "stone_dark": "#d8c3a0",  # alternate blocks, plinths
    "stone_cool": "#c2b29a",  # door recesses, shadowed trims, paving
    "roof": "#f29a6a",        # warm orange terracotta
    "roof_dark": "#dc7a50",   # alternate tile courses, ridges, trim bands
    "wood": "#cf8247",        # warm orange-brown beams
    "wood_dark": "#9c5a33",   # doors, dark frames
    "soil": "#a8693d",
    "wheat": "#f3cf55",
    "field_wheat": "#f0c44a",  # the Farm's wheat (review: #f0c44a)
    "field_frame": "#c9a26a",  # the Farm's board frame
    "wall_top": "#cbbd9f",     # the darker line along a wall's cap
    "wheat_tip": "#fbe27a",
    "wheat_dark": "#e9b93e",
    "gold": "#f8cf45",
    "gold_dark": "#e2ad2e",
    "silver": "#e4e6e8",
    "teal": "#7fd0c0",
    "grass": "#97cfb6",
    "grass_dark": "#86c393",
    "earth": "#7a5f55",
    "window": "#4f4640",
    "mortar": "#cdb995",      # wall cores between blocks
    "plaster": "#f6ead3",     # timber-frame infill
    "leaf": "#93c98c",
    "leaf_dark": "#7fb87e",
    "trunk": "#a0674a",
    "rock": "#c9c4c9",
    "rock_dark": "#b3adb6",
    "roof_blue": "#7fb6dc",
    "banner": "#e0563f",
    "banner_blue": "#5f95d8",
    "fire": "#f7a541",
    "flame": "#fde27a",
    "iron": "#6f7278",
    "sand": "#e9cf98",
    "thatch": "#f6cc5a",
    "awning_y": "#f9d65e",
    "awning_b": "#79b4e2",
    "dirt": "#d2a86c",
}


def srgb_to_linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def hex_rgba(h):
    h = h.lstrip("#")
    return tuple(srgb_to_linear(int(h[i:i + 2], 16) / 255) for i in (0, 2, 4)) + (1.0,)


def args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    out = {"render": True, "seed": 7}
    for a in argv:
        if a == "--no-render":
            out["render"] = False
        elif a.startswith("--seed="):
            out["seed"] = int(a.split("=")[1])
    random.seed(out["seed"])
    return out


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    random.seed(7)


_mats = {}


def mat(name):
    """Flat colour multiplied by the vertex colour "Col" (which carries block tints and the
    baked ground occlusion), exactly what the game does with glTF COLOR_0 x baseColorFactor."""
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.use_backface_culling = True
    nt = m.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    base = hex_rgba(PALETTE[name])
    ca = nt.nodes.new("ShaderNodeVertexColor")
    ca.layer_name = "Col"
    mix = nt.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MULTIPLY"
    mix.inputs["Factor"].default_value = 1.0
    mix.inputs["A"].default_value = base
    nt.links.new(ca.outputs["Color"], mix.inputs["B"])
    nt.links.new(mix.outputs["Result"], bsdf.inputs["Base Color"])
    bsdf.inputs["Base Color"].default_value = base
    bsdf.inputs["Roughness"].default_value = 0.9
    # leave Specular IOR Level and IOR at their defaults: changing either makes the exporter
    # write KHR_materials_specular / KHR_materials_ior, which the exact2 bake refuses
    if name in ("gold", "gold_dark", "silver", "teal"):
        bsdf.inputs["Roughness"].default_value = 0.5
    m.diffuse_color = base
    return m


def tint(ob, rgb):
    """Per-object vertex-colour multiplier (r, g, b), baked into COLOR_0 at finish()."""
    ob["tint"] = tuple(rgb)
    return ob


def noao(ob):
    ob["noao"] = 1
    return ob


# ---------------------------------------------------------------- primitives

def _obj_from_bm(bm, name, material):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    if material:
        ob.data.materials.append(mat(material))
    return ob


def _bevel(ob, width, segments=2, angle=40):
    if width <= 0:
        for p in ob.data.polygons:
            p.use_smooth = False
        return ob
    for p in ob.data.polygons:
        p.use_smooth = True
    m = ob.modifiers.new("bevel", "BEVEL")
    m.width = width
    m.segments = segments
    m.limit_method = "ANGLE"
    m.angle_limit = math.radians(angle)
    m.harden_normals = True
    m.miter_outer = "MITER_ARC"
    return ob


def place(ob, loc=(0, 0, 0), rot=(0, 0, 0), scale=None):
    ob.location = loc
    ob.rotation_euler = [math.radians(r) for r in rot]
    if scale:
        ob.scale = scale
    return ob


SOFT_BELOW = 0.0  # >0 makes small boxes smooth-shaded (cheaper, but they read as blobs)


def box(size, loc=(0, 0, 0), material="stone", bevel=0.04, rot=(0, 0, 0), segments=None, name="box"):
    """Box sitting on its base: loc is the centre of the bottom face."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=Vector(size), verts=bm.verts)
    bmesh.ops.translate(bm, vec=Vector((0, 0, size[2] / 2)), verts=bm.verts)
    ob = _obj_from_bm(bm, name, material)
    if segments is None:
        segments = 1 if max(size) < 0.6 else 2
    _bevel(ob, min(bevel, min(size) * 0.45), segments)
    if max(size) < SOFT_BELOW and bevel > 0:
        # small pieces (merlons, posts): plain smooth normals share every vertex (4x fewer
        # verts than hardened) and read as soft, hand-made lumps
        for m in ob.modifiers:
            m.harden_normals = False
    return place(ob, loc, rot)


def cyl(radius, depth, loc=(0, 0, 0), material="stone", segments=12, bevel=0.03, rot=(0, 0, 0),
        radius2=None, name="cyl", bsegs=2, harden=True):
    """Cylinder / truncated cone sitting on its base."""
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segments,
                          radius1=radius, radius2=radius if radius2 is None else radius2, depth=depth)
    bmesh.ops.translate(bm, vec=Vector((0, 0, depth / 2)), verts=bm.verts)
    ob = _obj_from_bm(bm, name, material)
    _bevel(ob, min(bevel, depth * 0.45), bsegs, angle=50)
    if not harden:
        for p in ob.data.polygons:
            p.use_smooth = True
        for m in ob.modifiers:
            m.harden_normals = False
    return place(ob, loc, rot)


def cone(radius, height, loc=(0, 0, 0), material="roof", segments=12, bevel=0.0, rot=(0, 0, 0), name="cone"):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=True, segments=segments,
                          radius1=radius, radius2=0.0, depth=height)
    bmesh.ops.translate(bm, vec=Vector((0, 0, height / 2)), verts=bm.verts)
    ob = _obj_from_bm(bm, name, material)
    _bevel(ob, bevel, 2, angle=50)
    return place(ob, loc, rot)


def pyramid(w, d, h, loc=(0, 0, 0), material="roof", top=0.0, bevel=0.03, rot=(0, 0, 0), name="pyr"):
    """Square frustum (hip roof). top = fraction of base kept at the top (0 = point)."""
    bm = bmesh.new()
    hw, hd = w / 2, d / 2
    tw, td = hw * top, hd * top
    b = [bm.verts.new(v) for v in ((-hw, -hd, 0), (hw, -hd, 0), (hw, hd, 0), (-hw, hd, 0))]
    if top > 0:
        t = [bm.verts.new(v) for v in ((-tw, -td, h), (tw, -td, h), (tw, td, h), (-tw, td, h))]
        for i in range(4):
            bm.faces.new((b[i], b[(i + 1) % 4], t[(i + 1) % 4], t[i]))
        bm.faces.new(t)
    else:
        apex = bm.verts.new((0, 0, h))
        for i in range(4):
            bm.faces.new((b[i], b[(i + 1) % 4], apex))
    bm.faces.new(list(reversed(b)))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = _obj_from_bm(bm, name, material)
    _bevel(ob, bevel, 2, angle=20)
    return place(ob, loc, rot)


def gable(w, d, h, loc=(0, 0, 0), material="roof", overhang=0.08, thick=0.08, bevel=0.03, rot=(0, 0, 0)):
    """Two-slab gable roof, ridge along X. w along ridge, d across, h rise."""
    obs = []
    half = d / 2 + overhang
    slope = math.hypot(half, h)
    ang = math.degrees(math.atan2(h, half))
    for s in (-1, 1):
        ob = box((w + 2 * overhang, slope + 0.02, thick), material=material, bevel=bevel)
        ob.rotation_euler = (math.radians(ang * s), 0, 0)
        ob.location = (0, -s * half / 2, h / 2 - thick * 0.2)
        obs.append(ob)
    grp = join(obs, "gable")
    return place(grp, loc, rot)


def prism(poly, depth, loc=(0, 0, 0), material="stone", bevel=0.02, rot=(0, 0, 0), name="prism", segments=1):
    """Extrude a 2D outline (list of (x, z) points, CCW seen from -y) by depth along +y.
    The front face sits at y=0, so it faces the camera-side -y before rotation."""
    bm = bmesh.new()
    front = [bm.verts.new((x, 0, z)) for x, z in poly]
    back = [bm.verts.new((x, depth, z)) for x, z in poly]
    n = len(poly)
    bm.faces.new(front)
    bm.faces.new(list(reversed(back)))
    for i in range(n):
        bm.faces.new((front[(i + 1) % n], front[i], back[i], back[(i + 1) % n]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = _obj_from_bm(bm, name, material)
    _bevel(ob, bevel, segments, angle=60)
    return place(ob, loc, rot)


def arch_outline(w, h, segs=8):
    """Tombstone outline: w wide, h tall, semicircular top."""
    r = w / 2
    pts = [(-r, 0), (r, 0)]
    for i in range(segs + 1):
        a = math.pi * i / segs
        pts.append((r * math.cos(a), h - r + r * math.sin(a)))
    return pts


def apply_all(ob):
    bpy.context.view_layer.objects.active = ob
    for m in list(ob.modifiers):
        with bpy.context.temp_override(object=ob, active_object=ob):
            bpy.ops.object.modifier_apply(modifier=m.name)
    return ob


def join(obs, name):
    for ob in obs:
        apply_all(ob)
    bpy.ops.object.select_all(action="DESELECT")
    for ob in obs:
        ob.select_set(True)
    bpy.context.view_layer.objects.active = obs[0]
    with bpy.context.temp_override(active_object=obs[0], selected_editable_objects=obs, selected_objects=obs):
        bpy.ops.object.join()
    obs[0].name = name
    # bake the transform so callers can place the group freely
    me = obs[0].data
    me.transform(obs[0].matrix_world)
    obs[0].matrix_world = Matrix.Identity(4)
    return obs[0]


def crenellate_line(x0, y0, x1, y1, z, mw=0.16, mh=0.16, gap=0.11, depth=0.16, material="stone", bevel=0.035):
    """Row of merlons from (x0,y0) to (x1,y1) at height z."""
    L = math.hypot(x1 - x0, y1 - y0)
    n = max(1, int((L + gap) // (mw + gap)))
    span = n * mw + (n - 1) * gap
    ang = math.degrees(math.atan2(y1 - y0, x1 - x0))
    out = []
    for i in range(n):
        t = (-span / 2 + mw / 2 + i * (mw + gap)) / L + 0.5
        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
        jitter = random.uniform(-0.012, 0.012)
        out.append(box((mw, depth, mh + jitter), (x, y, z), material, bevel, rot=(0, 0, ang)))
    return out


# ---------------------------------------------------------------- stone blocks, blobs

# block tints: mostly cream, some cooler grey, a few warm; the target's walls read as
# cut blocks with grey shading, never as clean plaster
BLOCK_TINTS = [((1.0, 1.0, 1.0), 6), ((0.97, 0.96, 0.95), 3), ((0.93, 0.92, 0.92), 3),
               ((1.02, 1.0, 0.96), 2), ((0.88, 0.875, 0.87), 1)]


def _pick_tint(tints=None):
    tints = tints or BLOCK_TINTS
    tot = sum(w for _, w in tints)
    r = random.uniform(0, tot)
    for t, w in tints:
        r -= w
        if r <= 0:
            return t
    return tints[0][0]


def blocks(origin, u, width, height, normal, row_h=0.15, bw=(0.2, 0.34), gap=0.016, depth=0.02,
           material="stone", holes=(), tints=None, name="blocks", v=(0, 0, 1), density=1.0):
    """Skin a wall face with slightly proud, chamfered stone blocks in running bond.
    origin: bottom-left corner on the face (world), u: unit vector along the face, normal: outward.
    holes: (u0, u1, v0, v1) rectangles left bare (windows, doors). One object, smooth-shaded
    pillowy blocks with per-block colour tints written straight to COLOR_0."""
    O, U, N, V = Vector(origin), Vector(u).normalized(), Vector(normal).normalized(), Vector(v).normalized()
    bm = bmesh.new()
    col = bm.loops.layers.color.new("Col")
    flip = U.cross(V).dot(N) < 0
    rows = max(1, int(round(height / row_h)))
    rh = height / rows
    for r in range(rows):
        y0, y1 = r * rh, (r + 1) * rh
        x = -random.uniform(0.3, 0.7) * bw[0] if r % 2 else 0.0
        while x < width - 1e-4:
            w = random.uniform(*bw)
            x0, x1 = max(0.0, x), min(width, x + w)
            if width - x1 < bw[0] * 0.45:
                x1 = width
            x = x1
            cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
            if any(h[0] - 0.01 < cx < h[1] + 0.01 and h[2] - 0.01 < cy < h[3] + 0.01 for h in holes):
                continue
            if x1 - x0 < 0.05:
                continue
            # sparse faces keep their corner blocks (quoins), like the reference sheets
            if density < 1.0 and x0 > 1e-4 and x1 < width - 1e-4 and random.random() > density:
                continue
            g = gap / 2
            c = min(depth * 0.9, (x1 - x0) * 0.2, rh * 0.25)
            dd = depth * random.uniform(0.7, 1.15)
            outer = [(x0 + g, y0 + g), (x1 - g, y0 + g), (x1 - g, y1 - g), (x0 + g, y1 - g)]
            inner = [(x0 + g + c, y0 + g + c), (x1 - g - c, y0 + g + c), (x1 - g - c, y1 - g - c), (x0 + g + c, y1 - g - c)]
            vo = [bm.verts.new(O + U * a + V * b + N * 0.002) for a, b in outer]
            vi = [bm.verts.new(O + U * a + V * b + N * dd) for a, b in inner]
            quads = [vi] + [[vo[i], vo[(i + 1) % 4], vi[(i + 1) % 4], vi[i]] for i in range(4)]
            faces = [bm.faces.new(list(reversed(q)) if flip else q) for q in quads]
            t = _pick_tint(tints)
            for f in faces:
                for lp in f.loops:
                    lp[col] = (*t, 1.0)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(mat(material))
    for p in me.polygons:
        p.use_smooth = True
    return ob


def wall_blocks(cx, cy, length, height, thick, z0=0.0, rot=0, faces=(-1, 1), holes=(), **kw):
    """Blocks on the long faces of a wall box centred at (cx, cy) along x (rot 0) or y (rot 90).
    faces: -1 = the -y (or -x) side, 1 = the +y (or +x) side."""
    out = []
    r = math.radians(rot)
    U = Vector((math.cos(r), math.sin(r), 0))
    Nb = Vector((-math.sin(r), math.cos(r), 0))
    for s in faces:
        N = Nb * s
        # origin: left end as seen from outside (u runs left->right when facing the wall)
        u = U if s < 0 else -U
        o = Vector((cx, cy, z0)) + N * (thick / 2) - u * (length / 2)
        out.append(blocks(o, u, length, height, N, holes=holes, **kw))
    return out


def skin_box(cx, cy, z0, w, d, h, faces=("-y", "+x"), holes=None, inset=0.0, **kw):
    """Stone blocks on the camera-facing sides of an axis-aligned box (centre cx, cy, base z0).
    holes: {face: [(u0, u1, v0, v1)]} in face coords (u from the face's left as seen from outside)."""
    holes = holes or {}
    out = []
    for f in faces:
        if f == "-y":
            o, u, n, L = (cx - w / 2 + inset, cy - d / 2, z0), (1, 0, 0), (0, -1, 0), w - 2 * inset
        elif f == "+y":
            o, u, n, L = (cx + w / 2 - inset, cy + d / 2, z0), (-1, 0, 0), (0, 1, 0), w - 2 * inset
        elif f == "+x":
            o, u, n, L = (cx + w / 2, cy - d / 2 + inset, z0), (0, 1, 0), (1, 0, 0), d - 2 * inset
        else:
            o, u, n, L = (cx - w / 2, cy + d / 2 - inset, z0), (0, -1, 0), (-1, 0, 0), d - 2 * inset
        out.append(blocks(o, u, L, h, n, holes=holes.get(f, ()), **kw))
    return out


def blob(radius, loc=(0, 0, 0), material="leaf", subdiv=1, squash=(1, 1, 1), jitter=0.12, name="blob", flat=True):
    """Faceted low-poly blob (trees, rocks, bushes): jittered icosphere, flat shaded."""
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=subdiv, radius=radius)
    for v in bm.verts:
        v.co *= 1 + random.uniform(-jitter, jitter)
        v.co.x *= squash[0]
        v.co.y *= squash[1]
        v.co.z *= squash[2]
    ob = _obj_from_bm(bm, name, material)
    for p in ob.data.polygons:
        p.use_smooth = not flat
    return place(ob, loc)


# ---------------------------------------------------------------- export / render

def stats(ob):
    tris = sum(len(p.vertices) - 2 for p in ob.data.polygons)
    return tris


# The game camera is fixed: it sits at +x, -y (Blender axes; glTF +x, +z), 40 deg down, 45 deg
# round, a 30 deg lens. Faces pointing well away from it are never drawn, so buildings drop
# them (about 40% of the triangles). Never yaw a culled building in the game; props that are
# spun at random (trees, rocks) export with cull_back=False.
TO_CAMERA = Vector((0.707, -0.707, 0.84)).normalized()

# baked ground occlusion: vertex colour fades from AO_LOW at z=0 to white at AO_H (model units)
AO_LOW = (0.8, 0.77, 0.74)
AO_H = 0.55


def _smooth(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def paint(ob, ao_h=None):
    """Write COLOR_0 ("Col"): existing colours (or the object's tint) x ground occlusion."""
    me = ob.data
    ao_h = ao_h or AO_H
    attr = me.color_attributes.get("Col")
    fresh = attr is None
    if fresh:
        attr = me.color_attributes.new("Col", "BYTE_COLOR", "CORNER")
    t = ob.get("tint", (1.0, 1.0, 1.0))
    mw = ob.matrix_world
    zs = [(mw @ v.co).z for v in me.vertices]
    noao = ob.get("noao", 0)
    for li, loop in enumerate(me.loops):
        c = (1.0, 1.0, 1.0) if fresh else tuple(attr.data[li].color[:3])
        k = 1.0 if noao else _smooth(zs[loop.vertex_index] / ao_h)
        out = [min(1.0, c[i] * t[i] * (AO_LOW[i] + (1 - AO_LOW[i]) * k)) for i in range(3)]
        attr.data[li].color = (*out, 1.0)
    me.color_attributes.active_color = attr
    me.color_attributes.render_color_index = me.color_attributes.find("Col")


# Coplanar overlapping faces (a trim band flush with the side of a core box, an arch frame or banner
# flush with a wall) z-fight in the game: patches flicker as the camera moves. finish() separates them.
ZSEP = 0.01      # tile units the smaller piece is lifted off the plane it shared
ZPLANE = 0.003   # tile units: faces closer than this to the same plane count as coplanar


def _overlap2d(A, B):
    """True if two planar polygons (2D point lists) overlap with positive area (touching edges don't)."""
    def pip(x, y, poly):
        ins = False
        for (xi, yi), (xj, yj) in zip(poly, poly[1:] + poly[:1]):
            if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi) + xi:
                ins = not ins
        return ins

    def shrink(poly, k=0.98):
        cx = sum(p[0] for p in poly) / len(poly)
        cy = sum(p[1] for p in poly) / len(poly)
        return [(cx + (x - cx) * k, cy + (y - cy) * k) for x, y in poly]

    def cross(p, q, r):
        return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])

    a, b = shrink(A), shrink(B)
    if any(pip(x, y, B) for x, y in a) or any(pip(x, y, A) for x, y in b):
        return True
    ca = (sum(p[0] for p in A) / len(A), sum(p[1] for p in A) / len(A))
    cb = (sum(p[0] for p in B) / len(B), sum(p[1] for p in B) / len(B))
    if pip(*ca, B) or pip(*cb, A):
        return True
    for p, q in zip(a, a[1:] + a[:1]):
        for r, s in zip(b, b[1:] + b[:1]):
            if cross(r, s, p) * cross(r, s, q) < 0 and cross(p, q, r) * cross(p, q, s) < 0:
                return True
    return False


def _coplanar_pairs(obs, scale, cull_down, cull_back):
    """[((obj, face), (obj, face), normal, gap)] for every pair of faces that share a plane (in
    exported tile units) and overlap. Faces finish() culls are ignored. gap = plane_a - plane_b."""
    from collections import defaultdict
    faces = []
    for oi, o in enumerate(obs):
        mw, m3 = o.matrix_world, o.matrix_world.to_3x3()
        me = o.data
        for p in me.polygons:
            n = (m3 @ p.normal).normalized()
            if cull_down and (n.z < -0.6 or (cull_back and n.dot(TO_CAMERA) < -0.3)):
                continue
            if p.area * scale * scale < 1e-7:
                continue
            vs = [(mw @ me.vertices[v].co) * scale for v in p.vertices]
            faces.append(((oi, p.index), n, n.dot(vs[0]), vs, p.area))
    buckets = defaultdict(list)
    for i, f in enumerate(faces):
        n = f[1]
        buckets[(round(n.x, 2), round(n.y, 2), round(n.z, 2), int(f[2] // ZPLANE))].append(i)
    out = []
    for (nx, ny, nz, k), idx in buckets.items():
        nxt = buckets.get((nx, ny, nz, k + 1), [])
        cand = [(i, j) for a, i in enumerate(idx) for j in idx[a + 1:]] + [(i, j) for i in idx for j in nxt]
        for i, j in cand:
            fi, fj = faces[i], faces[j]
            if fi[1].dot(fj[1]) < 0.999 or abs(fi[2] - fj[2]) > ZPLANE:
                continue
            ax = max(range(3), key=lambda c: abs(fi[1][c]))
            u, v = [c for c in range(3) if c != ax]
            if _overlap2d([(p[u], p[v]) for p in fi[3]], [(p[u], p[v]) for p in fj[3]]):
                out.append((fi[0], fj[0], fi[1], fi[2] - fj[2], fi[4], fj[4]))
    return out


def _islands(me):
    """poly index -> island id, and island id -> vertex indices (connected pieces of one mesh)."""
    parent = list(range(len(me.vertices)))

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    for p in me.polygons:
        vs = p.vertices
        r0 = find(vs[0])
        for v in vs[1:]:
            r = find(v)
            if r != r0:
                parent[r] = r0
    verts = {}
    for v in range(len(me.vertices)):
        verts.setdefault(find(v), []).append(v)
    return {p.index: find(p.vertices[0]) for p in me.polygons}, verts


def separate_coplanar(obs, scale=1.0, cull_down=True, cull_back=True, rounds=10):
    """Remove z-fighting: wherever two faces share a plane and overlap, move the piece that owns the
    face of the smaller object (bounding-box volume: the trim, frame, banner or block, not the wall it
    sits on) ZSEP tile units out along that face's normal. A piece is one connected mesh island (a
    single stone block, a box), moved rigidly, so nothing warps and nothing else shifts. A piece flush
    on two opposite sides (double-sided models) grows ZSEP on each side instead. Repeats until clean.
    Returns the number of overlapping pairs left (0 expected)."""
    bpy.context.view_layer.update()  # matrix_world is stale until the scene is evaluated
    vols = [o.dimensions.x * o.dimensions.y * o.dimensions.z for o in obs]
    isl = {}
    for _ in range(rounds):
        pairs = _coplanar_pairs(obs, scale, cull_down, cull_back)
        if not pairs:
            return 0
        moves = {}  # (obj, island) -> {normal key: (amount in model units, world normal)}
        for fa, fb, n, gap, area_a, area_b in pairs:
            ka = (vols[fa[0]], area_a, fa)
            kb = (vols[fb[0]], area_b, fb)
            mover, sign = (fa, 1.0) if ka <= kb else (fb, -1.0)
            amount = (ZSEP - sign * gap) / scale  # lands ZSEP in front of the other face
            oi = mover[0]
            if oi not in isl:
                isl[oi] = _islands(obs[oi].data)
            key = (round(n.x, 2) + 0.0, round(n.y, 2) + 0.0, round(n.z, 2) + 0.0)
            per = moves.setdefault((oi, isl[oi][0][mover[1]]), {})
            if amount > per.get(key, (0, None))[0]:
                per[key] = (amount, n.copy())
        for (oi, root), per in moves.items():
            o = obs[oi]
            mw = o.matrix_world
            inv = mw.inverted()
            vids = isl[oi][1][root]
            pts = [mw @ o.data.vertices[v].co for v in vids]
            ctr = sum(pts, Vector((0, 0, 0))) / len(pts)
            off = Vector((0, 0, 0))
            S = Matrix.Identity(3)
            done = set()
            for key, (amount, n) in per.items():
                if key in done:
                    continue
                opp = (-key[0] + 0.0, -key[1] + 0.0, -key[2] + 0.0)
                if opp in per:
                    done |= {key, opp}
                    ext = max(p.dot(n) for p in pts) - min(p.dot(n) for p in pts)
                    if ext > 1e-6:
                        k = 2 * max(amount, per[opp][0]) / ext
                        S = S @ (Matrix.Identity(3) + k * Matrix([[n[r] * n[c] for c in range(3)] for r in range(3)]))
                else:
                    done.add(key)
                    off += n * amount
            for v, p in zip(vids, pts):
                o.data.vertices[v].co = inv @ (ctr + S @ (p - ctr) + off)
        for o in obs:
            o.data.update()
    return len(_coplanar_pairs(obs, scale, cull_down, cull_back))


def _drop_degenerate(ob):
    """Delete zero-area faces (bevel leftovers): they draw nothing but sit on other faces' planes."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    dead = [f for f in bm.faces if f.calc_area() < 1e-9]
    if dead:
        bmesh.ops.delete(bm, geom=dead, context="FACES_ONLY")
        bm.to_mesh(ob.data)
    bm.free()
    return len(dead)


def finish(name, a, probes=None, scale=1.0, footprint=None, ao_h=None, render_kw=None, cull_down=True, cull_back=True):
    """Bake vertex colours, join every mesh into one object, scale to tile units, export
    art/custom/<name>.glb and optionally render a preview on a footprint-sized tile."""
    obs = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    for o in obs:
        apply_all(o)
        paint(o, ao_h)
    if os.environ.get("SH_DEBUG"):
        agg = {}
        for o in obs:
            k = (o.name.split(".")[0], o.data.materials[0].name if o.data.materials else "-")
            agg[k] = agg.get(k, 0) + len(o.data.loops)
        for k, v in sorted(agg.items(), key=lambda kv: -kv[1])[:12]:
            print("DEBUG loops", k, v)
    left = separate_coplanar(obs, scale, cull_down, cull_back)
    if left:
        print(f"WARN {name}: {left} coplanar overlapping face pairs left (z-fighting)")
    ob = join(obs, name)
    degen = _drop_degenerate(ob)
    if cull_down:
        # the game camera always looks down: faces pointing down are never seen
        import bmesh as _bm
        bm = _bm.new()
        bm.from_mesh(ob.data)
        dead = [f for f in bm.faces if f.normal.z < -0.6 or (cull_back and f.normal.dot(TO_CAMERA) < -0.3)]
        _bm.ops.delete(bm, geom=dead, context="FACES")
        bm.to_mesh(ob.data)
        bm.free()
    if scale != 1.0:
        ob.data.transform(Matrix.Scale(scale, 4))
    os.makedirs(GLB_DIR, exist_ok=True)
    path = os.path.join(GLB_DIR, f"{name}.glb")
    # written outside art/ (same disk) so the bake never sees the temp file
    tmp_dir = os.path.join(RENDER_DIR, ".tmp")
    os.makedirs(tmp_dir, exist_ok=True)
    tmp = os.path.join(tmp_dir, f"{name}.glb")
    bpy.ops.object.select_all(action="DESELECT")
    ob.select_set(True)
    bpy.ops.export_scene.gltf(filepath=tmp, export_format="GLB", use_selection=True,
                              export_apply=True, export_yup=True, export_texcoords=False,
                              export_normals=True, export_materials="EXPORT",
                              export_vertex_color="ACTIVE", export_all_vertex_colors=False,
                              export_extras=False, export_cameras=False, export_lights=False)
    quantize_glb(tmp)
    glow_glb(tmp)
    # atomic swap, so a concurrent bake never reads a half-written file
    os.replace(tmp, path)
    size = os.path.getsize(path)
    ext = max(max(abs(v.co.x), abs(v.co.y)) for v in ob.data.vertices)
    print(f"STAT {name} tris={stats(ob)} bytes={size} half_extent={ext:.3f} coplanar_left={left} "
          f"degenerate_dropped={degen} path={path}")
    if a.get("render", True):
        fp = footprint or 2.6
        kw = dict(tile_size=fp + 0.3)
        kw.update(render_kw or {})
        render_scene(os.path.join(RENDER_DIR, f"{name}.png"), focus=ob, probes=probes, **kw)
    return ob


BAKE_EXTENSIONS = {"KHR_materials_clearcoat", "KHR_materials_emissive_strength", "KHR_materials_sheen",
                   "KHR_materials_unlit", "KHR_texture_transform", "EXT_meshopt_compression",
                   "KHR_mesh_quantization"}


def quantize_glb(path):
    """Rewrite a Blender glb with KHR_mesh_quantization (positions int16 + node transform,
    normals int8, colours uint8). The exact2 bake accepts it; files shrink to ~45%."""
    import json
    import struct
    import numpy as np
    raw = open(path, "rb").read()
    jl = struct.unpack_from("<I", raw, 12)[0]
    gl = json.loads(raw[20:20 + jl])
    bl = struct.unpack_from("<I", raw, 20 + jl)[0]
    binb = raw[28 + jl:28 + jl + bl]
    CT = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
    NC = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}

    def read(ai):
        acc = gl["accessors"][ai]
        bv = gl["bufferViews"][acc["bufferView"]]
        dt = np.dtype(CT[acc["componentType"]])
        n, k = acc["count"], NC[acc["type"]]
        off = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
        stride = bv.get("byteStride", dt.itemsize * k)
        a = np.ndarray((n, k), dtype=dt, buffer=binb, offset=off, strides=(stride, dt.itemsize)).copy()
        if acc.get("normalized"):
            a = a.astype(np.float32) / float(np.iinfo(dt).max)
        return a.astype(np.float32) if dt != np.float32 and not acc["type"] == "SCALAR" else a

    out = bytearray()
    views, accs = [], []

    def add(arr, ctype, typ, normalized=False, target=None, stride=None, mm=False):
        while len(out) % 4:
            out.append(0)
        data = arr.tobytes()
        bv = {"buffer": 0, "byteOffset": len(out), "byteLength": len(data)}
        if stride:
            bv["byteStride"] = stride
        if target:
            bv["target"] = target
        out.extend(data)
        views.append(bv)
        acc = {"bufferView": len(views) - 1, "componentType": ctype, "count": int(arr.shape[0]), "type": typ}
        if normalized:
            acc["normalized"] = True
        if mm:
            k = NC[typ]
            v = arr.reshape(arr.shape[0], -1)[:, :k]
            acc["min"] = [int(x) for x in v.min(0)]
            acc["max"] = [int(x) for x in v.max(0)]
        accs.append(acc)
        return len(accs) - 1

    # one uniform dequantisation per mesh (applied on every node that uses the mesh)
    mesh_xf = {}
    for mi, mesh in enumerate(gl["meshes"]):
        pos = np.concatenate([read(p["attributes"]["POSITION"]) for p in mesh["primitives"]])
        lo, hi = pos.min(0), pos.max(0)
        centre = (lo + hi) / 2
        half = float(max((hi - lo).max() / 2, 1e-6))
        mesh_xf[mi] = (centre, half)
        for prim in mesh["primitives"]:
            at = prim["attributes"]
            new = {}
            p = read(at["POSITION"])
            q = np.round((p - centre) / half * 32767).clip(-32767, 32767).astype(np.int16)
            q4 = np.zeros((len(q), 4), np.int16)
            q4[:, :3] = q
            new["POSITION"] = add(q4, 5122, "VEC3", True, 34962, stride=8, mm=True)
            if "NORMAL" in at:
                nrm = read(at["NORMAL"])
                n8 = np.zeros((len(nrm), 4), np.int8)
                n8[:, :3] = np.round(nrm * 127).clip(-127, 127).astype(np.int8)
                new["NORMAL"] = add(n8, 5120, "VEC3", True, 34962, stride=4)
            if "COLOR_0" in at:
                c = read(at["COLOR_0"])
                if c.shape[1] == 3:
                    c = np.concatenate([c, np.ones((len(c), 1), np.float32)], 1)
                c8 = np.round(c * 255).clip(0, 255).astype(np.uint8)
                new["COLOR_0"] = add(c8, 5121, "VEC4", True, 34962)
            prim["attributes"] = new
            if "indices" in prim:
                idx = read(prim["indices"]).ravel()
                if idx.max() < 65535:
                    prim["indices"] = add(idx.astype(np.uint16).reshape(-1, 1), 5123, "SCALAR", target=34963)
                else:
                    prim["indices"] = add(idx.astype(np.uint32).reshape(-1, 1), 5125, "SCALAR", target=34963)
    for node in gl.get("nodes", []):
        if "mesh" in node:
            assert "matrix" not in node and "rotation" not in node and "scale" not in node, node
            centre, half = mesh_xf[node["mesh"]]
            t = node.get("translation", [0, 0, 0])
            node["translation"] = [float(centre[i] + t[i]) for i in range(3)]
            node["scale"] = [half, half, half]
    gl["accessors"], gl["bufferViews"] = accs, views
    while len(out) % 4:
        out.append(0)
    gl["buffers"] = [{"byteLength": len(out)}]
    for k in ("extensionsUsed", "extensionsRequired"):
        gl[k] = sorted(set(gl.get(k, [])) | {"KHR_mesh_quantization"})
    # the exact2 bake (game/bake/src/import.rs) refuses any other extension by name
    bad = set(gl["extensionsUsed"]) - BAKE_EXTENSIONS
    if bad:
        raise SystemExit(f"{path}: extensions the bake refuses: {sorted(bad)}")
    js = json.dumps(gl, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    total = 12 + 8 + len(js) + 8 + len(out)
    with open(path, "wb") as f:
        f.write(struct.pack("<III", 0x46546C67, 2, total))
        f.write(struct.pack("<II", len(js), 0x4E4F534A) + js)
        f.write(struct.pack("<II", len(out), 0x004E4942) + bytes(out))


def tile(size=2.6, height=0.18):
    """Sage-green rounded ground tile with an earth side, for renders only."""
    t = box((size, size, height), (0, 0, -height), "grass", bevel=0.06, name="tile")
    e = box((size - 0.06, size - 0.06, 0.5), (0, 0, -height - 0.45), "earth", bevel=0.06, name="tile_earth")
    return [t, e]


def render_scene(path, focus=None, ortho_scale=None, res=(1000, 1000), ground=None, look_at=None,
                 probes=None, tile_size=2.6):
    scn = bpy.context.scene
    if ground is None:
        ground = tile(tile_size)
    else:
        ground = ground()
    for o in bpy.context.scene.objects:
        if o.type == "MESH" and o.data.color_attributes.get("Col") is None:
            apply_all(o)
            noao(o)
            paint(o)
    dz = focus.dimensions.z if focus is not None else 1.0
    diag = tile_size * math.sqrt(2)
    if ortho_scale is None:
        ortho_scale = max(diag, diag * 0.56 + dz * 0.83 + 0.4) * 1.08
    if look_at is None:
        # centre of the projected box: from tile bottom-front corner to object top
        look_at = (0, 0, dz * 0.42 - 0.25)
    # camera: yaw 45 deg, pitch ~34 deg above horizon (the target's board edges run at ~29 deg)
    cam_data = bpy.data.cameras.new("cam")
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = ortho_scale or 4.0
    cam = bpy.data.objects.new("cam", cam_data)
    scn.collection.objects.link(cam)
    elev = math.radians(34)
    yaw = math.radians(45)
    dist = 30
    target = Vector(look_at)
    cam.location = target + Vector((math.sin(yaw) * math.cos(elev) * -1 * -1, -math.cos(yaw) * math.cos(elev), math.sin(elev))) * dist
    d = target - cam.location
    cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
    scn.camera = cam

    # warm key sun from the front-left, soft
    sun_d = bpy.data.lights.new("sun", "SUN")
    sun_d.energy = LIGHT['sun']
    sun_d.color = (1.0, 0.95, 0.87)
    sun_d.angle = math.radians(22)
    sun = bpy.data.objects.new("sun", sun_d)
    scn.collection.objects.link(sun)
    game = os.environ.get("SH_GAMELIGHT")
    # SH_GAMELIGHT=1 previews the game's current lights (logic/src/look.rs): key sun at glTF
    # (-30, 34, -6), i.e. behind the camera-facing walls, plus a cool fill from glTF (24, 14, 10)
    sun_from = Vector((-30, 6, 34) if game else SUN_FROM).normalized()
    sun.rotation_euler = (-sun_from).to_track_quat("-Z", "Y").to_euler()
    if game:
        fd = bpy.data.lights.new("fill", "SUN")
        fd.energy = LIGHT['sun'] * 0.17
        fd.color = (0.85, 0.88, 1.0)
        fill = bpy.data.objects.new("fill", fd)
        scn.collection.objects.link(fill)
        fill.rotation_euler = (-Vector((24, -10, 14)).normalized()).to_track_quat("-Z", "Y").to_euler()

    world = bpy.data.worlds.new("w")
    world.use_nodes = True
    bg = world.node_tree.nodes["Background"]
    bg.inputs["Color"].default_value = hex_rgba("#b8cde6" if os.environ.get("SH_GAMELIGHT") else LIGHT['sky'])
    bg.inputs["Strength"].default_value = LIGHT['sky_strength']
    # the camera sees a pale blue sky; the lighting uses the neutral fill above
    nt = world.node_tree
    sky = nt.nodes.new("ShaderNodeBackground")
    sky.inputs["Color"].default_value = hex_rgba("#bcd9f0")
    lp = nt.nodes.new("ShaderNodeLightPath")
    mix = nt.nodes.new("ShaderNodeMixShader")
    out = nt.nodes["World Output"]
    nt.links.new(lp.outputs["Is Camera Ray"], mix.inputs[0])
    nt.links.new(bg.outputs[0], mix.inputs[1])
    nt.links.new(sky.outputs[0], mix.inputs[2])
    nt.links.new(mix.outputs[0], out.inputs["Surface"])
    scn.world = world

    scn.render.engine = "BLENDER_EEVEE"
    try:
        ee = scn.eevee
        ee.use_shadows = True
        ee.use_raytracing = True
        ee.ray_tracing_options.trace_max_roughness = 0.5
        ee.fast_gi_method = "GLOBAL_ILLUMINATION"
        ee.taa_render_samples = 32
    except Exception as e:  # older/newer api names
        print("eevee opt", e)
    scn.view_settings.view_transform = "Standard"
    scn.view_settings.look = "None"
    scn.view_settings.exposure = 0.0
    scn.render.resolution_x, scn.render.resolution_y = res
    scn.render.film_transparent = False
    scn.render.filepath = path
    os.makedirs(os.path.dirname(path), exist_ok=True)
    bpy.ops.render.render(write_still=True)
    print(f"RENDER {path}")
    if probes:
        probe(path, cam, probes)
    return ground


def probe(path, cam, probes):
    """Print the rendered colour at world points: list of (label, (x,y,z), target_hex)."""
    from bpy_extras.object_utils import world_to_camera_view
    scn = bpy.context.scene
    img = bpy.data.images.load(path)
    w, h = img.size
    px = img.pixels[:]
    for pr in probes:
        label, pt, want = pr[:3]
        matname = pr[3] if len(pr) > 3 else None
        co = world_to_camera_view(scn, cam, Vector(pt))
        cx, cy = int(co.x * w), int(co.y * h)
        acc = []
        for dx in range(-3, 4):
            for dy in range(-3, 4):
                i = ((cy + dy) * w + (cx + dx)) * 4
                acc.append(px[i:i + 3])
        acc.sort(key=lambda c: sum(c))
        med = acc[len(acc) // 2]
        got = '#%02x%02x%02x' % tuple(int(round(v * 255)) for v in med)
        sug = ""
        if matname:
            wl = hex_rgba(want)
            base = hex_rgba(PALETTE[matname])
            out = []
            for c in range(3):
                g = srgb_to_linear(med[c]) or 1e-4
                v = min(1.0, base[c] * wl[c] / g)
                v = v * 12.92 if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055
                out.append(int(round(max(0, min(1, v)) * 255)))
            sug = f" -> {matname} base {'#%02x%02x%02x' % tuple(out)} (now {PALETTE[matname]})"
        print(f"PROBE {label:16s} got {got} want {want}{sug}")


# ---------------------------------------------------------------- glow (troops.py, pack.py)

# Glowing materials: (r, g, b) emissive factor and its strength, by material name. The glb is
# post-processed (glow_glb): emissiveFactor and KHR_materials_emissive_strength are what the
# exact2 bake takes.
GLOW = {
    "glow_flame": (1.0, 0.55, 0.12, 3.0),
    "glow_spark": (1.0, 0.92, 0.5, 3.0),
    "glow_violet": (0.75, 0.4, 1.0, 2.5),
    "glow_teal": (0.3, 1.0, 0.85, 2.5),
    "glow_warm": (1.0, 0.78, 0.4, 2.0),
}
PALETTE.update({
    "glow_flame": "#ffb347",
    "glow_spark": "#fff2a8",
    "glow_violet": "#c48cff",
    "glow_teal": "#5ef0dc",
    "glow_warm": "#ffd27a",
})


def read_glb(path):
    import json
    import struct
    raw = open(path, "rb").read()
    jl = struct.unpack_from("<I", raw, 12)[0]
    gl = json.loads(raw[20:20 + jl])
    bl = struct.unpack_from("<I", raw, 20 + jl)[0]
    return gl, bytearray(raw[28 + jl:28 + jl + bl])


def write_glb(path, gl, binb):
    import json
    import struct
    while len(binb) % 4:
        binb.append(0)
    gl["buffers"] = [{"byteLength": len(binb)}]
    js = json.dumps(gl, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    total = 12 + 8 + len(js) + 8 + len(binb)
    with open(path, "wb") as f:
        f.write(struct.pack("<III", 0x46546C67, 2, total))
        f.write(struct.pack("<II", len(js), 0x4E4F534A) + js)
        f.write(struct.pack("<II", len(binb), 0x004E4942) + bytes(binb))


def glow_glb(path):
    """Give every GLOW material in a written glb its emission."""
    gl, binb = read_glb(path)
    for m in gl.get("materials", []):
        if m.get("name") in GLOW:
            r, g, b, k = GLOW[m["name"]]
            m["emissiveFactor"] = [r, g, b]
            m.setdefault("extensions", {})["KHR_materials_emissive_strength"] = {"emissiveStrength": k}
            gl["extensionsUsed"] = sorted(set(gl.get("extensionsUsed", [])) | {"KHR_materials_emissive_strength"})
    write_glb(path, gl, binb)
