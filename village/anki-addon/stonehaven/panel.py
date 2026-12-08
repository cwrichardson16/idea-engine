"""The Stonehaven panel on Anki's home screen (deck list): data and HTML, no Anki imports.

village/PANEL-SPEC.md (owner-approved 2026-12-03) and village/ANKI-PANEL-PLAN.md. The look is B1 "Tidied"
(painted wood, few icons, roomy, quiet colours, one amber accent), with the content of mockup B1-d "after"
(village/artifacts/panel-final-180): a collapsed bar (the default) that expands into a board.

  Bar    Keep crest, Level + XP bar, minutes x/90 (x/180 Pro) + bar + MAXED tag, "N cards to <chest>",
         streak, "Open my village", expand; under it a rotating news line when there is news.
  Board  head: crest, "Level N" + streak pill, XP bar, wallet (Gold, Grain, Crowns, Knowledge), collapse.
         Study today: minutes with chest ticks 10/30/60/90; free players see the bar run to 180 with
           90-180 greyed and a lock, no text (Pro: a real 0-180); the daily-max note once maxed;
           cards today with the 5 card chests (Diamond and Mythic greyed with a lock for free players).
         Village: builders free, Dragon Knight level, streak with 7-day dots, Open my village, See Pro.
         Friends leaderboard: hidden until a leaderboard exists. Village news: up to 5 items.
  No "you missed X" or "+N min with Pro" text anywhere (owner 02:25).

The add-on (addon.py) appends `render(...)` to the deck browser's content.stats and updates it in place
with `update_js(...)`; this module only turns the cached server reply into a view and the view into HTML,
so the unit tests run without Anki. Every part shows only when the server sent its numbers.

What the server sends (supabase/functions/anki: the `reviews` reply; summary() and panel_view.ts):
  today {day, credited_min, ramp_min (90 / 180 Pro), knowledge, credited_reviews, chests, cards,
  card_chests, streak}, player {name, level, xp, xp_into, xp_need, dragon_knight_level},
  wallet {gold, grain, crowns, knowledge_total, lore}, builders, builders_free, builder_free,
  streak {days, week[7]}, news [{kind: raided|shield|chests|upgrade|army, ...}].
"""
import html
import json
import time

from .revfilter import anki_day

ELEMENT_ID = "stonehaven-panel"
# Card tier chests: Diamond and Mythic are Pro only.
# Same numbers as engine.ts CARD_TIERS / CARD_LORE / CARD_TIER_NAMES / FREE_CARD_TIERS.
TIERS = (("Bronze", 100, False, 20), ("Silver", 300, False, 40), ("Gold", 600, False, 80),
         ("Diamond", 1000, True, 70), ("Mythic", 1200, True, 70))
MINUTE_CHESTS = (10, 30, 60, 90)
FREE_CAP, PRO_CAP = 90, 180
XP_STEP = 50  # level L -> L+1 costs 50 x L XP
WALLET = (("gold", "Gold", "coin.png"), ("grain", "Grain", "wheat.png"), ("crowns", "Crowns", "crown.png"),
          ("knowledge_total", "Knowledge", "scroll.png"))
# economy.rs KINDS order -> the building's picture (assets/icons/b-*.png, 56 px).
KIND_ICONS = ("village", "b-mint", "b-farm", "b-treasury", "b-granary", "b-lodge", "b-barracks", "b-muster",
              "b-ballista", "b-watchtower", "b-wall", "b-trebuchet", "b-powderkeg", "b-snare", "b-greatkeg",
              "b-scholarshall", "b-skyguard", "b-magetower", "b-chapel", "b-skykeg")
NEWS_KINDS = ("raided", "shield", "chests", "upgrade", "army")
NEWS_MAX = 5
WEEKDAYS = ("Mo", "Tu", "We", "Th", "Fr", "Sa", "Su")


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


def next_chest(cards, pro, opened=()):
    """{"name", "at", "lore"} for the next card chest at `cards` cards today, or None when every chest this
    player can open (3 free, 5 Pro) is open. `opened`: thresholds the server says were paid today."""
    for name, at, pro_only, lore in TIERS:
        if pro_only and not pro:
            continue
        if cards < at and at not in opened:
            return {"name": name, "at": at, "lore": lore}
    return None


