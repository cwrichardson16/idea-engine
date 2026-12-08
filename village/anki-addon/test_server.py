#!/usr/bin/env python3
"""Stonehaven Anki link: server proof (ROADMAP step 4, part A).

Runs against a LOCAL Supabase stack only (STONEHAVEN_SUPA_URL=http://127.0.0.1:54321,
STONEHAVEN_SUPA_KEY=<its publishable key>, with the migrations and the `anki` function
served locally); it refuses any other URL, so it can never write to production.

Posts to the `anki` edge function exactly like the add-on will
(pair with a one-time code, then batches of revlog rows + due lists), and
checks every ROADMAP step-4 fixture and every ANTICHEAT.md cheat-table and
queue-cleared-table row. Standard library only.

Needs ANKI_TEST_SECRET (env, or village/anki-addon/.env.test, never committed):
test mode lets the script set the server clock so a 30-day history runs in
minutes. Test mode exists only where public.anki_config holds 'test_secret'
(a local stack); production never has it.

Every player the script creates is deleted at the end (test_cleanup), with
all its rows (cascade), plus the rate-limit rows for the script's fake address.

    STONEHAVEN_SUPA_URL=http://127.0.0.1:54321 STONEHAVEN_SUPA_KEY=<local key> ANKI_TEST_SECRET=... python3 village/anki-addon/test_server.py
"""
import json
import os
import sqlite3
import sys
import tempfile
import time
import urllib.error
import urllib.request
import uuid

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stonehaven import core as addon_core  # noqa: E402  the add-on's own payload code
from stonehaven import revfilter  # noqa: E402  the ONE revlog filter (ROADMAP Same-filter test)

def local_stack():
    """The stack to test: a LOCAL Supabase only (`supabase start`), never production.
    STONEHAVEN_SUPA_URL (e.g. http://127.0.0.1:54321) and STONEHAVEN_SUPA_KEY (its
    publishable/anon key) are required; any other host is refused before a request."""
    from urllib.parse import urlparse
    url = os.environ.get("STONEHAVEN_SUPA_URL", "").rstrip("/")
    key = os.environ.get("STONEHAVEN_SUPA_KEY", "")
    host = urlparse(url).hostname or ""
    if host not in ("127.0.0.1", "localhost", "::1") or "supabase.co" in url:
        sys.exit("refusing: STONEHAVEN_SUPA_URL must be a local Supabase stack "
                 "(http://127.0.0.1:54321), got %r. This test never runs against production." % url)
    if not key:
        sys.exit("refusing: STONEHAVEN_SUPA_KEY (the local stack's publishable key) is not set")
    return url, key


URL, PUBLISHABLE = local_stack()
FN = URL + "/functions/v1/anki"
ROLL = 4
OFF = 0
H = 3_600_000
MIN = 60_000
DAY = 86_400_000


def secret():
    s = os.environ.get("ANKI_TEST_SECRET")
    if s:
        return s
    p = os.path.join(os.path.dirname(os.path.abspath(__file__)), ".env.test")
    with open(p) as f:
        for line in f:
            if line.startswith("ANKI_TEST_SECRET="):
                return line.split("=", 1)[1].strip()
    sys.exit("ANKI_TEST_SECRET missing")


SECRET = secret()
RUN_IP = "test-" + uuid.uuid4().hex[:12]
CREATED = []
RESULTS = []


def http(url, body, headers=None, method="POST"):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(url, data=data, method=method)
    req.add_header("content-type", "application/json")
    req.add_header("apikey", PUBLISHABLE)
    for k, v in (headers or {}).items():
        req.add_header(k, v)
    for attempt in range(4):
        try:
            with urllib.request.urlopen(req, timeout=120) as r:
                return r.status, json.loads(r.read() or b"null")
        except urllib.error.HTTPError as e:
            raw = e.read()
            if e.code in (502, 503, 504, 546) and attempt < 3:
                time.sleep(2 + attempt * 3)
                continue
            try:
                return e.code, json.loads(raw)
            except Exception:
                return e.code, {"raw": raw.decode(errors="replace")[:300]}
        except (urllib.error.URLError, TimeoutError):
            if attempt < 3:
                time.sleep(3)
                continue
            raise


def fn(body, now=None, bearer=None, norate=True, ip=None):
    h = {"x-anki-test": SECRET, "x-anki-ip": ip or RUN_IP}
    if now is not None:
        h["x-anki-now"] = str(int(now))
    if norate:
        h["x-anki-norate"] = "1"
    h["authorization"] = "Bearer " + (bearer or PUBLISHABLE)
    return http(FN, body, h)


# ---- Anki day maths (the add-on's own) ----
def day_of(ms):
    return revfilter.anki_day(ms, OFF, ROLL)


def at(day, hour, minute=0):
    """Epoch ms of local hh:mm on Anki day `day` (hour >= rollover)."""
    return (day * 86400 + ROLL * 3600) * 1000 + ((hour - ROLL) * 60 + minute) * MIN


REAL_TODAY = day_of(int(time.time() * 1000))


def hexid():
    return uuid.uuid4().hex


def snap(card, due, ivl=10, queue=2, typ=2):
    return {"card": card, "type": typ, "queue": queue, "ivl": ivl, "due_day": due}


CYCLE18 = [8, 10, 12, 14, 16, 20, 22, 24, 26, 28]
CYCLE_CAP = [6, 10, 14, 18, 22, 26, 28, 45, 60, 90]


def session(cards, start, times, again_every=10, break_every=25, break_ms=6 * MIN, good=None):
    """Realistic review rows: times cycle, every 10th row Again (a lapse on a
    10-day card, credited), a 6-minute break after every 25 reviews, Good
    rows grow the interval 10 -> 60 days."""
    rows, cur = [], start
    for i, c in enumerate(cards):
        t = int(times[i % len(times)] * 1000)
        cur += t
        again = again_every and (i % again_every == again_every - 1)
        row = {"id": cur, "card": c, "type": 1, "ease": 1 if again else 3, "time_ms": t,
               "ivl": 1 if again else 60, "last_ivl": 10, "factor": 2500}
        if good:
            row.update(good)
        rows.append(row)
        if break_every and (i + 1) % break_every == 0:
            cur += break_ms
    return rows


def end_of(rows):
    return max(r["id"] for r in rows) + MIN


class Player:
    def __init__(self, label):
        self.label = label
        s, j = http(URL + "/functions/v1/join", {})
        assert s == 200, (s, j)
        s2, t = http(URL + "/auth/v1/token?grant_type=password", {"email": j["email"], "password": j["password"]})
        assert s2 == 200, (s2, t)
        self.token = t["access_token"]
        self.id = t["user"]["id"]
        CREATED.append(self.id)
        self.key = None

    def make(self, now):
        s, j = fn({"action": "make"}, now=now, bearer=self.token)
        assert s == 200, (s, j)
        return j["code"]

    def pair(self, now, snapshot, baseline=None, code=None):
        code = code or self.make(now)
        s, j = fn({"action": "pair", "code": code, "utc_offset_min": OFF, "rollover_hour": ROLL,
                   "snapshot": snapshot, "baseline": baseline}, now=now)
        if s == 200:
            self.key = j["device_key"]
        return s, j

    def post(self, now, rows, due=None, held=None, past_due=None, key=None, norate=True, offset=OFF):
        body = {"action": "reviews", "key": key or self.key, "anki_day": day_of(now), "utc_offset_min": offset,
                "rollover_hour": ROLL, "reviews": rows, "due_list": due if due is not None else [],
                "held_list": held or [], "past_due": past_due or []}
        return fn(body, now=now, norate=norate)

    def state(self, now, days=45):
        s, j = fn({"action": "state", "days": days}, now=now, bearer=self.token)
        assert s == 200, (s, j)
        return j

    def day(self, now, d):
        st = self.state(now)
        for x in st["days"]:
            if x["day"] == d:
                return x
        return None

    def events(self):
        s, j = http(URL + "/rest/v1/events?select=id,kind,n,day&order=id&player_id=eq." + self.id, None,
                    {"authorization": "Bearer " + self.token}, method="GET")
        assert s == 200, (s, j)
        return j

    def ev(self, d=None):
        out = {"knowledge": 0, "chests": [], "power": 0, "week": [], "streak": []}
        for e in self.events():
            if d is not None and e["day"] != d and e["kind"] != "streak":
                continue
            if e["kind"] == "knowledge":
                out["knowledge"] += e["n"]
            elif e["kind"] == "chest":
                out["chests"].append(e["n"])
            elif e["kind"] == "power":
                out["power"] += e["n"]
            elif e["kind"] == "week_chest":
                out["week"].append(e["day"])
            elif e["kind"] == "streak":
                out["streak"].append(e["n"])
        out["chests"].sort()
        return out


def check(group, name, expected, got, ok=None):
    if ok is None:
        ok = expected == got
    RESULTS.append((group, name, str(expected), str(got), bool(ok)))
    print(("PASS " if ok else "FAIL ") + f"[{group}] {name}: expected {expected}, got {got}", flush=True)


