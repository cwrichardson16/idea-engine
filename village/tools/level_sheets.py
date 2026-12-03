# Level contact sheets: crops each `dev levels <kind>` screenshot (1440x812,
# game zoom) to the showcase rows, enlarges it and adds a title.
# Usage: uv run --with pillow tools/level_sheets.py <raw dir> <out dir> <keys,...> <tops,...>
# (raw/<key>.png from `agent web ... 'post world "dev levels <key>"' "screenshot raw/<key>.png"`).
import os
import sys

from PIL import Image, ImageDraw, ImageFont

NAMES = {"townhall": "Keep", "goldmine": "Mint", "collector": "Farm", "goldstorage": "Treasury",
         "elixirstorage": "Granary", "barracks": "Barracks", "armycamp": "Muster Ground",
         "cannon": "Ballista", "archertower": "Watchtower", "wall": "Wall", "trebuchet": "Trebuchet",
         "powderkeg": "Powder Keg", "snare": "Snare", "greatkeg": "Great Keg",
         "scholarshall": "Scholar's Hall", "skyguard": "Skyguard", "magetower": "Mage Tower",
         "chapel": "Chapel", "skykeg": "Sky Keg"}

raw, out = sys.argv[1], sys.argv[2]
tops = dict(zip(sys.argv[3].split(","), map(int, sys.argv[4].split(","))))
os.makedirs(out, exist_ok=True)
font = ImageFont.truetype("/System/Library/Fonts/Supplemental/Arial Bold.ttf", 26)
small = ImageFont.truetype("/System/Library/Fonts/Supplemental/Arial.ttf", 17)
for key, top in tops.items():
    im = Image.open(f"{raw}/{key}.png").convert("RGB")
    px = im.load()
    xs, ys = [], []
    for y in range(150, 660, 2):
        for x in range(330, 1180, 2):
            r, g, b = px[x, y]
            grass = g > r + 12 and g > b + 8
            water = b > r + 30 and b > g - 5
            if not grass and not water:
                xs.append(x)
                ys.append(y)
    xs.sort()
    ys.sort()
    k = len(xs) // 300
    x0, x1, y0, y1 = xs[k] - 30, xs[-1 - k] + 30, ys[k] - 40, ys[-1 - k] + 30
    crop = im.crop((x0, y0, x1, y1))
    s = 1300 / crop.width
    crop = crop.resize((1300, int(crop.height * s)), Image.LANCZOS)
    sheet = Image.new("RGB", (1300, crop.height + 70), (30, 36, 48))
    sheet.paste(crop, (0, 70))
    d = ImageDraw.Draw(sheet)
    d.text((16, 10), f"{NAMES[key]}: levels 1 to {top} (enlarged {s:.1f}x from the game's zoom)", font=font, fill=(255, 255, 255))
    d.text((16, 42), "Level 1 is the one nearest the castle; levels rise along each row, then the next row nearer you. "
           "The castle behind is a Keep 8, not part of the set.", font=small, fill=(200, 210, 225))
    sheet.save(f"{out}/{key}.png")
    print(key, (x0, y0, x1, y1), f"x{s:.1f}")
