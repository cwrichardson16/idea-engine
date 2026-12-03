"""The panel, rendered from a stub `reviews` reply, screenshotted and checked against the owner-approved
mockup (harness/mockup-b1d: PANEL-SPEC.md's B1-d "after", the B1 Tidied look).

Needs Google Chrome and Pillow; skipped without them:

    <python with Pillow> -m unittest discover -s village/anki-addon/tests -p 'test_panel_shot.py' -v

Writes $PANEL_SHOT_OUT (default: a temp folder) /panel.png, /mockup.png and /side-by-side.png.

What is compared (the mockup draws a Friends column and "Gems"; the spec hides the leaderboard and the
game calls the currency Crowns, so the board can't match pixel for pixel):
  - the collapsed bar with its news line: same size, and nearly the same pixels;
  - the board: the same height within 12%, the same head row (crest, Level 7, streak pill, XP bar, wallet)
    nearly pixel for pixel, and the same colours overall (wood, paper, amber accent).
"""
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ADDON = os.path.dirname(HERE)
sys.path.insert(0, ADDON)
sys.path.insert(0, os.path.join(ADDON, "harness"))

try:
    from PIL import Image, ImageChops, ImageStat
except ImportError:
    Image = None

CHROME = next((p for p in ("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                           shutil.which("google-chrome") or "", shutil.which("chromium") or "") if p and os.path.exists(p)),
              None)
MOCKUP = os.path.join(ADDON, "harness", "mockup-b1d", "index.html")


def shoot(url, out, height):
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--allow-file-access-from-files",
                    "--force-device-scale-factor=1", "--virtual-time-budget=8000", f"--window-size=1012,{height}",
                    f"--screenshot={out}", url], check=True, capture_output=True, timeout=120)
    return Image.open(out).convert("RGB")


def wood_bands(im, x0=80, x1=930):
    """(top, bottom) row bands where most of the row (inside the deck screen) is painted wood."""
    w = im.crop((x0, 0, x1, im.height))
    px = w.load()
    rows = []
    for y in range(w.height):
        n = 0
        for x in range(0, w.width, 5):
            r, g, b = px[x, y]
            if 70 <= r <= 175 and 40 <= g <= 115 and 15 <= b <= 75 and r > g > b:
                n += 1
        rows.append(n / (w.width / 5))
    bands, start = [], None
    for y, f in enumerate(rows + [0]):
        if f > 0.03 and start is None:
            start = y
        elif f <= 0.03 and start is not None:
            if y - start > 40:
                bands.append((start, y))
            start = None
    return bands


def box(im, band):
    """The panel's box inside a band: the wood's left/right edges on its middle row."""
    y = (band[0] + band[1]) // 2
    px = im.load()
    xs = [x for x in range(im.width) if (lambda p: 70 <= p[0] <= 175 and 40 <= p[1] <= 115 and 15 <= p[2] <= 75
                                            and p[0] > p[1] > p[2])(px[x, y])]
    return (min(xs), band[0], max(xs) + 1, band[1])


def diff(a, b):
    """Mean absolute difference per channel (0-255) after scaling b to a's size."""
    b = b.resize(a.size)
    return sum(ImageStat.Stat(ImageChops.difference(a, b)).mean) / 3


def palette(im):
    """Share of wood, paper and amber pixels."""
    small = im.resize((im.width // 4, im.height // 4))
    wood = paper = amber = 0
    for r, g, b in small.getdata():
        if 70 <= r <= 175 and 40 <= g <= 115 and 15 <= b <= 75 and r > g > b:
            wood += 1
        elif r > 225 and 210 < g < 245 and 180 < b < 225:
            paper += 1
        elif r > 200 and 110 < g < 150 and b < 70:
            amber += 1
    n = small.width * small.height
    return wood / n, paper / n, amber / n


@unittest.skipIf(Image is None or CHROME is None, "needs Pillow and Google Chrome")
class Shot(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import preview

        cls.out = os.environ.get("PANEL_SHOT_OUT") or tempfile.mkdtemp(prefix="panel-shot-")
        os.makedirs(cls.out, exist_ok=True)
        page = os.path.join(cls.out, "panel.html")
        with open(page, "w") as f:
            f.write(preview.page("file://" + os.path.join(ADDON, "stonehaven", "web") + "/", time.time()))
        cls.ours = shoot("file://" + page, os.path.join(cls.out, "panel.png"), 2200)
        cls.mock = shoot("file://" + MOCKUP, os.path.join(cls.out, "mockup.png"), 2800)
        cls.ob, cls.mb = wood_bands(cls.ours), wood_bands(cls.mock)
        # ours: free bar, free board, Pro board; the mockup: before bar, before board, AFTER bar, AFTER board
        bar_o, bar_m = box(cls.ours, cls.ob[0]), box(cls.mock, cls.mb[2])
        brd_o, brd_m = box(cls.ours, cls.ob[1]), box(cls.mock, cls.mb[3])
        cls.crops = {"bar": (cls.ours.crop(bar_o), cls.mock.crop(bar_m)),
                     "board": (cls.ours.crop(brd_o), cls.mock.crop(brd_m))}
        # side by side, for a person to look at
        a, b = cls.crops["board"]
        c, d = cls.crops["bar"]
        w = a.width + b.width + 30
        sbs = Image.new("RGB", (w, c.height + 20 + max(a.height, b.height)), "white")
        sbs.paste(c, (0, 0))
        sbs.paste(d, (a.width + 30, 0))
        sbs.paste(a, (0, c.height + 20))
        sbs.paste(b, (a.width + 30, c.height + 20))
        sbs.save(os.path.join(cls.out, "side-by-side.png"))
        print(f"\npanel shots in {cls.out}", file=sys.stderr)

    def test_found_every_panel(self):
        self.assertEqual(len(self.ob), 3, self.ob)
        self.assertEqual(len(self.mb), 4, self.mb)

    def test_bar_matches_the_mockup(self):
        o, m = self.crops["bar"]
        self.assertLessEqual(abs(o.width - m.width), 4, (o.size, m.size))
        self.assertLessEqual(abs(o.height - m.height), 4, (o.size, m.size))
        d = diff(o, m)
        print(f"bar: ours {o.size}, mockup {m.size}, mean diff {d:.1f}", file=sys.stderr)
        self.assertLess(d, 9, "the collapsed bar drifted from the mockup")

    def test_board_matches_the_mockup(self):
        o, m = self.crops["board"]
        self.assertLessEqual(abs(o.width - m.width), 4, (o.size, m.size))
        self.assertLess(abs(o.height - m.height) / m.height, 0.12, (o.size, m.size))
        head = diff(o.crop((0, 0, o.width, 84)), m.crop((0, 0, m.width, 84)))
        po, pm = palette(o), palette(m)
        print(f"board: ours {o.size}, mockup {m.size}, head diff {head:.1f}, palette ours {po} mockup {pm}",
              file=sys.stderr)
        self.assertLess(head, 9, "the board's head row drifted from the mockup")
        for i, name in enumerate(("wood", "paper", "amber")):
            self.assertLess(abs(po[i] - pm[i]), 0.08, (name, po, pm))


if __name__ == "__main__":
    unittest.main()