def _news_item(n):
    """One validated news item from the server, or None."""
    if not isinstance(n, dict) or n.get("kind") not in NEWS_KINDS:
        return None
    k = n["kind"]
    if k == "raided":
        g, e = _num(n.get("gold")) or 0, _num(n.get("grain")) or 0
        return {"kind": k, "gold": g, "grain": e} if g or e else None
    if k == "shield":
        h = _num(n.get("hours"))
        return {"kind": k, "hours": h} if h else None
    if k == "chests":
        c = _num(n.get("n"))
        return {"kind": k, "n": c} if c else None
    if k == "upgrade":
        i, left = _num(n.get("k")), _num(n.get("left_min"))
        name = _text(n.get("name"), 20)
        if i is None or i >= len(KIND_ICONS) or left is None or not name:
            return None
        return {"kind": k, "k": i, "name": name, "left_min": left}
    left = _num(n.get("left_min"))
    return {"kind": k, "left_min": left} if left is not None else None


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
    if isinstance(today.get("card_chests"), list):
        tiers = {t[1] for t in TIERS}
        keep["card_chests"] = sorted({_num(x) for x in today["card_chests"] if _num(x) in tiers})
    sources = [resp] + [resp[k] for k in ("player", "wallet") if isinstance(resp.get(k), dict)] + [today]
    for src in sources:
        for k in ("xp", "level", "xp_into", "xp_need", "gold", "grain", "crowns", "knowledge_total", "lore",
                  "builders", "builders_free", "dragon_knight_level"):
            if k not in keep and _num(src.get(k)) is not None:
                keep[k] = _num(src[k])
        if "name" not in keep and _text(src.get("name")):
            keep["name"] = _text(src["name"])
        if "builder_free" not in keep and isinstance(src.get("builder_free"), bool):
            keep["builder_free"] = src["builder_free"]
    s = resp.get("streak")
    if isinstance(s, dict) and _num(s.get("days")) is not None:
        week = s.get("week")
        keep["streak"] = _num(s["days"])
        if isinstance(week, list) and len(week) == 7 and all(isinstance(x, bool) for x in week):
            keep["week"] = list(week)
    elif _num(today.get("streak")) is not None:
        keep["streak"] = _num(today["streak"])
    if isinstance(resp.get("news"), list):
        keep["news"] = [x for x in (_news_item(n) for n in resp["news"][:20]) if x][:NEWS_MAX]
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
        now_day = anki_day(int(now_s * 1000), off, int(c.get("roll", 4)))
        fresh = c.get("day") is not None and now_day == c["day"]
        days_on = max(0, now_day - c["day"]) if c.get("day") is not None else 7
    except Exception:
        fresh, days_on = False, 7
    if c:
        v["minutes"] = c.get("credited_min", 0) if fresh else 0
        v["cap"] = PRO_CAP if (c.get("ramp_min") or 0) >= PRO_CAP else FREE_CAP
        v["pro"] = v["cap"] == PRO_CAP
        v["chests"] = c.get("chests", []) if fresh else []
        if "knowledge" in c:
            v["knowledge"] = c["knowledge"] if fresh else 0
        tier_server = "cards" in c
        if tier_server:
            v["cards"] = c["cards"] if fresh else 0
        elif "credited_reviews" in c:
            v["cards"] = c["credited_reviews"] if fresh else 0
        if tier_server:  # None: every chest open today
            v["card_chests"] = c.get("card_chests", []) if fresh else []
            v["chest"] = next_chest(v["cards"], v["pro"], v["card_chests"])
    if "level" in c and "xp_into" in c and c.get("xp_need"):
        v["level"], v["xp_into"], v["xp_need"] = c["level"], min(c["xp_into"], c["xp_need"]), c["xp_need"]
    elif "xp" in c:
        v["level"], v["xp_into"], v["xp_need"] = level_from_xp(c["xp"])
    elif "level" in c:
        v["level"] = c["level"]
    for k in ("name", "gold", "grain", "crowns", "knowledge_total", "lore", "builders", "dragon_knight_level"):
        if k in c:
            v[k] = c[k]
    if "builders_free" in c:
        v["builders_free"] = c["builders_free"]
    elif "builder_free" in c:
        v["builders_free"] = 1 if c["builder_free"] else 0
    # The streak: a day missed since the reply (more than one day on) breaks it; the week slides on.
    if "streak" in c:
        v["streak"] = c["streak"] if days_on <= 1 else 0
        if "week" in c:
            v["week"] = (list(c["week"]) + [False] * min(days_on, 7))[-7:]
    # News ages with the clock: time left counts down from when the reply came.
    if "news" in c:
        gone_min = max(0, int((now_s - (c.get("at_s") or now_s)) // 60))
        news = []
        for n in c["news"]:
            n = dict(n)
            if "left_min" in n:
                n["left_min"] = max(0, n["left_min"] - gone_min)
            if n["kind"] == "shield":
                n["hours"] = n["hours"] - gone_min // 60
                if n["hours"] <= 0:
                    continue
            news.append(n)
        v["news"] = news
    return v


def _e(x):
    return html.escape(str(x), quote=True)


def _fmt(n):
    return f"{n:,}"


def _pct(a, b):
    return 0 if not b else round(max(0, min(100, 100 * a / b)), 2)


def _btn(cmd, label, cls, title=None):
    t = f' title="{_e(title)}" aria-label="{_e(title)}"' if title else ""
    return f"<button type=\"button\" class=\"{cls}\"{t} onclick=\"pycmd('stonehaven:{cmd}');return false;\">{label}</button>"


def _img(web, name, cls="", alt=""):
    c = f' class="{cls}"' if cls else ""
    return f'<img{c} src="{_e(web + name)}.png" alt="{_e(alt)}">' if web else ""


# Inline pictures (no ids, so nothing can clash with the deck list or other add-ons).
FLAME = ('<svg class="sh-flame" viewBox="0 0 20 25" aria-hidden="true"><path d="M10 1c1 4 6 6.5 6 13a6 6 0 0 1-12 '
         '0c0-3 1.5-5 3-6.5.3 2 1.2 3.2 2.5 3.7C9 8 8.5 4.5 10 1z" fill="currentColor"/><path d="M10 13c.4 2 3 3 3 '
         '5.6a3 3 0 0 1-6 0c0-1.6 1-2.4 1.6-3 .2.8.6 1.3 1.2 1.5-.3-1.5-.4-2.8.2-4.1z" fill="#fff3c4" opacity=".85"/>'
         '</svg>')
LOCK = ('<svg class="sh-lk" viewBox="0 0 10 12" aria-hidden="true"><rect x="1" y="5" width="8" height="7" rx="1.5" '
        'fill="currentColor"/><path d="M3 5V3.5a2 2 0 0 1 4 0V5" stroke="currentColor" stroke-width="1.5" fill="none"/>'
        '</svg>')
CHECK = ('<svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 6.3l2.3 2.3 4.7-5" '
         'stroke="#fff" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round"/></svg>')
# The wood grain (mockup --grain): an SVG noise drawn by the browser itself, no file and no fetch.
GRAIN = ("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='360' height='240'%3E%3Cfilter id='g'"
         "%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.006 0.22' numOctaves='3' seed='7'/%3E"
         "%3CfeColorMatrix values='0 0 0 0 0.18 0 0 0 0 0.09 0 0 0 0 0.03 1.6 0 0 0 -0.62'/%3E%3C/filter%3E"
         "%3Crect width='100%25' height='100%25' filter='url(%23g)'/%3E%3C/svg%3E")

# Mockup B1-d (village/artifacts/panel-final-180/index.html, ".v1" rules), scoped under #stonehaven-panel,
# every class prefixed sh- (the deck list and other add-ons style plain names like .badge or .cell).
CSS = """
#stonehaven-panel{all:initial;display:block;box-sizing:border-box;width:100%;max-width:852px;margin:14px auto 4px;
 font-family:"SH Nunito",Nunito,system-ui,-apple-system,"Segoe UI",sans-serif;font-weight:700;line-height:1.4;
 text-align:left;--acc:#d9822b;--ink:#3b2814;--soft:#7a6248;--paper:#f6ecd6;--line:#e3d4b4}
#stonehaven-panel *{box-sizing:border-box}
#stonehaven-panel img{display:block;border:0}
#stonehaven-panel button{font:inherit;cursor:pointer;margin:0}
#stonehaven-panel .sh-num,#stonehaven-panel .sh-big{font-family:"SH Lilita","Lilita One",Nunito,sans-serif;font-weight:400;
 font-variant-numeric:tabular-nums}
#stonehaven-panel .sh-wood{border-radius:12px;background-color:#7a4b26;
 background-image:url("GRAIN"),linear-gradient(180deg,#93603a,#7a4b26 50%,#5e381b);
 box-shadow:inset 0 1px 0 rgba(255,225,180,.35),inset 0 0 0 1px #4a2a12,0 4px 12px rgba(60,30,10,.25);color:#fbe9c8}
#stonehaven-panel .sh-crest{flex:none;width:40px;height:40px;border-radius:9px;background:#f6ecd6;display:grid;
 place-items:center;box-shadow:inset 0 0 0 2px #c79a5c}
#stonehaven-panel .sh-crest img{width:32px;height:32px}
#stonehaven-panel .sh-board .sh-crest{width:52px;height:52px}
#stonehaven-panel .sh-board .sh-crest img{width:44px;height:44px}
#stonehaven-panel .sh-go{flex:none;background:var(--acc);color:#fff;border:0;border-radius:8px;padding:9px 16px;
 font-weight:800;font-size:14.5px;box-shadow:inset 0 -2px 0 rgba(0,0,0,.18),0 1px 0 rgba(255,255,255,.2);white-space:nowrap}
#stonehaven-panel .sh-chev{flex:none;width:28px;height:28px;display:grid;place-items:center;border-radius:6px;border:0;
 padding:0;color:#f0d6a8;background:rgba(0,0,0,.18);font-size:12px;line-height:1}
#stonehaven-panel .sh-flame{display:block;color:var(--acc)}
/* collapsed bar */
#stonehaven-panel .sh-cbar{display:flex;align-items:center;gap:22px;padding:0 12px 0 10px;height:58px}
#stonehaven-panel .sh-it{display:flex;flex-direction:column;justify-content:center;min-width:0}
#stonehaven-panel .sh-it .sh-top{display:flex;align-items:baseline;gap:5px;white-space:nowrap}
#stonehaven-panel .sh-it .sh-top .sh-num{font-size:20px;color:#fff}
#stonehaven-panel .sh-it .sh-top small{font-size:12px;font-weight:700;color:#f0d6a8}
#stonehaven-panel .sh-mbar{width:120px;height:5px;border-radius:3px;margin-top:5px;overflow:hidden;background:rgba(0,0,0,.3)}
#stonehaven-panel .sh-mbar i{display:block;height:100%;background:var(--acc)}
#stonehaven-panel .sh-it.sh-streak .sh-top{align-items:center;gap:6px}
#stonehaven-panel .sh-it.sh-streak .sh-flame{width:16px;height:20px;color:#ffb35c}
#stonehaven-panel .sh-spacer{flex:1}
#stonehaven-panel .sh-maxtag{font-size:10.5px;font-weight:800;letter-spacing:.06em;text-transform:uppercase;
 background:var(--acc);color:#fff;border-radius:4px;padding:1px 6px;margin-left:4px;position:relative;top:-2px}
#stonehaven-panel .sh-msg-line{color:#f0d6a8}
#stonehaven-panel .sh-ticker{position:relative;display:flex;align-items:center;gap:9px;height:30px;padding:0 14px 0 16px;
 background:rgba(30,14,4,.28);border-top:1px solid rgba(0,0,0,.22);box-shadow:inset 0 1px 0 rgba(255,225,180,.08);
 border-radius:0 0 12px 12px;font-size:12.5px;font-weight:700;color:#f6e2bd}
#stonehaven-panel .sh-tmsgs{position:relative;flex:1;min-width:0;height:30px}
#stonehaven-panel .sh-tmsg{position:absolute;left:0;right:0;top:0;height:30px;display:flex;align-items:center;gap:9px;
 white-space:nowrap;overflow:hidden}
#stonehaven-panel .sh-tmsg img{width:18px;height:18px;flex:none}
#stonehaven-panel .sh-tmsg span{min-width:0;overflow:hidden;text-overflow:ellipsis}
#stonehaven-panel .sh-tmsg b{color:#fff;font-weight:800}
#stonehaven-panel .sh-dots{display:flex;gap:4px;flex:none}
#stonehaven-panel .sh-dots i{width:6px;height:6px;border-radius:50%;background:rgba(255,230,190,.3)}
#stonehaven-panel .sh-dots i.sh-on{background:var(--acc)}
/* board */
#stonehaven-panel .sh-board{padding:16px 18px}
#stonehaven-panel .sh-bhead{display:flex;align-items:center;gap:14px;padding:0 2px 14px}
#stonehaven-panel .sh-ident{width:300px;min-width:0}
#stonehaven-panel .sh-nm{display:flex;align-items:center;gap:12px;white-space:nowrap;
 font-family:"SH Cinzel",Cinzel,Georgia,serif;font-weight:700;font-size:17px;color:#fff}
#stonehaven-panel .sh-hstreak{display:inline-flex;align-items:center;gap:5px;font-family:"SH Nunito",Nunito,sans-serif;
 font-size:12.5px;font-weight:800;color:#f6e2bd;background:rgba(0,0,0,.18);border-radius:999px;padding:2px 10px 2px 7px}
#stonehaven-panel .sh-hstreak .sh-flame{width:12px;height:15px;color:#ffb35c}
#stonehaven-panel .sh-xpr{display:flex;align-items:center;gap:10px;margin-top:6px}
#stonehaven-panel .sh-xpbar{flex:1;height:6px;border-radius:3px;overflow:hidden;background:rgba(0,0,0,.3)}
#stonehaven-panel .sh-xpbar i{display:block;height:100%;background:var(--acc)}
#stonehaven-panel .sh-xpt{font-size:11.5px;white-space:nowrap;color:#f0d6a8}
#stonehaven-panel .sh-wal{margin-left:auto;display:flex;gap:20px;align-items:center}
#stonehaven-panel .sh-w{display:flex;align-items:center;gap:7px}
#stonehaven-panel .sh-w img{width:22px;height:22px}
#stonehaven-panel .sh-wt{display:flex;flex-direction:column;line-height:1.05}
#stonehaven-panel .sh-wt b{font-family:"SH Lilita","Lilita One",sans-serif;font-weight:400;font-size:15px;color:#fff}
#stonehaven-panel .sh-wt small{font-size:10.5px;letter-spacing:.04em;color:#e6c896;font-weight:700}
#stonehaven-panel .sh-bgrid{display:grid;grid-template-columns:1.35fr 1fr;gap:12px}
#stonehaven-panel .sh-cell{min-width:0;padding:14px 16px;background:var(--paper);color:var(--ink);border-radius:8px;
 box-shadow:inset 0 0 0 1px #d9c39a}
#stonehaven-panel .sh-h4{margin:0 0 10px;font-family:"SH Cinzel",Cinzel,Georgia,serif;font-size:12px;font-weight:700;
 letter-spacing:.12em;text-transform:uppercase;color:var(--soft)}
#stonehaven-panel .sh-statrow{display:flex;align-items:baseline;justify-content:space-between;gap:8px}
#stonehaven-panel .sh-big{font-size:28px;color:var(--ink);white-space:nowrap}
#stonehaven-panel .sh-big small{font-family:"SH Nunito",Nunito,sans-serif;font-weight:700;font-size:13px;color:var(--soft)}
#stonehaven-panel .sh-hint{text-align:right;font-size:12px;line-height:1.2;color:#a45a14;font-weight:800}
#stonehaven-panel .sh-track{position:relative;height:42px;margin:6px 12px 0 2px}
#stonehaven-panel .sh-rail{position:absolute;left:0;right:0;top:15px;height:6px;border-radius:3px;overflow:hidden;
 background:var(--line)}
#stonehaven-panel .sh-rail i{position:relative;z-index:1;display:block;height:100%;background:var(--acc)}
#stonehaven-panel .sh-lockseg{position:absolute;left:50%;right:0;top:0;bottom:0;
 background:repeating-linear-gradient(135deg,#d9ccb3 0 4px,#e6dcc8 4px 8px)}
#stonehaven-panel .sh-locki{position:absolute;left:75%;top:9px;transform:translateX(-50%);width:18px;height:18px;
 border-radius:50%;background:#a8977c;display:grid;place-items:center;box-shadow:0 0 0 2px var(--paper)}
#stonehaven-panel .sh-locki .sh-lk{width:8px;height:10px;color:#fff;display:block}
#stonehaven-panel .sh-tk{position:absolute;top:0;transform:translateX(-50%);display:flex;flex-direction:column;align-items:center}
#stonehaven-panel .sh-tk .sh-mk{height:20px;display:grid;place-items:center}
#stonehaven-panel .sh-tk .sh-mk img{width:22px;height:22px}
#stonehaven-panel .sh-tk:not(.sh-got) .sh-mk img{filter:grayscale(1);opacity:.45}
#stonehaven-panel .sh-tk b{font-size:10.5px;font-weight:600;margin-top:4px;color:var(--soft)}
#stonehaven-panel .sh-maxnote{margin-top:10px;display:flex;gap:9px;align-items:flex-start;background:#fbe1bd;border-radius:6px;
 padding:8px 10px;font-size:12px;font-weight:700;line-height:1.3;color:var(--ink);box-shadow:inset 3px 0 0 var(--acc)}
#stonehaven-panel .sh-maxnote img{width:20px;height:20px;flex:none}
#stonehaven-panel .sh-div{height:1px;margin:12px 0;background:var(--line)}
#stonehaven-panel .sh-cbar2{height:6px;border-radius:3px;overflow:hidden;margin:8px 0 6px;background:var(--line)}
#stonehaven-panel .sh-cbar2 i{display:block;height:100%;background:var(--acc)}
#stonehaven-panel .sh-scale{display:flex;justify-content:space-between;font-size:10px;color:var(--soft);font-weight:700}
#stonehaven-panel .sh-scale span{white-space:nowrap;text-align:center;line-height:1.2}
#stonehaven-panel .sh-scale span:first-child{text-align:left}
#stonehaven-panel .sh-scale span:last-child{text-align:right}
#stonehaven-panel .sh-scale .sh-lockd{color:#b3a48c}
#stonehaven-panel .sh-scale .sh-lk{width:7px;height:9px;color:#a8977c;margin-right:2px;vertical-align:-1px}
#stonehaven-panel .sh-vil{display:flex;flex-direction:column}
#stonehaven-panel .sh-vrow{display:flex;align-items:center;gap:10px;padding:8px 0;font-weight:800;font-size:13.5px}
#stonehaven-panel .sh-vrow+.sh-vrow{border-top:1px solid var(--line)}
#stonehaven-panel .sh-vrow img{width:28px;height:28px;flex:none}
#stonehaven-panel .sh-vrow .sh-g{flex:1;min-width:0;line-height:1.2}
#stonehaven-panel .sh-vrow .sh-g small{display:block;font-size:11.5px;color:var(--soft);font-weight:700}
#stonehaven-panel .sh-tagx{font-family:"SH Lilita","Lilita One",sans-serif;font-weight:400;font-size:15px;white-space:nowrap}
#stonehaven-panel .sh-vrow .sh-flame{width:22px;height:28px;flex:none;margin:0 3px}
#stonehaven-panel .sh-days{display:flex;gap:5px}
#stonehaven-panel .sh-day{display:flex;flex-direction:column;align-items:center;gap:3px;font-size:10px;font-weight:800;color:var(--soft)}
#stonehaven-panel .sh-day i{width:18px;height:18px;border-radius:50%;background:var(--line);display:grid;place-items:center}
#stonehaven-panel .sh-day.sh-on i{background:var(--acc)}
#stonehaven-panel .sh-day.sh-today{color:var(--ink)}
#stonehaven-panel .sh-day.sh-today i{box-shadow:0 0 0 2px var(--paper),0 0 0 3.5px var(--acc)}
#stonehaven-panel .sh-vspace{flex:1}
#stonehaven-panel .sh-go.sh-full{width:100%;margin-top:12px}
#stonehaven-panel .sh-seepro{width:100%;margin-top:6px;background:transparent;border:1.5px solid #c9a24a;color:#8a6a14;
 border-radius:8px;padding:5px 12px;font-weight:800;font-size:13px}
#stonehaven-panel .sh-newsrow{margin-top:12px}
#stonehaven-panel .sh-newsgrid{display:grid;grid-template-columns:repeat(5,1fr);gap:0}
#stonehaven-panel .sh-ni{display:flex;align-items:center;gap:9px;padding:4px 12px;min-width:0}
#stonehaven-panel .sh-ni+.sh-ni{border-left:1px solid var(--line)}
#stonehaven-panel .sh-ni:first-child{padding-left:0}
#stonehaven-panel .sh-ni img{width:28px;height:28px;flex:none}
#stonehaven-panel .sh-ni .sh-g{line-height:1.2;font-size:13px;font-weight:800;min-width:0}
#stonehaven-panel .sh-ni .sh-g small{display:block;font-size:11.5px;font-weight:700;color:var(--soft)}
#stonehaven-panel .sh-ni .sh-g small.sh-acc{color:#a45a14;font-weight:800}
#stonehaven-panel .sh-empty{font-size:12.5px;color:#f0d6a8}
#stonehaven-panel iframe{display:block;width:100%;height:320px;margin-top:12px;border:0;border-radius:8px;background:#b9dcf2}
/* "Update ready" strip (v5): the top of the wood, shown only when check_update found a newer version */
#stonehaven-panel .sh-upd{display:flex;align-items:center;flex-wrap:wrap;gap:4px 10px;padding:7px 12px 7px 14px;
 background:rgba(30,14,4,.28);border-bottom:1px solid rgba(0,0,0,.22);border-radius:12px 12px 0 0;font-size:12.5px;
 font-weight:700;color:#f6e2bd}
#stonehaven-panel .sh-upd b{color:#fff;font-weight:800}
#stonehaven-panel .sh-upd .sh-updgo{flex:none;background:var(--acc);color:#fff;border:0;border-radius:6px;padding:3px 12px;
 font-weight:800;font-size:12.5px;box-shadow:inset 0 -2px 0 rgba(0,0,0,.18)}
#stonehaven-panel .sh-upd small{flex:1 1 220px;min-width:0;font-size:11.5px;font-weight:700;color:#e6c896}
/* Narrow deck list (a ~640 px Anki window): nothing may overlap; the wide look above is unchanged. */
@media (max-width:880px){
#stonehaven-panel .sh-upd small{flex-basis:100%}
#stonehaven-panel .sh-cbar{gap:12px;padding:0 10px 0 8px}
#stonehaven-panel .sh-it{overflow:hidden}
#stonehaven-panel .sh-it .sh-top small{overflow:hidden;text-overflow:ellipsis}
#stonehaven-panel .sh-it.sh-streak{flex:none}
#stonehaven-panel .sh-it.sh-streak small{display:none}
#stonehaven-panel .sh-mbar{width:84px}
#stonehaven-panel .sh-go{padding:9px 12px}
#stonehaven-panel .sh-go.sh-full{padding:9px 16px}
#stonehaven-panel .sh-bhead{flex-wrap:wrap;row-gap:10px}
#stonehaven-panel .sh-ident{flex:1 1 200px;width:auto}
#stonehaven-panel .sh-bhead .sh-chev{order:2}
#stonehaven-panel .sh-wal{order:3;flex:1 1 100%;margin-left:0;flex-wrap:wrap;gap:10px 18px}
#stonehaven-panel .sh-bgrid{grid-template-columns:1fr}
#stonehaven-panel .sh-vrow{flex-wrap:wrap}
#stonehaven-panel .sh-vrow .sh-days{margin-left:auto}
#stonehaven-panel .sh-newsgrid{display:flex;flex-wrap:wrap;row-gap:8px}
#stonehaven-panel .sh-ni{flex:1 1 150px}
}
@media (max-width:640px){
#stonehaven-panel .sh-cbar>.sh-crest,#stonehaven-panel .sh-cbar .sh-maxtag{display:none}
#stonehaven-panel .sh-it .sh-top small{font-size:11px}
}
""".replace("GRAIN", GRAIN)


def _fonts(web):
    if not web:
        return ""
    w = _e(web)
    return (f'@font-face{{font-family:"SH Lilita";src:url("{w}LilitaOne-Regular.ttf")}}'
            f'@font-face{{font-family:"SH Nunito";font-weight:400 700;src:url("{w}Nunito-Bold.ttf")}}'
            f'@font-face{{font-family:"SH Nunito";font-weight:800 900;src:url("{w}Nunito-ExtraBold.ttf")}}'
            f'@font-face{{font-family:"SH Cinzel";src:url("{w}Cinzel-Bold.ttf")}}')


def _rotation_css(n):
    """The bar's news line shows each of `n` items for 4 s in turn, with pure CSS (no scripts)."""
    if n < 2:
        return ""
    per = 100 / n
    show, fade = per - 1.5, per
    out = [f"@keyframes sh-rot{n}{{0%,{show:.2f}%{{opacity:1;visibility:visible}}"
           f"{fade:.2f}%,100%{{opacity:0;visibility:hidden}}}}"
           f"@keyframes sh-dot{n}{{0%,{show:.2f}%{{background:var(--acc)}}{fade:.2f}%,100%{{background:rgba(255,230,190,.3)}}}}"]
    for i in range(n):
        d = f"{i * 4}s"
        out.append(f"#stonehaven-panel .sh-tmsg.sh-r{i}{{opacity:{1 if i == 0 else 0};"
                   f"animation:sh-rot{n} {n * 4}s linear {d} infinite}}"
                   f"#stonehaven-panel .sh-dots i.sh-r{i}{{animation:sh-dot{n} {n * 4}s linear {d} infinite}}")
    return "".join(out)


def _left(minutes):
    if minutes >= 120:
        return f"{_fmt(-(-minutes // 60))} h left"
    return f"{_fmt(max(1, minutes))} min left"


def news_text(n):
    """(picture, title, small line, small line is the accent, the bar's one-line message as HTML)."""
    k = n["kind"]
    if k == "raided":
        lost = " and ".join(f"{_fmt(n[r])} {r}" for r in ("gold", "grain") if n.get(r))
        return "attack", "You were raided", f"lost {lost}", False, f"<b>You were raided:</b> lost {_e(lost)}"
    if k == "shield":
        return "shield", "Shield up", f"{n['hours']} h left", False, f"<b>Shield up:</b> {n['hours']} h left"
    if k == "chests":
        t = "1 chest" if n["n"] == 1 else f"{_fmt(n['n'])} chests"
        return "chest", t, "ready to open", True, f"<b>{_e(t)}</b> ready to open"
    if k == "upgrade":
        pic = KIND_ICONS[n["k"]]
        if n["left_min"] <= 0:
            return pic, n["name"], "upgrade done", True, f"<b>{_e(n['name'])}:</b> upgrade done"
        return pic, n["name"], f"upgrade, {_left(n['left_min'])}", False, \
            f"<b>{_e(n['name'])}:</b> upgrade, {_left(n['left_min'])}"
    if n["left_min"] <= 0:
        return "troop", "Army", "ready", True, "<b>Army</b> ready"
    return "troop", "Army", f"training, {_left(n['left_min'])}", False, f"<b>Army:</b> training, {_left(n['left_min'])}"


def cards_hint(v):
    """The card chest hint: ('50 more', 'for Silver') or ('every chest', 'open')."""
    c = v.get("chest", "unknown")
    if c is None:
        return "every chest", "open"
    if isinstance(c, dict):
        return f"{_fmt(max(0, c['at'] - v.get('cards', 0)))} more", f"for {c['name']}"
    return None


def cards_line(v):
    """'50 cards to Silver' (the bar), or 'every chest open', or just '212 cards' when tiers aren't known."""
    c = v.get("chest", "unknown")
    if c is None:
        return "every chest open"
    if isinstance(c, dict):
        return f"{_fmt(max(0, c['at'] - v.get('cards', 0)))} cards to {c['name']}"
    return f"{_fmt(v.get('cards', 0))} cards"


def minutes_hint(v):
    m = v.get("minutes", 0)
    left = [t for t in MINUTE_CHESTS if t > m and t not in v.get("chests", ())]
    if not left:
        return "all 4 chests", "earned"
    return f"{left[0] - m} min to", "next chest"


def _bar(v, web):
    """The collapsed bar (and its news line)."""
    p = ['<div class="sh-cbar"><div class="sh-crest">' + _img(web, "village", alt="Stonehaven") + "</div>"]
    if "level" in v:
        xp = f'<div class="sh-mbar" style="width:70px"><i style="width:{_pct(v["xp_into"], v["xp_need"])}%"></i></div>' \
            if v.get("xp_need") else ""
        p.append(f'<div class="sh-it"><div class="sh-top"><small>Level</small><span class="sh-num">{_e(v["level"])}'
                 f"</span></div>{xp}</div>")
    if "minutes" in v:
        m, cap = v["minutes"], v["cap"]
        tag = '<span class="sh-maxtag">Maxed</span>' if m >= cap else ""
        p.append(f'<div class="sh-it"><div class="sh-top"><span class="sh-num">{_e(m)}</span><small>/ {cap} min</small>'
                 f'{tag}</div><div class="sh-mbar"><i style="width:{_pct(m, cap)}%"></i></div></div>')
    if "cards" in v:
        line = cards_line(v)
        c = v.get("chest", "unknown")
        if isinstance(c, dict):
            p.append(f'<div class="sh-it"><div class="sh-top"><span class="sh-num">{_e(_fmt(max(0, c["at"] - v["cards"])))}'
                     f'</span><small>cards to {_e(c["name"])}</small></div></div>')
        else:
            p.append(f'<div class="sh-it"><div class="sh-top"><small>{_e(line)}</small></div></div>')
    if v.get("streak"):
        p.append(f'<div class="sh-it sh-streak"><div class="sh-top">{FLAME}<span class="sh-num">{_e(v["streak"])}</span>'
                 "<small>day streak</small></div></div>")
    if not any(k in v for k in ("level", "minutes", "cards")):
        p.append('<div class="sh-it sh-empty">Loading your village…</div>')
    p.append('<span class="sh-spacer"></span>' + _btn("village", "Open my village", "sh-go")
             + _btn("expand", "&#9662;", "sh-chev", "Expand") + "</div>")
    news = v.get("news") or []
    if news:
        rows = []
        for i, n in enumerate(news[:3]):
            pic, _, _, _, msg = news_text(n)
            rows.append(f'<div class="sh-tmsg sh-r{i}">{_img(web, pic)}<span>{msg}</span></div>')
        dots = "".join(f'<i class="sh-r{i}{" sh-on" if i == 0 else ""}"></i>' for i in range(min(3, len(news))))
        p.append(f'<div class="sh-ticker"><div class="sh-tmsgs">{"".join(rows)}</div><span class="sh-dots">{dots}</span></div>')
    return "".join(p)


def _study_cell(v, web):
    m, cap, pro = v["minutes"], v["cap"], v.get("pro", False)
    full = PRO_CAP  # the bar always runs 0-180: free players see 90-180 greyed and locked, no text
    a, b = minutes_hint(v)
    got = set(v.get("chests", ()))
    ticks = "".join(
        f'<div class="sh-tk{" sh-got" if t <= m or t in got else ""}" style="left:{_pct(t, full)}%">'
        f'<span class="sh-mk">{_img(web, "chest", alt=f"{t} min chest")}</span><b>{t}</b></div>' for t in MINUTE_CHESTS)
    lock = "" if pro else '<span class="sh-lockseg"></span>'
    locki = "" if pro else f'<span class="sh-locki">{LOCK}</span>'
    p = ['<div class="sh-cell"><div class="sh-h4">Study today</div>',
         f'<div class="sh-statrow"><div class="sh-big">{_e(m)}<small> / {cap} min</small></div>'
         f'<div class="sh-hint">{_e(a)}<br>{_e(b)}</div></div>',
         f'<div class="sh-track"><div class="sh-rail"><i style="width:{_pct(m, full)}%"></i>{lock}</div>{ticks}{locki}</div>']
    if m >= cap:
        p.append(f'<div class="sh-maxnote">{_img(web, "clock")}<span>Today\'s study rewards are maxed. '
                 "Cards still count toward chests.</span></div>")
    if "cards" in v:
        cards = v["cards"]
        hint = cards_hint(v)
        c = v.get("chest", "unknown")
        fill = 100 if c is None else _pct(cards, c["at"]) if isinstance(c, dict) else 0
        p.append('<div class="sh-div"></div><div class="sh-h4">Cards today</div>'
                 f'<div class="sh-statrow"><div class="sh-big">{_e(_fmt(cards))}<small> cards</small></div>'
                 + (f'<div class="sh-hint">{_e(hint[0])}<br>{_e(hint[1])}</div>' if hint else "") + "</div>"
                 f'<div class="sh-cbar2"><i style="width:{fill}%"></i></div><div class="sh-scale">')
        for name, at, pro_only, _ in TIERS:
            if pro_only and not pro:
                p.append(f'<span class="sh-lockd">{LOCK}{name}<br>{_fmt(at)}</span>')
            else:
                p.append(f"<span>{name}<br>{_fmt(at)}</span>")
        p.append("</div>")
    p.append("</div>")
    return "".join(p)


def _village_cell(v, web, iframe_url):
    p = ['<div class="sh-cell sh-vil"><div class="sh-h4">Village</div>']
    if "builders_free" in v:
        free = v["builders_free"]
        p.append(f'<div class="sh-vrow">{_img(web, "builder")}<div class="sh-g">Builders<small>'
                 f'{"ready for a job" if free else "all busy"}</small></div><span class="sh-tagx">{_e(free)} free</span></div>')
    if "dragon_knight_level" in v:
        lv = v["dragon_knight_level"]
        p.append(f'<div class="sh-vrow">{_img(web, "shield")}<div class="sh-g">Dragon Knight<small>'
                 f'{"hero" if lv else "hero, not recruited yet"}</small></div>'
                 + (f'<span class="sh-tagx">Lv {_e(lv)}</span>' if lv else "") + "</div>")
    if "streak" in v:
        days = ""
        if "week" in v:
            wd = time.localtime().tm_wday
            names = [WEEKDAYS[(wd - 6 + i) % 7] for i in range(7)]
            days = '<div class="sh-days">' + "".join(
                f'<div class="sh-day{" sh-on" if on else ""}{" sh-today" if i == 6 else ""}"><i>{CHECK if on else ""}</i>'
                f'{"Today" if i == 6 else names[i]}</div>' for i, on in enumerate(v["week"])) + "</div>"
        s = v["streak"]
        p.append(f'<div class="sh-vrow">{FLAME}<div class="sh-g">{_e(s)}-day streak<small>'
                 f'{"this week" if s else "study today to start one"}</small></div>{days}</div>')
    if iframe_url:
        p.append(f'<iframe src="{_e(iframe_url)}" title="Stonehaven" '
                 'allow="autoplay; fullscreen" referrerpolicy="no-referrer"></iframe>')
    p.append('<div class="sh-vspace"></div>' + _btn("village", "Open my village", "sh-go sh-full")
             + _btn("pro", "See Pro", "sh-seepro") + "</div>")
    return "".join(p)


def _board(v, web, iframe_url):
    p = ['<div class="sh-board"><div class="sh-bhead"><div class="sh-crest">'
         + _img(web, "village", alt="Stonehaven") + "</div>"]
    title = f"Level {_e(v['level'])}" if "level" in v else _e(v.get("name") or "Stonehaven")
    pill = f'<span class="sh-hstreak">{FLAME}{_e(v["streak"])}-day streak</span>' if v.get("streak") else ""
    xp = (f'<div class="sh-xpr"><div class="sh-xpbar"><i style="width:{_pct(v["xp_into"], v["xp_need"])}%"></i></div>'
          f'<span class="sh-xpt sh-num">{_e(_fmt(v["xp_into"]))} / {_e(_fmt(v["xp_need"]))} XP</span></div>'
          if v.get("xp_need") else "")
    p.append(f'<div class="sh-ident"><div class="sh-nm">{title}{pill}</div>{xp}</div>')
    w = [f'<div class="sh-w">{_img(web, icon.rsplit(".", 1)[0])}<div class="sh-wt"><b class="sh-num">{_e(_fmt(v[k]))}</b>'
         f"<small>{label}</small></div></div>" for k, label, icon in WALLET if k in v]
    p.append('<div class="sh-wal">' + "".join(w) + "</div>" + _btn("collapse", "&#9652;", "sh-chev", "Collapse") + "</div>")
    p.append('<div class="sh-bgrid">')
    if "minutes" in v:
        p.append(_study_cell(v, web))
    else:
        p.append('<div class="sh-cell"><div class="sh-h4">Study today</div>'
                 '<div class="sh-statrow">Loading your village…</div></div>')
    p.append(_village_cell(v, web, iframe_url))
    # Friends leaderboard: hidden until a leaderboard exists (PANEL-SPEC.md).
    p.append("</div>")
    news = v.get("news") or []
    if news:
        items = []
        for n in news[:NEWS_MAX]:
            pic, title, small, acc, _ = news_text(n)
            cls = ' class="sh-acc"' if acc else ""
            items.append(f'<div class="sh-ni">{_img(web, pic)}<div class="sh-g">{_e(title)}'
                         f"<small{cls}>{_e(small)}</small></div></div>")
        p.append('<div class="sh-cell sh-newsrow"><div class="sh-h4">Village news</div>'
                 f'<div class="sh-newsgrid">{"".join(items)}</div></div>')
    p.append("</div>")
    return "".join(p)


def update_ready(update, current):
    """The update core.check_update found, if it is still newer than `current` (the installed version) and its
    link is https; else None. Anything else (junk, an http link, the same or an older version) shows nothing."""
    if not isinstance(update, dict):
        return None
    ver, url = update.get("version"), update.get("url")
    if isinstance(ver, bool) or not isinstance(ver, int) or not isinstance(url, str) or not url.startswith("https://"):
        return None
    if isinstance(current, bool) or not isinstance(current, int) or ver <= current:
        return None
    if any(ch.isspace() or ord(ch) < 32 for ch in url):
        return None
    return {"version": ver, "url": url}


def update_strip(update, current):
    """'Update ready: Stonehaven v6' + Download + how to install, or "" when there is no newer version.
    Download sends pycmd('stonehaven:update'); the add-on opens the https link it kept (never one from the page)."""
    u = update_ready(update, current)
    if not u:
        return ""
    return (f'<div class="sh-upd"><span><b>Update ready:</b> Stonehaven v{_e(u["version"])}</span>'
            + _btn("update", "Download", "sh-updgo", f"Download Stonehaven v{u['version']}")
            + "<small>Then double-click the downloaded file and restart Anki.</small></div>")


def render(v, web="", collapsed=False, iframe_url=None, update=None, current=None):
    """One self-contained block: scoped CSS under #stonehaven-panel, no scripts, clicks via pycmd.
    `web` is the add-on's /_addons/<module>/web/ path (setWebExports); "" leaves pictures and fonts out.
    `update` (core.check_update's {"version", "url"}) and `current` (the installed version) add the
    "Update ready" strip at the top of every state (unlinked, bar, board) when the update is newer."""
    rot = _rotation_css(min(3, len(v.get("news") or []))) if collapsed else ""
    p = [f'<div id="{ELEMENT_ID}" class="{"sh-collapsed" if collapsed else "sh-open"}"><style>{_fonts(web)}{CSS}{rot}</style>']
    strip = update_strip(update, current)
    if not v.get("linked"):
        p.append('<div class="sh-wood">' + strip + '<div class="sh-cbar"><div class="sh-crest">' + _img(web, "village", alt="Stonehaven")
                 + '</div><div class="sh-it"><div class="sh-top"><span class="sh-num">Stonehaven</span></div>'
                 '<div class="sh-msg-line">Link Anki and your reviews count in the game.</div></div>'
                 '<span class="sh-spacer"></span>' + _btn("link", "Link Stonehaven", "sh-go") + "</div></div></div>")
        return "".join(p)
    if collapsed:
        p.append('<div class="sh-wood">' + strip + _bar(v, web) + "</div></div>")
        return "".join(p)
    p.append('<div class="sh-wood">' + strip + _board(v, web, iframe_url) + "</div></div>")
    return "".join(p)


def update_js(block):
    """In-place update of our element only (no deck browser refresh, so no scroll jump or tree rebuild).
    No element yet (the deck list drew before our hook was registered, or the panel was just switched on):
    put it right after the deck table (and its <br>), where content.stats starts (v6: we go first). `block` None removes it."""
    i = json.dumps(ELEMENT_ID)
    if block is None:
        return f"(function(){{var e=document.getElementById({i});if(e)e.remove();}})();"
    s = json.dumps(block).replace("</", "<\\/")
    return (f"(function(){{var e=document.getElementById({i});if(e){{e.outerHTML={s};return;}}"
            f"var c=document.querySelector('center')||document.body;if(!c)return;"
            f"var t=c.querySelector(':scope > table');"
            f"if(t){{var n=t.nextElementSibling;(n&&n.tagName==='BR'?n:t).insertAdjacentHTML('afterend',{s});}}"
            f"else c.insertAdjacentHTML('afterbegin',{s});}})();")
