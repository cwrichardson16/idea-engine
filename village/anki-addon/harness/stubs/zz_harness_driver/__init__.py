"""Harness driver add-on (loads last). Drives a real Anki (temp profile) through the panel checks of
village/ANKI-PANEL-PLAN.md, then the "live village in Anki" feasibility measurements, and writes
$STONEHAVEN_HARNESS_OUT/report.json (+ screenshots), then exits.

"checks" are pass/fail rules the add-on must keep. "feasibility" holds plain measurements (no pass/fail).
No production: the add-on's HTTP post is replaced by an offline stub, and "Open my village" points at
$STONEHAVEN_HARNESS_GAME (a local development build served on 127.0.0.1, or about:blank).
"""
import json
import os
import signal
import subprocess
import sys
import time
import traceback

from aqt import gui_hooks, mw
from aqt.qt import QApplication, QDialog, QTimer

OUT = os.environ.get("STONEHAVEN_HARNESS_OUT", ".")
GAME = os.environ.get("STONEHAVEN_HARNESS_GAME", "about:blank")
R = {"checks": {}, "feasibility": {}, "notes": [], "errors": []}
F = R["feasibility"]
opened = []


def trace(msg):
    with open(os.path.join(OUT, "trace.txt"), "a") as f:
        f.write(f"{time.time():.1f} {msg}\n")


trace("driver imported")


def sh():
    return sys.modules["stonehaven.addon"]


def core():
    return sys.modules["stonehaven.core"]


def offline(*a, **k):
    raise core().Offline("harness: no network")


import aqt.utils as _u  # noqa: E402

_u.openLink = lambda url: opened.append(url)  # nothing may launch a browser on the test machine


def no_network():
    """Add-on load order isn't guaranteed, so patch at profile_did_open (before the add-on's first send)."""
    core().post = offline
    core().check_update.__defaults__ = (lambda url: None, None)
    assert "vercel.app" not in GAME and "supabase" not in GAME, "the harness never opens production"
    core().GAME_URL = GAME
    trace("stonehaven modules: " + ",".join(k for k in sys.modules if k.startswith("stonehaven")))


def check(name, ok, detail=None):
    R["checks"][name] = {"ok": bool(ok), "detail": detail}


def finish():
    try:
        R.pop("_keep", None)
        R["anki"] = getattr(__import__("aqt"), "appVersion", "?")
        R["ok"] = bool(R["checks"]) and all(c["ok"] for c in R["checks"].values()) and not R["errors"]
        with open(os.path.join(OUT, "report.json"), "w") as f:
            json.dump(R, f, indent=1)
        pid = os.environ.get("STONEHAVEN_HARNESS_SERVER_PID")
        if pid:
            os.kill(int(pid), signal.SIGTERM)
    finally:
        os._exit(0)


def close_dialogs():
    """Error popups (from the deliberately raising stub) are closed; our village window is left alone."""
    for w in QApplication.topLevelWidgets():
        if isinstance(w, QDialog) and w.isVisible() and type(w).__name__ != "VillageWindow":
            txt = w.text()[:120] if hasattr(w, "text") else ""
            R["notes"].append("closed dialog: " + (w.windowTitle() or type(w).__name__) + " " + txt)
            w.reject()


PROBE = """(function(){var p=document.getElementById('stonehaven-panel');var img=p?p.querySelector('img'):null;
return JSON.stringify({panel:!!p, panels:document.querySelectorAll('#stonehaven-panel').length,
cls:p?p.className:'', text:p?p.innerText.replace(/\\s+/g,' '):'', h_panel:p?p.offsetHeight:0,
row_h:(document.querySelector('tr.deck')||{}).offsetHeight||0, iframe:p?!!p.querySelector('iframe'):false,
stub:!!document.getElementById('stub-stats'), decks:document.querySelectorAll('tr.deck').length,
img:img?{w:img.naturalWidth,done:img.complete,src:img.getAttribute('src')}:null,
icons:p?Array.from(p.querySelectorAll('img')).filter(function(i){return i.naturalWidth>0}).length:0,
font:(document.fonts&&document.fonts.check)?['SH Lilita','SH Nunito','SH Cinzel'].map(function(f){return document.fonts.check('13px "'+f+'"')}):null,
fonts_loaded:document.fonts?Array.from(document.fonts).filter(function(f){return f.status==='loaded'&&f.family.indexOf('SH ')>=0}).length:null,
old:!!window.__shOld, y:window.pageYOffset, h:document.body.scrollHeight, night:document.body.className});})()"""


