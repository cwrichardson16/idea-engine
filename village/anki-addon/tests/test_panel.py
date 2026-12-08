"""The home-screen panel (village/ANKI-PANEL-PLAN.md), without Anki.

    python3 -m unittest discover -s village/anki-addon/tests -v

`panel` is tested directly; the Anki glue in addon.py is imported against a stub `aqt`
(MagicMock modules) so the hook rules from the plan's pressure test are checked as behaviour:
pass-through of other add-ons' messages, append-only, a raising hook adds nothing, the off
switch, in-place updates only on the deck list, and no deckBrowser.refresh().
"""
import json
import os
import re
import sys
import time
import types
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(os.path.dirname(HERE), "stonehaven")
sys.path.insert(0, os.path.dirname(HERE))

from stonehaven import panel  # noqa: E402
from stonehaven.revfilter import anki_day  # noqa: E402

NOW_S = 1_800_000_000.0


def today_day(now_s=NOW_S, roll=4):
    return anki_day(int(now_s * 1000), int(time.localtime(now_s).tm_gmtoff // 60), roll)


LIVE_REPLY = {  # the live server's `reviews` reply today (v3: no card tiers, no XP)
    "ok": True, "accepted": 12, "server_day": 1,
    "today": {"day": None, "credited_min": 41, "raw_min": 44, "ramp_min": 90, "knowledge": 41,
              "credited_reviews": 230, "raw_reviews": 241, "counted": "counted 41 of 44 minutes",
              "chests": [10, 30], "queue": {"cleared": False, "due": 300, "remaining": 70}},
}


def reply(now_s=NOW_S, **today):
    r = json.loads(json.dumps(LIVE_REPLY))
    r["today"]["day"] = today_day(now_s)
    r["today"].update(today)
    return r


def linked(cache):
    return {"device_key": "k", "panel": cache}


WEB = "/_addons/stonehaven/web/"


FULL = {  # the lore server's `reviews` reply (supabase/functions/anki panel_view.ts + summary())
    "player": {"name": "Conner", "level": 7, "xp_into": 150, "xp_need": 350, "dragon_knight_level": 3},
    "wallet": {"gold": 12345, "grain": 8200, "crowns": 25, "knowledge_total": 410, "lore": 60},
    "builders": 2, "builders_free": 2, "builder_free": True,
    "streak": {"days": 12, "week": [False, True, True, True, True, True, True]},
    "news": [{"kind": "raided", "gold": 9400, "grain": 0}, {"kind": "shield", "hours": 14},
             {"kind": "chests", "n": 2}, {"kind": "upgrade", "k": 6, "name": "Barracks", "left_min": 120},
             {"kind": "army", "left_min": 0}],
}


def full_reply(now_s=NOW_S, **today):
    r = reply(now_s, cards=250, card_chests=[100], streak=12, **today)
    r.update(json.loads(json.dumps(FULL)))
    return r


def body(h):
    """The HTML without its <style> block."""
    return h.split("</style>", 1)[1]


class Data(unittest.TestCase):
    def test_live_server_shows_minutes_knowledge_cards_only(self):
        c = panel.cache_from_reply(reply(), today_day(), -420, 4, NOW_S)
        v = panel.view(linked(c), NOW_S)
        self.assertEqual(v, {"linked": True, "minutes": 41, "cap": 90, "pro": False, "chests": [10, 30],
                             "knowledge": 41, "cards": 230})
        h = body(panel.render(v, WEB, collapsed=False))
        self.assertIn('41<small> / 90 min</small>', h)
        self.assertIn("230<small> cards</small>", h)  # no tier server yet: no "more for Silver"
        self.assertNotIn("more<br>for", h)
        self.assertNotIn("Level", h)  # no level yet
        self.assertNotIn('class="sh-wal"><div', h)  # no wallet
        self.assertNotIn("Village news", h)
        self.assertNotIn("Friends", h)  # the leaderboard stays hidden
        self.assertIn("pycmd('stonehaven:village')", h)
        self.assertIn("pycmd('stonehaven:pro')", h)
        self.assertNotIn("<iframe", h)
        # chest ticks at 10/30/60/90: two earned
        self.assertEqual(h.count('class="sh-tk sh-got"'), 2)
        self.assertEqual(h.count('class="sh-tk"'), 2)

    def test_full_board_matches_the_spec(self):
        c = panel.cache_from_reply(full_reply(credited_min=90, chests=[10, 30, 60, 90]), None, -420, 4, NOW_S)
        v = panel.view(linked(c), NOW_S)
        self.assertEqual((v["level"], v["xp_into"], v["xp_need"], v["cards"], v["chest"]["name"], v["streak"],
                          v["builders_free"], v["dragon_knight_level"]), (7, 150, 350, 250, "Silver", 12, 2, 3))
        h = body(panel.render(v, WEB, collapsed=False))
        self.assertIn("Level 7", h)
        self.assertIn("12-day streak", h)
        self.assertIn("150 / 350 XP", h)
        for icon, val, label in (("coin", "12,345", "Gold"), ("wheat", "8,200", "Grain"), ("crown", "25", "Crowns"),
                                 ("scroll", "410", "Knowledge")):
            self.assertIn(f'src="{WEB}{icon}.png" alt=""><div class="sh-wt"><b class="sh-num">{val}</b><small>{label}', h)
        self.assertNotIn("Lore", h)  # the wallet is Gold, Grain, Crowns, Knowledge (PANEL-SPEC.md)
        self.assertIn("90<small> / 90 min</small>", h)
        self.assertIn("all 4 chests<br>earned", h)
        self.assertIn("Today's study rewards are maxed. Cards still count toward chests.", h)
        self.assertIn("50 more<br>for Silver", h)
        self.assertIn("width:83.33%", h)  # 250 of 300 cards
        # Diamond and Mythic are always shown, greyed and locked, for a free player
        self.assertEqual(h.count('class="sh-lockd"'), 2)
        self.assertIn('Diamond<br>1,000', h)
        self.assertIn('Mythic<br>1,200', h)
        # the minutes bar runs to 180: 90-180 greyed with a lock and no text
        self.assertIn('<span class="sh-lockseg"></span>', h)
        self.assertIn('class="sh-locki"', h)
        self.assertIn('style="left:50.0%"><span class="sh-mk"', h)  # the 90 tick sits halfway
        self.assertNotIn("180", h)
        for gone in ("missed", "with Pro", "+40", "+90 min"):
            self.assertNotIn(gone, h)
        self.assertIn("2 free", h)
        self.assertIn("Dragon Knight", h)
        self.assertIn("Lv 3", h)
        self.assertEqual(h.count('class="sh-day sh-on'), 6)
        self.assertIn("Today</div>", h)
        self.assertIn("Village news", h)
        for line in ("You were raided", "lost 9,400 gold", "Shield up", "14 h left", "2 chests", "ready to open",
                     "Barracks", "upgrade, 2 h left", "Army", ">ready<"):
            self.assertIn(line, h)
        self.assertIn(f'src="{WEB}b-barracks.png"', h)
        self.assertLess(h.index("Open my village"), h.index("See Pro"))
        self.assertNotIn("Friends", h)

    def test_pro_sees_a_real_180(self):
        c = panel.cache_from_reply(full_reply(credited_min=120, ramp_min=180, chests=[10, 30, 60, 90]), None, -420, 4,
                                   NOW_S)
        v = panel.view(linked(c), NOW_S)
        self.assertTrue(v["pro"])
        h = body(panel.render(v, WEB, collapsed=False))
        self.assertIn("120<small> / 180 min</small>", h)
        self.assertNotIn("sh-lockseg", h)
        self.assertNotIn("sh-locki", h)
        self.assertNotIn("sh-lockd", h)
        self.assertNotIn("maxed", h)  # 120 of 180
        self.assertIn("width:66.67%", h)
        v["minutes"] = 180
        self.assertIn("rewards are maxed", panel.render(v, WEB, collapsed=False))
        self.assertIn('class="sh-maxtag">Maxed', panel.render(v, WEB, collapsed=True))

    def test_collapsed_bar_is_the_default_shape(self):
        c = panel.cache_from_reply(full_reply(credited_min=90, chests=[10, 30, 60, 90]), None, -420, 4, NOW_S)
        v = panel.view(linked(c), NOW_S)
        h = panel.render(v, WEB, collapsed=True)
        self.assertIn('class="sh-collapsed"', h)
        b = body(h)
        self.assertIn('<small>Level</small><span class="sh-num">7</span>', b)
        self.assertIn('90</span><small>/ 90 min</small><span class="sh-maxtag">Maxed</span>', b)
        self.assertIn('50</span><small>cards to Silver</small>', b)
        self.assertIn('12</span><small>day streak</small>', b)
        self.assertIn("pycmd('stonehaven:expand')", b)
        self.assertIn("Open my village", b)
        self.assertNotIn("See Pro", b)
        # the news line rotates through the first three items, with pure CSS
        self.assertEqual(b.count('class="sh-tmsg sh-r'), 3)
        self.assertIn("<b>You were raided:</b> lost 9,400 gold", b)
        self.assertIn("@keyframes sh-rot3", h)
        for gone in ("Study today", "Village news", "Dragon Knight"):
            self.assertNotIn(gone, b)
        self.assertIn("pycmd('stonehaven:collapse')", panel.render(v, WEB))
        one = dict(v, news=v["news"][:1])
        self.assertNotIn("@keyframes", panel.render(one, WEB, collapsed=True))
        self.assertNotIn("sh-ticker", body(panel.render(dict(v, news=[]), WEB, collapsed=True)))

    def test_iframe_only_when_asked(self):
        v = panel.view(linked(panel.cache_from_reply(reply(), None, -420, 4, NOW_S)), NOW_S)
        self.assertNotIn("<iframe", panel.render(v, WEB))
        h = panel.render(v, WEB, iframe_url="https://example.invalid/")
        self.assertIn('<iframe src="https://example.invalid/"', h)
        self.assertNotIn("<iframe", panel.render(v, WEB, collapsed=True, iframe_url="https://example.invalid/"))
        self.assertNotIn("<iframe", panel.render({"linked": False}, WEB, iframe_url="https://example.invalid/"))

    def test_all_chests_open(self):
        c = panel.cache_from_reply(reply(cards=1300, card_chests=[100, 300, 600], xp=1520), None, -420, 4, NOW_S)
        v = panel.view(linked(c), NOW_S)
        self.assertEqual((v["chest"], v["level"], v["xp_into"], v["xp_need"]), (None, 8, 120, 400))  # 1,400 XP reach level 8
        h = panel.render(v, "", collapsed=False)
        self.assertIn("every chest<br>open", h)
        self.assertIn('<div class="sh-cbar2"><i style="width:100%">', h)
        self.assertIn("every chest open", panel.render(v, "", collapsed=True))

    def test_card_tier_boundaries(self):
        def line(cards, pro=False):
            return panel.cards_line({"cards": cards, "chest": panel.next_chest(cards, pro)})

        self.assertEqual(line(0), "100 cards to Bronze")
        self.assertEqual(line(99), "1 cards to Bronze")
        self.assertEqual(line(100), "200 cards to Silver")
        self.assertEqual(line(299), "1 cards to Silver")
        self.assertEqual(line(300), "300 cards to Gold")
        self.assertEqual(line(600), "every chest open")  # Gold is the free top tier
        self.assertEqual(line(5000), "every chest open")
        self.assertEqual(line(600, pro=True), "400 cards to Diamond")
        self.assertEqual(line(1000, pro=True), "200 cards to Mythic")
        self.assertEqual(line(1199, pro=True), "1 cards to Mythic")
        self.assertEqual(line(1200, pro=True), "every chest open")
        self.assertEqual(panel.next_chest(80, False, opened=[100]), {"name": "Silver", "at": 300, "lore": 40})
        self.assertEqual(panel.cards_line({"cards": 212}), "212 cards")  # tiers not known yet

    def test_minute_hints(self):
        self.assertEqual(panel.minutes_hint({"minutes": 42, "chests": [10, 30]}), ("18 min to", "next chest"))
        self.assertEqual(panel.minutes_hint({"minutes": 0}), ("10 min to", "next chest"))
        self.assertEqual(panel.minutes_hint({"minutes": 95, "chests": [10, 30, 60, 90]}), ("all 4 chests", "earned"))

    def test_level_from_xp(self):
        self.assertEqual(panel.level_from_xp(0), (1, 0, 50))
        self.assertEqual(panel.level_from_xp(49), (1, 49, 50))
        self.assertEqual(panel.level_from_xp(50), (2, 0, 100))
        self.assertEqual(panel.level_from_xp(150), (3, 0, 150))
        self.assertEqual(panel.level_from_xp(10 ** 12)[0] > 100, True)

    def test_yesterday_reads_zero_but_level_and_wallet_stay(self):
        c = panel.cache_from_reply(full_reply(NOW_S - 86400), None, -420, 4, NOW_S - 86400)
        v = panel.view(linked(c), NOW_S)
        self.assertEqual((v["minutes"], v["knowledge"], v["cards"], v["chests"], v["level"], v["gold"]),
                         (0, 0, 0, [], 7, 12345))
        self.assertEqual(v["chest"], {"name": "Bronze", "at": 100, "lore": 20})  # a fresh day
        # one day on: the streak still stands (today not studied yet) and the week slides
        self.assertEqual(v["streak"], 12)
        self.assertEqual(v["week"], [True, True, True, True, True, True, False])
        # news counts down: a day later the Barracks is done and the shield is gone
        kinds = {n["kind"]: n for n in v["news"]}
        self.assertNotIn("shield", kinds)
        self.assertEqual(kinds["upgrade"]["left_min"], 0)
        self.assertIn("upgrade done", panel.render(v, "", collapsed=False))
        # two days on: the streak broke
        self.assertEqual(panel.view(linked(c), NOW_S + 86400)["streak"], 0)

    def test_junk_is_missing_not_shown(self):
        bad = {"today": {"day": "x", "credited_min": -5, "ramp_min": "90", "knowledge": True, "chests": [7, "10", 30],
                         "cards": None, "card_chests": [100, 5]},
               "xp": "lots", "gold": float("nan"), "name": "   ", "builder_free": "yes",
               "streak": {"days": -1, "week": [1, 2]}, "news": [{"kind": "nuke"}, {"kind": "upgrade", "k": 99,
                                                                                     "name": "x", "left_min": 1},
                                                                    {"kind": "shield", "hours": 0}, "x",
                                                                    {"kind": "raided", "gold": "<b>"}]}
        c = panel.cache_from_reply(bad, today_day(), -420, 4, NOW_S)
        self.assertEqual(c["chests"], [30])
        self.assertEqual(c["card_chests"], [100])
        self.assertEqual(c["news"], [])
        for k in ("xp", "gold", "name", "builder_free", "streak", "knowledge"):
            self.assertNotIn(k, c)
        v = panel.view(linked(c), NOW_S)
        self.assertEqual(v, {"linked": True, "minutes": 0, "cap": 90, "pro": False, "chests": [30], "news": []})
        self.assertIsNone(panel.cache_from_reply("oops", 1, 0, 4))
        self.assertEqual(panel.view(None), {"linked": False})
        self.assertEqual(panel.view({"device_key": "k", "panel": "bad"}), {"linked": True})
        h = panel.render(panel.view({"device_key": "k"}), WEB)
        self.assertIn("Loading your village", h)  # v6: the panel refresh fills it without a send
        self.assertIn("Loading your village", panel.render(panel.view({"device_key": "k"}), WEB, collapsed=True))
        self.assertNotIn("after the next send", h)

    def test_unlinked_offers_link(self):
        for collapsed in (True, False):
            h = panel.render(panel.view({}), WEB, collapsed=collapsed)
            self.assertIn("pycmd('stonehaven:link')", h)
            self.assertNotIn("stonehaven:village", h)
            self.assertNotIn("stonehaven:pro", h)
            self.assertIn("Link Stonehaven", h)


class Html(unittest.TestCase):
    def full(self):
        v = panel.view(linked(panel.cache_from_reply(full_reply(), None, -420, 4, NOW_S)), NOW_S)
        v["name"] = '<img src=x onerror="alert(1)">'
        v["news"][3]["name"] = "<b>x</b>"
        return panel.render(v, '/_addons/stonehaven/web/"x/', collapsed=False)

    def test_self_contained_and_scoped(self):
        for h in (self.full(), panel.render(panel.view({}), WEB),
                  panel.render(panel.view(linked(panel.cache_from_reply(full_reply(), None, -420, 4, NOW_S)), NOW_S),
                               WEB, collapsed=True)):
            self.assertTrue(h.startswith('<div id="stonehaven-panel" class="sh-'))
            self.assertEqual(h.count("<div"), h.count("</div>"))
            self.assertNotIn("<script", h.lower())
            # no external fetches: pictures and fonts are the add-on's own /_addons/ files; the wood grain is an
            # inline data: SVG (its xmlns is a name, never fetched)
            self.assertNotIn("http", re.sub(r"url\(\"data:[^\"]*\"\)", "", h))
            self.assertNotIn(" id=", body(h).replace('id="stonehaven-panel"', ""))  # no ids to clash with
            css = h.split("<style>")[1].split("</style>")[0]
            css = re.sub(r"/\*.*?\*/", "", re.sub(r"@font-face\{[^}]*\}", "", css), flags=re.S)
            css = re.sub(r"@keyframes[^{]*\{(?:[^{}]*\{[^}]*\})*[^}]*\}", "", css)
            # @media blocks (the narrow-width rules) are unwrapped: every rule inside must be scoped too
            css = re.sub(r"@media[^{]*\{((?:[^{}]*\{[^}]*\})*)\s*\}", r"\1", css)
            self.assertNotIn("@media", css)
            for rule in css.split("}"):
                sel = rule.split("{")[0].strip()
                if sel:
                    for one in sel.split(","):
                        self.assertTrue(one.strip().startswith("#stonehaven-panel"), one)
            # every class in the markup is ours
            for cls in re.findall(r'class="([^"]*)"', body(h)):
                for name in cls.split():
                    self.assertTrue(name.startswith("sh-"), name)
        h = self.full()
        self.assertNotIn("<img src=x", h)  # escaped
        self.assertNotIn("<b>x</b>", h)
        self.assertIn('stonehaven/web/&quot;x/village.png"', h)
        for cmd in re.findall(r"pycmd\('([^']*)'\)", h):
            self.assertIn(cmd, ("stonehaven:village", "stonehaven:collapse", "stonehaven:pro"))

    def test_pictures_and_fonts_ship(self):
        h = panel.render(panel.view(linked(panel.cache_from_reply(full_reply(), None, -420, 4, NOW_S)), NOW_S), WEB,
                         collapsed=False) + panel.render(panel.view(linked(panel.cache_from_reply(
                             full_reply(), None, -420, 4, NOW_S)), NOW_S), WEB, collapsed=True)
        files = set(re.findall(re.escape(WEB) + r"([\w.-]+)", h))
        files |= {i + ".png" for i in panel.KIND_ICONS}
        for f in sorted(files):
            self.assertTrue(os.path.isfile(os.path.join(SRC, "web", f)), f)
        self.assertEqual(len(panel.KIND_ICONS), 20)  # economy.rs KINDS

    def test_python_39_syntax(self):
        import ast
        for f in ("panel.py", "addon.py", "core.py", "qr.py", "revfilter.py", "__init__.py"):
            ast.parse(open(os.path.join(SRC, f)).read(), f, feature_version=(3, 9))

    def test_update_js_is_in_place(self):
        js = panel.update_js(self.full())
        self.assertNotIn("</", js)  # can't end a <script> early
        self.assertIn("getElementById(\"stonehaven-panel\")", js)
        self.assertIn("outerHTML=", js)
        self.assertIn("insertAdjacentHTML('afterend'", js)  # v6: right after the deck table, before other add-ons
        self.assertIn(":scope > table", js)
        self.assertNotIn("'beforeend'", js)
        self.assertNotIn("location", js)
        self.assertIn("e.remove()", panel.update_js(None))
        lit = js[js.index("outerHTML=") + len("outerHTML="):js.index(";return;")]
        self.assertEqual(json.loads(lit.replace("<\\/", "</")), self.full())


# ---------------------------------------------------------------- addon.py against a stub aqt
class FakeHooks:
    def __init__(self):
        self.lists = {}

    def __getattr__(self, name):
        if name.startswith("__"):
            raise AttributeError(name)
        return self.lists.setdefault(name, [])


def load_addon(config):
    hooks = FakeHooks()
    mw = mock.MagicMock()
    mw.pm.name = "User 1"
    mw.state = "deckBrowser"
    store = {"c": config}
    mw.addonManager.getConfig.side_effect = lambda m: json.loads(json.dumps(store["c"]))
    mw.addonManager.writeConfig.side_effect = lambda m, c: store.update(c=json.loads(json.dumps(c)))
    mw.addonManager.addonsFolder.return_value = "/nonexistent"
    aqt = types.ModuleType("aqt")
    aqt.mw, aqt.gui_hooks = mw, hooks
    mods = {"aqt": aqt, "aqt.operations": mock.MagicMock(), "aqt.qt": mock.MagicMock(), "aqt.utils": mock.MagicMock()}
    patch = mock.patch.dict(sys.modules, mods)  # stays on for the test (the glue imports openLink lazily)
    patch.start()
    sys.modules.pop("stonehaven.addon", None)
    import importlib
    addon = importlib.import_module("stonehaven.addon")
    addon.setup()
    return addon, mw, hooks, store, patch


class Fut:
    def __init__(self, fn):
        try:
            self.v, self.e = fn(), None
        except Exception as e:
            self.v, self.e = None, e

    def result(self):
        if self.e:
            raise self.e
        return self.v


class GlueV6(unittest.TestCase):
    """v6 (owner 12-08): the board opens expanded once, then the arrow's choice rules; the panel refresh fills the
    numbers without a send; it is silent on every failure, unlinks on 401, never overwrites a newer send reply."""

    def load(self, config):
        a, mw, hooks, store, patch = load_addon(config)
        self.addCleanup(patch.stop)
        a._bg = lambda task, done: done(Fut(task))  # run the background work inline
        return a, mw, store

    def render(self, a):
        c = Content("")
        a._on_deck_browser_render(None, c)
        return c.stats

    def test_v1_user_opens_expanded_and_stays_expanded(self):
        a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k"}}})  # v1 config: no panel keys
        self.assertIn('class="sh-open"', self.render(a))
        self.assertEqual((store["c"]["panel_v6_opened"], store["c"]["panel_collapsed"]), (True, False))
        self.assertIn('class="sh-open"', self.render(a))  # the next redraw (after studying) doesn't collapse it

    def test_v5_saved_default_collapsed_still_opens_once(self):
        a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k"}}, "panel_collapsed": True})
        self.assertIn('class="sh-open"', self.render(a))
        a._on_js_message((False, None), "stonehaven:collapse", None)
        self.assertIn('class="sh-collapsed"', self.render(a))  # their choice now rules
        self.assertIs(store["c"]["panel_v6_opened"], True)

    def test_collapse_before_any_render_is_kept(self):
        a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k"}}})
        a._on_js_message((False, None), "stonehaven:collapse", None)
        self.assertIn('class="sh-collapsed"', self.render(a))

    def test_refresh_fills_the_panel_without_a_send(self):
        a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k", "rollover_hour": 4}},
                                  "panel_v6_opened": True, "panel_collapsed": False})
        self.assertIn("Loading your village", self.render(a))
        r = reply(time.time(), cards=40)
        r["gold"] = 4321
        with mock.patch.object(a.core, "post", return_value=(200, r)) as post:
            a._panel_fetch()
        body = post.call_args[0][0]
        self.assertEqual((body["action"], body["key"], body["addon_version"]), ("panel", "k", a.core.local_version()))
        link = store["c"]["profiles"]["User 1"]
        self.assertEqual((link["panel"]["cards"], link["panel"]["gold"]), (40, 4321))
        self.assertNotIn("last_error", link)
        self.assertIn("4,321", mw.deckBrowser.web.eval.call_args[0][0])
        self.assertNotIn("Loading your village", self.render(a))
        mw.deckBrowser.refresh.assert_not_called()

    def test_refresh_is_silent_on_failures(self):
        for result in ((400, {"error": "unknown action"}), (429, {"error": "slow down"}), (500, None)):
            a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k"}}, "panel_v6_opened": True})
            with mock.patch.object(a.core, "post", return_value=result):
                a._panel_fetch()
            self.assertEqual(store["c"]["profiles"]["User 1"], {"device_key": "k"}, result)
            self.assertFalse(a._state["panel_busy"])
        a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k"}}, "panel_v6_opened": True})
        with mock.patch.object(a.core, "post", side_effect=a.core.Offline("no network")):
            a._panel_fetch()
        self.assertEqual(store["c"]["profiles"]["User 1"], {"device_key": "k"})
        self.assertFalse(a._state["panel_busy"])

    def test_refresh_retries_once_after_a_429(self):
        a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k"}}, "panel_v6_opened": True})
        timers = []
        a.QTimer.singleShot = lambda ms, fn: timers.append((ms, fn))
        r = reply(time.time(), cards=7)
        with mock.patch.object(a.core, "post", side_effect=[(429, {"error": "slow down", "retry_ms": 55_000}),
                                                         (429, {"error": "slow down", "retry_ms": 55_000}), (200, r)]):
            a._panel_fetch()
            a._panel_fetch()  # a second refusal while a retry is pending adds no second timer
            self.assertEqual([t[0] for t in timers], [56_000])
            timers[0][1]()  # the retry fires and fills the panel
        self.assertEqual(store["c"]["profiles"]["User 1"]["panel"]["cards"], 7)
        self.assertFalse(a._state["panel_retry"])

    def test_refresh_401_unlinks_like_a_send(self):
        a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k"}}, "panel_v6_opened": True})
        with mock.patch.object(a.core, "post", return_value=(401, {"error": "this add-on isn't paired any more"})):
            a._panel_fetch()
        link = store["c"]["profiles"]["User 1"]
        self.assertEqual((link["device_key"], link["unpaired_reason"]), (None, "this add-on isn't paired any more"))

    def test_refresh_never_overwrites_a_newer_send_reply(self):
        a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k"}}, "panel_v6_opened": True})

        def slow(body):
            a._state["send_gen"] += 1  # a send's reply landed while the refresh was in flight
            return 200, reply(time.time(), cards=1)
        with mock.patch.object(a.core, "post", side_effect=slow):
            a._panel_fetch()
        self.assertNotIn("panel", store["c"]["profiles"]["User 1"])

    def test_refresh_skips_while_busy_or_unlinked(self):
        a, mw, store = self.load({"profiles": {"User 1": {"device_key": "k"}}, "panel_v6_opened": True})
        with mock.patch.object(a.core, "post") as post:
            a._state["busy"] = True
            a._panel_fetch()
            a._state["busy"] = False
            a._state["panel_busy"] = True
            a._panel_fetch()
            a._state["panel_busy"] = False
            store["c"]["profiles"]["User 1"]["device_key"] = None
            a._panel_fetch()
        post.assert_not_called()


