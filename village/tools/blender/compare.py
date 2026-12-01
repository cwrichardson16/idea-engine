"""Side-by-side: the target's board (HUD trimmed) next to combined.png, at the same height.
blender -b -P tools/blender/compare.py"""
import os

import bpy
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
V = os.path.abspath(os.path.join(HERE, "..", ".."))
ref = bpy.data.images.load(os.path.join(V, "reference", "chosen-look.png"))
ours = bpy.data.images.load(os.path.join(V, "artifacts", "blender", "combined.png"))


def arr(img):
    w, h = img.size
    return np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)  # bottom-up rows


r = arr(ref)
H = r.shape[0]
x0, x1, y0, y1 = 190, 1250, 70, 720  # target crop, top-left origin (inside the HUD)
crop = r[H - y1:H - y0, x0:x1]
oh = ours.size[1]
scale = oh / crop.shape[0]
ys = (np.arange(oh) / scale).astype(int).clip(0, crop.shape[0] - 1)
xs = (np.arange(int(crop.shape[1] * scale)) / scale).astype(int).clip(0, crop.shape[1] - 1)
big = crop[ys][:, xs]
out = np.concatenate([big, np.ones((oh, 16, 4), np.float32), arr(ours)], axis=1)
img = bpy.data.images.new("cmp", out.shape[1], out.shape[0])
img.pixels = out.ravel()
img.filepath_raw = os.path.join(V, "artifacts", "blender", "compare.png")
img.file_format = "PNG"
img.save()
print("WROTE", img.filepath_raw)
