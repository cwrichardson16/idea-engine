"""Anki glue: menu, hooks, timers. Collection reads run in QueryOp (background,
read-only); network runs in a background task without the collection; config
and the sent-id store are written on the main thread after a reply."""
import json
import os
import time

from aqt import gui_hooks, mw
from aqt.operations import QueryOp
from aqt.qt import QAction, QMenu, QTimer
from aqt.utils import getText, showInfo, tooltip

from . import core

MODULE = __name__.split(".")[0]
TIMER_S = 5 * 60  # catch-up timer while a profile is open
AFTER_ANSWER_S = 60  # debounce after a review
AFTER_SYNC_S = 5

_state = {"busy": False, "next_ok": 0.0, "timer": None, "tick": None, "menu": None}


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

    return core.Reader(col.db, col.sched.today, col.get_config("rollover", 4), resched_off, salt)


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

        def done(fut):
            _state["busy"] = False
            try:
                status, resp = fut.result()
            except Exception as e:  # never bother the player; retry later
                status, resp = None, "error: " + str(e)[:120]
            res = core.finish_batch(prep, status, resp, store)
            _record(res, prof)

        _bg(lambda: core.network_batch(prep), done)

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
    if not mw.col:
        return
    code, ok = getText("Enter the 8-letter code from the Stonehaven game (Study panel, Link Anki):",
                       parent=mw, title="Link Stonehaven")
    if not ok or not core.clean_code(code):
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
            showInfo(msg or "Linked. Your reviews from now on count in Stonehaven.", title="Stonehaven")
            _schedule(2)

        _bg(lambda: core.pair_network(first, more), done)

    QueryOp(parent=mw, op=gather, success=gathered).with_progress("Reading your collection...").run_in_background()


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
        lines.append("Not linked. Use Tools > Stonehaven > Link Stonehaven.")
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


# ---------------------------------------------------------------- hooks
def _on_profile_open():
    t = QTimer(mw)
    t.timeout.connect(lambda: _schedule(0))
    t.start(TIMER_S * 1000)
    _state["tick"] = t
    _schedule(10)
    path = os.environ.get("STONEHAVEN_SELFTEST")
    if path:
        _selftest(path)


def _on_profile_close():
    for k in ("tick", "timer"):
        if _state[k] is not None:
            _state[k].stop()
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
    for label, fn in (("Link Stonehaven...", _pair), ("Status", _status), ("Send reviews now", _send_now)):
        a = QAction(label, mw)
        a.triggered.connect(fn)
        menu.addAction(a)
    mw.form.menuTools.addMenu(menu)
    _state["menu"] = menu
    gui_hooks.profile_did_open.append(_on_profile_open)
    gui_hooks.profile_will_close.append(_on_profile_close)
    gui_hooks.reviewer_did_answer_card.append(lambda *a: _schedule(AFTER_ANSWER_S))
    gui_hooks.sync_did_finish.append(lambda: _schedule(AFTER_SYNC_S))