class Content:
    def __init__(self, stats):
        self.tree, self.stats = "<tr>deck tree</tr>", stats


class Glue(unittest.TestCase):
    def setUp(self):
        self.cache = panel.cache_from_reply(reply(time.time()), None, -420, 4)
        self.addon, self.mw, self.hooks, self.store, patch = load_addon(
            {"profiles": {"User 1": {"device_key": "k", "panel": self.cache}},
             "panel_v6_opened": True, "panel_collapsed": True})  # a user who chose the bar
        self.addCleanup(patch.stop)

    def test_registered_late_and_once(self):
        a, h = self.addon, self.hooks
        self.assertEqual(h.deck_browser_will_render_content, [])  # not at import / setup
        self.assertIn(a._on_js_message, h.webview_did_receive_js_message)
        with mock.patch.object(a, "_schedule"), mock.patch.object(a, "_check_update"):
            a._on_profile_open()
            a._on_profile_open()  # a second profile open doesn't add a second hook
        self.assertEqual(h.deck_browser_will_render_content, [a._on_deck_browser_render])
        self.mw.addonManager.setWebExports.assert_called_once()
        self.assertEqual(self.mw.addonManager.setWebExports.call_args[0][1], r"web/.*\.(png|ttf)")

    def test_goes_first_under_the_deck_list(self):
        a = self.addon
        c = Content("<div id='other-addon'>replaced stats</div>")
        a._on_deck_browser_render(None, c)
        self.assertTrue(c.stats.startswith('<div id="stonehaven-panel" class="sh-collapsed">'))
        self.assertTrue(c.stats.endswith("<div id='other-addon'>replaced stats</div>"))  # theirs kept whole, after ours
        self.assertIn('41</span><small>/ 90 min</small>', c.stats)  # the bar is the default
        self.assertIn("/_addons/stonehaven/web/village.png", c.stats)
        self.assertEqual(c.tree, "<tr>deck tree</tr>")
        c = Content(None)  # another add-on blanked stats
        a._on_deck_browser_render(None, c)
        self.assertIn("stonehaven-panel", c.stats)

    def test_a_failure_adds_nothing_and_never_raises(self):
        a = self.addon
        self.mw.addonManager.getConfig.side_effect = RuntimeError("config broke")
        c = Content("stats")
        a._on_deck_browser_render(None, c)
        self.assertEqual(c.stats, "stats")
        with mock.patch.object(a.panel, "render", side_effect=ValueError("x")):
            self.mw.addonManager.getConfig.side_effect = lambda m: json.loads(json.dumps(self.store["c"]))
            c = Content("stats")
            a._on_deck_browser_render(None, c)
            self.assertEqual(c.stats, "stats")
            a._panel_refresh()  # no raise
        self.mw.deckBrowser.web.eval.side_effect = RuntimeError("webview gone")
        a._panel_refresh()  # no raise

    def test_guards_profile_and_collection(self):
        a = self.addon
        self.mw.col = None
        c = Content("s")
        a._on_deck_browser_render(None, c)
        self.assertEqual(c.stats, "s")
        self.mw.col = object()
        self.mw.pm.name = None
        a._on_deck_browser_render(None, c)
        self.assertEqual(c.stats, "s")

    def test_off_switch(self):
        a = self.addon
        self.store["c"]["show_panel"] = False
        c = Content("s")
        a._on_deck_browser_render(None, c)
        self.assertEqual(c.stats, "s")
        a._panel_refresh()
        self.assertIn("e.remove()", self.mw.deckBrowser.web.eval.call_args[0][0])
        a._toggle_panel(True)
        self.assertTrue(self.store["c"]["show_panel"])
        self.assertIn("outerHTML", self.mw.deckBrowser.web.eval.call_args[0][0])
        self.assertIn("User 1", self.store["c"]["profiles"])  # toggling keeps the link
        # Existing installs have no "show_panel" key: on by default.
        self.store["c"].pop("show_panel")
        self.assertTrue(a.panel_on())

    def test_js_messages_pass_through(self):
        a = self.addon
        for handled in ((False, None), (True, "other add-on's result"), (True, None)):
            for msg in ("ankihub:open", "open:123", "", "stonehaven", None, 5):
                self.assertIs(a._on_js_message(handled, msg, object()), handled)
        with mock.patch.object(a, "_link_window") as lw:
            self.assertEqual(a._on_js_message((False, None), "stonehaven:link", None), (True, None))
            lw.assert_called_once()
        with mock.patch.object(a, "open_village") as ov:
            self.assertEqual(a._on_js_message((False, None), "stonehaven:village", None), (True, None))
            ov.assert_called_once_with()
        self.assertEqual(a._on_js_message((False, None), "stonehaven:unknown", None), (True, None))
        with mock.patch.object(a, "_link_window", side_effect=RuntimeError("x")):
            self.assertEqual(a._on_js_message((False, None), "stonehaven:link", None), (True, None))

    def test_open_village_defaults_to_the_browser(self):
        a = self.addon
        link = sys.modules["aqt.utils"].openLink
        with mock.patch.object(a, "VillageWindow") as vw:
            self.assertIsNone(a.open_village())  # default: the player's browser
            link.assert_called_once_with(a.core.GAME_URL)
            vw.assert_not_called()
            self.store["c"]["village_in_anki"] = True
            with mock.patch.object(a, "window_supported", return_value=False):  # Qt 6.2 (Anki 2.1.50)
                a.open_village()
            vw.assert_not_called()
            self.assertEqual(link.call_count, 2)
            with mock.patch.object(a, "window_supported", return_value=True):
                w = a.open_village()
            vw.assert_called_once_with(a.core.GAME_URL)
            w.show.assert_called_once()
        self.assertIs(json.load(open(os.path.join(SRC, "config.json")))["village_in_anki"], False)

    def test_profile_close_never_raises(self):
        a = self.addon
        dead = mock.MagicMock()
        dead.isVisible.side_effect = RuntimeError("wrapped C/C++ object has been deleted")
        a._state["village"] = dead
        a._state["window"] = None
        a._on_profile_close()  # no raise
        self.assertIsNone(a._state["village"])
        dead.close.assert_not_called()

    def test_updates_in_place_only_on_the_deck_list(self):
        a = self.addon
        web = self.mw.deckBrowser.web
        a._panel_refresh()
        js = web.eval.call_args[0][0]
        self.assertIn("outerHTML", js)
        web.eval.reset_mock()
        for state in ("review", "overview", "profileManager"):
            self.mw.state = state
            a._panel_refresh()
        web.eval.assert_not_called()
        self.mw.deckBrowser.refresh.assert_not_called()

    def test_send_reply_updates_cache_and_panel(self):
        a = self.addon
        r = reply(time.time(), cards=120, card_chests=[100])
        r["xp"] = 75
        res = {"sent": 5, "status": 200, "resp": r, "error": None, "unpaired": False, "retry_s": None}
        a._record(res, "User 1", {"anki_day": 1, "utc_offset_min": -420, "rollover_hour": 4})
        link = self.store["c"]["profiles"]["User 1"]
        self.assertEqual((link["panel"]["cards"], link["panel"]["xp"]), (120, 75))
        js = self.mw.deckBrowser.web.eval.call_args[0][0]
        self.assertIn('180<\\/span><small>cards to Silver', js)
        self.assertIn('Level<\\/small><span class=\\"sh-num\\">2<\\/span>', js)
        self.mw.deckBrowser.refresh.assert_not_called()

    def test_collapse_is_remembered_and_in_place(self):
        a = self.addon
        self.assertEqual(a._on_js_message((False, None), "stonehaven:collapse", None), (True, None))
        self.assertIs(self.store["c"]["panel_collapsed"], True)
        self.assertIn("sh-collapsed", self.mw.deckBrowser.web.eval.call_args[0][0])
        c = Content("")
        a._on_deck_browser_render(None, c)
        self.assertIn("sh-collapsed", c.stats)
        a._on_js_message((False, None), "stonehaven:expand", None)
        self.assertIs(self.store["c"]["panel_collapsed"], False)
        self.assertIn("sh-open", self.mw.deckBrowser.web.eval.call_args[0][0])
        self.assertIn("User 1", self.store["c"]["profiles"])
        self.mw.deckBrowser.refresh.assert_not_called()

    def test_iframe_off_by_default(self):
        a = self.addon
        self.store["c"]["panel_collapsed"] = False  # the board (the bar never has the game in it)
        c = Content("")
        a._on_deck_browser_render(None, c)
        self.assertNotIn("<iframe", c.stats)
        self.store["c"]["village_iframe"] = "yes"  # only a real true turns it on
        c = Content("")
        a._on_deck_browser_render(None, c)
        self.assertNotIn("<iframe", c.stats)
        self.store["c"]["village_iframe"] = True
        c = Content("")
        a._on_deck_browser_render(None, c)
        self.assertIn(f'<iframe src="{a.core.GAME_URL}"', c.stats)
        defaults = json.load(open(os.path.join(SRC, "config.json")))
        self.assertIs(defaults["village_iframe"], False)
        self.assertIs(defaults["panel_collapsed"], False)  # v6: the board first (owner 12-08)
        self.assertIs(defaults["panel_v6_opened"], False)

    def test_see_pro_opens_the_explainer_and_only_notes_interest_locally(self):
        a = self.addon
        with mock.patch.object(a, "pro_window") as pw:
            self.assertEqual(a._on_js_message((False, None), "stonehaven:pro", None), (True, None))
            pw.assert_called_once_with()
        self.assertIsNone(a.pro_interest())
        a.note_pro_interest()
        first = self.store["c"]["pro_interest_s"]
        self.assertIsInstance(first, int)
        a.note_pro_interest()  # a second tap keeps the first time
        self.assertEqual(self.store["c"]["pro_interest_s"], first)
        self.assertIn("User 1", self.store["c"]["profiles"])  # the link is untouched
        d = a.pro_window()  # builds against the stub Qt without raising
        self.assertIsNotNone(d)
        for word in ("price", "$", "buy", "missed", "you lose"):
            self.assertNotIn(word, (a.PRO_TEXT + a.PRO_THANKS).lower())
        self.assertIn("coming soon", a.PRO_TEXT.lower())
        src = open(os.path.join(SRC, "addon.py")).read()
        block = src[src.index("def pro_interest"):src.index("def _web_classes")]
        for net in ("urlopen", "core.post", "requests", "http"):
            self.assertNotIn(net, block)

    def test_sync_is_debounced(self):
        a = self.addon
        self.assertIn(a._panel_after_sync, self.hooks.sync_did_finish)
        for _ in range(5):
            a._panel_after_sync()
        timer = a._state["panel_timer"]
        self.assertEqual(timer.start.call_count, 5)  # one single-shot timer, restarted
        timer.setSingleShot.assert_called_once_with(True)
        self.mw.deckBrowser.web.eval.assert_not_called()  # nothing drawn until it fires

    def test_source_rules(self):
        src = open(os.path.join(SRC, "addon.py")).read()
        self.assertNotIn("deckBrowser.refresh", src)
        hook = src[src.index("def _on_deck_browser_render"):src.index("def _panel_refresh")]
        self.assertNotIn("urlopen", hook)
        self.assertNotIn("sqlite", hook.lower())
        self.assertNotIn("_store(", src[src.index("# ---------------------------------------------------------------- the home-screen panel"):
                                         src.index("def _on_profile_close")])
        setup = src[src.index("def setup():"):]
        self.assertNotIn("deck_browser_will_render_content", setup)


    # ------------------------------------------------------------ v5: the "Update ready" line in the panel
    def test_update_found_shows_in_place_and_download_opens_the_kept_link(self):
        a = self.addon
        url = "https://example.invalid/stonehaven.ankiaddon"
        fut = mock.MagicMock()
        fut.result.return_value = {"version": 99, "url": url}
        with mock.patch.object(a, "_bg", side_effect=lambda task, done: done(fut)), \
                mock.patch.object(a, "_update_notice") as notice:
            a._check_update()
        notice.assert_called_once()  # the once-a-day dialog is kept
        js = self.mw.deckBrowser.web.eval.call_args[0][0]
        self.assertIn("Update ready:", js)
        self.assertIn("Stonehaven v99", js)
        self.assertIn("stonehaven:update", js)
        self.assertNotIn(url, js)  # the page never carries the link; the add-on keeps it
        self.mw.deckBrowser.refresh.assert_not_called()
        # "Later" today: the dialog doesn't come back, the strip stays (bar, board, and every redraw).
        with mock.patch.object(a, "_bg", side_effect=lambda task, done: done(fut)), \
                mock.patch.object(a, "_update_notice") as notice:
            a._check_update()
        notice.assert_not_called()
        for collapsed in (True, False):
            self.store["c"]["panel_collapsed"] = collapsed
            c = Content("")
            a._on_deck_browser_render(None, c)
            self.assertIn("Then double-click the downloaded file and restart Anki.", c.stats)
        link = sys.modules["aqt.utils"].openLink
        link.reset_mock()
        self.assertEqual(a._on_js_message((False, None), "stonehaven:update", None), (True, None))
        link.assert_called_once_with(url)

    def test_no_update_no_strip_and_download_does_nothing(self):
        a = self.addon
        fut = mock.MagicMock()
        fut.result.return_value = None
        with mock.patch.object(a, "_bg", side_effect=lambda task, done: done(fut)), \
                mock.patch.object(a, "_update_notice") as notice:
            a._check_update()
        notice.assert_not_called()
        c = Content("")
        a._on_deck_browser_render(None, c)
        self.assertNotIn('class="sh-upd"', c.stats)
        self.assertNotIn("Update ready:", c.stats)
        link = sys.modules["aqt.utils"].openLink
        link.reset_mock()
        a._on_js_message((False, None), "stonehaven:update", None)
        link.assert_not_called()
        # A kept update that isn't newer than the installed add-on (installed meanwhile) shows nothing.
        a._state["update_ready"] = {"version": a.core.local_version(), "url": "https://example.invalid/x"}
        c = Content("")
        a._on_deck_browser_render(None, c)
        self.assertNotIn("Update ready:", c.stats)
        a._on_js_message((False, None), "stonehaven:update", None)
        link.assert_not_called()
        a._state["update_ready"] = {"version": 99, "url": "http://evil.example/x"}  # never a non-https link
        a._on_js_message((False, None), "stonehaven:update", None)
        link.assert_not_called()


