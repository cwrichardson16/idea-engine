"""Stonehaven add-on core: collection reads, payloads and the HTTP client.

No Anki imports here, so the unit tests run without Anki. Every collection
read is a SELECT through `db.all(sql, *args)`; the add-on never writes to the
collection. What is sent follows ANTICHEAT.md "Design B" + "v3":
  pair     {code, utc_offset_min, rollover_hour, snapshot, baseline, coll}
  qr_start {}  -> {token, poll}           (the "Link Stonehaven" window's QR code)
  qr_poll  {poll} -> {waiting} | {code}   (then pair with that code)
  snapshot {key, snapshot}                (more cards, before the first batch)
  reviews  {key, anki_day, utc_offset_min, rollover_hour, reviews, due_list, held_list, past_due}
Card ids leave the computer only as HMAC-SHA256(salt, cid) cut to 16 bytes
(32 hex); the salt never leaves the computer. No card or deck content is sent.
`coll` is SHA-256 of the collection's creation time and first review id: the
server uses it only so two game accounts can't both claim the link day.
"""
import hashlib
import hmac
import json
import os
import secrets
import sqlite3
import time
import urllib.error
import urllib.request

from . import revfilter
from .revfilter import anki_day, day_start_ms

FUNCTION_URL = "https://lqcecndhhmbifrxbexne.supabase.co/functions/v1/anki"
# The game; the QR code opens it with a one-time token (`?link=`), and the game asks before linking.
GAME_URL = "https://stonehaven-spike.vercel.app/"
# Public by design (the game ships the same publishable key in data/src/lib.rs).
PUBLISHABLE = "sb_publishable_INxedNXuIKyn3VJZxYpSgg_enBjwiaY"  # gitleaks:allow (public by design)

MAX_ROWS = 2_000  # server: at most 2,000 rows per batch
BATCH_GAP_S = 20  # server: one batch per device every 20 s
MAX_SNAPSHOT = 50_000  # server: at most 50,000 cards per snapshot post
MAX_PAST_DAYS = 60  # server reads at most 60 past_due entries
MAX_DUE = 30_000  # server: at most 30,000 due/held hashes per batch
BASELINE_DAYS = 30
SENT_KEEP_DAYS = 70  # server keeps raw rows 60 days; ids older than this are never resent
HTTP_TIMEOUT_S = 30
UPDATE_URL = "https://stonehaven-spike.vercel.app/stonehaven-addon.json"  # written by build.py beside the add-on
UPDATE_TIMEOUT_S = 5
UPDATE_NOTICE_GAP_S = 86_400  # at most one "new version" notice a day
QR_POLL_S = 3  # the link window asks every 3 s whether the phone has claimed the QR code


# ---------------------------------------------------------------- identity
def new_salt():
    return secrets.token_hex(32)


def card_hash(salt, cid):
    return hmac.new(salt.encode(), str(int(cid)).encode(), hashlib.sha256).hexdigest()[:32]


