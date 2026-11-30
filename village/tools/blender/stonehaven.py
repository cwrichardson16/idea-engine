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

LIGHT = {"sun": 1.5, "sky": "#e6e6e4", "sky_strength": 1.0}

HERE = os.path.dirname(os.path.abspath(__file__))
VILLAGE = os.path.abspath(os.path.join(HERE, "..", ".."))
GLB_DIR = os.path.join(VILLAGE, "art", "custom")
RENDER_DIR = os.path.join(VILLAGE, "artifacts", "blender")

# Base colours (sRGB hex). Tuned so that the lit render matches samples of the target.
PALETTE = {
    "stone": "#e8dccb",       # cream plaster / cut stone
    "stone_dark": "#d6c8b2",  # alternate blocks, plinths
    "stone_cool": "#b9b4ab",  # door recesses, shadowed trims
    "roof": "#e0a387",        # warm orange-terracotta
    "roof_dark": "#d98d70",   # roof ridges / trims
    "wood": "#d7a96e",        # beams, frames
    "wood_dark": "#a8835f",   # soil-side frames, doors
    "soil": "#b98a5e",
    "wheat": "#fcdf7a",
    "wheat_tip": "#fbe796",
    "wheat_dark": "#efc865",
    "gold": "#f6d568",
    "gold_dark": "#e3bf5c",
    "silver": "#e6e6e2",
    "teal": "#8fd0c4",
    "grass": "#97cfb6",
    "grass_dark": "#86c393",
    "earth": "#7a5f55",
    "window": "#5f6670",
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
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = hex_rgba(PALETTE[name])
    bsdf.inputs["Roughness"].default_value = 0.85
    if name in ("gold", "gold_dark", "silver"):
        bsdf.inputs["Roughness"].default_value = 0.45
        bsdf.inputs["Metallic"].default_value = 0.0
    m.diffuse_color = hex_rgba(PALETTE[name])
    return m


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


# ---------------------------------------------------------------- export / render

def stats(ob):
    tris = sum(len(p.vertices) - 2 for p in ob.data.polygons)
    return tris


def finish(name, a, probes=None):
    """Join every mesh in the scene into one object, export glb, optionally render."""
    obs = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    ob = join(obs, name)
    # remove unused material slots that duplicate
    os.makedirs(GLB_DIR, exist_ok=True)
    path = os.path.join(GLB_DIR, f"{name}.glb")
    bpy.ops.object.select_all(action="DESELECT")
    ob.select_set(True)
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", use_selection=True,
                              export_apply=True, export_yup=True, export_texcoords=False,
                              export_normals=True, export_materials="EXPORT",
                              export_extras=False, export_cameras=False, export_lights=False)
    size = os.path.getsize(path)
    print(f"STAT {name} tris={stats(ob)} bytes={size} path={path}")
    if a.get("render", True):
        render_scene(os.path.join(RENDER_DIR, f"{name}.png"), focus=ob, probes=probes)
    return ob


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
    sun_from = Vector(SUN_FROM).normalized()
    sun.rotation_euler = (-sun_from).to_track_quat("-Z", "Y").to_euler()

    world = bpy.data.worlds.new("w")
    world.use_nodes = True
    bg = world.node_tree.nodes["Background"]
    bg.inputs["Color"].default_value = hex_rgba(LIGHT['sky'])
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