def probe(cb):
    mw.deckBrowser.web.evalWithCallback(PROBE, lambda s: cb(json.loads(s) if s else {}))


def step(fn):
    def run(*a):
        try:
            trace("step " + fn.__name__)
            fn(*a)
        except Exception:
            R["errors"].append(fn.__name__ + ": " + traceback.format_exc())
            finish()
    run.__name__ = fn.__name__
    return run


def wait_for(pred, then, label, tries=80):
    def go(n):
        def got(p):
            if pred(p):
                step(then)(p)
            elif n <= 0:
                R["errors"].append(f"timeout waiting for {label}: {p}")
                finish()
            else:
                QTimer.singleShot(250, lambda: go(n - 1))
        try:
            close_dialogs()
            probe(got)
        except Exception:
            R["errors"].append(traceback.format_exc())
            finish()
    go(tries)


def later(ms, fn):
    QTimer.singleShot(ms, step(fn))


def panel_shot(name, then=None):
    """Scroll our panel into view, then capture the main window; then(colours) if given."""
    mw.deckBrowser.web.eval("var e=document.getElementById('stonehaven-panel');if(e)e.scrollIntoView({block:'center'});")

    def take():
        n = shot(mw, name)
        if then:
            then(n)
    QTimer.singleShot(400, step(take))


def shot(widget, name):
    try:
        img = widget.grab()
        path = os.path.join(OUT, name)
        img.save(path)
        # distinct colours on a 24x24 grid: ~1 means a blank (black/white) capture
        im = img.toImage()
        cols = {im.pixel(int(x * (im.width() - 1) / 23), int(y * (im.height() - 1) / 23))
                for x in range(24) for y in range(24)} if im.width() and im.height() else set()
        R["notes"].append(f"screenshot {name} {img.width()}x{img.height()} colours={len(cols)}")
        return len(cols)
    except Exception as e:
        R["notes"].append(f"screenshot {name} failed: {e}")
        return 0