def local_utc_offset_min(now_s=None):
    t = time.localtime(now_s if now_s is not None else time.time())
    return int(t.tm_gmtoff // 60)


# ---------------------------------------------------------------- reading the collection
class Reader:
    """Read-only view of one collection at one moment.

    db:           object with .all(sql, *args) -> list of rows (Anki's col.db)
    sched_today:  col.sched.today (days since collection creation)
    rollover:     col.get_config("rollover", 4)
    resched_off:  did -> True when that deck is a filtered deck with rescheduling off
    """

    def __init__(self, db, sched_today, rollover, resched_off, salt, now_ms=None, utc_offset_min=None, crt=None):
        self.db = db
        self.crt = int(crt) if crt is not None else None
        self.sched_today = int(sched_today)
        self.roll = int(rollover) if rollover is not None else 4
        if not 0 <= self.roll <= 23:
            self.roll = 4
        self.resched_off = resched_off
        self.salt = salt
        self.now_ms = int(now_ms if now_ms is not None else time.time() * 1000)
        self.off = int(utc_offset_min if utc_offset_min is not None else local_utc_offset_min(self.now_ms / 1000))
        self.today = anki_day(self.now_ms, self.off, self.roll)
        self._held_decks = {}

    def h(self, cid):
        return card_hash(self.salt, cid)

    def day_of(self, ms):
        return anki_day(ms, self.off, self.roll)

    def abs_day(self, due):
        """A cards.due/odue value as an absolute Anki day.

        Review and day-learning cards store days since collection creation;
        intraday learning stores epoch seconds (Anki's own test: > 1e9)."""
        due = int(due)
        if due > 1_000_000_000:
            d = self.day_of(due * 1000)
        else:
            d = due - self.sched_today + self.today
        return max(0, min(d, 1_000_000))

    def card_due(self, due, odue, odid):
        """Filtered-deck cards are judged by odue (their home-deck due)."""
        return self.abs_day(odue if odid else due)

    def held_deck(self, did):
        if did not in self._held_decks:
            try:
                self._held_decks[did] = bool(self.resched_off(did))
            except Exception:
                self._held_decks[did] = False
        return self._held_decks[did]

    # -- pairing
    def coll_hash(self):
        """SHA-256 of the collection's creation time and its first review id: the same collection gives the
        same hash on any computer or profile copy. None when the creation time isn't known."""
        if self.crt is None:
            return None
        rows = self.db.all("select min(id) from revlog")
        first = int(rows[0][0]) if rows and rows[0][0] is not None else 0
        return hashlib.sha256(f"stonehaven-coll:{self.crt}:{first}".encode()).hexdigest()

    def snapshot(self):
        """Every non-new card: {card, type, queue, ivl, due_day}."""
        out = []
        for cid, typ, queue, ivl, due, odue, odid in self.db.all(
            "select id, type, queue, ivl, due, odue, odid from cards where type != 0"
        ):
            out.append({
                "card": self.h(cid), "type": int(typ), "queue": max(-3, min(int(queue), 4)),
                "ivl": max(-1_000_000_000, min(int(ivl), 100_000)), "due_day": self.card_due(due, odue, odid),
            })
        return out

    def baseline(self):
        """The past 30 Anki days {day: {reviews, seconds}} through the shared filter, zero days included."""
        first = self.today - BASELINE_DAYS
        rows = self.revlog_rows(day_start_ms(first, self.off, self.roll), day_start_ms(self.today, self.off, self.roll))
        per = revfilter.daily(rows, self.off, self.roll)
        out = {}
        for d in range(first, self.today):
            n, ms = per.get(d, (0, 0))
            out[str(d)] = {"reviews": n, "seconds": ms // 1000}
        return out

    # -- revlog
    def revlog_rows(self, since_ms, before_ms=None):
        sql = "select id, cid, type, ease, time, ivl, lastIvl, factor from revlog where id >= ?"
        args = [int(since_ms)]
        if before_ms is not None:
            sql += " and id < ?"
            args.append(int(before_ms))
        sql += " order by id"
        return [
            {"id": int(i), "cid": int(c), "type": int(t), "ease": int(e), "time_ms": int(ms),
             "ivl": int(iv), "last_ivl": int(li), "factor": int(f)}
            for i, c, t, e, ms, iv, li, f in self.db.all(sql, *args)
        ]

    def post_row(self, r):
        """A revlog row as the server takes it (card hashed, time clamped to what the server accepts)."""
        return {
            "id": r["id"], "card": self.h(r["cid"]), "type": max(0, min(r["type"], 5)), "ease": max(0, min(r["ease"], 4)),
            "time_ms": max(0, min(r["time_ms"], revfilter.MAX_TIME_MS)),
            "ivl": max(-1_000_000_000, min(r["ivl"], 1_000_000)), "last_ivl": max(-1_000_000_000, min(r["last_ivl"], 1_000_000)),
            "factor": max(-1_000_000, min(r["factor"], 1_000_000)),
        }

    # -- queue cleared lists
    def due_today(self):
        """(due_list, held_list) for today, from the cards table (not the scheduler queue)."""
        due, held = set(), set()
        for cid, did, queue, typ, d, odue, odid in self.db.all(
            "select id, did, queue, type, due, odue, odid from cards where type != 0 and (queue in (2, 3) or odid != 0)"
        ):
            if odid and self.held_deck(did):
                held.add(cid)
                continue
            if queue in (2, 3) and self.card_due(d, odue, odid) <= self.today:
                due.add(cid)
        start = day_start_ms(self.today, self.off, self.roll)
        for (cid,) in self.db.all("select distinct cid from revlog where id >= ? and type in (0, 1, 2)", start):
            if cid not in held:
                due.add(cid)
        return sorted(self.h(c) for c in due), sorted(self.h(c) for c in held)

    def due_on(self, day):
        """Rebuilt due list for a past day D (late phone sync, ANTICHEAT.md v3):
        cards with a type 0/1/2 row on D, plus review cards whose last answered row
        before D + its ivl <= D (skipping cards whose latest row before D was a
        manual/reschedule row, cards now suspended or deleted)."""
        start = day_start_ms(day, self.off, self.roll)
        end = day_start_ms(day + 1, self.off, self.roll)
        due = {c for (c,) in self.db.all(
            "select distinct cid from revlog where id >= ? and id < ? and type in (0, 1, 2)", start, end)}
        latest = {}
        for cid, rid, typ, ease, ivl in self.db.all(
            "select r.cid, r.id, r.type, r.ease, r.ivl from revlog r join "
            "(select cid, max(id) m from revlog where id < ? group by cid) x on r.id = x.m", start
        ):
            latest[cid] = (rid, typ, ease, ivl)
        live = {c: q for c, q in self.db.all("select id, queue from cards")}
        for cid, (rid, typ, ease, ivl) in latest.items():
            if cid in due or typ not in (0, 1, 2) or ease <= 0 or ivl <= 0:
                continue
            if live.get(cid, -1) == -1:  # deleted or suspended now
                continue
            if self.day_of(rid) + ivl <= day:
                due.add(cid)
        return sorted(self.h(c) for c in due)


# ---------------------------------------------------------------- what to send
def unsent(reader, paired_ms, sent_ids):
    """Revlog rows since pairing that the server hasn't confirmed, oldest first."""
    return [r for r in reader.revlog_rows(paired_ms) if r["id"] not in sent_ids]


def build_batch(reader, rows, pair_day, key, version=None):
    """One `reviews` post from at most MAX_ROWS of `rows` (oldest first). Returns (body, ids).
    It carries this add-on's version (v4+), which the server records on the link."""
    chunk = rows[:MAX_ROWS]
    due, held = reader.due_today()
    past_days = sorted({reader.day_of(r["id"]) for r in chunk if pair_day <= reader.day_of(r["id"]) < reader.today})
    past_days = past_days[-MAX_PAST_DAYS:]
    past = []
    budget = MAX_DUE - len(due) - len(held)
    for d in reversed(past_days):  # newest past days first if the due budget runs short
        lst = reader.due_on(d)
        if len(lst) > budget:
            break
        budget -= len(lst)
        past.append({"day": d, "due_list": lst, "held_list": []})
    past.sort(key=lambda p: p["day"])
    body = {
        "action": "reviews", "key": key, "anki_day": reader.today, "utc_offset_min": reader.off,
        "rollover_hour": reader.roll, "reviews": [reader.post_row(r) for r in chunk],
        "due_list": due[:MAX_DUE], "held_list": held[: max(0, MAX_DUE - len(due))], "past_due": past,
        "addon_version": local_version() if version is None else version,
    }
    return body, [r["id"] for r in chunk]


def pair_bodies(reader, code):
    """The pair post plus any extra `snapshot` posts (each at most 50,000 cards)."""
    snap = reader.snapshot()
    first = {
        "action": "pair", "code": code, "utc_offset_min": reader.off, "rollover_hour": reader.roll,
        "snapshot": snap[:MAX_SNAPSHOT], "baseline": reader.baseline(), "addon_version": local_version(),
    }
    coll = reader.coll_hash()
    if coll:
        first["coll"] = coll
    more = [snap[i:i + MAX_SNAPSHOT] for i in range(MAX_SNAPSHOT, len(snap), MAX_SNAPSHOT)]
    return first, more


def clean_code(code):
    return "".join(ch for ch in str(code).upper() if ch.isalnum())


# ---------------------------------------------------------------- HTTP
class Offline(Exception):
    pass


def post(body, url=FUNCTION_URL, timeout=HTTP_TIMEOUT_S):
    """POST JSON to the anki function. Returns (status, json). Raises Offline on network errors."""
    req = urllib.request.Request(url, data=json.dumps(body).encode(), method="POST")
    req.add_header("content-type", "application/json")
    req.add_header("apikey", PUBLISHABLE)
    req.add_header("authorization", "Bearer " + PUBLISHABLE)
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            return r.status, json.loads(r.read() or b"null")
    except urllib.error.HTTPError as e:
        raw = e.read()
        if e.code >= 500 or e.code in (408,):
            raise Offline(f"server {e.code}")
        try:
            return e.code, json.loads(raw)
        except Exception:
            return e.code, {"error": raw.decode(errors="replace")[:200]}
    except (urllib.error.URLError, TimeoutError, OSError) as e:
        raise Offline(str(e)[:120])


# ---------------------------------------------------------------- local sent-id store (not the collection)
class SentStore:
    """Revlog ids the server has confirmed, in the add-on's own user_files folder.

    Phone reviews arrive in the desktop revlog days later (sync keeps their
    original ids), so a simple "highest id sent" watermark would skip them."""

    def __init__(self, path):
        self.path = path

    def _con(self):
        os.makedirs(os.path.dirname(self.path) or ".", exist_ok=True)
        con = sqlite3.connect(self.path, timeout=10)
        con.execute("create table if not exists sent (id integer primary key)")
        return con

    def ids(self, since_ms=0):
        con = self._con()
        try:
            return {i for (i,) in con.execute("select id from sent where id >= ?", (int(since_ms),))}
        finally:
            con.close()

    def add(self, ids, now_ms=None):
        now_ms = int(now_ms if now_ms is not None else time.time() * 1000)
        con = self._con()
        try:
            with con:
                con.executemany("insert or ignore into sent (id) values (?)", [(int(i),) for i in ids])
                con.execute("delete from sent where id < ?", (now_ms - SENT_KEEP_DAYS * 86_400_000,))
        finally:
            con.close()

    def clear(self):
        try:
            os.remove(self.path)
        except FileNotFoundError:
            pass


def count_from(link):
    """Where sending starts: the start of the link day on a first link (the server's count_from_ms), else pairing."""
    paired = int(link["paired_ms"])
    return min(paired, int(link.get("count_from_ms") or paired))


# ---------------------------------------------------------------- one send step
def prepare_batch(reader, link, store):
    """Collection side of a send (run where the collection may be read).
    Returns None when nothing is unsent, else {"body", "ids", "more"}."""
    since = max(count_from(link), reader.now_ms - SENT_KEEP_DAYS * 86_400_000)
    rows = unsent(reader, since, store.ids(since))
    if not rows:
        return None
    body, ids = build_batch(reader, rows, int(link["pair_day"]), link["device_key"])
    return {"body": body, "ids": ids, "more": len(rows) > len(ids), "now_ms": reader.now_ms}


def network_batch(prep, http=post):
    """Network side: (status, resp) or (None, "offline: ...")."""
    try:
        return http(prep["body"])
    except Offline as e:
        return None, "offline: " + str(e)


def finish_batch(prep, status, resp, store):
    """Record the outcome. Returns
      {"sent", "more", "status", "resp", "error", "unpaired", "retry_s"}."""
    out = {"sent": 0, "more": True, "status": status, "resp": resp, "error": None, "unpaired": False, "retry_s": None}
    if status is None:
        out.update(error=str(resp), retry_s=300, resp=None)
        return out
    if status == 200 and isinstance(resp, dict) and resp.get("ok"):
        store.add(prep["ids"], prep["now_ms"])
        out.update(sent=len(prep["ids"]), more=prep["more"], retry_s=BATCH_GAP_S + 1 if prep["more"] else None)
        return out
    err = resp.get("error") if isinstance(resp, dict) else None
    out["error"] = err or f"server said {status}"
    if status == 401:
        out.update(unpaired=True, more=False)
    elif status == 429:
        retry_ms = resp.get("retry_ms") if isinstance(resp, dict) else None
        if retry_ms:
            out["retry_s"] = max(1, int(retry_ms / 1000) + 1)
        else:
            out["retry_s"] = 3600 if "hour" in str(err) else BATCH_GAP_S + 1
    else:
        out["retry_s"] = 600
    return out


def send_background(prep, store, http=post):
    """Background half of a send: the network post AND the sent-id store write (SQLite, up to a 10 s lock
    wait), so neither ever runs on Anki's main thread. Returns finish_batch's result."""
    status, resp = network_batch(prep, http)
    return finish_batch(prep, status, resp, store)


def send_result(fut):
    """Main-thread half: the background result, or a retry-later error. No I/O."""
    try:
        return fut.result()
    except Exception as e:  # never bother the player; retry later
        return {"sent": 0, "more": True, "status": None, "resp": None, "error": "error: " + str(e)[:120],
                "unpaired": False, "retry_s": 300}


def send_step(reader, link, store, http=post):
    """Send at most one batch (all three halves, on one thread). None when nothing is unsent."""
    prep = prepare_batch(reader, link, store)
    if prep is None:
        return None
    status, resp = network_batch(prep, http)
    return finish_batch(prep, status, resp, store)


def pair_network(first, more, http=post):
    """Pair with the bodies from pair_bodies(). Returns (link dict or None, message or None)."""
    try:
        status, resp = http(first)
    except Offline as e:
        return None, "Can't reach Stonehaven (" + str(e) + "). Check your connection and try again."
    if status != 200 or not isinstance(resp, dict) or not resp.get("device_key"):
        err = resp.get("error") if isinstance(resp, dict) else None
        return None, err or f"Pairing failed ({status})."
    link = {
        "device_key": resp["device_key"], "paired_ms": int(resp["paired_ms"]), "pair_day": int(resp["pair_day"]),
        "count_from_ms": int(resp.get("count_from_ms") or resp["paired_ms"]),
        "utc_offset_min": first["utc_offset_min"], "rollover_hour": first["rollover_hour"],
        "snapshot_cards": len(first["snapshot"]),
    }
    for part in more:
        try:
            status, resp = http({"action": "snapshot", "key": link["device_key"], "snapshot": part,
                                 "addon_version": local_version()})
        except Offline:
            status = None
        if status != 200:
            return link, "Linked, but part of the card list didn't upload; new reviews still count."
        link["snapshot_cards"] += len(part)
    return link, None


def pair_step(reader, code, http=post):
    first, more = pair_bodies(reader, clean_code(code))
    return pair_network(first, more, http)


# ---------------------------------------------------------------- "Report a problem" (Tools menu)
REPORT_MAX = 2000


def report_body(link, text, version=None):
    """The `report` post: the player's words, the add-on's last error and its version. None when
    there is nothing to send. Never anything from the collection (no cards, no decks)."""
    text = " ".join(str(text or "").split())[:REPORT_MAX]
    if not text or not (link or {}).get("device_key"):
        return None
    body = {"action": "report", "key": link["device_key"], "text": text,
            "addon_version": local_version() if version is None else version}
    if link.get("last_error"):
        body["last_error"] = str(link["last_error"])[:500]
    return body


def report_step(link, text, http=post):
    """Send a report. Returns (ok, message for the player)."""
    if not (link or {}).get("device_key"):
        return False, "Link Stonehaven first (Tools > Stonehaven), then report from here."
    body = report_body(link, text)
    if body is None:
        return False, "Say what went wrong first."
    try:
        status, resp = http(body)
    except Offline:
        return False, "Can't reach Stonehaven right now. Check your connection and try again."
    if status == 200 and isinstance(resp, dict) and resp.get("ok"):
        return True, "Thanks, we got it."
    err = resp.get("error") if isinstance(resp, dict) else None
    return False, err or f"The report didn't go through ({status}). Try again later."


# ---------------------------------------------------------------- QR linking
def qr_url(token):
    """The game link inside the QR code."""
    return GAME_URL + "?link=" + token


def qr_start(http=post):
    """A fresh QR token. Returns ({"token", "poll", "url", "expires_ms"}, None) or (None, message)."""
    try:
        status, resp = http({"action": "qr_start"})
    except Offline as e:
        return None, "Can't reach Stonehaven (" + str(e) + "). Retrying..."
    if status != 200 or not isinstance(resp, dict) or not resp.get("token") or not resp.get("poll"):
        err = resp.get("error") if isinstance(resp, dict) else None
        return None, err or f"Couldn't get a link code ({status})."
    return {"token": resp["token"], "poll": resp["poll"], "url": qr_url(resp["token"]),
            "expires_ms": int(resp.get("expires_ms") or 0)}, None


def qr_poll(poll, http=post):
    """("waiting", None) | ("code", "<8 letters>") | ("expired", None) | ("error", message)."""
    try:
        status, resp = http({"action": "qr_poll", "poll": poll})
    except Offline as e:
        return "error", "Can't reach Stonehaven (" + str(e) + "). Retrying..."
    if status == 200 and isinstance(resp, dict) and resp.get("code"):
        return "code", clean_code(resp["code"])
    if status == 200 and isinstance(resp, dict) and resp.get("waiting"):
        return "waiting", None
    if status in (400, 404):
        return "expired", None
    err = resp.get("error") if isinstance(resp, dict) else None
    return "error", err or f"server said {status}"


# ---------------------------------------------------------------- "update available" (a notice only; never installs)
def local_version():
    """The installed add-on's version (manifest.json "version"), 0 if unreadable."""
    try:
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "manifest.json")) as f:
            v = json.load(f).get("version")
        return v if isinstance(v, int) and not isinstance(v, bool) else 0
    except Exception:
        return 0


def fetch_json(url, timeout=UPDATE_TIMEOUT_S):
    req = urllib.request.Request(url, headers={"accept": "application/json"})
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.loads(r.read(4096) or b"null")


def check_update(get=fetch_json, current=None):
    """{"version", "url"} when the published version is newer than this one, else None.
    Silent: any failure (offline, timeout, bad JSON, wrong shape, non-https URL) is None.
    Runs on a background thread only."""
    try:
        j = get(UPDATE_URL)
        v, url = j.get("version"), j.get("url")
        if not isinstance(v, int) or isinstance(v, bool) or not isinstance(url, str) or not url.startswith("https://"):
            return None
        have = local_version() if current is None else current
        return {"version": v, "url": url} if v > have else None
    except Exception:
        return None


def update_notice_due(last_s, now_s=None):
    """At most one notice a day."""
    now_s = time.time() if now_s is None else now_s
    try:
        return not last_s or now_s - float(last_s) >= UPDATE_NOTICE_GAP_S
    except (TypeError, ValueError):
        return True