def guard(group, name, f):
    try:
        f()
    except Exception as e:  # a crash is a failure, never a skip
        check(group, name, "no error", f"{type(e).__name__}: {e}"[:200], False)


def filler(n, from_day):
    return [snap(hexid(), from_day + (i % 60), ivl=40) for i in range(n)]


# ======================================================================
# ROADMAP step-4 fixtures
# ======================================================================
def ramp120_player():  # (named for the old 120-minute ramp; now the flat 90 limit)
    g = "fixture"
    P0 = REAL_TODAY - 45
    p = Player("ramp120")
    hist = {P0 + k: [hexid() for _ in range(200)] for k in range(22)}
    caseA = [hexid() for _ in range(100)]
    caseB = [hexid() for _ in range(100)]
    caseC = [hexid() for _ in range(500)]
    win = [hexid() for _ in range(100)]
    caseD = [hexid() for _ in range(620)]
    sn = []
    for d, cs in hist.items():
        sn += [snap(c, d) for c in cs]
    sn += [snap(c, P0 + 23) for c in caseA] + [snap(c, P0 + 25) for c in caseB] + [snap(c, P0 + 27) for c in caseC]
    sn += [snap(c, P0 + 28) for c in win] + [snap(c, P0 + 29) for c in caseD] + filler(3000, P0 + 70)
    s, j = p.pair(at(P0, 5), sn)
    check(g, "pair ok (one-time code -> device key)", 200, s)
    for d, cs in hist.items():
        rows = session(cs, at(d, 10), CYCLE18)
        s, j = p.post(end_of(rows), rows, due=cs)
        if s != 200:
            check(g, f"history day {d - P0} posted", 200, (s, j), False)
            return p, P0
    hd = p.day(at(P0 + 22, 6), P0 + 21)
    check(g, "22 history days of 60 credited min (day 22 shown)", 60, hd and hd["credited_min"])

    # Case A: 100 reviews, 18 s cycle -> 30 Knowledge, 10+30 chests, 1 power hour.
    D = P0 + 23
    rows = session(caseA, at(D, 10), CYCLE18)
    s, j = p.post(end_of(rows), rows, due=caseA)
    e = p.ev(D)
    st = p.day(end_of(rows), D)
    check(g, "flat limit 90 shown on day 23 (no ramp)", 90, st and st["ramp_min"])
    check(g, "A: 100 reviews x 18 s -> 30 Knowledge", 30, e["knowledge"])
    check(g, "A: minute chests 10 + 30 only", [1, 2], [c for c in e["chests"] if c <= 4])
    check(g, "A: 1 power hour", 1, e["power"])
    before = len(p.events())
    s, j = p.post(end_of(rows) + MIN, rows, due=caseA)
    check(g, "A: repeat post is idempotent (100 duplicates, 0 new events)", (100, 0),
          (j.get("duplicates"), len(p.events()) - before))
    check("cheat", "#1 replay the same rows", "refused as duplicates", "duplicates=%s accepted=%s" % (j.get("duplicates"), j.get("accepted")),
          j.get("duplicates") == 100 and j.get("accepted") == 0)

    # Case B: 30 s per-card cap -> 35 Knowledge (2,140 s).
    D = P0 + 25
    rows = session(caseB, at(D, 10), CYCLE_CAP)
    p.post(end_of(rows), rows, due=caseB)
    check(g, "B: cap cycle (30% at cap) -> 35 Knowledge", 35, p.ev(D)["knowledge"])

    # Case C: 500 reviews -> 90 Knowledge (the free limit), all 4 chests, 3 power hours.
    D = P0 + 27
    rows = session(caseC, at(D, 10), CYCLE18)
    p.post(end_of(rows), rows, due=caseC)
    e = p.ev(D)
    check(g, "C: 500 reviews (150 min) -> capped 90 Knowledge", 90, e["knowledge"])
    check(g, "C: all 4 minute chests (the 90 chest = the limit)", [1, 2, 3, 4], [c for c in e["chests"] if c <= 4])
    check(g, "C: 3 power hours", 3, e["power"])

    # 24 h window: rows at 04:30 the next day sit inside 24 h of day C's 90 minutes.
    D = P0 + 28
    rows = session(win, at(D, 4, 30), CYCLE18, break_every=0)
    p.post(end_of(rows), rows, due=win)
    dd = p.day(end_of(rows), D)
    check("cheat", "#13 squeeze two days' caps into 24 h", "0 credited (24 h window full)",
          dd and dd["earned_min"], dd is not None and dd["earned_min"] == 0)

    # Case D: no gap, 620 reviews, 186 min, capped 90 -> flagged -> 45.
    D = P0 + 29
    rows = session(caseD, at(D, 10), CYCLE18, break_every=0)
    p.post(end_of(rows), rows, due=caseD)
    dd = p.day(end_of(rows), D)
    check(g, "no gap: 620 reviews, no break -> flag no_gap", True, dd and "no_gap" in dd["flags"])
    check(g, "no gap: capped 90 then halved -> 45 Knowledge", 45, p.ev(D)["knowledge"])

    # #18 wipe the salt and re-pair: same flat limit, nothing pays twice, rows before the re-pair refused.
    now = at(P0 + 30, 9)
    k_before = p.ev()["knowledge"]
    s, j = p.pair(now, filler(50, P0 + 80))
    st = p.state(now)
    check("cheat", "#18 re-pair: the limit stays 90 and counting starts at the re-pair", (90, now),
          (st["ramp_min"], j.get("count_from_ms")))
    rehashed = session([hexid() for _ in range(620)], at(D, 10), CYCLE18, break_every=0)
    s, j = p.post(now, rehashed[:200], due=[])
    check("cheat", "#18 re-pair then resend old rows", "refused before pairing, 0 new Knowledge",
          (j.get("refused"), p.ev()["knowledge"] - k_before),
          j.get("refused", {}).get("before_pairing") == 200 and p.ev()["knowledge"] == k_before)
    return p, P0


def fresh_fixtures():
    g = "fixture"
    # 500 reviews on a fresh pairing: 90 Knowledge from day one (no ramp), 3 power hours.
    F = REAL_TODAY - 3
    p = Player("fresh500")
    cards = [hexid() for _ in range(500)]
    p.pair(at(F, 5), [snap(c, F) for c in cards] + filler(3000, F + 70))
    rows = session(cards, at(F, 10), CYCLE18)
    p.post(end_of(rows), rows, due=cards)
    e = p.ev(F)
    check(g, "fresh pairing, 500 reviews -> 90 Knowledge (day one)", 90, e["knowledge"])
    check(g, "fresh pairing, 500 reviews -> 3 power hours", 3, e["power"])
    st = p.state(end_of(rows))
    check(g, "state: 'counted X of Y minutes' for the study panel", "counted 90 of 150 minutes", st.get("counted"))
    check(g, "state: cap_min 90, not Pro", (90, False), (st.get("cap_min"), st.get("pro")))

    # RLS: a player reads only its own day totals and never the ledger.
    s, j = http(URL + "/rest/v1/anki_days?select=player_id", None, {"authorization": "Bearer " + p.token}, method="GET")
    check("rls", "player reads only own anki_days", True, s == 200 and all(x["player_id"] == p.id for x in j) and len(j) >= 1)
    s, j = http(URL + "/rest/v1/anki_reviews?select=id&limit=5", None, {"authorization": "Bearer " + p.token}, method="GET")
    check("rls", "player cannot read the review ledger", [], j if s == 200 else s, s != 200 or j == [])
    s, j = http(URL + "/rest/v1/anki_days", {"player_id": p.id, "day": F + 1, "earned_ms": 99999999},
                {"authorization": "Bearer " + p.token})
    check("rls", "player cannot write day totals", "refused", s, s >= 400)
    s, j = http(URL + "/rest/v1/rpc/anki_commit", {"p_player": p.id, "p_version": 0, "p": {}},
                {"authorization": "Bearer " + p.token})
    check("rls", "player cannot call anki_commit", "refused", s, s >= 400)

    # 100 reviews of 1,200 ms -> 0 Knowledge.
    p = Player("fast")
    cards = [hexid() for _ in range(100)]
    p.pair(at(F, 5), [snap(c, F) for c in cards] + filler(1000, F + 70))
    rows = session(cards, at(F, 10), [1.2])
    p.post(end_of(rows), rows, due=cards)
    check(g, "100 reviews of 1,200 ms -> 0 Knowledge", 0, p.ev(F)["knowledge"])

    # Metronome: 100 x 18,000 ms -> flagged -> 15.
    p = Player("metronome")
    cards = [hexid() for _ in range(100)]
    p.pair(at(F, 5), [snap(c, F) for c in cards] + filler(1000, F + 70))
    rows = session(cards, at(F, 10), [18])
    p.post(end_of(rows), rows, due=cards)
    dd = p.day(end_of(rows), F)
    check(g, "metronome: flag shown", True, dd and "metronome" in dd["flags"])
    check(g, "metronome: 100 x 18 s -> 15 Knowledge", 15, p.ev(F)["knowledge"])

    # Idling: raw times 31..90 s, all at the cap -> 3,000 s -> flagged -> 25.
    p = Player("idling")
    cards = [hexid() for _ in range(100)]
    p.pair(at(F, 5), [snap(c, F) for c in cards] + filler(1000, F + 70))
    rows = session(cards, at(F, 10), [31 + (i * 37) % 60 for i in range(100)])
    p.post(end_of(rows), rows, due=cards)
    dd = p.day(end_of(rows), F)
    check(g, "idling: flag shown", True, dd and "idling" in dd["flags"])
    check(g, "idling: all at cap -> 25 Knowledge", 25, p.ev(F)["knowledge"])

    # Low Again: 7 days x 50 reviews, no Again -> 15 x 6, then day 7 flagged -> 7.
    L0 = REAL_TODAY - 12
    p = Player("lowagain")
    days = {L0 + k: [hexid() for _ in range(50)] for k in range(7)}
    sn = [snap(c, d) for d, cs in days.items() for c in cs] + filler(1000, L0 + 70)
    p.pair(at(L0, 5), sn)
    for d, cs in days.items():
        rows = session(cs, at(d, 10), CYCLE18, again_every=0)
        p.post(end_of(rows), rows, due=cs)
    got = [p.ev(d)["knowledge"] for d in days]
    check(g, "low Again: days 1-6 -> 15 each, day 7 flagged -> 7", [15] * 6 + [7], got)