def stub_reply():
    """A `reviews` reply as the lore server sends it (supabase/functions/anki summary() + panel_view.ts)."""
    now = time.time()
    off = int(time.localtime(now).tm_gmtoff // 60)
    day = sys.modules["stonehaven.revfilter"].anki_day(int(now * 1000), off, 4)
    return {"ok": True,
            "today": {"day": day, "credited_min": 41, "ramp_min": 90, "knowledge": 41, "credited_reviews": 230,
                      "cards": 230, "chests": [10, 30], "card_chests": [100], "streak": 12},
            "player": {"name": "Harness Hamlet", "xp": 75, "dragon_knight_level": 3},
            "wallet": {"gold": 12345, "grain": 800, "crowns": 25, "knowledge_total": 410, "lore": 60},
            "builders": 2, "builders_free": 1, "builder_free": True,
            "streak": {"days": 12, "week": [True, True, True, True, True, True, False]},
            "news": [{"kind": "raided", "gold": 9400, "grain": 0}, {"kind": "shield", "hours": 14},
                     {"kind": "chests", "n": 2}, {"kind": "upgrade", "k": 6, "name": "Barracks", "left_min": 120},
                     {"kind": "army", "left_min": 0}]}


def set_cache(**kw):
    c = mw.addonManager.getConfig("stonehaven")
    c["profiles"]["User 1"]["panel"].update(kw)
    mw.addonManager.writeConfig("stonehaven", c)


def set_conf(**kw):
    c = mw.addonManager.getConfig("stonehaven")
    c.update(kw)
    mw.addonManager.writeConfig("stonehaven", c)


# ---------------------------------------------------------------- process CPU (this Anki and its children)
def _secs(t):
    parts = t.replace("-", ":").split(":")
    total = 0.0
    for p in parts:
        total = total * 60 + float(p)
    return total


def proc_tree():
    """(CPU seconds, QtWebEngineProcess count) of this Anki and all its descendants.
    psutil when it is installed (the Windows CI installs it); otherwise `ps` (macOS / Linux)."""
    try:
        import psutil
    except ImportError:
        psutil = None
    if psutil is not None:
        me = psutil.Process()
        cpu, web = 0.0, 0
        for p in [me] + me.children(recursive=True):
            try:
                t = p.cpu_times()
                name = p.name()
            except psutil.Error:  # exited meanwhile
                continue
            cpu += t.user + t.system
            web += "QtWebEngineProcess" in name
        return cpu, web
    rows = subprocess.run(["ps", "-A", "-o", "pid=,ppid=,time=,comm="], capture_output=True, text=True).stdout
    procs = {}
    for line in rows.splitlines():
        bits = line.split(None, 3)
        if len(bits) == 4:
            procs[int(bits[0])] = (int(bits[1]), _secs(bits[2]), bits[3])
    mine, todo = set(), [os.getpid()]
    while todo:
        p = todo.pop()
        mine.add(p)
        todo += [c for c, v in procs.items() if v[0] == p and c not in mine]
    cpu = sum(procs[p][1] for p in mine if p in procs)
    web = sum(1 for p in mine if p in procs and "QtWebEngineProcess" in procs[p][2])
    return cpu, web


def measure_cpu(seconds, then):
    """CPU % of Anki + its web helpers over `seconds` (100 = one core), then then(pct, helpers)."""
    c0, _ = proc_tree()
    t0 = time.time()

    def done():
        c1, web = proc_tree()
        then(round(100 * (c1 - c0) / (time.time() - t0), 1), web)
    QTimer.singleShot(int(seconds * 1000), step(done))


def main_thread_lag(seconds, then):
    """How late Anki's main (UI) thread runs a 50 ms timer: the 'is Anki responsive' number."""
    st = {"last": time.perf_counter(), "max": 0.0, "sum": 0.0, "n": 0, "t0": time.perf_counter()}
    t = QTimer(mw)
    t.setInterval(50)

    def tick():
        now = time.perf_counter()
        d = (now - st["last"]) * 1000 - 50
        st["max"], st["sum"], st["n"], st["last"] = max(st["max"], d), st["sum"] + max(0, d), st["n"] + 1, now
        if now - st["t0"] >= seconds:
            t.stop()
            then({"max_ms": round(st["max"]), "avg_ms": round(st["sum"] / max(1, st["n"]), 1)})
    t.timeout.connect(step(tick))
    t.start()
    R.setdefault("_keep", []).append(t)


DECK_LAG_JS = """window.__lag=null;(function(){var max=0,sum=0,n=0,last=performance.now(),t0=last;
function tick(){var now=performance.now(),d=now-last-50;if(d>max)max=d;sum+=Math.max(0,d);n++;last=now;
if(now-t0<5000)setTimeout(tick,50);else window.__lag={max_ms:Math.round(max),avg_ms:Math.round(sum/n*10)/10};}
setTimeout(tick,50);})();"""


def responsiveness(label, then):
    """Deck screen: page timer lag (5 s), Anki main-thread lag (5 s), eval round trip, CPU (8 s)."""
    res = {}
    mw.deckBrowser.web.eval(DECK_LAG_JS)

    def rt(n=10, times=None):
        times = times or []
        t0 = time.perf_counter()

        def back(_):
            times.append((time.perf_counter() - t0) * 1000)
            if len(times) < n:
                QTimer.singleShot(50, lambda: rt(n, times))
            else:
                res["eval_roundtrip_ms"] = {"avg": round(sum(times) / n, 1), "max": round(max(times), 1)}
                main_thread_lag(5, lag)
        mw.deckBrowser.web.evalWithCallback("1", back)

    def lag(m):
        res["anki_main_thread_lag"] = m

        def page(s):
            res["deck_page_timer_lag"] = json.loads(s) if s else None
            measure_cpu(8, cpu)
        mw.deckBrowser.web.evalWithCallback("JSON.stringify(window.__lag)", page)

    def cpu(pct, helpers):
        res["cpu_pct_8s"] = pct
        res["web_processes"] = helpers
        F[label] = res
        then()
    QTimer.singleShot(200, lambda: rt())


GAME_PROBE = """window.__shp=null;(async function(){var o={};try{
o.url=location.href;o.title=document.title;o.canvases=document.querySelectorAll('canvas').length;
o.webgpu_api=!!navigator.gpu;try{o.webgpu_adapter=navigator.gpu?!!(await navigator.gpu.requestAdapter()):false}
catch(e){o.webgpu_adapter='error: '+e}
var c=document.createElement('canvas');o.webgl2=!!c.getContext('webgl2');
var c2=document.createElement('canvas');o.webgl=!!c2.getContext('webgl');
o.harness_key_before=localStorage.getItem('sh-harness');o.storage_keys=Object.keys(localStorage).length;
localStorage.setItem('sh-harness','set-'+Date.now());
var n=0,t0=performance.now();await new Promise(function(r){function f(){n++;
if(performance.now()-t0<3000)requestAnimationFrame(f);else r();}requestAnimationFrame(f);});
o.raf_fps=Math.round(n/((performance.now()-t0)/1000));
o.text=((document.body&&document.body.innerText)||'').replace(/\\s+/g,' ').slice(0,160);
}catch(e){o.error=String(e)}window.__shp=o;})();"""


def game_probe(win, then, tries=40):
    win.page.runJavaScript(GAME_PROBE)

    def poll(n):
        def got(v):
            if v and v != "null":
                then(json.loads(v))
            elif n <= 0:
                then({"error": "probe timed out"})
            else:
                QTimer.singleShot(250, lambda: poll(n - 1))
        win.page.runJavaScript("JSON.stringify(window.__shp)", got)
    QTimer.singleShot(500, lambda: poll(tries))


# ---------------------------------------------------------------- the steps
@step
def start():
    mw.resize(900, 640)
    # The panel's numbers come from a stub reply through the add-on's own cache_from_reply.
    c = mw.addonManager.getConfig("stonehaven")
    now = time.time()
    c["profiles"]["User 1"]["panel"] = sh().panel.cache_from_reply(stub_reply(), None,
                                                                    int(time.localtime(now).tm_gmtoff // 60), 4, now)
    mw.addonManager.writeConfig("stonehaven", c)
    hooks = gui_hooks.deck_browser_will_render_content
    check("hook_registered_late", sh()._on_deck_browser_render in hooks._hooks,
          "our hook is in the list after profile_did_open")
    for i in range(70):  # enough decks that the deck list scrolls
        mw.col.decks.id(f"Harness deck {i:02d}")
    mw.deckBrowser.refresh()  # the harness (not the add-on) redraws after adding decks
    wait_for(lambda p: p.get("decks", 0) >= 70 and p.get("panel") and p.get("img") and p["img"]["done"],
             first_draw, "first draw with 70 decks")


def first_draw(p):
    R["first"] = p
    check("panel_rendered", p["panel"] and p["panels"] == 1, p["text"])
    check("stub_stats_kept", p["stub"], "the other add-on's replaced stats are still there")
    check("deck_tree_rendered", p["decks"] >= 70, p["decks"])
    check("village_image_served", p["img"]["w"] > 0, p["img"])
    check("game_icons_served", p["icons"] >= 15, {"icons_loaded": p["icons"]})
    check("panel_fonts_served", p["font"] == [True, True, True] or (p.get("fonts_loaded") or 0) >= 3,
          {"font_ready": p["font"], "fonts_loaded": p.get("fonts_loaded")})
    want = ("Level 2", "25 / 100 XP", "12-day streak", "41 / 90 min", "230 cards", "70 more for Silver",
            "Bronze 100", "Diamond 1,000", "Mythic 1,200", "12,345", "800", "25", "410", "Gold", "Grain", "Crowns",
            "Knowledge", "1 free", "Dragon Knight", "Lv 3", "Village news", "You were raided", "lost 9,400 gold",
            "Shield up", "14 h left", "2 chests", "Barracks", "upgrade, 2 h left", "Army", "Open my village", "See Pro")
    check("no_leaderboard", "Friends" not in p["text"] and "This week" not in p["text"], p["text"])
    check("no_pro_upsell_text", "missed" not in p["text"] and "with Pro" not in p["text"], p["text"])
    check("panel_shows_server_fields", all(s.lower() in p["text"].lower() for s in want),
          {"text": p["text"], "missing": [s for s in want if s.lower() not in p["text"].lower()]})
    check("iframe_off_by_default", not p["iframe"])
    F["panel_height_px"] = {"open": p["h_panel"], "deck_row": p["row_h"]}
    # a blank (all-black / all-white) capture has ~1 colour; the drawn deck screen has dozens
    panel_shot("panel-light.png", lambda n: check("panel_screenshot_not_blank", n >= 8, {"colours": n}))
    QTimer.singleShot(900, lambda: mw.deckBrowser.web.eval("window.scrollTo(0, 500);"))
    later(1300, scrolled)


def scrolled():
    def got(p):
        y0 = p["y"]
        calls = []
        orig = mw.deckBrowser.refresh
        mw.deckBrowser.refresh = lambda *a: calls.append(1) or orig(*a)
        set_cache(credited_min=55, knowledge=55, cards=420)
        sh()._panel_refresh()

        def after(q):
            mw.deckBrowser.refresh = orig
            check("update_in_place_text", "55 / 90" in q["text"] and "420 cards" in q["text"]
                  and "180 more for Gold" in q["text"], q["text"])
            check("update_kept_scroll", y0 > 0 and q["y"] == y0, {"before": y0, "after": q["y"], "height": q["h"]})
            check("update_no_deckbrowser_refresh", not calls and q["decks"] >= 70 and q["stub"] and q["panels"] == 1,
                  {"refresh_calls": len(calls)})
            collapse()

        wait_for(lambda q: "55 / 90" in q.get("text", ""), after, "in-place update", tries=20)
    probe(got)


def collapse():
    y0 = None

    def go(p):
        nonlocal y0
        y0 = p["y"]
        mw.deckBrowser.web.eval("pycmd('stonehaven:collapse');")
        wait_for(lambda q: q.get("cls") == "sh-collapsed", collapsed, "collapsed panel", tries=20)

    def collapsed(q):
        check("collapse_is_the_bar", q["h_panel"] <= 100 and "village news" not in q["text"].lower()
              and "Open my village" in q["text"] and "You were raided" in q["text"],
              {"collapsed_px": q["h_panel"], "deck_row_px": q["row_h"], "text": q["text"]})
        check("collapse_remembered", mw.addonManager.getConfig("stonehaven").get("panel_collapsed") is True)
        check("collapse_kept_scroll", q["y"] == y0, {"before": y0, "after": q["y"]})
        F["panel_height_px"]["collapsed"] = q["h_panel"]
        panel_shot("panel-collapsed.png")
        QTimer.singleShot(900, lambda: mw.deckBrowser.web.eval("pycmd('stonehaven:expand');"))
        QTimer.singleShot(1000, lambda: wait_for(lambda r: r.get("cls") == "sh-open", expanded, "expanded", tries=20))

    def expanded(r):
        check("expand_remembered", mw.addonManager.getConfig("stonehaven").get("panel_collapsed") is False)
        pycmd_test()
    probe(go)


def pycmd_test():
    js = ("window.__r={};pycmd('stubcmd:ping',function(r){window.__r.stub=r;});"
          "pycmd('stonehaven:village',function(r){window.__r.ours=(r===null||r===undefined)?'none':r;});"
          "pycmd('stonehaven:pro');")
    mw.deckBrowser.web.eval(js)

    def poll(n=20):
        def got(s):
            r = json.loads(s) if s else {}
            if ("stub" in r and "ours" in r) or n <= 0:
                check("pycmd_other_addon_passes_through", r.get("stub") == "stub-ok:ping", r)
                check("open_my_village_default_is_browser", opened == [GAME] and sh()._state.get("village") is None,
                      {"browser_opened": opened})
                d = sh()._state.get("pro")
                check("see_pro_opens_explainer", d is not None and d.isVisible() and d.windowTitle() == "Stonehaven Pro",
                      {"dialog": bool(d)})
                if d is not None:
                    from aqt.qt import QPushButton
                    shot(d, "pro-explainer.png")
                    b = [x for x in d.findChildren(QPushButton) if x.text().startswith("Coming soon")]
                    if b:
                        b[0].click()
                    conf = mw.addonManager.getConfig("stonehaven")
                    check("tell_me_when_noted_locally", bool(b) and isinstance(conf.get("pro_interest_s"), int)
                          and not b[0].isEnabled() and opened == [GAME], {"pro_interest_s": conf.get("pro_interest_s")})
                    d.reject()
                F["qt"] = __import__("PyQt6.QtCore", fromlist=["x"]).QT_VERSION_STR
                F["window_supported"] = sh().window_supported()
                set_conf(village_in_anki=True)  # the opt-in experiment
                mw.deckBrowser.web.eval("pycmd('stonehaven:village');")

                def opened_window():
                    w = sh()._state.get("village")
                    if not F["window_supported"]:
                        check("old_qt_falls_back_to_browser", w is None and len(opened) == 2, {"opened": opened})
                        later(100, raising_stub)
                        return
                    check("village_in_anki_opens_a_window", w is not None and w.isVisible(), {"window": bool(w)})
                    later(100, lambda: village_window(w))
                later(800, opened_window)
            else:
                QTimer.singleShot(200, lambda: poll(n - 1))
        mw.deckBrowser.web.evalWithCallback("JSON.stringify(window.__r||{})", got)
    QTimer.singleShot(300, poll)


def village_window(w):
    F["game_url"] = GAME
    _, web_before = proc_tree()

    def title():
        F["window_title_screen_colours"] = shot(w, "village-title.png")
        # Tap Play like a player would, so the 3D village (WebGPU / WebGL) actually starts drawing.
        w.page.runJavaScript("""(function(){var b=Array.from(document.querySelectorAll('button,[role=button]'))
            .find(function(x){return /^\\s*play\\s*$/i.test(x.innerText||x.getAttribute('aria-label')||'')});
            if(b){b.click();return 'clicked';}return 'no play button';})()""",
                             lambda r: F.__setitem__("play_tap", r))
        later(15000, loaded)

    def loaded():
        def probed(o):
            F["window_first_open"] = o
            F["window_screenshot_colours"] = shot(w, "village-window.png")
            errs = [m for lv, m in w.console if "rror" in lv]
            F["window_console_errors"] = errs[:15]
            F["window_console_count"] = len(w.console)
            later(5000, idle)
        game_probe(w, step(probed))

    def idle():
        def cpu(pct, helpers):
            F["window_idle_cpu_pct_10s"] = pct
            F["web_processes_with_window"] = helpers
            w.close()
            later(3000, closed)
        measure_cpu(10, cpu)

    def closed():
        def cpu(pct, helpers):
            F["after_close_cpu_pct_5s"] = pct
            F["web_processes_after_close"] = helpers
            check("closing_the_window_frees_it", sh()._state.get("village") is None and
                  helpers < F["web_processes_with_window"],
                  {"web_processes": [web_before, F["web_processes_with_window"], helpers]})
            reopen()
        measure_cpu(5, cpu)

    later(12000, title)  # give the game time to load


def reopen():
    w = sh().open_village()

    def probed(o):
        F["window_second_open"] = {k: o.get(k) for k in ("harness_key_before", "storage_keys", "raf_fps")}
        F["storage_persists_between_opens"] = bool(o.get("harness_key_before"))
        files = []
        root = os.path.join(mw.addonManager.addonsFolder("stonehaven"), "user_files")
        for d, _, fs in os.walk(root):
            files += [os.path.relpath(os.path.join(d, f), root) for f in fs]
        F["storage_files_on_disk"] = len([f for f in files if f.startswith("game-web-")])
        w.reject()  # the Esc-key path: no closeEvent on Qt 6.3+
        later(800, esc_closed)

    def esc_closed():
        gone = sh()._state.get("village") is None
        w3 = sh().open_village()  # must open a fresh window, not raise on a deleted one
        ok = w3 is not None and w3.isVisible()
        w3.close()
        check("esc_close_then_reopen", gone and ok, {"state_cleared": gone, "reopened": ok})
        later(1500, raising_stub)
    QTimer.singleShot(8000, lambda: game_probe(w, step(probed)))


def raising_stub():
    rs = sys.modules["aa_stub_raise"]
    rs.arm()
    try:
        mw.deckBrowser.refresh()  # this draw hits the raising add-on (Anki removes it and re-raises)
    except RuntimeError as e:  # older Anki draws synchronously, so the re-raise lands here
        R["notes"].append(f"raising add-on surfaced in the caller (synchronous draw): {e}")

    def again():
        close_dialogs()
        mw.deckBrowser.refresh()  # the next draw
        wait_for(lambda p: p.get("decks", 0) >= 70 and p.get("panel"), after, "draw after the raising add-on")

    def after(p):
        hooks = gui_hooks.deck_browser_will_render_content._hooks
        check("raising_addon_removed_by_anki", rs.CALLS and rs._boom not in hooks, {"calls": len(rs.CALLS)})
        check("ours_never_removed", sh()._on_deck_browser_render in hooks)
        check("draw_after_raise_ok", p["panel"] and p["stub"] and p["decks"] >= 70, p["text"][:80])
        iframe_baseline()

    later(1500, again)


def iframe_baseline():
    responsiveness("deck_screen_without_iframe", iframe_on)


def iframe_on():
    set_conf(village_iframe=True)
    sh()._panel_refresh()  # in place, like any panel update

    def shown(p):
        F["iframe_in_deck_page"] = p["iframe"]
        later(15000, measure)

    def measure():
        panel_shot("panel-iframe.png")
        later(1200, redraw)

    def redraw():
        # A deck-list redraw rebuilds the page, so the iframe (the whole game) reloads: how long until it's back?
        mw.deckBrowser.web.eval("window.__shOld=1;")
        t0 = time.perf_counter()
        mw.deckBrowser.refresh()

        def redrawn(p):
            F["deck_redraw_with_iframe_ms"] = round((time.perf_counter() - t0) * 1000)
            later(10000, lambda: responsiveness("deck_screen_with_iframe", iframe_off))
        QTimer.singleShot(50, lambda: wait_for(lambda p: not p.get("old") and p.get("iframe") and
                                               p.get("decks", 0) >= 70, redrawn, "redraw with iframe", tries=200))

    wait_for(lambda p: p.get("iframe"), shown, "iframe in panel", tries=20)


def iframe_off():
    set_conf(village_iframe=False)
    sh()._panel_refresh()
    wait_for(lambda p: p.get("panel") and not p.get("iframe"), night, "iframe removed", tries=20)


def night(_p=None):
    try:
        from aqt.theme import Theme
        mw.set_theme(Theme.DARK)
        R["notes"].append("night mode via mw.set_theme(Theme.DARK)")
    except Exception as e:
        R["notes"].append(f"night mode not set: {e}")
    mw.deckBrowser.refresh()

    def after(p):
        check("night_mode_draw_ok", p["panel"] and p["decks"] >= 70, p["night"])
        # the next steps change the panel, so they wait until the night picture is taken
        panel_shot("panel-night.png", lambda n: unlinked())

    QTimer.singleShot(1200, lambda: wait_for(lambda p: p.get("panel") and p.get("decks", 0) >= 70, after, "night"))


def unlinked():
    c = mw.addonManager.getConfig("stonehaven")
    c["profiles"]["User 1"]["device_key"] = None
    mw.addonManager.writeConfig("stonehaven", c)
    sh()._panel_refresh()

    def after(p):
        check("unlinked_shows_link_button", "Link Stonehaven" in p["text"] and "Open my village" not in p["text"],
              p["text"])
        off_switch()

    wait_for(lambda p: "Link Stonehaven" in p.get("text", ""), after, "unlinked panel", tries=20)


def off_switch():
    sh()._toggle_panel(False)

    def gone(p):
        mw.deckBrowser.refresh()
        QTimer.singleShot(1200, lambda: wait_for(lambda q: q.get("decks", 0) >= 70, redrawn, "redraw with panel off"))

    def redrawn(p):
        check("off_switch_hides_panel", not p["panel"] and p["stub"] and p["decks"] >= 70,
              {k: p[k] for k in ("panel", "stub", "decks")})
        check("config_show_panel_false", mw.addonManager.getConfig("stonehaven").get("show_panel") is False)
        R.pop("_keep", None)
        finish()

    wait_for(lambda p: not p.get("panel"), gone, "panel removed in place", tries=20)


def _on_open():
    trace("profile_did_open")
    try:
        no_network()
    except Exception:
        R["errors"].append(traceback.format_exc())
        finish()
    QTimer.singleShot(1500, start)
    QTimer.singleShot(240_000, lambda: (R["errors"].append("harness timeout 240 s"), finish()))


gui_hooks.profile_did_open._hooks.insert(0, _on_open)  # before the add-on's own profile_did_open handler
