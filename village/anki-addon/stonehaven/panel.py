"""The Stonehaven panel on Anki's home screen (deck list): data and HTML, no Anki imports.

village/ANKI-PANEL-PLAN.md. The add-on (addon.py) appends `render(...)` to the deck browser's
content.stats and updates it in place with `update_js(...)`; this module only turns the cached
server reply into a view and the view into HTML, so the unit tests run without Anki.

Layout (owner-approved, 2026-12-02), top to bottom, every line shown only when the server sent it:
  1 header   village picture, player name, level + XP bar
  2 today    minutes counted of 90/180 with a bar and ticks at the 10/30/60/90 chests;
             cards today with a bar to the next card tier ("212 cards, 88 to Silver")
  3 wallet   Gold, Grain, Crowns, Knowledge, Lore (the game's own icons)
  4 nudge    "Builder free" / "Upgrade ready"
  5 ranking  weekly rank among friends/clan (hidden until the league exists)
  6 "Open my village" (a separate Anki window; never the deck screen)
Collapsed (remembered in config): one row about a deck row tall.

What the server may send (the `reviews` reply). Live today (v3): today.day, today.credited_min,
today.ramp_min (90 or 180), today.knowledge (earned today), today.credited_reviews, today.chests
(minute chests opened: [10, 30, ...]). Expected later (card tiers / Lore / XP / wallet), at the top
level, in `player`, in `wallet` or in `today`, all optional:
  name, xp (total; 1 card = 1 XP, level L -> L+1 costs 50 x L) or level + xp_into + xp_need,
  cards (today, for the card tiers), next_chest {"name", "at", "lore"?} or null,
  gold, grain, crowns, knowledge_total, lore, builder_free (bool), upgrade_ready (bool),
  rank {"rank", "of"?, "group"?}
"""
import html
import json
import time

from .revfilter import anki_day

ELEMENT_ID = "stonehaven-panel"
# Card tier chests (STATE.md step 5): Diamond and Mythic are Pro only.
TIERS = (("Bronze", 100, False), ("Silver", 300, False), ("Gold", 600, False),
         ("Diamond", 1000, True), ("Mythic", 1200, True))
MINUTE_CHESTS = (10, 30, 60, 90)
XP_STEP = 50  # level L -> L+1 costs 50 x L XP
WALLET = (("gold", "Gold", "coin.png"), ("grain", "Grain", "wheat.png"), ("crowns", "Crowns", "crown.png"),
          ("knowledge_total", "Knowledge", "scroll.png"), ("lore", "Lore", "study.png"))
ICONS = ("village.png", "coin.png", "wheat.png", "crown.png", "scroll.png", "study.png", "chest.png",
         "builder.png", "trophy.png")


def _num(v):
    """A plain non-negative int, else None (bools, strings, junk are 'missing')."""
    if isinstance(v, bool) or not isinstance(v, (int, float)) or v != v or v < 0 or v > 10 ** 12:
        return None
    return int(v)


def _text(v, n=24):
    return v.strip()[:n] if isinstance(v, str) and v.strip() else None


def level_from_xp(total):
    """(level, xp into this level, xp this level needs), starting at level 1."""
    level, left = 1, int(total)
    while left >= XP_STEP * level and level < 10_000:
        left -= XP_STEP * level
        level += 1
    return level, left, XP_STEP * level


def next_chest(cards, pro):
    """{"name", "at"} for the next tier chest at `cards` cards today, or None when all are open."""
    for name, at, pro_only in TIERS:
        if pro_only and not pro:
            continue
        if cards < at:
            return {"name": name, "at": at}
    return None


def cache_from_reply(resp, day, utc_offset_min, rollover_hour, now_s=None):
    """What the add-on keeps (in its config) from one `reviews` reply: only the fields the panel shows."""
    if not isinstance(resp, dict):
        return None
    today = resp.get("today") if isinstance(resp.get("today"), dict) else {}
    keep = {"day": _num(today.get("day")) if _num(today.get("day")) is not None else _num(day),
            "off": utc_offset_min, "roll": rollover_hour, "at_s": now_s if now_s is not None else time.time()}
    for k in ("credited_min", "ramp_min", "knowledge", "credited_reviews", "cards"):
        if _num(today.get(k)) is not None:
            keep[k] = _num(today[k])
    if isinstance(today.get("chests"), list):
        keep["chests"] = sorted({_num(x) for x in today["chests"] if _num(x) in MINUTE_CHESTS})
    if "next_chest" in today:
        nc = today["next_chest"]
        if nc is None:
            keep["next_chest"] = None
        elif isinstance(nc, dict) and _text(nc.get("name")) and _num(nc.get("at")) is not None:
            keep["next_chest"] = {"name": _text(nc["name"]), "at": _num(nc["at"])}
            if _num(nc.get("lore")) is not None:
                keep["next_chest"]["lore"] = _num(nc["lore"])
    sources = [resp] + [resp[k] for k in ("player", "wallet") if isinstance(resp.get(k), dict)] + [today]
    for src in sources:
        for k in ("xp", "level", "xp_into", "xp_need", "gold", "grain", "crowns", "knowledge_total", "lore"):
            if k not in keep and _num(src.get(k)) is not None:
                keep[k] = _num(src[k])
        if "name" not in keep and _text(src.get("name")):
            keep["name"] = _text(src["name"])
        for k in ("builder_free", "upgrade_ready"):
            if k not in keep and isinstance(src.get(k), bool):
                keep[k] = src[k]
        r = src.get("rank")
        if "rank" not in keep and isinstance(r, dict) and _num(r.get("rank")):
            keep["rank"] = {"rank": _num(r["rank"])}
            if _num(r.get("of")):
                keep["rank"]["of"] = _num(r["of"])
            if _text(r.get("group")):
                keep["rank"]["group"] = _text(r["group"])
    return keep