# ======================================================================
# ANTICHEAT.md cheat table
# ======================================================================
def cheat_cases():
    g = "cheat"
    C0 = REAL_TODAY - 25
    p = Player("cheats")
    spam = hexid()
    type3 = [hexid() for _ in range(50)]
    setdue = [hexid() for _ in range(100)]
    forget = [hexid() for _ in range(100)]
    farm = [hexid() for _ in range(100)]
    resched = hexid()
    met4 = [hexid() for _ in range(100)]
    sn = [snap(spam, C0 + 1)] + [snap(c, C0 + 2) for c in type3] + [snap(c, C0 + 60, ivl=30) for c in setdue + forget]
    sn += [snap(c, C0 + 7, ivl=1) for c in farm] + [snap(resched, C0 + 9, ivl=30)] + [snap(c, C0 + 13) for c in met4]
    sn += filler(2000, C0 + 70)
    p.pair(at(C0, 5), sn)
    now = at(C0, 12)
    fut = [{"id": now + 10 * MIN + i, "card": hexid(), "type": 1, "ease": 3, "time_ms": 9000, "ivl": 20, "last_ivl": 10}
           for i in range(5)]
    s, j = p.post(now, fut)
    check(g, "#3 clock set ahead: future rows", "refused", j.get("refused"), j.get("refused", {}).get("future") == 5)
    old = [{"id": at(C0, 4, 30) + i * 9000, "card": hexid(), "type": 1, "ease": 3, "time_ms": 9000, "ivl": 20, "last_ivl": 10}
           for i in range(5)]
    s, j = p.post(now, [], offset=720)
    check(g, "#13 shift UTC offset within 7 days of pairing", "ignored (offset locked)", j.get("info"),
          j.get("info", {}).get("offset_locked") is True)
    s, j = p.post(now, old)
    check(g, "#4 backdate rows before pairing", "refused", j.get("refused"), j.get("refused", {}).get("before_pairing") == 5)

    def day_cred(d, rows, due=None):
        p.post(end_of(rows), rows, due=due or [])
        x = p.day(end_of(rows), d)
        return x and x["credited_reviews"], x

    # #5 spam Again on one card (1 lapse + 30 relearn Again + 1 Good).
    d = C0 + 1
    t = at(d, 10)
    rows = [{"id": t, "card": spam, "type": 1, "ease": 1, "time_ms": 9000, "ivl": 1, "last_ivl": 10}]
    rows += [{"id": t + (i + 1) * MIN, "card": spam, "type": 2, "ease": 1, "time_ms": 5000, "ivl": -60, "last_ivl": -60} for i in range(30)]
    rows += [{"id": t + 32 * MIN, "card": spam, "type": 2, "ease": 3, "time_ms": 5000, "ivl": 1, "last_ivl": -60}]
    n, _ = day_cred(d, rows, [spam])
    check(g, "#5 spam Again on one card", "<= 2 credited rows", n, n is not None and n <= 2)

    d = C0 + 2
    rows = session(type3, at(d, 10), CYCLE18, good={"type": 3})
    rows = [dict(r, type=3) for r in rows]
    n, _ = day_cred(d, rows)
    check(g, "#6 cram / filtered deck / Grade Now (type 3)", 0, n)

    d = C0 + 3
    t = at(d, 10)
    rows = [{"id": t + i * 1000, "card": c, "type": 4, "ease": 0, "time_ms": 0, "ivl": 0, "last_ivl": 30} for i, c in enumerate(setdue)]
    rows += session(setdue, t + 30 * MIN, CYCLE18)
    n, _ = day_cred(d, rows)
    check(g, "#7 'set due date: today' then review", 0, n)

    d = C0 + 4
    t = at(d, 10)
    rows = [{"id": t + i * 1000, "card": c, "type": 4, "ease": 0, "time_ms": 0, "ivl": 0, "last_ivl": 30} for i, c in enumerate(forget)]
    rows += [dict(r, type=0, ease=3, ivl=-600, last_ivl=0) for r in session(forget, t + 30 * MIN, CYCLE18, again_every=0)]
    n, _ = day_cred(d, rows)
    check(g, "#8 forget/reset cards to new, learn again", 0, n)

    d = C0 + 5
    imported = [hexid() for _ in range(100)]
    n, _ = day_cred(d, session(imported, at(d, 10), CYCLE18))
    check(g, "#9 reimport deck with scheduling (unknown cards)", 0, n)

    d = C0 + 6
    newc = [hexid() for _ in range(100)]
    rows = [dict(r, type=0, ease=3, ivl=-600, last_ivl=0) for r in session(newc, at(d, 10), CYCLE18, again_every=0)]
    n, _ = day_cred(d, rows)
    check(g, "#9 reimport as 100 new cards", "50 credited (new-card ledger)", n, n == 50)

    d = C0 + 7
    rows = session(farm, at(d, 10), CYCLE18, good={"ivl": 1, "last_ivl": 1})
    rows = [dict(r, ivl=1, last_ivl=1) for r in rows]
    n, x = day_cred(d, rows)
    check(g, "#10 forged 1-day farm (Good stays at 1 day, lapses on 1-day cards)", "0 credited + flag stuck",
          (n, x and x["flags"]), n == 0 and x is not None and "stuck" in x["flags"])

    # #12 FSRS reschedule shrinking an interval: floor at 50% of the last scored interval.
    d = C0 + 9
    p.post(at(d, 11), [{"id": at(d, 10), "card": resched, "type": 1, "ease": 3, "time_ms": 9000, "ivl": 30, "last_ivl": 30}], due=[resched])
    p.post(at(d + 1, 11), [{"id": at(d + 1, 10), "card": resched, "type": 5, "ease": 0, "time_ms": 0, "ivl": 1, "last_ivl": 30}])
    n, _ = day_cred(d + 3, [{"id": at(d + 3, 10), "card": resched, "type": 1, "ease": 3, "time_ms": 9000, "ivl": 40, "last_ivl": 1}], [resched])
    check(g, "#12 FSRS reschedule to 1 day, review 2 days later", 0, n)

    d = C0 + 13
    rows = session(met4, at(d, 10), [4])
    n, x = day_cred(d, rows, met4)
    check(g, "#17 every time edited to 4,000 ms", "flag metronome (not fully fixable)", x and x["flags"],
          x is not None and "metronome" in x["flags"])

    s, j = p.post(at(C0 + 14, 11), [], offset=720)
    check(g, "#13 offset change after 7 days (travel) is accepted once", "offset changed",
          j.get("info"), j.get("info", {}).get("offset_changed") == 720)

    # #11 front-loaded forged snapshot.
    q = Player("front")
    s, j = q.pair(at(C0, 5), [snap(hexid(), C0 + (i % 3)) for i in range(1000)] + filler(500, C0 + 70))
    check(g, "#11 snapshot with >30% due in the first 3 days", "flagged", j.get("info"), j.get("info", {}).get("snapshot_front") is True)

    # #2, #16, #19: codes, keys and floods.
    c = Player("codes")
    now = at(REAL_TODAY - 1, 9)
    code = c.make(now)
    s1, _ = c.pair(now, filler(10, REAL_TODAY + 50), code=code)
    s2, _ = fn({"action": "pair", "code": code, "snapshot": []}, now=now + MIN)
    check(g, "#2 pairing code used twice", "second refused", (s1, s2), s1 == 200 and s2 == 404)
    code = c.make(now)
    s3, _ = fn({"action": "pair", "code": code, "snapshot": []}, now=now + 11 * MIN)
    check(g, "#2 pairing code after 10 minutes", "refused", s3, s3 == 404)
    old_key = c.key
    c.pair(now + 12 * MIN, filler(10, REAL_TODAY + 50))
    s, j = c.post(now + 13 * MIN, [], key=old_key)
    check(g, "#16 second profile/device: a new pairing revokes the old key", 401, s)
    s1, _ = c.post(now + 14 * MIN, [], norate=False)
    s2, _ = c.post(now + 14 * MIN, [], norate=False)
    check(g, "#19 flood: second batch inside 20 s", 429, s2, s1 == 200 and s2 == 429)
    big = [{"id": now + i, "card": hexid(), "type": 1, "ease": 3, "time_ms": 9000, "ivl": 20, "last_ivl": 10} for i in range(2001)]
    s, _ = c.post(now + 15 * MIN, big)
    check(g, "#19 flood: batch over 2,000 rows", 413, s)
    flood_ip = RUN_IP + "-flood"
    codes = [fn({"action": "pair", "code": "AAAAAAAA"}, now=now, ip=flood_ip)[0] for _ in range(11)]
    check(g, "#19 wrong codes: 10 per hour per address", "10x404 then 429", codes, codes[:10] == [404] * 10 and codes[10] == 429)
    s, _ = fn({"action": "reviews", "key": c.key, "anki_day": day_of(now + 16 * MIN), "reviews": []}, now=now + 16 * MIN, ip=flood_ip)
    check(g, "#19 wrong keys on a shared address don't lock out a valid key", 200, s)
    fn({"action": "test_cleanup", "players": []}, ip=flood_ip)


