"""Tile preview renders into one sheet. blender -b -P montage.py -- out.png cols a.png b.png ..."""
import sys

import bpy
import numpy as np

argv = sys.argv[sys.argv.index("--") + 1:]
out, cols, files = argv[0], int(argv[1]), argv[2:]
imgs = []
for f in files:
    im = bpy.data.images.load(f)
    w, h = im.size
    a = np.array(im.pixels[:], dtype=np.float32).reshape(h, w, 4)
    k = max(1, w // 400)
    imgs.append(a[::k, ::k])
th = max(i.shape[0] for i in imgs)
tw = max(i.shape[1] for i in imgs)
rows = (len(imgs) + cols - 1) // cols
sheet = np.ones((rows * th, cols * tw, 4), np.float32)
for n, a in enumerate(imgs):
    r, c = divmod(n, cols)
    y0 = (rows - 1 - r) * th
    sheet[y0:y0 + a.shape[0], c * tw:c * tw + a.shape[1]] = a
o = bpy.data.images.new("m", sheet.shape[1], sheet.shape[0])
o.pixels = sheet.ravel()
o.filepath_raw = out
o.file_format = "PNG"
o.save()
