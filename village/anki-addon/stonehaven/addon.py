"""Anki glue: menu, hooks, timers. Collection reads run in QueryOp (background,
read-only); network runs in a background task without the collection; config
and the sent-id store are written on the main thread after a reply."""
import json
import os
import time

from aqt import gui_hooks, mw
from aqt.operations import QueryOp
from aqt.qt import (QAction, QColor, QDialog, QHBoxLayout, QLabel, QMenu, QPainter, QPixmap, QPushButton, Qt,
                    QTimer, QVBoxLayout)
from aqt.utils import getText, showInfo, tooltip

from . import core, qr

MODULE = __name__.split(".")[0]
TIMER_S = 5 * 60  # catch-up timer while a profile is open
AFTER_ANSWER_S = 60  # debounce after a review
AFTER_SYNC_S = 5
LINK_WINDOW_DELAY_S = 3  # after a profile opens unlinked, the "Link Stonehaven" window pops up

_state = {"busy": False, "next_ok": 0.0, "timer": None, "tick": None, "menu": None, "window": None, "update": None}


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
            return

        # Main thread: only state and the result (no SQLite; the sent-id store is written in the background).
        def done(fut):
            _state["busy"] = False
            _record(core.send_result(fut), prof)

        _bg(lambda: core.send_background(prep, store), done)

    def failed(e):
        _state["busy"] = False
        _note_error("couldn't read the review log: " + str(e)[:120])
        _schedule(600)

    QueryOp(parent=mw, op=gather, success=gathered).failure(failed).run_in_background()


def _record(res, prof):
    link = _link(prof)
    now = time.time()
    if res["status"] is not None:
        _state["next_ok"] = now + core.BATCH_GAP_S + 1
    if res["sent"]:
        link["last_sent_s"] = now
        link["last_sent_rows"] = res["sent"]
        today = (res.get("resp") or {}).get("today")
        if today:
            link["today"] = {"day": today.get("day"), "counted": today.get("counted"),
                             "credited_min": today.get("credited_min"), "raw_min": today.get("raw_min"),
                             "queue": today.get("queue"), "streak": today.get("streak")}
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


# ---------------------------------------------------------------- hooks
def _on_profile_open():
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
    for k in ("tick", "timer"):
        if _state[k] is not None:
            _state[k].stop()
            _state[k] = None
    if _state["window"] is not None:
        _state["window"].close()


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
    mw.form.menuTools.addMenu(menu)
    _state["menu"] = menu
    gui_hooks.profile_did_open.append(_on_profile_open)
    gui_hooks.profile_will_close.append(_on_profile_close)
    gui_hooks.reviewer_did_answer_card.append(lambda *a: _schedule(AFTER_ANSWER_S))
    # Debounced: one timer; a sync burst only ever moves the next send, never stacks sends or windows.
    gui_hooks.sync_did_finish.append(lambda: _schedule(AFTER_SYNC_S))
