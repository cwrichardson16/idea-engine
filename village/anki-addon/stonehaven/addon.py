"""Anki glue: menu, hooks, timers. Collection reads run in QueryOp (background,
read-only); network runs in a background task without the collection; config
and the sent-id store are written on the main thread after a reply."""
import json
import os
import time

from aqt import gui_hooks, mw
from aqt.operations import QueryOp
from aqt.qt import (QAction, QColor, QDialog, QHBoxLayout, QLabel, QMenu, QPainter, QPixmap, QPlainTextEdit,
                    QPushButton, Qt, QTimer, QVBoxLayout)
from aqt.utils import getText, showInfo, tooltip

from . import core, panel, qr

MODULE = __name__.split(".")[0]
TIMER_S = 5 * 60  # catch-up timer while a profile is open
AFTER_ANSWER_S = 60  # debounce after a review
AFTER_SYNC_S = 5
LINK_WINDOW_DELAY_S = 3  # after a profile opens unlinked, the "Link Stonehaven" window pops up
PANEL_AFTER_SYNC_S = 2  # debounce: a sync burst redraws the home-screen panel once

_state = {"busy": False, "next_ok": 0.0, "timer": None, "tick": None, "menu": None, "window": None, "update": None,
          "report": None, "report_action": None, "update_ready": None,
          "panel_hooked": False, "panel_busy": False, "panel_retry": False, "send_gen": 0, "panel_timer": None, "panel_action": None, "village": None, "game_profiles": {}}


# ---------------------------------------------------------------- config (the add-on's own, never the collection)

def _bg(task, done):
    """Run network work off the main thread. `uses_collection` exists only on Anki 23.10+."""
    try:
        mw.taskman.run_in_background(task, done, uses_collection=False)
    except TypeError:
        mw.taskman.run_in_background(task, done)

def _conf():
    c = mw.addonManager.getConfig(MODULE) or {}
    c.setdefault("profiles", {})
    return c


def _profile():
    return mw.pm.name if mw.pm and mw.pm.name else "default"


def _link(prof=None):
    return _conf()["profiles"].get(prof or _profile()) or {}


def _save_link(link, prof=None):
    c = _conf()
    c["profiles"][prof or _profile()] = link
    mw.addonManager.writeConfig(MODULE, c)


def _store(prof=None):
    folder = os.path.join(mw.addonManager.addonsFolder(MODULE), "user_files")
    safe = "".join(ch if ch.isalnum() else "_" for ch in (prof or _profile()))
    return core.SentStore(os.path.join(folder, f"sent-{safe}.sqlite3"))


def _reader(col, salt):
    def resched_off(did):
        d = col.decks.get(did, default=False)
        return bool(d and d.get("dyn") and not d.get("resched", True))

    try:
        crt = col.crt
    except Exception:
        crt = None
    return core.Reader(col.db, col.sched.today, col.get_config("rollover", 4), resched_off, salt, crt=crt)


# ---------------------------------------------------------------- sending
def _schedule(delay_s):
    if not _link().get("device_key"):
        return
    delay_s = max(delay_s, _state["next_ok"] - time.time(), 0)
    t = _state["timer"]
    if t is None:
        t = QTimer(mw)
        t.setSingleShot(True)
        t.timeout.connect(_send)
        _state["timer"] = t
    if t.isActive() and t.remainingTime() <= delay_s * 1000:
        return
    t.start(int(delay_s * 1000))


def _send():
    link = _link()
    if _state["busy"] or not link.get("device_key") or not mw.col:
        return
    if time.time() < _state["next_ok"]:
        _schedule(_state["next_ok"] - time.time())
        return
    _state["busy"] = True
    prof = _profile()  # a reply after a profile switch still lands on this profile's link
    store = _store(prof)

    def gather(col):
        return core.prepare_batch(_reader(col, link["salt"]), link, store)

    def gathered(prep):
        if prep is None:
            _state["busy"] = False
            _panel_fetch()  # nothing new to send: refresh the panel's numbers instead (v6)
            return

        # Main thread: only state and the result (no SQLite; the sent-id store is written in the background).
        def done(fut):
            _state["busy"] = False
            _record(core.send_result(fut), prof, prep["body"])

        _bg(lambda: core.send_background(prep, store), done)

    def failed(e):
        _state["busy"] = False
        _note_error("couldn't read the review log: " + str(e)[:120])
        _schedule(600)

    QueryOp(parent=mw, op=gather, success=gathered).failure(failed).run_in_background()


