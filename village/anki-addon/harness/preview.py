#!/usr/bin/env python3
"""Render the home-screen panel from a stub `reviews` reply into a page shaped like the mockup
(village/artifacts/panel-final-180, B1-d "after"): an Anki deck screen stand-in with the bar (collapsed,
the default) and the board (expanded), for a free player and a Pro player.

    python3 village/anki-addon/harness/preview.py <out.html>
    then screenshot it (tests/test_panel_shot.py does, with headless Chrome).

The stub reply uses the mockup's own numbers (Level 7, 150 / 350 XP, 90 of 90 minutes, 250 cards, a
12-day streak, 12,345 Gold, 8,200 Grain, 25 Crowns, 410 Knowledge, 2 builders free, Dragon Knight 3,
five news items), so the two can be compared side by side. No network, no Anki.
"""
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from stonehaven import panel  # noqa: E402
from stonehaven.revfilter import anki_day  # noqa: E402


def stub_reply(now_s, minutes=90, pro=False):
    day = anki_day(int(now_s * 1000), int(time.localtime(now_s).tm_gmtoff // 60), 4)
    return {
        "ok": True,
        "today": {"day": day, "credited_min": minutes, "ramp_min": 180 if pro else 90, "knowledge": 90,
                  "credited_reviews": 250, "cards": 250, "chests": [t for t in (10, 30, 60, 90) if t <= minutes],
                  "card_chests": [100], "streak": 12},
        "player": {"name": "Harness Hamlet", "level": 7, "xp": 1200, "xp_into": 150, "xp_need": 350,
                   "dragon_knight_level": 3},
        "wallet": {"gold": 12345, "grain": 8200, "crowns": 25, "knowledge_total": 410, "lore": 60},
        "builders": 2, "builders_free": 2, "builder_free": True,
        "streak": {"days": 12, "week": [True] * 7},
        "news": [{"kind": "raided", "gold": 9400, "grain": 0}, {"kind": "shield", "hours": 14},
                 {"kind": "chests", "n": 2}, {"kind": "upgrade", "k": 6, "name": "Barracks", "left_min": 120},
                 {"kind": "army", "left_min": 0}],
    }


def view_of(reply, now_s):
    cache = panel.cache_from_reply(reply, None, int(time.localtime(now_s).tm_gmtoff // 60), 4, now_s)
    return panel.view({"device_key": "k", "panel": cache}, now_s)


DECKS = """<div class="decks"><table>
<tr><th>Deck</th><th>New</th><th>Learn</th><th>Due</th></tr>
<tr><td>Spanish · Core 2k</td><td class="n c-new">20</td><td class="n c-lrn">6</td><td class="n c-due">84</td></tr>
<tr><td>Anatomy · Upper Limb</td><td class="n c-new">15</td><td class="n z">0</td><td class="n c-due">122</td></tr>
<tr><td>Pharmacology</td><td class="n z">0</td><td class="n c-lrn">4</td><td class="n c-due">57</td></tr>
</table></div>"""
PAGE_CSS = """body{margin:0;background:#f7f7f5;font-family:-apple-system,"Segoe UI",Helvetica,Arial,sans-serif}
.page{width:980px;margin:0 auto;padding:24px 16px 40px}
.state{font-size:12px;font-weight:600;letter-spacing:.1em;text-transform:uppercase;color:#6b6b6b;margin:18px auto 8px;width:900px}
.anki{width:900px;margin:0 auto;background:#ececec;border:1px solid #d2d2d2;border-radius:10px;padding:0 24px 20px;color:#222}
.anki-top{display:flex;justify-content:center;gap:26px;padding:10px 0 12px;font-size:14px;font-weight:500;color:#444}
.anki-top span:first-child{color:#000;font-weight:600}
.decks{background:#f8f8f8;border:1px solid #dcdcdc;border-radius:8px;padding:8px 16px 10px;margin-top:14px}
.decks table{width:100%;border-collapse:collapse;font-size:14px}
.decks th{font-weight:500;color:#888;text-align:right;padding:4px 8px 6px;font-size:13px}
.decks th:first-child{text-align:left}.decks td{padding:4px 8px}
.decks td.n{text-align:right;width:60px}.c-new{color:#1a6fd8}.c-lrn{color:#c62828}.c-due{color:#2e8b3a}.z{color:#aaa}
#stonehaven-panel{margin:0 auto!important}"""
TOP = '<div class="anki-top"><span>Decks</span><span>Add</span><span>Browse</span><span>Stats</span><span>Sync</span></div>'


def page(web, now_s=None):
    now_s = time.time() if now_s is None else now_s
    free = view_of(stub_reply(now_s), now_s)
    pro = view_of(stub_reply(now_s, minutes=120, pro=True), now_s)
    part = []
    for label, v, collapsed in (("Free: collapsed (default)", free, True), ("Free: expanded", free, False),
                                ("Pro, 120 minutes: expanded", pro, False)):
        part.append(f'<div class="state">{label}</div><div class="anki">{TOP}'
                    f'{panel.render(v, web, collapsed=collapsed)}{DECKS}</div>')
    return (f'<!doctype html><html><head><meta charset="utf-8"><title>Panel preview</title><style>{PAGE_CSS}</style>'
            f'</head><body><div class="page">{"".join(part)}</div></body></html>')


def main():
    out = os.path.abspath(sys.argv[1])
    web = "file://" + os.path.join(os.path.dirname(HERE), "stonehaven", "web") + "/"
    with open(out, "w") as f:
        f.write(page(web))
    print(out)


if __name__ == "__main__":
    main()
