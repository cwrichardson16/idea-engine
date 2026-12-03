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


class Data(unittest.TestCase):
    def test_live_server_shows_minutes_knowledge_cards_only(self):
        c = panel.cache_from_reply(reply(), today_day(), -420, 4, NOW_S)
        v = panel.view(linked(c), NOW_S)
        self.assertEqual(v, {"linked": True, "minutes": 41, "cap": 90, "chests": [10, 30], "knowledge": 41,
                             "cards": 230})
        h = panel.render(v, WEB)
        self.assertIn("41 / 90 min counted", h)
        self.assertIn("+41 Knowledge", h)
        self.assertIn("230 cards</div>", h)  # no tier server yet: no "to Silver"
        self.assertNotIn(" to ", h.split("230 cards")[1][:20])
        self.assertNotIn('class="sh-lv"', h)  # no level yet
        self.assertNotIn('class="sh-wallet"', h)
        self.assertNotIn('class="sh-nudge"', h)
        self.assertNotIn("This week", h)
        self.assertIn("pycmd('stonehaven:village')", h)
        self.assertIn("Open my village", h)
        self.assertNotIn("<iframe", h)
        # minute chest ticks at 10/30/60/90 of 90 (90 sits on the end, so 3 marks), 10 and 30 opened
        self.assertEqual(h.count('<b class="on"'), 2)
        self.assertEqual(h.count('<b class=""'), 1)

    def test_full_layout_from_the_tier_server(self):
        r = reply(cards=212, card_chests=[100])  # the exact fields claude/lore-hero ed91e51 sends
        r["player"] = {"xp": 149, "name": "Conner"}
        r["wallet"] = {"gold": 12345, "grain": 800, "crowns": 25, "knowledge_total": 410, "lore": 60}
        r["builder_free"] = True
        r["rank"] = {"rank": 3, "of": 12, "group": "friends"}  # owner: no rank line, even when sent
        v = panel.view(linked(panel.cache_from_reply(r, None, -420, 4, NOW_S)), NOW_S)
        self.assertEqual((v["cards"], v["chest"], v["level"], v["xp_into"], v["xp_need"], v["name"]),
                         (212, {"name": "Silver", "at": 300, "lore": 40}, 2, 99, 100, "Conner"))
        h = panel.render(v, WEB)
        self.assertIn('<div class="sh-name">Conner</div>', h)
        self.assertIn('<span class="sh-lv">2</span>', h)
        self.assertIn("99 / 100 XP", h)
        self.assertIn("212 cards, 88 to Silver (40 Lore)", h)
        self.assertIn("width:71%", h)  # 212 of 300
        for icon, val in (("coin", "12,345"), ("wheat", "800"), ("crown", "25"), ("scroll", "410"), ("study", "60")):
            self.assertIn(f'src="{WEB}{icon}.png" alt="">{val}', h)
        self.assertIn("Builder free", h)
        self.assertNotIn("This week", h)
        self.assertNotIn("of 12", h)
        self.assertNotIn("rank", v)
        order = [h.index(s) for s in ('class="sh-name"', "min counted", "to Silver", 'class="sh-wallet"', "Builder free",
                                      "Open my village")]
        self.assertEqual(order, sorted(order))
        r["upgrade_ready"] = True
        v = panel.view(linked(panel.cache_from_reply(r, None, -420, 4, NOW_S)), NOW_S)
        self.assertEqual(v["nudge"], "Upgrade ready")

    def test_collapsed_is_one_row(self):
        r = reply(cards=212)
        r["xp"] = 149
        v = panel.view(linked(panel.cache_from_reply(r, None, -420, 4, NOW_S)), NOW_S)
        h = panel.render(v, WEB, collapsed=True)
        self.assertIn('class="sh-collapsed"', h)
        self.assertIn("41/90 min", h)
        self.assertIn("212 cards", h)
        self.assertIn("pycmd('stonehaven:expand')", h)
        self.assertIn("Open my village", h)
        for gone in ("sh-wallet", "sh-bar\"", "sh-name", "<iframe"):
            self.assertNotIn(gone, h.split("</style>")[1])
        self.assertIn("pycmd('stonehaven:collapse')", panel.render(v, WEB))

    def test_iframe_only_when_asked(self):
        v = {"linked": True, "minutes": 1}
        self.assertNotIn("<iframe", panel.render(v, WEB))
        h = panel.render(v, WEB, iframe_url="https://example.invalid/")
        self.assertIn('<iframe src="https://example.invalid/"', h)
        self.assertNotIn("<iframe", panel.render(v, WEB, collapsed=True, iframe_url="https://example.invalid/"))
        self.assertNotIn("<iframe", panel.render({"linked": False}, WEB, iframe_url="https://example.invalid/"))

    def test_all_chests_open(self):
        r = reply(cards=1300, ramp_min=180, level=7, xp_into=20, xp_need=350)
        v = panel.view(linked(panel.cache_from_reply(r, None, -420, 4, NOW_S)), NOW_S)
        self.assertEqual((v["chest"], v["level"], v["xp_into"], v["xp_need"]), (None, 7, 20, 350))
        self.assertIn("1,300 cards, every chest open", panel.render(v, ""))

    def test_card_tier_boundaries(self):
        def line(cards, pro=False):
            r = reply(cards=cards, ramp_min=180 if pro else 90)
            return panel.cards_line(panel.view(linked(panel.cache_from_reply(r, None, 0, 4, NOW_S)), NOW_S))
        self.assertEqual(line(0), "0 cards, 100 to Bronze (20 Lore)")
        self.assertEqual(line(99), "99 cards, 1 to Bronze (20 Lore)")
        self.assertEqual(line(100), "100 cards, 200 to Silver (40 Lore)")
        self.assertEqual(line(230), "230 cards, 70 to Silver (40 Lore)")
        self.assertEqual(line(299), "299 cards, 1 to Silver (40 Lore)")
        self.assertEqual(line(300), "300 cards, 300 to Gold (80 Lore)")
        self.assertEqual(line(599), "599 cards, 1 to Gold (80 Lore)")
        self.assertEqual(line(600), "600 cards, every chest open")  # Gold is the free top tier
        self.assertEqual(line(5000), "5,000 cards, every chest open")
        self.assertEqual(line(600, pro=True), "600 cards, 400 to Diamond (70 Lore)")
        self.assertEqual(line(999, pro=True), "999 cards, 1 to Diamond (70 Lore)")
        self.assertEqual(line(1000, pro=True), "1,000 cards, 200 to Mythic (70 Lore)")
        self.assertEqual(line(1199, pro=True), "1,199 cards, 1 to Mythic (70 Lore)")
        self.assertEqual(line(1200, pro=True), "1,200 cards, every chest open")
        self.assertEqual(line(9999, pro=True), "9,999 cards, every chest open")
        # a chest the server already paid is never "next" (e.g. a flagged day halved the count afterwards)
        self.assertEqual(panel.next_chest(80, False, opened=[100]), {"name": "Silver", "at": 300, "lore": 40})
        # without the tier server's `cards`, no chest line at all
        v = panel.view(linked(panel.cache_from_reply(reply(), None, 0, 4, NOW_S)), NOW_S)
        self.assertNotIn("chest", v)

    def test_level_from_xp(self):
        self.assertEqual(panel.level_from_xp(0), (1, 0, 50))
        self.assertEqual(panel.level_from_xp(49), (1, 49, 50))
        self.assertEqual(panel.level_from_xp(50), (2, 0, 100))
        self.assertEqual(panel.level_from_xp(150), (3, 0, 150))
        self.assertEqual(panel.level_from_xp(10 ** 12)[0] > 100, True)

    def test_yesterday_reads_zero_but_level_and_wallet_stay(self):
        r = reply(cards=500, card_chests=[100, 300])
        r["xp"] = 60
        r["gold"] = 9
        c = panel.cache_from_reply(r, None, -420, 4, NOW_S)
        v = panel.view(linked(c), NOW_S + 86_400)
        self.assertEqual((v["minutes"], v["knowledge"], v["cards"], v["chests"], v["level"], v["gold"]),
                         (0, 0, 0, [], 2, 9))
        self.assertEqual(v["chest"], {"name": "Bronze", "at": 100, "lore": 20})  # a fresh day

    def test_junk_is_missing_not_shown(self):
        r = reply(knowledge="lots", cards=True, credited_reviews=-3, card_chests=["x", 7, True],
                  chests="all")
        r["today"].pop("credited_min")
        r["xp"] = float("nan")
        r["gold"] = "12"
        r["name"] = "   "
        r["builder_free"] = "yes"
        r["rank"] = {"rank": 0}
        c = panel.cache_from_reply(r, None, -420, 4, NOW_S)
        v = panel.view(linked(c), NOW_S)
        self.assertEqual(v, {"linked": True, "minutes": 0, "cap": 90})
        self.assertIsNone(panel.cache_from_reply("oops", 1, 0, 4))
        self.assertEqual(panel.view(None), {"linked": False})
        self.assertEqual(panel.view({"device_key": "k", "panel": "bad"}), {"linked": True})
        h = panel.render({"linked": True}, "")
        self.assertIn("after the next send", h)

    def test_unlinked_offers_link(self):
        h = panel.render(panel.view({}), WEB)
        self.assertIn("pycmd('stonehaven:link')", h)
        self.assertNotIn("stonehaven:village", h)
        h = panel.render(panel.view({"unpaired_reason": "revoked"}), WEB)
        self.assertIn("Link Stonehaven", h)