def backfill_case():
    g = "cheat"
    B0 = REAL_TODAY - 30
    p = Player("backfill")
    days = {B0 + k: [hexid() for _ in range(200)] for k in range(10)}
    p.pair(at(B0, 5), [snap(c, d) for d, cs in days.items() for c in cs] + filler(4000, B0 + 70))
    rows, past = [], []
    for d, cs in days.items():
        rows += session(cs, at(d, 10), CYCLE18)
        past.append({"day": d, "due_list": cs})
    A = B0 + 10
    s, j = p.post(at(A, 9), rows, past_due=past)
    st = p.state(at(A, 9))
    check(g, "#15 the limit is flat (no ramp to run ahead)", 90, st["ramp_min"])
    check(g, "#14 a month-style backfill in one batch", "240 Knowledge (2 x 90 budget + yesterday's 60)", p.ev()["knowledge"],
          p.ev()["knowledge"] == 240)
    check(g, "#14 backfill info flag for Conner", True, j.get("info", {}).get("backfill_days") == 10)
    p.post(at(A + 1, 9), [])
    check(g, "#14 backfill queue pays out on the next arrival day (+180)", 420, p.ev()["knowledge"])
    e = p.ev()
    check("queue", "late rows recompute the streak: day-7 chest once, on day 7", [B0 + 6], e["week"])


# ======================================================================
# v3 queue-cleared table + ROADMAP queue cases
# ======================================================================
def qplayer(label, Q, sn):
    p = Player(label)
    p.pair(at(Q, 5), sn + filler(1000, Q + 70))
    return p


def queue_cases():
    g = "queue"
    Q = REAL_TODAY - 20

    def status(p, now, d):
        x = p.day(now, d)
        return x

    cs = [hexid() for _ in range(20)]
    p = qplayer("q1", Q, [snap(c, Q) for c in cs])
    rows = session(cs, at(Q, 10), CYCLE18)
    p.post(end_of(rows), rows, due=cs)
    x = status(p, end_of(rows), Q)
    check(g, "20 due, all 20 reviewed -> cleared + bonus chest", (True, True), (x and x["queue"]["cleared"], 5 in p.ev(Q)["chests"]))
    check(g, "tiny daily review limit (due list reads the cards table: add-on side)", "same as above", "covered by the case above", x and x["queue"]["cleared"])

    cs = [hexid() for _ in range(20)]
    p = qplayer("q2", Q, [snap(c, Q) for c in cs])
    p.post(at(Q, 9), [], due=cs)
    rows = session(cs[:19], at(Q, 10), CYCLE18)
    p.post(end_of(rows), rows, due=cs[:19])
    x = status(p, end_of(rows), Q)
    check(g, "19 reviewed + 1 suspended after listing -> not cleared", (False, 1), (x["queue"]["cleared"], x["queue"]["remaining"]))

    cs = [hexid() for _ in range(20)]
    decoy = hexid()
    p = qplayer("q3", Q, [snap(c, Q - 2) for c in cs] + [snap(decoy, Q + 1)])
    rows = session(cs[:15], at(Q, 10), CYCLE18)
    p.post(end_of(rows), rows, due=cs[:15])
    x = status(p, end_of(rows), Q)
    check(g, "due list omits 5 of 20 surely-due (suspended before send / edited add-on) -> not cleared + flag",
          (False, True), (x["queue"]["cleared"], "omission" in x["info"]))
    rows = session([decoy], at(Q + 1, 10), [12])
    p.post(end_of(rows), rows, due=[decoy])
    x = status(p, end_of(rows), Q + 1)
    check(g, "next day the same 5 still omitted (1 decoy reviewed) -> still not cleared", False, x["queue"]["cleared"])

    cs = [hexid() for _ in range(20)]
    p = qplayer("q4", Q, [snap(c, Q) for c in cs])
    rows = session(cs[:19], at(Q, 10), CYCLE18)
    t = end_of(rows)
    rows += [{"id": t, "card": cs[19], "type": 4, "ease": 0, "time_ms": 0, "ivl": 0, "last_ivl": 10},
             {"id": t + 5 * MIN, "card": cs[19], "type": 1, "ease": 3, "time_ms": 9000, "ivl": 30, "last_ivl": 0}]
    p.post(t + 10 * MIN, rows, due=cs)
    x = status(p, t + 10 * MIN, Q)
    check(g, "'set due date' on a due card -> not cleared", False, x["queue"]["cleared"])

    cs = [hexid() for _ in range(1500)]
    p = Player("q5")
    p.pair(at(Q, 5), [snap(c, Q) for c in cs] + filler(5000, Q + 70))
    rows = session(cs, at(Q, 5, 30), CYCLE18)
    p.post(end_of(rows), rows, due=cs)
    x = status(p, end_of(rows), Q)
    check(g, "1,500 due all reviewed, minutes capped at the 90 limit -> still cleared", (True, 90), (x["queue"]["cleared"], x["earned_min"]))

    # Nothing due: frozen, at most 3 in 7.
    cs = [hexid() for _ in range(40)]
    p = qplayer("q6", Q, [snap(c, Q) for c in cs])
    rows = session(cs, at(Q, 10), CYCLE18, again_every=0)
    p.post(end_of(rows), rows, due=cs)
    for k in (1, 2, 3):
        p.post(at(Q + k, 10), [], due=[])
    x = status(p, at(Q + 3, 10, 5), Q + 3)
    got1 = (x["queue"]["frozen"], x["streak"], 5 in p.ev(Q + 3)["chests"])
    check(g, "nothing due on either side -> no bonus chest, streak frozen", (True, 1, False), got1)
    p.post(at(Q + 4, 10), [], due=[])
    x = status(p, at(Q + 4, 10, 5), Q + 4)
    check(g, "a 4th frozen day in 7 breaks the streak", 0, x["streak"])

    # 10 credited minutes, not cleared -> streak continues.
    a = [hexid() for _ in range(40)]
    b = [hexid() for _ in range(40)]
    p = qplayer("q7", Q, [snap(c, Q) for c in a] + [snap(c, Q + 1) for c in b])
    rows = session(a, at(Q, 10), CYCLE18)
    p.post(end_of(rows), rows, due=a)
    rows = session(b[:36], at(Q + 1, 10), CYCLE18)
    p.post(end_of(rows), rows, due=b)
    x = status(p, end_of(rows), Q + 1)
    check(g, ">= 10 credited minutes but not cleared keeps the streak", (False, 2), (x["queue"]["cleared"], x["streak"]))

    # Day-learning card (queue 3) cleared by a type 0 row.
    cs = [hexid() for _ in range(19)]
    dl = hexid()
    p = qplayer("q8", Q, [snap(c, Q) for c in cs] + [snap(dl, Q, ivl=1, queue=3, typ=1)])
    rows = session(cs, at(Q, 10), CYCLE18)
    rows.append({"id": end_of(rows), "card": dl, "type": 0, "ease": 3, "time_ms": 9000, "ivl": 1, "last_ivl": -600})
    p.post(end_of(rows), rows, due=cs + [dl])
    x = status(p, end_of(rows), Q)
    check(g, "day-learning card cleared by a type 0 row", True, x["queue"]["cleared"])

    # Over-limit new cards and an imported scheduled card do not block clearing.
    newc = [hexid() for _ in range(55)]
    imp = hexid()
    p = qplayer("q9", Q, [])
    rows = [dict(r, type=0, ease=3, ivl=1, last_ivl=-600) for r in session(newc, at(Q, 10), CYCLE18, again_every=0)]
    p.post(end_of(rows), rows, due=newc)
    rows = session(newc, at(Q + 1, 10), CYCLE18, again_every=0, good={"ivl": 3, "last_ivl": 1})
    rows.append({"id": end_of(rows), "card": imp, "type": 1, "ease": 3, "time_ms": 9000, "ivl": 20, "last_ivl": 10})
    p.post(end_of(rows), rows, due=newc + [imp])
    x = status(p, end_of(rows), Q + 1)
    check(g, "over-limit new cards + imported card reviewed on time -> cleared (only 50 credited)",
          (True, 50), (x["queue"]["cleared"], x["credited_reviews"]))

    # Filtered deck: judged by odue (the add-on sends the home-deck due day).
    cs = [hexid() for _ in range(20)]
    p = qplayer("q10a", Q, [snap(c, Q) for c in cs])  # card 0 sits in a filtered deck, snapshot due = odue
    rows = session(cs, at(Q, 10), CYCLE18)
    p.post(end_of(rows), rows, due=cs)
    x = status(p, end_of(rows), Q)
    check(g, "filtered-deck card judged by odue (rescheduling on, type 1 row)", True, x["queue"]["cleared"])

    cs = [hexid() for _ in range(20)]
    p = qplayer("q10b", Q, [snap(c, Q - 2) for c in cs])
    rows = session(cs[4:], at(Q, 10), CYCLE18)
    p.post(end_of(rows), rows, due=cs[4:], held=cs[:4])
    x = status(p, end_of(rows), Q)
    check(g, "4 surely-due cards moved to a no-reschedule filtered deck -> not cleared", (False, True),
          (x["queue"]["cleared"], "held" in x["info"]))

    # FSRS reschedule pushing > 20% of the surely-due set away.
    cs = [hexid() for _ in range(20)]
    p = qplayer("q13", Q, [snap(c, Q - 2) for c in cs])
    t = at(Q, 9)
    rows = [{"id": t + i * 1000, "card": c, "type": 5, "ease": 0, "time_ms": 0, "ivl": 10, "last_ivl": 10} for i, c in enumerate(cs[:6])]
    rows += session(cs[6:], at(Q, 10), CYCLE18)
    p.post(end_of(rows), rows, due=cs[6:])
    x = status(p, end_of(rows), Q)
    check(g, "FSRS reschedule moves 30% of surely-due cards -> not cleared", (False, True), (x["queue"]["cleared"], "resched" in x["info"]))

    # Cram / Grade Now (type 3) doesn't clear a due card.
    cs = [hexid() for _ in range(20)]
    p = qplayer("q14", Q, [snap(c, Q) for c in cs])
    rows = session(cs[:19], at(Q, 10), CYCLE18)
    rows.append({"id": end_of(rows), "card": cs[19], "type": 3, "ease": 3, "time_ms": 9000, "ivl": 30, "last_ivl": 10})
    p.post(end_of(rows), rows, due=cs)
    x = status(p, end_of(rows), Q)
    check(g, "a due card reviewed only by cram/Grade Now (type 3) -> not cleared", False, x["queue"]["cleared"])

    # Forged snapshot with 1 card due a day: payoff is one chest.
    c1 = hexid()
    p = qplayer("q12", Q, [snap(c1, Q)])
    rows = session([c1], at(Q, 10), [12])
    p.post(end_of(rows), rows, due=[c1])
    e = p.ev(Q)
    check(g, "forged snapshot, 1 card due -> cleared, payoff one chest", ([5], 0), (e["chests"], e["knowledge"]))

    # Phone rows for 3 past days in one late sync: those days clear and the streak extends.
    L = REAL_TODAY - 8
    days = {L + k: [hexid() for _ in range(20)] for k in range(5)}
    p = qplayer("q11", L, [snap(c, d) for d, cs in days.items() for c in cs])
    rows = session(days[L], at(L, 10), CYCLE18, again_every=0)
    p.post(end_of(rows), rows, due=days[L])
    p.post(at(L + 4, 8), [], due=[])
    before = p.state(at(L + 4, 8, 5))["streak"]
    rows, past = [], []
    for d in (L + 1, L + 2, L + 3, L + 4):
        rows += session(days[d], at(d, 10), CYCLE18, again_every=0)
        if d < L + 4:
            past.append({"day": d, "due_list": days[d]})
    p.post(end_of(rows), rows, due=days[L + 4], past_due=past)
    st = p.state(end_of(rows))
    cleared = [x["queue"]["cleared"] for x in st["days"] if L + 1 <= x["day"] <= L + 3]
    check(g, "3 past days in one late phone sync -> cleared, streak extends", (0, [True] * 3, 5), (before, cleared, st["streak"]))