class UpdateStrip(unittest.TestCase):
    URL = "https://stonehaven.example/stonehaven.ankiaddon"

    def test_shown_with_a_newer_version_in_every_state(self):
        u = {"version": 6, "url": self.URL}
        v = panel.view(linked(panel.cache_from_reply(full_reply(), None, -420, 4, NOW_S)), NOW_S)
        for view, collapsed in ((v, True), (v, False), ({"linked": False}, True), ({"linked": False}, False)):
            h = panel.render(view, WEB, collapsed=collapsed, update=u, current=5)
            self.assertIn('<div class="sh-upd"><span><b>Update ready:</b> Stonehaven v6</span>', h)
            self.assertIn("pycmd('stonehaven:update')", h)
            self.assertIn(">Download</button>", h)
            self.assertIn("Then double-click the downloaded file and restart Anki.", h)
            self.assertNotIn(self.URL, h)

    def test_hidden_otherwise(self):
        v = panel.view(linked(panel.cache_from_reply(full_reply(), None, -420, 4, NOW_S)), NOW_S)
        for u, cur in ((None, 5), ({"version": 5, "url": self.URL}, 5), ({"version": 4, "url": self.URL}, 5),
                       ({"version": 6, "url": self.URL}, None), ({"version": True, "url": self.URL}, 0),
                       ({"version": "6", "url": self.URL}, 5), ({"version": 6}, 5), ([6, self.URL], 5), ("x", 5)):
            for collapsed in (True, False):
                self.assertNotIn("sh-upd\"", panel.render(v, WEB, collapsed=collapsed, update=u, current=cur), (u, cur))
            self.assertIsNone(panel.update_ready(u, cur))
        self.assertNotIn('class="sh-upd"', panel.render(v, WEB))  # the default: no strip

    def test_non_https_url_refused(self):
        for url in ("http://stonehaven.example/x.ankiaddon", "javascript:alert(1)", "file:///etc/passwd",
                    "HTTPS://x", " https://x", "https://x/a b", "https://x/\n", "//x", "", 7, None):
            self.assertIsNone(panel.update_ready({"version": 6, "url": url}, 5), url)
            self.assertEqual(panel.update_strip({"version": 6, "url": url}, 5), "", url)
        self.assertEqual(panel.update_ready({"version": 6, "url": self.URL}, 5), {"version": 6, "url": self.URL})

    def test_html_escaped(self):
        class Sneaky(int):  # an int whose text is markup: only ever printed escaped
            def __str__(self):
                return '6<script>x</script>"'
            __format__ = lambda self, spec: str(self)  # noqa: E731
        h = panel.update_strip({"version": Sneaky(6), "url": self.URL + '"><img/src=x/onerror=alert(1)>'}, 5)
        self.assertNotIn("<script>", h)
        self.assertNotIn("<img", h)
        self.assertIn("6&lt;script&gt;x&lt;/script&gt;&quot;", h)
        self.assertNotIn("onerror", h)  # the link never goes into the page at all
        js = panel.update_js(panel.render({"linked": False}, WEB, update={"version": 6, "url": self.URL}, current=5))
        self.assertNotIn("</", js)  # the in-place update stays one script-safe string


class Package(unittest.TestCase):
    def test_version_6_and_image(self):
        m = json.load(open(os.path.join(SRC, "manifest.json")))
        self.assertEqual((m["version"], m["human_version"]), (6, "6"))
        img = os.path.join(SRC, "web", "village.png")
        self.assertLess(os.path.getsize(img), 150_000)
        self.assertEqual(open(img, "rb").read(8), b"\x89PNG\r\n\x1a\n")
        self.assertIs(json.load(open(os.path.join(SRC, "config.json")))["show_panel"], True)


if __name__ == "__main__":
    unittest.main()