class Html(unittest.TestCase):
    def full(self):
        return panel.render({"linked": True, "name": "<b>x</b>", "minutes": 1, "cap": 90, "knowledge": 1,
                             "cards": 1, "chest": {"name": "<img src=x onerror=alert(1)>", "at": 9}, "level": 1,
                             "xp_into": 1, "xp_need": 50, "gold": 1, "nudge": "Builder free",
                             "rank": {"rank": 1, "group": "<i>"}}, '/_addons/stonehaven/web/"x/')

    def test_self_contained_and_scoped(self):
        h = self.full()
        self.assertTrue(h.startswith('<div id="stonehaven-panel" class="sh-open">'))
        self.assertEqual(h.count("<div"), h.count("</div>"))
        self.assertNotIn("<script", h.lower())
        self.assertNotIn("http", h)  # no external fetches: pictures and font are the add-on's own /_addons/ files
        css = h[h.index("<style>") + 7:h.index("</style>")]
        css = re.sub(r"@font-face\{[^}]*\}", "", css)
        for rule in re.findall(r"([^{}]+)\{", css):
            for sel in rule.split(","):
                self.assertTrue(sel.strip().startswith("#stonehaven-panel"), sel)
        self.assertNotIn("<img src=x", h)  # escaped
        self.assertNotIn("<b>x</b>", h)
        self.assertNotIn("<i>", h)
        self.assertIn('stonehaven/web/&quot;x/village.png"', h)
        for cmd in re.findall(r"pycmd\('([^']*)'\)", h):
            self.assertIn(cmd, ("stonehaven:village", "stonehaven:collapse"))

    def test_update_js_is_in_place(self):
        js = panel.update_js(self.full())
        self.assertNotIn("</", js)  # can't end a <script> early
        self.assertIn("getElementById(\"stonehaven-panel\")", js)
        self.assertIn("outerHTML=", js)
        self.assertIn("insertAdjacentHTML('beforeend'", js)
        self.assertNotIn("location", js)
        self.assertIn("e.remove()", panel.update_js(None))
        # the HTML round-trips through the JS string literal
        lit = js[js.index("outerHTML=") + len("outerHTML="):js.index(";return;}")]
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


