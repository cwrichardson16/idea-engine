#!/usr/bin/env python3
"""Pack Stonehaven's painted buildings, wall icons, and troop portraits into one WebP atlas.

Sources (read-only, under village/ via the village-2d symlinks):
  art/textures/paint_<pic>_<level>.png  — isometric building paintings
  assets/icons/b-<pic>-<level>.webp     — isometric icons where no painting exists (walls, traps, towers)
  assets/portraits/<troop>-1.webp       — troop and hero figures
"""
import json
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]  # repo root: web/tools -> web -> village-2d -> repo
ART = ROOT / "village" / "art" / "textures"
ICONS = ROOT / "village" / "assets" / "icons"
PORTS = ROOT / "village" / "assets" / "portraits"
OUT_DIR = Path(__file__).resolve().parents[1] / "public"
ATLAS_W = 2048

PICS_PAINT = [
    "keep", "mint", "farm", "treasury", "granary", "barracks", "muster",
    "lodge", "magetower", "trebuchet", "scholarshall", "chapel",
]
PICS_ICON = [
    "wall", "ballista", "watchtower", "skyguard", "powderkeg", "snare",
    "greatkeg", "skykeg", "dragonroost",
]
TROOPS = ["fighter", "archer", "brute", "looter", "sapper", "balloon", "wizard", "dragonknight"]


def unground(im: Image.Image) -> Image.Image:
    """Drop edge-connected pale lawn (the Roost's mint plate, level-1 pads).

    A pixel goes if it touches the border through other lawn pixels. Roofs and
    stone stay: they are darker or not this pale mint.
    """
    im = im.convert("RGBA")
    w, h = im.size
    px = im.load()

    def lawn(x: int, y: int) -> bool:
        r, g, b, a = px[x, y]
        if a < 16:
            return True
        if a < 90 and g > r and g > 100:
            return True
        # Pale lawn pads. A roof is a stronger green (much greener than its blue).
        return g > 118 and g + 6 >= r and g + 8 >= b and (g - b) < 42 and (g - r) < 90

    seen = bytearray(w * h)
    stack = []
    for x in range(w):
        stack.append((x, 0))
        stack.append((x, h - 1))
    for y in range(h):
        stack.append((0, y))
        stack.append((w - 1, y))
    while stack:
        x, y = stack.pop()
        if x < 0 or y < 0 or x >= w or y >= h:
            continue
        i = y * w + x
        if seen[i] or not lawn(x, y):
            continue
        seen[i] = 1
        r, g, b, a = px[x, y]
        if a:
            px[x, y] = (r, g, b, 0)
        stack.extend(((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)))
    return im


def trim(im: Image.Image) -> Image.Image:
    im = im.convert("RGBA")
    box = im.getbbox()
    return im.crop(box) if box else im


def fit(im: Image.Image, max_w: int, max_h: int) -> Image.Image:
    im = trim(im)
    s = min(max_w / im.width, max_h / im.height, 1.0)
    if s < 1:
        im = im.resize((max(1, int(im.width * s)), max(1, int(im.height * s))), Image.Resampling.LANCZOS)
    return im


def tree(variant: int) -> Image.Image:
    im = Image.new("RGBA", (72, 96), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.polygon([(33, 92), (40, 92), (38, 58), (35, 58)], fill=(122, 84, 52, 255))
    blobs = [
        (36, 48, 22, (74, 122, 58, 255)),
        (22, 40, 16, (58, 104, 48, 255)),
        (50, 38, 15, (96, 140, 64, 255)),
        (34, 28, 14, (168, 186, 92, 255)),
        (28, 52, 10, (46, 86, 40, 255)),
    ]
    if variant:
        blobs = [(x + 2, y + 4, r, c) for x, y, r, c in blobs]
    for x, y, r, c in blobs:
        d.ellipse((x - r, y - r, x + r, y + r), fill=c)
    return trim(im)


def collect() -> list[tuple[str, Image.Image]]:
    items: list[tuple[str, Image.Image]] = []
    for pic in PICS_PAINT:
        for path in sorted(ART.glob(f"paint_{pic}_*.png")):
            level = path.stem.rsplit("_", 1)[-1]
            items.append((f"b:{pic}:{level}", fit(unground(Image.open(path)), 168, 150)))
    for pic in PICS_ICON:
        for path in sorted(ICONS.glob(f"b-{pic}-*.webp")):
            level = path.stem.rsplit("-", 1)[-1]
            cap = 96 if pic == "wall" else 140
            items.append((f"b:{pic}:{level}", fit(unground(Image.open(path)), cap, cap)))
    for key in TROOPS:
        path = PORTS / f"{key}-1.webp"
        if path.exists():
            items.append((f"t:{key}", fit(Image.open(path), 72, 96)))
    items.append(("tree:0", tree(0)))
    items.append(("tree:1", tree(1)))
    return items


def pack(items: list[tuple[str, Image.Image]]) -> tuple[Image.Image, dict]:
    items = sorted(items, key=lambda it: -it[1].height)
    x = y = row_h = 0
    frames = {}
    placed: list[tuple[str, Image.Image, int, int]] = []
    for name, im in items:
        if x + im.width > ATLAS_W:
            y += row_h + 1
            x = 0
            row_h = 0
        placed.append((name, im, x, y))
        frames[name] = {"x": x, "y": y, "w": im.width, "h": im.height}
        x += im.width + 1
        row_h = max(row_h, im.height)
    atlas = Image.new("RGBA", (ATLAS_W, y + row_h + 1), (0, 0, 0, 0))
    for name, im, px, py in placed:
        atlas.paste(im, (px, py), im)
    return atlas, {"w": atlas.width, "h": atlas.height, "frames": frames}


def main() -> None:
    atlas, meta = pack(collect())
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    webp = OUT_DIR / "atlas.webp"
    atlas.save(webp, format="WEBP", quality=68, method=6)
    (OUT_DIR / "atlas.json").write_text(json.dumps(meta, separators=(",", ":")))
    print(f"{webp} {webp.stat().st_size} bytes  {atlas.size}  frames {len(meta['frames'])}")


if __name__ == "__main__":
    main()