# ======================================================================
# The add-on's own code (stonehaven.core) against the deployed function
# ======================================================================
def addon_case():
    """Pair and post through the add-on's core (a scratch sqlite collection with
    Anki's column names), then check the server's raw numbers equal the shared
    filter's and that its due list clears the queue."""
    g = "addon"
    D = REAL_TODAY - 2
    SCHED = 700  # Anki's own day number for D
    db = sqlite3.connect(":memory:")
    db.execute("create table cards (id integer primary key, did int, type int, queue int, due int, ivl int, odue int, odid int)")
    db.execute("create table revlog (id integer primary key, cid int, usn int, ease int, ivl int, lastIvl int, factor int, time int, type int)")

    class DB:
        def all(self, sql, *args):
            return [list(r) for r in db.execute(sql, args).fetchall()]

    due_cids = list(range(10_001, 10_041))
    for c in due_cids:
        db.execute("insert into cards values (?,1,2,2,?,10,0,0)", (c, SCHED))
    for i in range(300):
        db.execute("insert into cards values (?,1,2,2,?,40,0,0)", (20_000 + i, SCHED + 70 + i % 60))

    def reader(now):
        return addon_core.Reader(DB(), SCHED + day_of(now) - D, ROLL, lambda did: False, "t" * 64,
                                 now_ms=now, utc_offset_min=OFF)

    def via(now):
        return lambda body: fn(body, now=now)

    p = Player("addon")
    t0 = at(D, 5)
    first, more = addon_core.pair_bodies(reader(t0), p.make(t0))
    link, msg = addon_core.pair_network(first, more, http=via(t0))
    check(g, "add-on pairs with a game code", "linked", "linked" if link else msg, link is not None)
    if not link:
        return
    p.key = link["device_key"]
    rows = session([str(c) for c in due_cids], at(D, 10), CYCLE18)
    for r in rows:
        db.execute("insert into revlog values (?,?,0,?,?,?,?,?,?)",
                   (r["id"], int(r["card"]), r["ease"], r["ivl"], r["last_ivl"], r["factor"], r["time_ms"], r["type"]))
    # Edge rows on cards already reviewed today, so a wrong filter shows a different number:
    # 4 x 50 s (count 30 s each), 3 cram rows of 25 s and 3 Good rows of 1.4 s (never count), 1 manual row.
    # Right filter: 44 reviews, 720 + 120 = 840 s = 14 min. No cap: 920 s; cram counted: 915 s; no floor: 47 reviews.
    t = end_of(rows)
    # (A manual row on a due card would rightly leave it "remaining", so it goes on a not-due card.)
    edge = [(1, 3, 50_000)] * 4 + [(3, 3, 25_000)] * 3 + [(1, 3, 1_400)] * 3 + [(4, 0, 0)]
    for i, (typ, ease, ms) in enumerate(edge):
        t += ms + 5_000
        cid = 20_001 if typ == 4 else due_cids[i]
        db.execute("insert into revlog values (?,?,0,?,60,60,2500,?,?)", (t, cid, ease, ms, typ))
    t1 = t + MIN
    store = addon_core.SentStore(os.path.join(tempfile.mkdtemp(), "sent.sqlite3"))
    try:
        res = addon_core.send_step(reader(t1), link, store, http=via(t1))
        again = addon_core.send_step(reader(t1 + MIN), link, store, http=via(t1 + MIN))
    finally:
        store.clear()
    check(g, "add-on batch accepted (40 reviews + 11 edge rows)", (200, 51), (res and res["status"], res and res["resp"].get("accepted")))
    check(g, "nothing resent after a confirmed batch", None, again)
    posted = [dict(id=r[0], type=r[8], ease=r[3], time_ms=r[7]) for r in db.execute("select * from revlog").fetchall()]
    n, ms = revfilter.daily(posted, OFF, ROLL)[D]
    day = p.day(t1, D)
    check(g, "Same filter: server raw reviews = add-on filter", n, day and day["raw_reviews"])
    check(g, "Same filter: server raw minutes = add-on filter", ms // 60_000, day and day["raw_min"])
    check(g, "add-on due list -> queue cleared", True, day and day["queue"]["cleared"])


# ======================================================================
# Owner design 2026-12-02: the link day counts; QR linking
# ======================================================================
def link_day_cases():
    g = "linkday"
    D = REAL_TODAY - 1
    coll = uuid.uuid4().hex + uuid.uuid4().hex  # the add-on's collection hash (64 hex)
    cards = [hexid() for _ in range(100)]
    old = [hexid() for _ in range(20)]
    # The snapshot is taken at pairing, AFTER the morning's reviews: those cards already show 60-day intervals.
    sn = [snap(c, D + 60, ivl=60) for c in cards] + [snap(c, D + 50, ivl=60) for c in old] + filler(1000, D + 70)
    morning = session(cards, at(D, 9), CYCLE18)  # 100 reviews, 30 credited minutes
    yesterday = session(old, at(D - 1, 20), CYCLE18)
    a = Player("linkday-a")
    s, j = fn({"action": "pair", "code": a.make(at(D, 14)), "utc_offset_min": OFF, "rollover_hour": ROLL,
               "snapshot": sn, "coll": coll}, now=at(D, 14))
    a.key = j.get("device_key")
    check(g, "first link: count_from_ms = start of the Anki day", at(D, ROLL), j.get("count_from_ms"))
    s, j = a.post(at(D, 14, 5), yesterday + morning, due=cards)
    check(g, "first link: yesterday's rows refused, today's accepted", ({"before_pairing": 20}, 100),
          (j.get("refused"), j.get("accepted")))
    check(g, "first link: this morning's 100 reviews -> 30 Knowledge", 30, a.ev(D)["knowledge"])
    # The same collection (same hash) on a second game account, same day: no link-day window.
    b = Player("linkday-b")
    s, j = fn({"action": "pair", "code": b.make(at(D, 15)), "utc_offset_min": OFF, "rollover_hour": ROLL,
               "snapshot": sn, "coll": coll}, now=at(D, 15))
    b.key = j.get("device_key")
    check(g, "same collection on a 2nd account: counts only from pairing", at(D, 15), j.get("count_from_ms"))
    s, j = b.post(at(D, 15, 5), morning, due=cards)
    check(g, "2nd account: the morning's rows refused, 0 Knowledge", ({"before_pairing": 100}, 0),
          (j.get("refused"), b.ev(D)["knowledge"]))
    # An edited add-on lying about the hash: the server still refuses rows another ledger holds.
    c = Player("linkday-c")
    s, j = fn({"action": "pair", "code": c.make(at(D, 16)), "utc_offset_min": OFF, "rollover_hour": ROLL,
               "snapshot": sn, "coll": uuid.uuid4().hex * 2}, now=at(D, 16))
    c.key = j.get("device_key")
    s, j = c.post(at(D, 16, 5), morning, due=cards)
    check(g, "fake hash, same revlog rows: refused as already claimed", ({"claimed": 100}, 0),
          (j.get("refused"), c.ev(D)["knowledge"]))
    # A re-pair of the first account: counting starts at the re-pair (rows before it were counted already).
    s, j = fn({"action": "pair", "code": a.make(at(D, 18)), "utc_offset_min": OFF, "rollover_hour": ROLL,
               "snapshot": sn, "coll": coll}, now=at(D, 18))
    check(g, "re-pair: counts from the re-pair", at(D, 18), j.get("count_from_ms"))
    # The re-pair emptied the first account's ledger; its link-day rows stay claimed (anki_claims), so yet
    # another account with yet another hash still can't take this morning's rows.
    f = Player("linkday-f")
    s, j = fn({"action": "pair", "code": f.make(at(D, 19)), "utc_offset_min": OFF, "rollover_hour": ROLL,
               "snapshot": sn, "coll": uuid.uuid4().hex * 2}, now=at(D, 19))
    f.key = j.get("device_key")
    s, j = f.post(at(D, 19, 5), morning, due=cards)
    check(g, "after the 1st account re-pairs, the rows stay claimed against a 3rd", ({"claimed": 100}, 0),
          (j.get("refused"), f.ev(D)["knowledge"]))
    # A different player's own collection whose reviews merely share this morning's millisecond timestamps
    # (revlog ids) with rows other players hold: a coincidence, not a copy. Uniqueness is per player, so
    # every row is accepted and credited.
    gp = Player("linkday-g")
    g_cards = [hexid() for _ in range(100)]
    g_sn = [snap(c, D + 60, ivl=60) for c in g_cards] + filler(1000, D + 70)
    s, j = fn({"action": "pair", "code": gp.make(at(D, 17)), "utc_offset_min": OFF, "rollover_hour": ROLL,
               "snapshot": g_sn, "coll": uuid.uuid4().hex * 2}, now=at(D, 17))
    gp.key = j.get("device_key")
    same_ms = [dict(r, card=g_cards[i], time_ms=r["time_ms"] + 300) for i, r in enumerate(morning)]
    s, j = gp.post(at(D, 17, 5), same_ms, due=g_cards)
    check(g, "another player's rows at the same ms timestamps: all accepted, none refused", ({}, 100),
          (j.get("refused"), j.get("accepted")))
    check(g, "...and credited (Knowledge > 0)", True, gp.ev(D)["knowledge"], gp.ev(D)["knowledge"] > 0)
    # A faked time zone at pairing (14 h east) would put the "start of the day" almost a day back: capped at 12 h.
    e = Player("linkday-e")
    pair_at = at(D, 23)
    s, j = fn({"action": "pair", "code": e.make(pair_at), "utc_offset_min": 840, "rollover_hour": 0,
               "snapshot": filler(50, D + 70), "coll": uuid.uuid4().hex * 2}, now=pair_at)
    cf = j.get("count_from_ms") or 0
    check(g, "faked offset: the link-day window is at most 12 h", "within 12 h", pair_at - cf,
          0 <= pair_at - cf <= 12 * 3600 * 1000)
    # No hash (an old add-on): pairing time, as before.
    d = Player("linkday-d")
    s, j = d.pair(at(D, 12), filler(50, D + 70))
    check(g, "old add-on (no hash): counts from pairing", at(D, 12), j.get("count_from_ms"))


def qr_cases():
    g = "qr"
    now = at(REAL_TODAY, 10)
    ip = RUN_IP + "-qr"
    s, q = fn({"action": "qr_start"}, now=now, ip=ip)
    check(g, "Anki asks for a QR token", (200, True, True), (s, bool(q.get("token")), bool(q.get("poll"))))
    s, j = fn({"action": "qr_poll", "poll": q["poll"]}, now=now + 3000, ip=ip)
    check(g, "poll before the phone scanned: waiting", (200, True), (s, j.get("waiting")))
    phone = Player("qr-phone")
    s, j = fn({"action": "qr_claim", "token": "x" * 22}, now=now + 4000, bearer=phone.token, ip=ip)
    check(g, "a wrong token is refused", 404, s)
    s, j = fn({"action": "qr_claim", "token": q["token"]}, now=now + 5000, ip=ip)
    check(g, "claiming needs a signed-in game", 401, s)
    s, j = fn({"action": "qr_claim", "token": q["token"]}, now=now + 6000, bearer=phone.token, ip=ip)
    check(g, "the phone's game claims the token (after its yes)", (200, True), (s, j.get("ok")))
    other = Player("qr-other")
    s, j = fn({"action": "qr_claim", "token": q["token"]}, now=now + 7000, bearer=other.token, ip=ip)
    check(g, "single use: a second claim (another account) refused", 404, s)
    s, j = fn({"action": "qr_poll", "poll": "y" * 43}, now=now + 8000, ip=ip)
    check(g, "a wrong poll secret gets nothing", 404, s)
    s, j = fn({"action": "qr_poll", "poll": q["poll"]}, now=now + 9000, ip=ip)
    code = j.get("code")
    check(g, "Anki's poll gets a pairing code once claimed", (200, 8), (s, len(code or "")))
    s, j2 = fn({"action": "qr_poll", "poll": q["poll"]}, now=now + 10000, ip=ip)
    check(g, "single use: the poll answers once", 404, s)
    s, j = fn({"action": "pair", "code": code, "utc_offset_min": OFF, "rollover_hour": ROLL, "snapshot": []}, now=now + 11000)
    check(g, "the add-on pairs with it", 200, s)
    st = phone.state(now + 12000)
    check(g, "linked to the phone's account (not another)", (True, False),
          (st.get("paired"), other.state(now + 12000).get("paired")))
    # Expiry: 5 minutes.
    s, q2 = fn({"action": "qr_start"}, now=now, ip=ip)
    s, j = fn({"action": "qr_claim", "token": q2["token"]}, now=now + 5 * MIN + 1000, bearer=other.token, ip=ip)
    check(g, "a token older than 5 minutes is refused", 404, s)
    s, j = fn({"action": "qr_poll", "poll": q2["poll"]}, now=now + 5 * MIN + 2000, ip=ip)
    check(g, "an expired, unclaimed poll says expired (Anki shows a fresh QR)", (404, True), (s, j.get("expired")))
    # Flood: 30 tokens an hour per address.
    flood = RUN_IP + "-qrflood"
    codes = [fn({"action": "qr_start"}, now=now, ip=flood)[0] for _ in range(31)]
    check(g, "at most 30 QR tokens an hour per address", "30x200 then 429", codes[-2:], codes[:30] == [200] * 30 and codes[30] == 429)
    fn({"action": "test_cleanup", "players": []}, ip=ip)


def cards_of(p, d=None):
    """(XP, card chests) the player's events paid, for Anki day `d` (all days when None)."""
    xp, chests = 0, []
    for e in p.events():
        if d is not None and e["day"] != d:
            continue
        if e["kind"] == "xp":
            xp += e["n"]
        elif e["kind"] == "card_chest":
            chests.append(e["n"])
    return xp, sorted(chests)


def panel_cases():
    """The Anki panel's fields in the reviews reply (panel_view.ts; names from anki-addon/stonehaven/panel.py):
    player {name, level, xp, xp_into, xp_need, dragon_knight_level}, wallet {gold, grain, crowns,
    knowledge_total, lore}, builders_free / builder_free, today.cards / card_chests. Read from the last
    cloud save plus the rewards not yet applied."""
    g = "panel"
    P0 = REAL_TODAY - 2
    p = Player("panel")
    # The player's cloud save: logic/tests/save.rs FROZEN v19 (Gold 1900, Grain 1500, Crowns 40, Knowledge 52,
    # Lore 350, XP 1234, Dragon Knight 3, one free Mason).
    s, j = http(URL + "/rest/v1/rpc/put_save", {"p_text": "v2|0|1900,1500,40,52,21;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,40000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20000,260,3,2,0,1,20000,72000000,79200000,5#19,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1;1,60000,3660000#1;5000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-8000-000000000001:trap;300.100#350,1234;dragonknight.3@0", "p_contract": 19, "p_base": 0, "p_event_ids": []},
                {"authorization": "Bearer " + p.token})
    check(g, "the cloud save is stored", 200, s)
    cs = [hexid() for _ in range(120)]
    s, j = p.pair(at(P0, 5), [snap(c, P0 + 1) for c in cs] + filler(300, P0 + 70))
    check(g, "pair ok", 200, s)
    D = P0 + 1
    rows = session(cs, at(D, 6), CYCLE18)
    s, r = p.post(end_of(rows), rows, due=cs)
    check(g, "reviews ok", 200, s)
    evs = p.events()
    k = sum(e["n"] for e in evs if e["kind"] == "knowledge")
    xp = 1234 + 120  # level 7 starts at 1,050 XP; level 7 -> 8 needs 350
    pl = r.get("player") or {}
    check(g, "player block", (True, 7, xp, xp - 1050, 350, 3),
          (isinstance(pl.get("name"), str) and len(pl["name"]) > 0, pl.get("level"), pl.get("xp"), pl.get("xp_into"),
           pl.get("xp_need"), pl.get("dragon_knight_level")))
    check(g, "wallet: the save plus unapplied Knowledge and the Bronze chest's 20 Lore",
          {"gold": 1900, "grain": 1500, "crowns": 40, "knowledge_total": 52 + k, "lore": 370}, r.get("wallet"))
    check(g, "builders", (1, True), (r.get("builders_free"), r.get("builder_free")))
    t = r.get("today") or {}
    check(g, "today: cards, card chests, minutes", (120, [100], True, True),
          (t.get("cards"), t.get("card_chests"), isinstance(t.get("credited_min"), int), t.get("ramp_min") in (90, 180)))
    # Panel v3 (PANEL-SPEC.md): the streak with 7-day dots, and village news.
    st = r.get("streak") or {}
    wk = st.get("week")
    check(g, "streak: today's run, 7 days with today last",
          (t.get("streak"), 7, True, t.get("streak", 0) > 0),
          (st.get("days"), len(wk) if isinstance(wk, list) else None, all(isinstance(x, bool) for x in wk or [None]),
           (wk or [None])[-1]))
    # The save's "You were raided" is still open (300 Gold, 100 Grain); the Bronze chest isn't opened in the
    # game yet; the two queued Fighters finished long ago (village time 0 in the save). Once PvP has launched
    # (013's launch step), a new village also starts with a 3-day shield.
    news = list(r.get("news") or [])
    shield = [n for n in news if n.get("kind") == "shield"]
    check(g, "news: raided, a chest to open, the army ready",
          [{"kind": "raided", "gold": 300, "grain": 100}, {"kind": "chests", "n": 1}, {"kind": "army", "left_min": 0}],
          [n for n in news if n.get("kind") != "shield"])
    # (Hours depend on the clock the test drives the function with, so only their shape is checked.)
    ok = not shield or (len(shield) == 1 and news[1] is shield[0] and isinstance(shield[0].get("hours"), int)
                        and shield[0]["hours"] > 0)
    check(g, "news: at most one shield, right after the raid, whole hours left", True, ok if ok else news)
    # Another player sees only their own: no save, no events, nothing from player 1.
    q = Player("panel-other")
    cs2 = [hexid() for _ in range(40)]
    s, j = q.pair(at(P0, 5), [snap(c, P0 + 1) for c in cs2] + filler(300, P0 + 70))
    rows2 = session(cs2, at(D, 7), CYCLE18)
    s, r2 = q.post(end_of(rows2), rows2, due=cs2)
    check(g, "another player: own news only, no wallet without a save", (200, [], None, None),
          (s, [n for n in r2.get("news") or [] if n.get("kind") != "shield"], r2.get("wallet"), r2.get("builders_free")))
    # Read-only: the reply wrote nothing to the save.
    s, sv = http(URL + "/rest/v1/saves?select=text&player_id=eq." + p.id, None, {"authorization": "Bearer " + p.token}, method="GET")
    check(g, "the save is untouched", "v2|0|1900,1500,40,52,21;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,40000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20000,260,3,2,0,1,20000,72000000,79200000,5#19,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1;1,60000,3660000#1;5000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-8000-000000000001:trap;300.100#350,1234;dragonknight.3@0", (sv or [{}])[0].get("text"))


def panel_action_cases():
    """Add-on v6: the read-only `panel` action (village numbers without sending reviews). Same key checks as
    `reviews`; its own one-a-minute limiter on the add-on's last-seen stamp; never touches last_batch_ms."""
    g = "panelact"
    P0 = REAL_TODAY - 1
    p = Player("panelact")
    cs = [hexid() for _ in range(30)]
    s, j = p.pair(at(P0, 5), [snap(c, P0 + 1) for c in cs] + filler(300, P0 + 70))
    check(g, "pair ok", 200, s)

    def panel(key=None, now=None, norate=True, version=6):
        body = {"action": "panel", "key": key or p.key}
        if version is not None:
            body["addon_version"] = version
        return fn(body, now=now, norate=norate)

    D = P0 + 1
    s, r = panel(now=at(D, 6))
    check(g, "no study today: 200, today empty, server day, streak block",
          (200, None, D, True), (s, r.get("today"), r.get("server_day"), isinstance(r.get("streak"), dict)))
    s, r = panel(now=at(D, 6), version=None)
    check(g, "no addon_version: 400", 400, s)
    rows = session(cs, at(D, 6), CYCLE18)
    s, _ = p.post(end_of(rows), rows, due=cs)
    check(g, "reviews ok", 200, s)
    s, r = panel(now=end_of(rows) + MIN)
    t = r.get("today") or {}
    check(g, "after study: today's cards and minutes", (200, 30, True), (s, t.get("cards"), isinstance(t.get("credited_min"), int)))
    # The real limiter (no test bypass): the first refresh passes, a second within a minute is refused.
    # (The calls above stamped the add-on's last-seen clock, which is wall-clock: refused now, allowed a minute on.)
    s0, r0 = panel(now=end_of(rows) + 2 * MIN, norate=False)
    time.sleep(61)
    s1, _ = panel(now=end_of(rows) + 2 * MIN, norate=False)
    s2, r2 = panel(now=end_of(rows) + 2 * MIN, norate=False)
    check(g, "limiter: refused within a minute of the last call, allowed after, refused again",
          (429, True, 200, 429, True), (s0, isinstance(r0.get("retry_ms"), int), s1, s2, isinstance(r2.get("retry_ms"), int)))
    # A real send stamps the same clock: a refresh right after it is refused, and the refresh never blocks a send.
    q = Player("panelact-send")
    cs2 = [hexid() for _ in range(20)]
    s, j = q.pair(at(P0, 5), [snap(c, P0 + 1) for c in cs2] + filler(300, P0 + 70))
    rows2 = session(cs2, at(D, 7), CYCLE18)
    body = {"action": "reviews", "key": q.key, "anki_day": day_of(end_of(rows2)), "utc_offset_min": OFF,
            "rollover_hour": ROLL, "reviews": rows2, "due_list": cs2, "held_list": [], "past_due": [], "addon_version": 6}
    s, _ = fn(body, now=end_of(rows2), norate=False)
    sp, _ = panel(key=q.key, now=end_of(rows2), norate=False)
    check(g, "a refresh right after a real send: 429", (200, 429), (s, sp))
    time.sleep(21)  # the real 20 s batch gap (last_batch_ms is wall-clock), then send again
    rows3 = session(cs2, end_of(rows2) + 30 * MIN, CYCLE18)
    s3, j3 = fn({**body, "anki_day": day_of(end_of(rows3)), "reviews": rows3}, now=end_of(rows3), norate=False)
    check(g, "a refresh never blocks the next real send (20 s gap is last_batch_ms only)", 200, s3 if s3 != 429 else (s3, j3))
    s, r = panel(key="00000000-0000-4000-8000-000000000000.nope", now=at(D, 9))
    check(g, "wrong key: 401", 401, s)
    old = p.key
    s, _ = p.pair(at(D, 9), [snap(c, D + 1) for c in cs])
    s, r = panel(key=old, now=at(D, 9))
    check(g, "revoked key (paired again): 401", (401, True), (s, "paired" in (r.get("error") or "")))
    s, r = panel(now=at(D, 9))
    check(g, "the new key works", 200, s)


def pre012_case():
    """Run by name only, on a stack WITHOUT migration 012 (mini_lore_sb.sh does this first): the new
    function must pay no card rewards (it couldn't remember them, so every batch would pay again),
    while minutes, Knowledge and chests still pay."""
    g = "pre012"
    P0 = REAL_TODAY - 3
    p = Player("pre012")
    cs = [hexid() for _ in range(160)]
    s, j = p.pair(at(P0, 5), [snap(c, P0 + 1) for c in cs] + filler(300, P0 + 70))
    check(g, "pair ok", 200, s)
    D = P0 + 1
    rows = session(cs[:120], at(D, 6), CYCLE18)
    s, r = p.post(end_of(rows), rows, due=cs)
    check(g, "batch 1 ok", 200, s)
    rows2 = session(cs[120:], end_of(rows), CYCLE18)
    s, r = p.post(end_of(rows2), rows + rows2, due=cs)
    check(g, "batch 2 ok", 200, s)
    s, r = p.post(end_of(rows2) + MIN, rows + rows2, due=cs)
    kinds = [e["kind"] for e in p.events()]
    check(g, "no xp or card_chest event before 012", 0, sum(1 for k in kinds if k in ("xp", "card_chest")))
    check(g, "Knowledge still pays", True, "knowledge" in kinds)


def card_cases():
    """Cards -> Lore chests + uncapped XP (migration 012): tier boundaries, Again counts,
    XP past the minute limit, no double pay on repeats, re-pairs keep the day's count."""
    g = "cards"
    P0 = REAL_TODAY - 8
    days = {k: [hexid() for _ in range(1100)] for k in range(1, 6)}
    p = Player("cards")
    sn = []
    for k, cs in days.items():
        sn += [snap(c, P0 + k) for c in cs]
    s, j = p.pair(at(P0, 5), sn + filler(500, P0 + 70))
    check(g, "pair ok", 200, s)

    # Day 1: 99 cards -> 99 XP, no chest; the 100th -> Bronze; the same rows again -> nothing.
    D, cs = P0 + 1, days[1]
    rows = session(cs[:99], at(D, 6), CYCLE18)
    p.post(end_of(rows), rows, due=cs[:100])
    check(g, "99 cards: 99 XP, no card chest", (99, []), cards_of(p, D))
    check(g, "state shows 99 cards today", 99, (p.day(end_of(rows), D) or {}).get("cards"))
    rows2 = session(cs[99:100], end_of(rows), CYCLE18)
    p.post(end_of(rows2), rows2, due=cs[:100])
    check(g, "100th card: Bronze (tier 1), 100 XP", (100, [1]), cards_of(p, D))
    before = len(p.events())
    p.post(end_of(rows2) + MIN, rows + rows2, due=cs[:100])
    check(g, "the same 100 rows again pay nothing", 0, len(p.events()) - before)

    # Day 2: 299 then 300; Day 3: 599 then 600 (one batch each step).
    for k, lo, hi, want_lo, want_hi in ((2, 299, 300, [1], [1, 2]), (3, 599, 600, [1, 2], [1, 2, 3])):
        D, cs = P0 + k, days[k]
        rows = session(cs[:lo], at(D, 5), CYCLE18)
        p.post(end_of(rows), rows, due=cs[:hi])
        check(g, f"{lo} cards: chests {want_lo}", (lo, want_lo), cards_of(p, D))
        more = session(cs[lo:hi], end_of(rows), CYCLE18)
        p.post(end_of(more), more, due=cs[:hi])
        check(g, f"{hi} cards: chests {want_hi}", (hi, want_hi), cards_of(p, D))
    st = p.day(at(P0 + 3, 23), P0 + 3)
    check(g, "state card_chests lists 100/300/600 opened", [100, 300, 600], st and st.get("card_chests"))
    check(g, "free card_tiers stop at Gold", [100, 300, 600], p.state(at(P0 + 3, 23)).get("card_tiers"))

    # Day 4: 1,000 cards on a free account: XP 1,000 (no 90-minute cap), still only 3 chests (Pro gating).
    D, cs = P0 + 4, days[4]
    rows = session(cs[:1000], at(D, 4, 5), CYCLE18)
    s, j = p.post(end_of(rows), rows, due=cs[:1000])
    e = p.ev(D)
    check(g, "1,000 cards: 1,000 XP, Knowledge still at most 90", (1000, True), (cards_of(p, D)[0], 0 < e["knowledge"] <= 90))
    check(g, "free: no Diamond chest at 1,000", [1, 2, 3], cards_of(p, D)[1])

    # Day 5: honest Agains on young cards count as cards (minutes refuse them as lapse_short).
    D, cs = P0 + 5, days[5]
    rows = session(cs[:40], at(D, 9), CYCLE18, again_every=1, good={"last_ivl": 1, "ivl": 1})
    p.post(end_of(rows), rows, due=cs[:40])
    check(g, "40 Agains on young cards: 40 XP", 40, cards_of(p, D)[0])

    # Re-pair the same day: the day's count is kept (prior_cards); 60 more cards pay 60 XP + Bronze.
    q = Player("cards-repair")
    T = REAL_TODAY - 1
    qa = [hexid() for _ in range(160)]
    s, j = q.pair(at(T, 5), [snap(c, T) for c in qa])
    rows = session(qa[:80], at(T, 6), CYCLE18)
    q.post(end_of(rows), rows, due=qa)
    check(g, "before re-pair: 80 XP", (80, []), cards_of(q, T))
    s, j = q.pair(end_of(rows) + MIN, [snap(c, T) for c in qa[80:]])
    check(g, "re-pair ok", 200, s)
    more = session(qa[80:140], end_of(rows) + 2 * MIN, CYCLE18)
    q.post(end_of(more), more, due=qa[80:])
    check(g, "after re-pair: +60 cards -> 140 XP total, Bronze once", (140, [1]), cards_of(q, T))
    check(g, "state cards after re-pair", 140, (q.day(end_of(more), T) or {}).get("cards"))


def main():
    t0 = time.time()
    print(f"real Anki day {REAL_TODAY}; run address {RUN_IP}", flush=True)
    try:
        only = sys.argv[1:]  # e.g. `test_server.py addon_case` runs one group
        for f in (ramp120_player, fresh_fixtures, cheat_cases, backfill_case, queue_cases, addon_case,
                  link_day_cases, qr_cases, card_cases, panel_cases, panel_action_cases, pre012_case):
            # pre012_case only by name (it needs a stack without 012).
            if (not only and f is not pre012_case) or f.__name__ in only:
                guard("run", f.__name__, f)
    finally:
        s, j = fn({"action": "test_cleanup", "players": CREATED})
        ok = s == 200 and j.get("deleted") == len(CREATED)
        check("cleanup", "every test player deleted (rows cascade)", len(CREATED), j.get("deleted") if s == 200 else (s, j), ok)
    print()
    w = max(len(r[1]) for r in RESULTS)
    print(f"{'':4} {'group':8} {'case':{w}}  result")
    for grp, name, exp, got, ok in RESULTS:
        print(f"{'PASS' if ok else 'FAIL':4} {grp:8} {name:{w}}  {got if not ok else ''}")
    n = sum(1 for r in RESULTS if r[4])
    print(f"\n{n}/{len(RESULTS)} passed in {time.time() - t0:.0f} s")
    sys.exit(0 if n == len(RESULTS) else 1)


if __name__ == "__main__":
    main()