def _panel_fetch():
    """v6: ask the server for the panel's numbers (village, wallet, streak, today) without sending reviews, so the
    bar is filled from the moment Anki opens and follows what the player does in the game. Silent on every failure
    (offline, an older server's 400, the one-a-minute 429); a 401 unlinks exactly like a send's 401."""
    try:
        link = _link()
        if _state["busy"] or _state["panel_busy"] or not link.get("device_key") or not mw.col:
            return
        prof = _profile()
        gen = _state["send_gen"]
        now = time.time()
        off = int(time.localtime(now).tm_gmtoff // 60)
        roll = link.get("rollover_hour", 4)
        try:
            roll = int(roll)
        except Exception:
            roll = 4
        day = core.anki_day(int(now * 1000), off, roll)
        body = {"action": "panel", "key": link["device_key"], "addon_version": core.local_version()}
        _state["panel_busy"] = True
    except Exception as e:
        _log(e)
        return

    def task():
        return core.post(body)

    def done(fut):
        _state["panel_busy"] = False
        try:
            status, resp = fut.result()
        except Exception:
            return  # offline or anything else: keep what we have
        try:
            lk = _link(prof)
            if status == 401 and lk.get("device_key") == body["key"]:
                lk["device_key"] = None
                lk["unpaired_reason"] = (resp or {}).get("error") if isinstance(resp, dict) else None
                _save_link(lk, prof)
            elif status == 429 and isinstance(resp, dict) and not _state["panel_retry"]:
                # Refused by the one-a-minute limiter (e.g. right after linking, which stamps the same clock):
                # try once more when it allows, instead of showing "Loading" until the 5-minute tick.
                try:
                    wait_ms = int(resp.get("retry_ms") or 60_000)
                except Exception:
                    wait_ms = 60_000
                wait_ms = min(max(wait_ms, 1_000), 60_000) + 1_000
                _state["panel_retry"] = True

                def again():
                    _state["panel_retry"] = False
                    _panel_fetch()
                QTimer.singleShot(wait_ms, again)
                return
            elif status == 200 and _state["send_gen"] == gen and lk.get("device_key") == body["key"]:
                cache = panel.cache_from_reply(resp, day, off, roll, time.time())
                if cache is None:
                    return
                lk["panel"] = cache
                _save_link(lk, prof)
            else:
                return
            if prof == _profile():
                _panel_refresh()
        except Exception as e:
            _log(e)

    _bg(task, done)


def _record(res, prof, body=None):
    link = _link(prof)
    now = time.time()
    if res["status"] is not None:
        _state["next_ok"] = now + core.BATCH_GAP_S + 1
    if res["sent"]:
        _state["send_gen"] += 1  # a panel refresh started before this reply must not overwrite it
        link["last_sent_s"] = now
        link["last_sent_rows"] = res["sent"]
        today = (res.get("resp") or {}).get("today")
        if today:
            link["today"] = {"day": today.get("day"), "counted": today.get("counted"),
                             "credited_min": today.get("credited_min"), "raw_min": today.get("raw_min"),
                             "queue": today.get("queue"), "streak": today.get("streak")}
        body = body or {}
        cache = panel.cache_from_reply(res.get("resp"), body.get("anki_day"), body.get("utc_offset_min"),
                                       body.get("rollover_hour", 4), now)
        if cache is not None:
            link["panel"] = cache
        link["last_error"] = None
    if res["error"]:
        link["last_error"] = res["error"]
        link["last_error_s"] = now
    if res["unpaired"]:
        link["device_key"] = None
        link["unpaired_reason"] = res["error"]
    _save_link(link, prof)
    if res["retry_s"] and prof == _profile():
        _schedule(res["retry_s"])
    if prof == _profile():
        _panel_refresh()


def _note_error(msg):
    link = _link()
    if link:
        link["last_error"] = msg
        link["last_error_s"] = time.time()
        _save_link(link)


# ---------------------------------------------------------------- pairing
def _pair():
    """Tools > Stonehaven > Link with a code: the typed fallback."""
    if not mw.col:
        return
    code, ok = getText("Enter the 8-letter code from the Stonehaven game (Study panel, Link Anki):",
                       parent=mw, title="Link Stonehaven")
    if not ok or not core.clean_code(code):
        return
    _pair_with(core.clean_code(code))


def _pair_with(code):
    """Pair this profile with a one-time code (typed, or collected after the phone claimed the QR code)."""
    if not mw.col:
        return
    prof = _profile()
    salt = _link(prof).get("salt") or core.new_salt()

    def gather(col):
        return core.pair_bodies(_reader(col, salt), core.clean_code(code))

    def gathered(bodies):
        first, more = bodies

        def done(fut):
            try:
                link, msg = fut.result()
            except Exception as e:
                link, msg = None, "Pairing failed: " + str(e)[:120]
            if link is None:
                showInfo(msg or "Pairing failed.", title="Stonehaven")
                return
            link["salt"] = salt
            link["linked_s"] = time.time()
            _store(prof).clear()
            _save_link(link, prof)
            if link["count_from_ms"] < link["paired_ms"]:
                ok_msg = "Linked. Today's reviews (from the start of your Anki day) and everything from now on count in Stonehaven."
            else:
                ok_msg = "Linked. Your reviews from now on count in Stonehaven."
            showInfo(msg or ok_msg, title="Stonehaven")
            _schedule(2)

        _bg(lambda: core.pair_network(first, more), done)

    QueryOp(parent=mw, op=gather, success=gathered).with_progress("Reading your collection...").run_in_background()


# ---------------------------------------------------------------- the "Link Stonehaven" window (QR code)
def _qr_pixmap(text, scale=7, quiet=4):
    mods = qr.matrix(text)
    n = len(mods) + 2 * quiet
    pm = QPixmap(n * scale, n * scale)
    pm.fill(QColor("white"))
    p = QPainter(pm)
    for y, row in enumerate(mods):
        for x, dark in enumerate(row):
            if dark:
                p.fillRect((x + quiet) * scale, (y + quiet) * scale, scale, scale, QColor("black"))
    p.end()
    return pm


class LinkWindow(QDialog):
    """Shows a QR code holding a one-time game link (5 minutes). The phone that scans it opens the game,
    which asks "Link this Anki to your village?"; once the player says yes, the poll here gets a pairing
    code and the add-on pairs exactly as with a typed code. A fresh code replaces an expired one."""

    def __init__(self):
        super().__init__(mw)
        self.setWindowTitle("Link Stonehaven")
        self.prof = _profile()
        self.qr = None
        self.busy = False
        self.closed = False  # replies after closing are dropped
        lay = QVBoxLayout(self)
        head = QLabel("<b>Link Anki to your Stonehaven village</b><br>"
                      "Scan this with your phone's camera. Stonehaven opens and asks "
                      "\"Link this Anki to your village?\" Tap Link.")
        head.setWordWrap(True)
        lay.addWidget(head)
        self.image = QLabel("Getting a link code...")
        self.image.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.image.setMinimumSize(260, 260)
        lay.addWidget(self.image)
        self.note = QLabel("The code works once, for 5 minutes. On your first link, today's earlier reviews count too.")
        self.note.setWordWrap(True)
        lay.addWidget(self.note)
        row = QHBoxLayout()
        typed = QPushButton("Type a code instead")
        typed.clicked.connect(self.type_code)
        later = QPushButton("Not now")
        later.clicked.connect(self.close)
        row.addWidget(typed)
        row.addStretch(1)
        row.addWidget(later)
        lay.addLayout(row)
        self.timer = QTimer(self)
        self.timer.timeout.connect(self.tick)
        self.timer.start(core.QR_POLL_S * 1000)
        self.fresh()

    def fresh(self):
        self.busy = True
        self.qr = None

        def done(fut):
            self.busy = False
            try:
                q, msg = fut.result()
            except Exception as e:
                q, msg = None, "Couldn't get a link code: " + str(e)[:120]
            if self.closed:
                return
            if q is None:
                self.image.setText(msg or "Couldn't get a link code. Retrying...")
                return
            self.qr = q
            self.image.setPixmap(_qr_pixmap(q["url"]))

        _bg(core.qr_start, done)

    def tick(self):
        if self.busy or self.closed:
            return
        # A profile switch or close (mw.col None) or a link made meanwhile ends the window.
        if not mw.col or _profile() != self.prof or _link(self.prof).get("device_key"):
            self.close()
            return
        if self.qr is None:
            self.fresh()
            return
        self.busy = True
        poll = self.qr["poll"]

        def done(fut):
            self.busy = False
            try:
                what, val = fut.result()
            except Exception as e:
                what, val = "error", str(e)[:120]
            if self.closed:
                return
            if what == "code":
                self.close()
                if mw.col and self.prof == _profile():
                    _pair_with(val)
            elif what == "expired":
                self.fresh()
            elif what == "error":
                self.note.setText(val or "Something went wrong. Retrying...")

        _bg(lambda: core.qr_poll(poll), done)

    def type_code(self):
        self.close()
        _pair()

    def closeEvent(self, ev):
        self.closed = True
        self.timer.stop()
        _state["window"] = None
        super().closeEvent(ev)

    def close(self):
        self.closed = True
        self.timer.stop()
        _state["window"] = None
        return super().close()


def _link_window(auto=False):
    """Tools > Stonehaven > Link Stonehaven, and on start while this profile isn't linked."""
    if not mw.col:
        return
    if auto and _link().get("device_key"):
        return
    w = _state["window"]
    if w is None:
        w = _state["window"] = LinkWindow()
    w.show()
    w.raise_()
    w.activateWindow()


# ---------------------------------------------------------------- status
def _when(s):
    return time.strftime("%a %H:%M", time.localtime(s)) if s else "never"


def status_text():
    link = _link()
    lines = []
    if link.get("device_key"):
        lines.append("Linked since " + _when(link.get("linked_s")) + ".")
    elif link.get("unpaired_reason"):
        lines.append("Not linked any more: " + str(link["unpaired_reason"]))
    else:
        lines.append("Not linked. Use Tools > Stonehaven > Link Stonehaven (QR code), or Link with a code.")
    if link.get("device_key"):
        lines.append(f"Last sent: {_when(link.get('last_sent_s'))}" +
                     (f" ({link.get('last_sent_rows')} reviews)" if link.get("last_sent_s") else ""))
        t = link.get("today") or {}
        if t.get("counted"):
            q = t.get("queue") or {}
            queue = "queue cleared" if q.get("cleared") else f"{q.get('remaining', 0)} due cards left"
            lines.append(f"Today: {t['counted']}, {queue}.")
        if link.get("last_error"):
            lines.append(f"Last problem ({_when(link.get('last_error_s'))}): {link['last_error']} (will retry)")
    return "\n".join(lines)


def _status():
    showInfo(status_text(), title="Stonehaven")


def _send_now():
    if not _link().get("device_key"):
        _status()
        return
    tooltip("Stonehaven: sending reviews...")
    _schedule(0)


# ---------------------------------------------------------------- Tools > "Stonehaven: Report a problem..."
class ReportWindow(QDialog):
    """A text box and Send. The report carries the words, the add-on's last error and its
    version (core.report_body); nothing from the collection. Sent off the main thread."""

    def __init__(self):
        super().__init__(mw)
        self.setWindowTitle("Stonehaven: Report a problem")
        self.setModal(False)
        lay = QVBoxLayout(self)
        lay.addWidget(QLabel("What went wrong? We read every report."))
        self.box = QPlainTextEdit(self)
        self.box.setPlaceholderText("For example: my reviews didn't count today")
        self.box.setMinimumSize(380, 140)
        lay.addWidget(self.box)
        self.note = QLabel("")
        self.note.setWordWrap(True)
        lay.addWidget(self.note)
        row = QHBoxLayout()
        self.send = QPushButton("Send")
        self.send.clicked.connect(self._send)
        close = QPushButton("Close")
        close.clicked.connect(self.close)
        row.addWidget(self.send)
        row.addWidget(close)
        lay.addLayout(row)

    def _send(self):
        link = _link()
        text = self.box.toPlainText()
        if not text.strip():
            self.note.setText("Say what went wrong first.")
            return
        self.send.setEnabled(False)
        self.note.setText("Sending...")

        def task():
            return core.report_step(link, text)

        def done(fut):
            self.send.setEnabled(True)
            try:
                ok, msg = fut.result()
            except Exception as e:  # never let a report crash Anki
                ok, msg = False, f"The report didn't go through ({e})."
            self.note.setText(msg)
            if ok:
                self.box.setPlainText("")

        _bg(task, done)


def _report():
    w = _state["report"]
    if w is None:
        w = _state["report"] = ReportWindow()
    w.note.setText("" if _link().get("device_key") else "Link Stonehaven first (Tools > Stonehaven), then report from here.")
    w.show()
    w.raise_()
    w.activateWindow()


# ---------------------------------------------------------------- "a new version is ready" (notice only)
def _check_update():
    """Background fetch of the published version file (short timeout, silent on any failure);
    a newer version shows one non-blocking notice a day. Nothing is ever downloaded or installed."""

    def done(fut):
        try:
            new = fut.result()
        except Exception:
            return
        if not new or not mw.col:
            return
        # Kept for this Anki session: the panel shows "Update ready" (with Download) in every state until
        # Anki restarts on the new version, even after "Later" on the once-a-day notice below.
        _state["update_ready"] = new
        _panel_refresh()
        c = _conf()
        if not core.update_notice_due(c.get("update_notice_s")):
            return
        c["update_notice_s"] = time.time()
        mw.addonManager.writeConfig(MODULE, c)
        _update_notice(new)

    _bg(core.check_update, done)


def _update_notice(new):
    from aqt.utils import openLink

    d = QDialog(mw)
    d.setWindowTitle("Stonehaven")
    d.setModal(False)
    lay = QVBoxLayout(d)
    lay.addWidget(QLabel("A new Stonehaven version is ready."))
    row = QHBoxLayout()
    dl = QPushButton("Download")
    dl.clicked.connect(lambda: (openLink(new["url"]), d.close()))
    later = QPushButton("Later")
    later.clicked.connect(d.close)
    row.addWidget(dl)
    row.addStretch(1)
    row.addWidget(later)
    lay.addLayout(row)
    _state["update"] = d  # keep a reference while it shows
    d.show()


def open_update():
    """The panel's Download: opens the https link check_update found (kept here, never taken from the page)."""
    from aqt.utils import openLink

    u = panel.update_ready(_state.get("update_ready"), core.local_version())
    if u:
        openLink(u["url"])


# ---------------------------------------------------------------- the home-screen panel (ANKI-PANEL-PLAN.md)
# Rules from the plan's pressure test: never refresh the whole deck browser for our updates (in place, web.eval);
# pass every other add-on's pycmd through untouched; register late (profile_did_open) and only append; every
# hook body in try/except (Anki drops a hook that raises); image via setWebExports; no network or SQLite here.

def _log(msg):
    try:
        print("Stonehaven panel: " + str(msg)[:300])
    except Exception:
        pass


def panel_on():
    """The off switch: config "show_panel" (default on), also Tools > Stonehaven > Show panel on home screen."""
    try:
        return _conf().get("show_panel", True) is not False
    except Exception:
        return False


def _panel_web():
    return f"/_addons/{MODULE}/web/"


def panel_html():
    """Our block for the current profile, or None (off, no profile, no collection, any error).
    Config "panel_collapsed" (remembered from the toggle) and "village_iframe" (default off: the live game
    inside the deck screen, an experiment; measured in the harness) shape it."""
    try:
        if not panel_on() or not mw.pm or not mw.pm.name or not mw.col:
            return None
        c = _conf()
        if c.get("panel_v6_opened") is not True:
            # v6: everyone sees the full board once; after that the arrow's choice (panel_collapsed) rules.
            c["panel_v6_opened"] = True
            c["panel_collapsed"] = False
            mw.addonManager.writeConfig(MODULE, c)
        frame = core.GAME_URL if c.get("village_iframe") is True and _link().get("device_key") else None
        return panel.render(panel.view(_link()), _panel_web(), collapsed=c.get("panel_collapsed") is not False,
                            iframe_url=frame, update=_state.get("update_ready"), current=core.local_version())
    except Exception as e:
        _log(e)
        return None


def _on_deck_browser_render(deck_browser, content):
    try:
        block = panel_html()
        if block:
            content.stats = block + (content.stats or "")  # v6: right under the deck list
    except Exception as e:
        _log(e)


def _panel_refresh():
    """Update our element in place when the deck list is showing (no refresh, no scroll jump)."""
    try:
        if not mw.col or getattr(mw, "state", None) != "deckBrowser":
            return
        web = getattr(getattr(mw, "deckBrowser", None), "web", None)
        if web is None:
            return
        web.eval(panel.update_js(panel_html()))
    except Exception as e:
        _log(e)


def _panel_after_sync():
    """Debounced: a burst of sync_did_finish redraws the panel once, PANEL_AFTER_SYNC_S later."""
    try:
        t = _state["panel_timer"]
        if t is None:
            t = QTimer(mw)
            t.setSingleShot(True)
            t.timeout.connect(_panel_refresh)
            _state["panel_timer"] = t
        t.start(PANEL_AFTER_SYNC_S * 1000)
    except Exception as e:
        _log(e)


def _on_js_message(handled, message, context):
    """Only "stonehaven:" messages are ours; everything else goes back exactly as it came."""
    try:
        if not isinstance(message, str) or not message.startswith("stonehaven:"):
            return handled
        what = message[len("stonehaven:"):]
        if what in ("village", "open"):
            open_village()
        elif what == "link":
            _link_window()
        elif what == "pro":
            pro_window()
        elif what == "update":
            open_update()
        elif what in ("collapse", "expand"):
            c = _conf()
            c["panel_collapsed"] = what == "collapse"
            c["panel_v6_opened"] = True  # their own choice from now on
            mw.addonManager.writeConfig(MODULE, c)
            _panel_refresh()
        return (True, None)
    except Exception as e:
        _log(e)
        return handled if not (isinstance(message, str) and message.startswith("stonehaven:")) else (True, None)


# ---------------------------------------------------------------- "See Pro": an explainer, no payments (PANEL-SPEC.md)
PRO_TEXT = ("<h3>Stonehaven Pro</h3>"
            "<p>Pro is coming soon. With Pro:</p>"
            "<ul><li>Study rewards count up to 180 minutes a day (90 without Pro).</li>"
            "<li>Two more card chests each day: Diamond at 1,000 cards and Mythic at 1,200.</li></ul>"
            "<p>Pro isn't available yet, and nothing here asks for payment.</p>")
PRO_THANKS = "Thanks! We'll let you know in Stonehaven when Pro is ready."


def pro_interest():
    """When this person asked to hear about Pro (seconds), or None. Kept only in the add-on's own config."""
    try:
        s = _conf().get("pro_interest_s")
        return s if isinstance(s, (int, float)) and not isinstance(s, bool) else None
    except Exception:
        return None


def note_pro_interest():
    """'Coming soon, tell me when': remembered locally (the add-on config); nothing is sent or charged."""
    c = _conf()
    if not pro_interest():
        c["pro_interest_s"] = int(time.time())
        mw.addonManager.writeConfig(MODULE, c)


def pro_window():
    d = QDialog(mw)
    d.setWindowTitle("Stonehaven Pro")
    lay = QVBoxLayout(d)
    text = QLabel(PRO_TEXT)
    text.setWordWrap(True)
    lay.addWidget(text)
    done = QLabel(PRO_THANKS)
    done.setWordWrap(True)
    done.setVisible(bool(pro_interest()))
    lay.addWidget(done)
    row = QHBoxLayout()
    tell = QPushButton("Coming soon: tell me when")
    tell.setEnabled(not pro_interest())

    def told():
        try:
            note_pro_interest()
        except Exception as e:
            _log(e)
        tell.setEnabled(False)
        done.setVisible(True)

    tell.clicked.connect(told)
    close = QPushButton("Close")
    close.clicked.connect(d.accept)
    row.addWidget(tell)
    row.addWidget(close)
    lay.addLayout(row)
    d.setMinimumWidth(380)
    d.show()
    _state["pro"] = d  # keep a reference so it isn't collected while open
    return d


# ---------------------------------------------------------------- "Open my village": the live game in its own window
def _web_classes():
    try:
        from aqt.qt import QWebEnginePage, QWebEngineProfile, QWebEngineView
    except ImportError:
        from PyQt6.QtWebEngineCore import QWebEnginePage, QWebEngineProfile
        from PyQt6.QtWebEngineWidgets import QWebEngineView
    return QWebEnginePage, QWebEngineProfile, QWebEngineView


def _game_profile():
    """One persistent browser profile for the game (its own cookies and storage under the add-on's
    user_files, so a sign-in survives closing the window and restarting Anki). Kept for the session:
    a page must never outlive its profile. One per Anki profile (each may be a different player)."""
    safe = "".join(ch if ch.isalnum() else "_" for ch in _profile())
    profiles = _state.setdefault("game_profiles", {})
    if profiles.get(safe) is None:
        _, QWebEngineProfile, _ = _web_classes()
        path = os.path.join(mw.addonManager.addonsFolder(MODULE), "user_files", "game-web-" + safe)
        os.makedirs(path, exist_ok=True)
        prof = QWebEngineProfile("stonehaven-game-" + safe, mw)
        prof.setPersistentStoragePath(path)
        prof.setCachePath(os.path.join(path, "cache"))
        try:
            prof.setPersistentCookiesPolicy(QWebEngineProfile.PersistentCookiesPolicy.ForcePersistentCookies)
        except Exception as e:
            _log(e)
        profiles[safe] = prof
    return profiles[safe]


class VillageWindow(QDialog):
    """The live game in a separate, non-modal Anki window (never inside the deck screen). Closing it
    deletes the page and the view, which ends the game's renderer, timers and GPU work."""

    def __init__(self, url):
        super().__init__(None)
        QWebEnginePage, _, QWebEngineView = _web_classes()
        self.setWindowTitle("Stonehaven")
        self.setAttribute(Qt.WidgetAttribute.WA_DeleteOnClose, True)
        self.console = []  # (level, message) from the page, for the Status view and the harness

        win = self

        class Page(QWebEnginePage):
            def javaScriptConsoleMessage(self, level, message, line, source):
                try:
                    lv = getattr(level, "name", str(level))
                    win.console.append((lv, str(message)[:300]))
                    del win.console[:-200]
                except Exception:
                    pass

        self.page = Page(_game_profile(), self)
        self.view = QWebEngineView(self)
        self.view.setPage(self.page)
        lay = QVBoxLayout(self)
        lay.setContentsMargins(0, 0, 0, 0)
        lay.addWidget(self.view)
        self.resize(1000, 700)
        from aqt.qt import QUrl
        self.view.setUrl(QUrl(url))

    def _teardown(self):
        """Free the page and view once, however the window goes away (close button, Esc, profile close)."""
        if _state.get("village") is self:
            _state["village"] = None
        if getattr(self, "_gone", False):
            return
        self._gone = True
        try:
            self.view.setPage(None)
            self.page.deleteLater()
            self.view.deleteLater()
        except Exception as e:
            _log(e)

    def closeEvent(self, ev):
        self._teardown()
        super().closeEvent(ev)

    def done(self, r):
        # Esc / reject() closes a QDialog without a closeEvent on Qt 6.3+ (and WA_DeleteOnClose deletes it).
        self._teardown()
        super().done(r)


def _alive(w):
    try:
        w.isVisible()  # a deleted C++ object raises RuntimeError
        return True
    except Exception:
        return False


def window_supported():
    """The in-Anki game window needs Qt 6.3+: on Qt 6.2 (Anki 2.1.50) closing a QWebEngineView that uses
    its own profile crashes Anki (harness, 2026-12-02)."""
    try:
        from PyQt6.QtCore import QT_VERSION_STR
        return tuple(int(x) for x in QT_VERSION_STR.split(".")[:2]) >= (6, 3)
    except Exception:
        return False


def open_village():
    """Panel "Open my village". Default: the game in the player's own browser. The game needs WebGPU, and
    no Anki version's built-in browser (Qt WebEngine) gives it a WebGPU adapter yet (harness, 2026-12-02),
    so the in-Anki window (config "village_in_anki": true, Qt 6.3+) only shows "needs WebGPU" today."""
    if _conf().get("village_in_anki") is not True or not window_supported():
        from aqt.utils import openLink
        openLink(core.GAME_URL)
        return None
    w = _state.get("village")
    if w is None or not _alive(w):
        w = _state["village"] = VillageWindow(core.GAME_URL)
    w.show()
    w.raise_()
    w.activateWindow()
    return w


def _toggle_panel(checked=None):
    try:
        c = _conf()
        c["show_panel"] = not panel_on() if checked is None else bool(checked)
        mw.addonManager.writeConfig(MODULE, c)
        a = _state["panel_action"]
        if a is not None:
            a.setChecked(c["show_panel"])
        _panel_refresh()
    except Exception as e:
        _log(e)


def _hook_panel():
    """Late registration (first profile_did_open), once; always appended, so content.stats set by other
    add-ons' hooks earlier in the list is kept and we add after it."""
    if _state["panel_hooked"]:
        return
    try:
        mw.addonManager.setWebExports(__name__, r"web/.*\.(png|ttf)")
    except Exception as e:
        _log(e)
    gui_hooks.deck_browser_will_render_content.append(_on_deck_browser_render)
    _state["panel_hooked"] = True
    # Older Anki draws the deck list before profile_did_open: add our block to that page in place.
    _panel_refresh()


# ---------------------------------------------------------------- hooks
def _on_profile_open():
    try:
        _hook_panel()
    except Exception as e:
        _log(e)
    t = QTimer(mw)
    t.timeout.connect(lambda: _schedule(0))
    t.start(TIMER_S * 1000)
    _state["tick"] = t
    _schedule(10)
    if not _link().get("device_key"):
        QTimer.singleShot(LINK_WINDOW_DELAY_S * 1000, lambda: _link_window(auto=True))
    _check_update()
    path = os.environ.get("STONEHAVEN_SELFTEST")
    if path:
        _selftest(path)


def _on_profile_close():
    # Never raise here: Anki removes a raising hook and skips closing the collection.
    for k in ("tick", "timer", "panel_timer"):
        try:
            if _state[k] is not None:
                _state[k].stop()
        except Exception as e:
            _log(e)
        _state[k] = None
    for k in ("window", "village"):
        try:
            if _state.get(k) is not None and _alive(_state[k]):
                _state[k].close()
        except Exception as e:
            _log(e)
        _state[k] = None


def _selftest(path):
    """Local load proof (no network): reads the collection the way a send does and writes a JSON report."""

    def gather(col):
        r = _reader(col, "selftest-salt")
        due, held = r.due_today()
        return {"loaded": True, "anki_today": r.today, "rollover": r.roll, "utc_offset_min": r.off,
                "snapshot_cards": len(r.snapshot()), "baseline_days": len(r.baseline()),
                "due_today": len(due), "held": len(held), "revlog_rows": len(r.revlog_rows(0))}

    def done(rep):
        rep["menu"] = [a.text() for a in _state["menu"].actions()] if _state["menu"] else []
        rep["status_text"] = status_text()
        with open(path, "w") as f:
            json.dump(rep, f)

    QueryOp(parent=mw, op=gather, success=done).run_in_background()


def setup():
    menu = QMenu("Stonehaven", mw)
    for label, fn in (("Link Stonehaven (QR code)...", _link_window), ("Link with a code...", _pair),
                      ("Status", _status), ("Send reviews now", _send_now)):
        a = QAction(label, mw)
        a.triggered.connect(fn)
        menu.addAction(a)
    a = QAction("Show panel on home screen", mw)
    a.setCheckable(True)
    a.setChecked(panel_on())
    a.triggered.connect(_toggle_panel)
    menu.addAction(a)
    _state["panel_action"] = a
    mw.form.menuTools.addMenu(menu)
    _state["menu"] = menu
    a = QAction("Stonehaven: Report a problem...", mw)
    a.triggered.connect(_report)
    mw.form.menuTools.addAction(a)
    _state["report_action"] = a
    gui_hooks.profile_did_open.append(_on_profile_open)
    gui_hooks.profile_will_close.append(_on_profile_close)
    gui_hooks.reviewer_did_answer_card.append(lambda *a: _schedule(AFTER_ANSWER_S))
    # Debounced: one timer; a sync burst only ever moves the next send, never stacks sends or windows.
    gui_hooks.sync_did_finish.append(lambda: _schedule(AFTER_SYNC_S))
    gui_hooks.sync_did_finish.append(_panel_after_sync)
    gui_hooks.webview_did_receive_js_message.append(_on_js_message)