def view(link, now_s=None):
    """The panel's view of one profile's link (from the add-on config). Keys absent = not shown."""
    link = link if isinstance(link, dict) else {}
    if not link.get("device_key"):
        return {"linked": False}
    v = {"linked": True}
    c = link.get("panel") if isinstance(link.get("panel"), dict) else {}
    now_s = time.time() if now_s is None else now_s
    # "Today" numbers belong to the day they were sent on; after the Anki day rolls over they read 0.
    try:
        off = int(time.localtime(now_s).tm_gmtoff // 60)
        fresh = c.get("day") is not None and anki_day(int(now_s * 1000), off, int(c.get("roll", 4))) == c["day"]
    except Exception:
        fresh = False
    if c:
        v["minutes"] = c.get("credited_min", 0) if fresh else 0
        if c.get("ramp_min"):
            v["cap"] = c["ramp_min"]
        if "chests" in c:
            v["chests"] = c["chests"] if fresh else []
        if "knowledge" in c:
            v["knowledge"] = c["knowledge"] if fresh else 0
        tier_server = "cards" in c
        if tier_server:
            v["cards"] = c["cards"] if fresh else 0
        elif "credited_reviews" in c:
            v["cards"] = c["credited_reviews"] if fresh else 0
        if "next_chest" in c and fresh:
            v["chest"] = c["next_chest"]  # None: every chest open today
        elif tier_server:
            v["chest"] = next_chest(v["cards"], (c.get("ramp_min") or 0) >= 180)
    if "level" in c and "xp_into" in c and c.get("xp_need"):
        v["level"], v["xp_into"], v["xp_need"] = c["level"], min(c["xp_into"], c["xp_need"]), c["xp_need"]
    elif "xp" in c:
        v["level"], v["xp_into"], v["xp_need"] = level_from_xp(c["xp"])
    elif "level" in c:
        v["level"] = c["level"]
    for k in ("name", "gold", "grain", "crowns", "knowledge_total", "lore", "rank"):
        if k in c:
            v[k] = c[k]
    if c.get("upgrade_ready"):
        v["nudge"] = "Upgrade ready"
    elif c.get("builder_free"):
        v["nudge"] = "Builder free"
    return v


# The game's HUD colours (app.contract): dark plate #1d2838, ink #0b1220, gold #f6c343, grain #f2d27a,
# crowns #f6a043, knowledge #cfe2f2, XP blue #6cc0ee, study orange #ec7f3a, green #43a047.
CSS = """
#stonehaven-panel{all:initial;display:block;box-sizing:border-box;max-width:480px;margin:12px auto;padding:8px 10px;
 border-radius:12px;border:2px solid #0d1420;background:linear-gradient(180deg,#26324a,#1b2433);color:#fff;
 box-shadow:inset 0 2px 0 #ffffff22,0 3px 0 #1b243355;font:13px/1.3 "Stonehaven Lilita",system-ui,-apple-system,"Segoe UI",sans-serif;
 text-align:left;text-shadow:0 1px 0 #0b1220}
#stonehaven-panel *{box-sizing:border-box}
#stonehaven-panel .sh-row{display:flex;gap:8px;align-items:center;min-width:0}
#stonehaven-panel .sh-col{flex:1;min-width:0}
#stonehaven-panel .sh-pic{width:52px;height:52px;flex:none;border-radius:10px;border:2px solid #fff;background:#b9dcf2}
#stonehaven-panel .sh-pic-s{width:26px;height:26px;flex:none;border-radius:6px;border:1.5px solid #fff;background:#b9dcf2}
#stonehaven-panel .sh-name{font-size:16px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#stonehaven-panel .sh-lv{display:inline-block;min-width:26px;padding:1px 6px;margin-right:6px;border-radius:8px;
 background:#3d6fb6;border:1.5px solid #fff;text-align:center}
#stonehaven-panel .sh-bar{position:relative;height:10px;border-radius:5px;background:#0d1420;border:1px solid #0d1420;
 overflow:hidden;margin-top:3px}
#stonehaven-panel .sh-bar i{position:absolute;left:0;top:0;bottom:0;border-radius:4px}
#stonehaven-panel .sh-bar b{position:absolute;top:0;bottom:0;width:2px;margin-left:-1px;background:#ffffff55}
#stonehaven-panel .sh-bar b.on{background:#ffffff;width:3px}
#stonehaven-panel .sh-sec{margin-top:7px}
#stonehaven-panel .sh-k{opacity:.85}
#stonehaven-panel .sh-wallet{display:flex;flex-wrap:wrap;gap:4px 10px;margin-top:7px}
#stonehaven-panel .sh-wallet span{display:inline-flex;align-items:center;gap:3px}
#stonehaven-panel .sh-ic{width:18px;height:18px;flex:none}
#stonehaven-panel .sh-nudge{margin-top:7px;padding:3px 8px;border-radius:8px;background:#43a047;border:1.5px solid #fff;
 display:inline-flex;align-items:center;gap:4px}
#stonehaven-panel .sh-muted{opacity:.75}
#stonehaven-panel button{font:inherit;cursor:pointer;color:#fff;text-shadow:0 1px 0 #0b1220;border-radius:9px;
 border:2px solid #fff;padding:3px 10px;background:linear-gradient(180deg,#f9b071,#ef8c45 48%,#d96a2a);
 box-shadow:inset 0 -2px 0 #b4501f66,0 2px 0 #1b243388;white-space:nowrap}
#stonehaven-panel button.sh-go{margin-top:8px;width:100%;font-size:15px;padding:5px 10px}
#stonehaven-panel button.sh-tog{background:#26324a;padding:1px 7px;box-shadow:none;border-width:1.5px}
#stonehaven-panel iframe{display:block;width:100%;height:320px;margin-top:8px;border:2px solid #fff;border-radius:10px;
 background:#b9dcf2}
"""


def _e(x):
    return html.escape(str(x), quote=True)


def _fmt(n):
    return f"{n:,}"


def _pct(a, b):
    return 0 if not b else max(0, min(100, round(100 * a / b)))


def _bar(into, need, color, ticks=(), opened=()):
    marks = "".join(f'<b class="{"on" if t in opened else ""}" style="left:{_pct(t, need)}%"></b>'
                    for t in ticks if 0 < t < need)
    return (f'<div class="sh-bar"><i style="width:{_pct(into, need)}%;background:{color}"></i>{marks}</div>')


def _btn(cmd, label, cls=""):
    c = f' class="{cls}"' if cls else ""
    return f"<button{c} onclick=\"pycmd('stonehaven:{cmd}');return false;\">{label}</button>"


def _img(web, name, cls):
    return f'<img class="{cls}" src="{_e(web + name)}" alt="">' if web else ""


def cards_line(v):
    """'212 cards, 88 to Silver' (or just '212 cards' when the next tier isn't known)."""
    cards = v.get("cards", 0)
    c = v.get("chest", "unknown")
    if c is None:
        return f"{_fmt(cards)} cards, every chest open"
    if isinstance(c, dict):
        lore = f" ({c['lore']} Lore)" if c.get("lore") is not None else ""
        return f"{_fmt(cards)} cards, {_fmt(max(0, c['at'] - cards))} to {c['name']}{lore}"
    return f"{_fmt(cards)} cards"


def render(v, web="", collapsed=False, iframe_url=None):
    """One self-contained block: scoped CSS under #stonehaven-panel, no scripts, clicks via pycmd.
    `web` is the add-on's /_addons/<module>/web/ path (setWebExports); "" leaves pictures out."""
    font = (f'@font-face{{font-family:"Stonehaven Lilita";src:url("{_e(web)}LilitaOne-Regular.ttf")}}' if web else "")
    p = [f'<div id="{ELEMENT_ID}" class="{"sh-collapsed" if collapsed else "sh-open"}"><style>{font}{CSS}</style>']
    if not v.get("linked"):
        p.append('<div class="sh-row">' + _img(web, "village.png", "sh-pic-s") +
                 '<div class="sh-col">Stonehaven <span class="sh-muted">Link Anki and your reviews count in the game.'
                 "</span></div>" + _btn("link", "Link Stonehaven") + "</div></div>")
        return "".join(p)
    if collapsed:
        bits = []
        if "level" in v:
            bits.append(f'<span class="sh-lv">{_e(v["level"])}</span>')
        if "minutes" in v:
            cap = f"/{_e(v['cap'])}" if v.get("cap") else ""
            bits.append(f"<span>{_e(v['minutes'])}{cap} min</span>")
        if "cards" in v:
            bits.append(f'<span class="sh-muted">&nbsp;&middot; {_e(_fmt(v["cards"]))} cards</span>')
        p.append('<div class="sh-row">' + _img(web, "village.png", "sh-pic-s") +
                 '<div class="sh-col" style="white-space:nowrap;overflow:hidden">' + ("".join(bits) or "Stonehaven") +
                 "</div>" + _btn("village", "Open my village") + _btn("expand", "&#9662;", "sh-tog") + "</div></div>")
        return "".join(p)
    # 1 header
    head = [f'<div class="sh-name">{_e(v.get("name") or "Stonehaven")}</div>']
    if "level" in v:
        if v.get("xp_need"):
            head.append(f'<div><span class="sh-lv">{_e(v["level"])}</span>'
                        f'<span class="sh-k">{_e(_fmt(v["xp_into"]))} / {_e(_fmt(v["xp_need"]))} XP</span></div>'
                        + _bar(v["xp_into"], v["xp_need"], "#6cc0ee"))
        else:
            head.append(f'<div><span class="sh-lv">{_e(v["level"])}</span></div>')
    p.append('<div class="sh-row">' + _img(web, "village.png", "sh-pic") + '<div class="sh-col">' + "".join(head) +
             "</div>" + _btn("collapse", "&#9652;", "sh-tog") + "</div>")
    # 2 today
    if "minutes" in v:
        cap = v.get("cap")
        p.append(f'<div class="sh-sec"><span class="sh-k">Today</span> {_e(v["minutes"])}'
                 + (f" / {_e(cap)}" if cap else "") + " min counted"
                 + (f' <span class="sh-muted">&middot; +{_e(v["knowledge"])} Knowledge</span>' if "knowledge" in v else "")
                 + "</div>")
        if cap:
            p.append(_bar(v["minutes"], cap, "#f6c343", MINUTE_CHESTS, v.get("chests", ())))
    if "cards" in v:
        c = v.get("chest")
        p.append(f'<div class="sh-sec">{_img(web, "chest.png", "sh-ic")} {_e(cards_line(v))}</div>'.replace(
            '<div class="sh-sec"><img', '<div class="sh-sec sh-row" style="gap:4px"><img'))
        if isinstance(c, dict) and c.get("at"):
            p.append(_bar(v["cards"], c["at"], "#ec7f3a"))
    elif not ("minutes" in v):
        p.append('<div class="sh-sec sh-muted">Your reviews today show here after the next send.</div>')
    # 3 wallet
    w = [f'<span title="{label}">{_img(web, icon, "sh-ic")}{_e(_fmt(v[k]))}'
         + ("" if web else f" {label}") + "</span>" for k, label, icon in WALLET if k in v]
    if w:
        p.append('<div class="sh-wallet">' + "".join(w) + "</div>")
    # 4 nudge
    if v.get("nudge"):
        p.append(f'<div class="sh-nudge">{_img(web, "builder.png", "sh-ic")}{_e(v["nudge"])}</div>')
    # 5 ranking (only when the server has a league)
    r = v.get("rank")
    if isinstance(r, dict) and r.get("rank"):
        of = f" of {_e(r['of'])}" if r.get("of") else ""
        grp = f" in {_e(r['group'])}" if r.get("group") else ""
        p.append(f'<div class="sh-sec sh-row" style="gap:4px">{_img(web, "trophy.png", "sh-ic")}'
                 f"This week: #{_e(r['rank'])}{of}{grp}</div>")
    # 6 open
    if iframe_url:
        p.append(f'<iframe src="{_e(iframe_url)}" title="Stonehaven" '
                 'allow="autoplay; fullscreen" referrerpolicy="no-referrer"></iframe>')
    p.append(_btn("village", "Open my village", "sh-go") + "</div>")
    return "".join(p)


def update_js(block):
    """In-place update of our element only (no deck browser refresh, so no scroll jump or tree rebuild).
    No element yet (the deck list drew before our hook was registered, or the panel was just switched on):
    append it to the end of the deck list's <center>, where content.stats goes. `block` None removes it."""
    i = json.dumps(ELEMENT_ID)
    if block is None:
        return f"(function(){{var e=document.getElementById({i});if(e)e.remove();}})();"
    s = json.dumps(block).replace("</", "<\\/")
    return (f"(function(){{var e=document.getElementById({i});if(e){{e.outerHTML={s};return;}}"
            f"var c=document.querySelector('center')||document.body;if(c)c.insertAdjacentHTML('beforeend',{s});}})();")