class Content:
    def __init__(self, stats):
        self.tree, self.stats = "<tr>deck tree</tr>", stats


class Glue(unittest.TestCase):
    def setUp(self):
        self.cache = panel.cache_from_reply(reply(time.time()), None, -420, 4)
        self.addon, self.mw, self.hooks, self.store, patch = load_addon(
            {"profiles": {"User 1": {"device_key": "k", "panel": self.cache}}})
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

    def test_appends_after_other_addons(self):
        a = self.addon
        c = Content("<div id='other-addon'>replaced stats</div>")
        a._on_deck_browser_render(None, c)
        self.assertTrue(c.stats.startswith("<div id='other-addon'>replaced stats</div><div id=\"stonehaven-panel\" class=\"sh-open\">"))
        self.assertIn("41 / 90 min counted", c.stats)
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
        self.assertIn("120 cards, 180 to Silver", js)
        self.assertIn('sh-lv\\">2<\\/span>', js)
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
        self.assertIs(defaults["panel_collapsed"], False)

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


class Package(unittest.TestCase):
    def test_version_3_and_image(self):
        m = json.load(open(os.path.join(SRC, "manifest.json")))
        self.assertEqual((m["version"], m["human_version"]), (3, "3"))
        img = os.path.join(SRC, "web", "village.png")
        self.assertLess(os.path.getsize(img), 150_000)
        self.assertEqual(open(img, "rb").read(8), b"\x89PNG\r\n\x1a\n")
        self.assertIs(json.load(open(os.path.join(SRC, "config.json")))["show_panel"], True)


if __name__ == "__main__":
    unittest.main()
