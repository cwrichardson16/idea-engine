"""Unit tests for the Stonehaven add-on, without Anki.

    python3 -m unittest discover -s village/anki-addon/tests -v

The fake collection is an in-memory sqlite database with Anki's real `cards`
and `revlog` tables (copied from Anki 26.9.4's schema) behind a `db.all()`
that records every statement, so the tests also prove the add-on only reads.
"""
import json
import os
import re
import sqlite3
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from stonehaven import core, revfilter  # noqa: E402
from stonehaven.revfilter import anki_day, day_start_ms  # noqa: E402

CARDS = """CREATE TABLE cards (id integer PRIMARY KEY, nid integer NOT NULL, did integer NOT NULL,
  ord integer NOT NULL, mod integer NOT NULL, usn integer NOT NULL, type integer NOT NULL,
  queue integer NOT NULL, due integer NOT NULL, ivl integer NOT NULL, factor integer NOT NULL,
  reps integer NOT NULL, lapses integer NOT NULL, left integer NOT NULL, odue integer NOT NULL,
  odid integer NOT NULL, flags integer NOT NULL, data text NOT NULL)"""
REVLOG = """CREATE TABLE revlog (id integer PRIMARY KEY, cid integer NOT NULL, usn integer NOT NULL,
  ease integer NOT NULL, ivl integer NOT NULL, lastIvl integer NOT NULL, factor integer NOT NULL,
  time integer NOT NULL, type integer NOT NULL)"""

OFF, ROLL = -420, 4  # Utah winter, 4 am rollover
DAY_MS = 86_400_000
HOME, FILTERED, NORESCHED = 1, 2, 3
HEX32 = re.compile(r"^[0-9a-f]{32}$")


class FakeDB:
    def __init__(self):
        self.con = sqlite3.connect(":memory:")
        self.con.execute(CARDS)
        self.con.execute(REVLOG)
        self.sql = []

    def all(self, sql, *args):
        self.sql.append(sql)
        return [list(r) for r in self.con.execute(sql, args).fetchall()]

    # test setup only (the add-on never calls these)
    def card(self, cid, typ=2, queue=2, due=0, ivl=10, did=HOME, odue=0, odid=0):
        self.con.execute("insert into cards values (?,1,?,0,0,0,?,?,?,?,2500,1,0,0,?,?,0,'')",
                         (cid, did, typ, queue, due, ivl, odue, odid))

    def rev(self, rid, cid, typ=1, ease=3, time_ms=8000, ivl=20, last=10):
        self.con.execute("insert into revlog values (?,?,0,?,?,?,2500,?,?)", (rid, cid, ease, ivl, last, time_ms, typ))


def resched_off(did):
    return did == NORESCHED


TODAY = 20_400  # an absolute Anki day
SCHED_TODAY = 900  # the same day as Anki counts it (days since collection creation)
NOW = day_start_ms(TODAY, OFF, ROLL) + 10 * 3_600_000  # 2 pm local


def at(day, hour, minute=0, sec=0):
    return day_start_ms(day, OFF, ROLL) + ((hour - ROLL) * 3600 + minute * 60 + sec) * 1000


def reader(db, now=NOW, salt="s" * 64):
    return core.Reader(db, SCHED_TODAY + (anki_day(now, OFF, ROLL) - TODAY), ROLL, resched_off, salt,
                       now_ms=now, utc_offset_min=OFF)


class Server:
    """Records posts and answers like the deployed function (validation ported from index.ts)."""

    def __init__(self, replies=None):
        self.posts = []
        self.replies = list(replies or [])

    def __call__(self, body):
        self.posts.append(json.loads(json.dumps(body)))
        if self.replies:
            r = self.replies.pop(0)
            if isinstance(r, Exception):
                raise r
            return r
        if body["action"] == "pair":
            return 200, {"ok": True, "device_key": "0" * 8 + "-0000-0000-0000-" + "0" * 12 + ".secret", "paired_ms": NOW, "pair_day": TODAY}
        return 200, {"ok": True, "accepted": len(body.get("reviews", [])), "today": {"day": TODAY, "counted": "counted 1 of 1 minutes"}}


def is_int(v, lo=-(2 ** 53), hi=2 ** 53):
    return isinstance(v, int) and not isinstance(v, bool) and lo <= v <= hi


def server_accepts_row(r):
    """index.ts `reviews` row validation."""
    return (isinstance(r, dict) and is_int(r["id"], 1) and isinstance(r["card"], str) and HEX32.match(r["card"])
            and is_int(r["type"], 0, 5) and is_int(r["ease"], 0, 4) and is_int(r["time_ms"], 0, 3_600_000)
            and is_int(r["ivl"], -10 ** 9, 10 ** 6) and is_int(r["last_ivl"], -10 ** 9, 10 ** 6)
            and (r["factor"] is None or is_int(r["factor"], -10 ** 6, 10 ** 6)))


def server_accepts_snap(c):
    """index.ts cleanSnapshot."""
    return (HEX32.match(c["card"]) and is_int(c["type"], 0, 3) and is_int(c["queue"], -3, 4)
            and is_int(c["ivl"], -10 ** 9, 100_000) and is_int(c["due_day"], 0, 1_000_000))


# A revlog fixture over 6 past days: every filter edge appears.
def fixture(db):
    rows = []
    rid = at(TODAY - 6, 9)
    edge = [  # (type, ease, time_ms) -> counts? worth
        (0, 3, 9_000), (1, 3, 12_000), (2, 1, 20_000),  # counted, full time
        (1, 3, 45_000), (1, 4, 30_000), (0, 1, 61_000),  # counted, capped at 30 s
        (1, 3, 1_500), (1, 3, 1_499), (1, 3, 0),  # the floor: 1.5 s counts, 1.499 s doesn't
        (3, 3, 10_000), (4, 0, 0), (5, 0, 0), (1, 0, 8_000),  # cram, manual, rescheduled, ease 0: never
        (1, 3, 4_000_000),  # longer than the server accepts: clamped, still worth 30 s
    ]
    for d in range(TODAY - 6, TODAY):
        rid = at(d, 9)
        for k in range(3):
            for i, (t, e, ms) in enumerate(edge):
                cid = 1000 + i
                rid += 37_000 + i * 11
                db.rev(rid, cid, t, e, ms)
                rows.append((rid, t, e, ms))
        # one row just before the 4 am rollover belongs to the previous day
        db.rev(at(d, 4) - 1000, 2000 + d, 1, 3, 10_000)
        rows.append((at(d, 4) - 1000, 1, 3, 10_000))
    for i in range(len(edge)):
        db.card(1000 + i)
    return rows


class SameFilter(unittest.TestCase):
    """ROADMAP step 4 Same-filter test: one fixture, same count AND same seconds both ways."""

    def test_baseline_equals_live_posts(self):
        db = FakeDB()
        fixture(db)
        # baseline: what pairing at NOW sends for the past 30 days
        base = reader(db).baseline()
        self.assertEqual(len(base), 30)
        # live: the same rows posted as batches by a device paired before them
        srv = Server()
        store = core.SentStore(os.path.join(tempfile.mkdtemp(), "sent.sqlite3"))
        link = {"device_key": "k", "paired_ms": at(TODAY - 7, 5), "pair_day": TODAY - 7}
        while core.send_step(reader(db), link, store, http=srv):
            pass
        posted = [r for p in srv.posts for r in p["reviews"]]
        live = revfilter.daily(posted, OFF, ROLL)

        base_n = sum(v["reviews"] for v in base.values())
        live_n = sum(n for n, _ in live.values())
        base_s = sum(v["seconds"] for v in base.values())
        live_s = sum(ms // 1000 for _, ms in live.values())
        # hand count: per fixture day 3 x 8 counted rows (the clamped 4,000 s row counts 30 s) = 24,
        # plus one pre-rollover row that lands on the day before -> 6 x 25
        self.assertEqual(live_n, base_n)
        self.assertEqual(live_s, base_s)
        self.assertEqual(base_n, 6 * 25)
        for d, v in base.items():
            n, ms = live.get(int(d), (0, 0))
            self.assertEqual((v["reviews"], v["seconds"]), (n, ms // 1000), d)
        # the day before the fixture holds only its first pre-rollover row
        self.assertEqual(base[str(TODAY - 7)], {"reviews": 1, "seconds": 10})
        # 3 x (9 + 12 + 20 + 30 + 30 + 30 + 1.5 + 30) = 487.5 s, plus the next day's pre-rollover 10 s row
        self.assertEqual(base[str(TODAY - 6)], {"reviews": 25, "seconds": 497})

    def test_filter_matches_server_rule(self):
        # engine.ts: r.type <= 2 && r.ease > 0 && r.time_ms >= FLOOR_MS; raw_ms += min(t, 30000)
        for typ in range(6):
            for ease in range(5):
                for t in (0, 1499, 1500, 29_999, 30_000, 30_001, 3_600_000):
                    r = {"id": NOW, "type": typ, "ease": ease, "time_ms": t}
                    srv = typ <= 2 and ease > 0 and t >= 1500
                    self.assertEqual(revfilter.counts(r), srv)
                    self.assertEqual(revfilter.worth_ms(r), min(t, 30_000) if srv else 0)


class ReadOnly(unittest.TestCase):
    def test_every_query_is_a_select_and_nothing_changes(self):
        db = FakeDB()
        fixture(db)
        db.card(5, due=SCHED_TODAY - 1)
        db.con.commit()
        before = db.con.total_changes
        r = reader(db)
        r.snapshot(), r.baseline(), r.due_today(), r.due_on(TODAY - 2)
        srv = Server()
        store = core.SentStore(os.path.join(tempfile.mkdtemp(), "sent.sqlite3"))
        link = {"device_key": "k", "paired_ms": at(TODAY - 7, 5), "pair_day": TODAY - 7}
        core.pair_step(r, "abcd-efgh", http=srv)
        core.send_step(r, link, store, http=srv)
        self.assertTrue(db.sql)
        for sql in db.sql:
            self.assertTrue(sql.strip().lower().startswith("select"), sql)
        self.assertEqual(db.con.total_changes, before)

    def test_addon_source_never_writes_the_collection(self):
        pkg = os.path.join(os.path.dirname(HERE), "stonehaven")
        for name in os.listdir(pkg):
            if name.endswith(".py"):
                src = open(os.path.join(pkg, name)).read()
                for bad in ("col.db.execute", "db.execute(", "col.save", "update_card", "set_config", "col.decks.save",
                            "col.sched.", "mw.col.db"):
                    if bad == "col.sched." and "col.sched.today" in src:
                        src = src.replace("col.sched.today", "")
                    self.assertNotIn(bad, src, f"{name} uses {bad}")


class Payloads(unittest.TestCase):
    def test_card_ids_are_hmac16_and_never_raw(self):
        db = FakeDB()
        db.card(1234567890123, due=SCHED_TODAY)
        db.rev(NOW - 60_000, 1234567890123)
        r = reader(db, salt="a" * 64)
        h = r.h(1234567890123)
        self.assertRegex(h, HEX32)
        self.assertEqual(h, core.card_hash("a" * 64, 1234567890123))
        self.assertNotEqual(h, core.card_hash("b" * 64, 1234567890123))
        srv = Server()
        core.pair_step(r, "ABCDEFGH", http=srv)
        core.send_step(r, {"device_key": "k", "paired_ms": NOW - DAY_MS, "pair_day": TODAY - 1},
                       core.SentStore(os.path.join(tempfile.mkdtemp(), "s")), http=srv)
        blob = json.dumps(srv.posts)
        self.assertNotIn("1234567890123", blob)
        self.assertNotIn("a" * 64, blob)  # the salt never leaves

    def test_pair_body_shape(self):
        db = FakeDB()
        db.card(1, typ=0, queue=0, due=5)  # new: not in the snapshot
        db.card(2, due=SCHED_TODAY + 3, ivl=12)
        db.card(3, typ=1, queue=1, due=(NOW // 1000) + 600, ivl=0)  # intraday learning: epoch seconds
        db.card(4, due=-100_000, odue=SCHED_TODAY - 2, odid=HOME, did=FILTERED)  # filtered: odue
        db.card(5, typ=2, queue=-1, due=SCHED_TODAY + 40, ivl=60)  # suspended review card
        srv = Server()
        link, msg = core.pair_step(reader(db), " abcd-efgh ", http=srv)
        self.assertIsNone(msg)
        body = srv.posts[0]
        self.assertEqual(body["action"], "pair")
        self.assertEqual(body["code"], "ABCDEFGH")
        self.assertEqual((body["utc_offset_min"], body["rollover_hour"]), (OFF, ROLL))
        due = {c["card"]: c["due_day"] for c in body["snapshot"]}
        r = reader(db)
        self.assertEqual(set(due), {r.h(2), r.h(3), r.h(4), r.h(5)})
        self.assertEqual(due[r.h(2)], TODAY + 3)
        self.assertEqual(due[r.h(3)], TODAY)
        self.assertEqual(due[r.h(4)], TODAY - 2)
        self.assertEqual(due[r.h(5)], TODAY + 40)
        self.assertTrue(all(server_accepts_snap(c) for c in body["snapshot"]))
        self.assertEqual(sorted(int(d) for d in body["baseline"]), list(range(TODAY - 30, TODAY)))
        self.assertEqual(link["device_key"].split(".")[1], "secret")
        self.assertEqual((link["paired_ms"], link["pair_day"]), (NOW, TODAY))

    def test_big_snapshot_goes_in_parts(self):
        db = FakeDB()
        for i in range(25):
            db.card(100 + i, due=SCHED_TODAY + i)
        old = core.MAX_SNAPSHOT
        core.MAX_SNAPSHOT = 10
        try:
            srv = Server()
            link, msg = core.pair_step(reader(db), "ABCDEFGH", http=srv)
        finally:
            core.MAX_SNAPSHOT = old
        self.assertEqual([p["action"] for p in srv.posts], ["pair", "snapshot", "snapshot"])
        self.assertEqual([len(p["snapshot"]) for p in srv.posts], [10, 10, 5])
        self.assertEqual(link["snapshot_cards"], 25)
        self.assertIsNone(msg)

    def test_pair_errors(self):
        db = FakeDB()
        link, msg = core.pair_step(reader(db), "X", http=Server([(404, {"error": "that code isn't valid any more"})]))
        self.assertIsNone(link)
        self.assertIn("isn't valid", msg)
        link, msg = core.pair_step(reader(db), "X", http=Server([core.Offline("no network")]))
        self.assertIsNone(link)
        self.assertIn("Can't reach", msg)

    def test_rows_match_server_validation(self):
        db = FakeDB()
        fixture(db)
        db.rev(NOW - 5000, 1000, 0, 2, 9000, ivl=-600, last=-60)  # learning steps: negative seconds
        srv = Server()
        link = {"device_key": "k", "paired_ms": at(TODAY - 7, 5), "pair_day": TODAY - 7}
        while core.send_step(reader(db), link, core.SentStore(os.path.join(tempfile.mkdtemp(), "s")), http=srv):
            break
        rows = srv.posts[0]["reviews"]
        self.assertTrue(rows)
        self.assertTrue(all(server_accepts_row(x) for x in rows))
        self.assertEqual(max(x["time_ms"] for x in rows), 3_600_000)


class DueLists(unittest.TestCase):
    def test_today_due_held_and_reviewed(self):
        db = FakeDB()
        db.card(1, due=SCHED_TODAY)  # due today
        db.card(2, due=SCHED_TODAY - 5)  # overdue
        db.card(3, due=SCHED_TODAY + 1)  # tomorrow: not due
        db.card(4, typ=3, queue=3, due=SCHED_TODAY)  # day-learning: due
        db.card(5, typ=1, queue=1, due=NOW // 1000 - 60)  # intraday learning: excluded
        db.card(6, typ=0, queue=0, due=1)  # new: excluded
        db.card(7, due=-100_000, odue=SCHED_TODAY - 1, odid=HOME, did=FILTERED)  # filtered, resched on: odue
        db.card(8, due=-100_000, odue=SCHED_TODAY + 9, odid=HOME, did=FILTERED)  # filtered, not due by odue
        db.card(9, due=-100_000, odue=SCHED_TODAY - 1, odid=HOME, did=NORESCHED)  # resched off: held
        db.card(10, due=SCHED_TODAY + 30, ivl=30)  # reviewed earlier today (now due in 30 days)
        db.rev(day_start_ms(TODAY, OFF, ROLL) + 60_000, 10)
        db.card(11, due=SCHED_TODAY + 30, ivl=30)  # reviewed yesterday: not today's
        db.rev(day_start_ms(TODAY, OFF, ROLL) - 60_000, 11)
        db.card(12, typ=2, queue=-1, due=SCHED_TODAY - 1)  # suspended: not in the table read (queue 2/3 only)
        r = reader(db)
        due, held = r.due_today()
        self.assertEqual(set(due), {r.h(c) for c in (1, 2, 4, 7, 10)})
        self.assertEqual(held, [r.h(9)])

    def test_past_day_rebuilt_from_revlog(self):
        db = FakeDB()
        D = TODAY - 3
        for c in range(1, 7):
            db.card(c, due=SCHED_TODAY + 50, ivl=60)
        db.rev(at(D, 11), 1)  # reviewed on D
        db.rev(at(D - 10, 11), 2, ivl=10)  # last answer D-10, ivl 10 -> due on D
        db.rev(at(D - 10, 12), 3, ivl=11)  # due D+1: not due
        db.rev(at(D - 20, 11), 4, ivl=5)  # due D-15, then a set-due-date row: skipped
        db.rev(at(D - 12, 11), 4, typ=4, ease=0, ivl=0)
        db.rev(at(D - 30, 11), 5, ivl=3)  # due long ago but now suspended: skipped
        db.con.execute("update cards set queue = -1 where id = 5")
        db.rev(at(D - 30, 12), 99, ivl=3)  # card since deleted: skipped
        db.rev(at(D - 8, 11), 6, typ=3, ease=3, ivl=5)  # cram row last: skipped
        r = reader(db)
        self.assertEqual(set(r.due_on(D)), {r.h(1), r.h(2)})

    def test_late_phone_rows_carry_past_due(self):
        db = FakeDB()
        for c in range(1, 5):
            db.card(c, due=SCHED_TODAY + 20, ivl=30)
        # rows from 2 days ago arrive (sync) after today's were already sent
        db.rev(NOW - 3_600_000, 1)
        srv = Server()
        store = core.SentStore(os.path.join(tempfile.mkdtemp(), "s"))
        link = {"device_key": "k", "paired_ms": at(TODAY - 5, 5), "pair_day": TODAY - 5}
        core.send_step(reader(db), link, store, http=srv)
        self.assertEqual(srv.posts[-1]["past_due"], [])
        db.rev(at(TODAY - 2, 12), 2)
        db.rev(at(TODAY - 2, 12, 1), 3)
        res = core.send_step(reader(db), link, store, http=srv)
        body = srv.posts[-1]
        self.assertEqual(res["sent"], 2)
        self.assertEqual(len(body["reviews"]), 2)  # the old row isn't resent
        self.assertEqual([p["day"] for p in body["past_due"]], [TODAY - 2])
        r = reader(db)
        self.assertEqual(set(body["past_due"][0]["due_list"]), {r.h(2), r.h(3)})


class Sending(unittest.TestCase):
    def setUp(self):
        self.db = FakeDB()
        for i in range(2_500):
            self.db.rev(NOW - 3_000_000 + i * 1000, 10 + i % 50)
        self.db.rev(at(TODAY - 9, 12), 1)  # before pairing: never sent
        self.store = core.SentStore(os.path.join(tempfile.mkdtemp(), "user_files", "sent.sqlite3"))
        self.link = {"device_key": "dev.key", "paired_ms": at(TODAY - 8, 5), "pair_day": TODAY - 8}

    def test_batches_of_2000_then_nothing(self):
        srv = Server()
        a = core.send_step(reader(self.db), self.link, self.store, http=srv)
        self.assertEqual((a["sent"], a["more"], a["retry_s"]), (2_000, True, 21))
        b = core.send_step(reader(self.db, NOW + 21_000), self.link, self.store, http=srv)
        self.assertEqual((b["sent"], b["more"], b["retry_s"]), (500, False, None))
        self.assertIsNone(core.send_step(reader(self.db, NOW + 42_000), self.link, self.store, http=srv))
        ids = [r["id"] for p in srv.posts for r in p["reviews"]]
        self.assertEqual(len(ids), 2_500)
        self.assertEqual(len(set(ids)), 2_500)
        self.assertEqual(ids, sorted(ids))
        for p in srv.posts:
            self.assertEqual(p["key"], "dev.key")
            self.assertEqual(p["anki_day"], TODAY)
            self.assertEqual((p["utc_offset_min"], p["rollover_hour"]), (OFF, ROLL))
            self.assertLessEqual(len(p["reviews"]), 2_000)

    def test_offline_keeps_rows_and_retries(self):
        srv = Server([core.Offline("no route"), core.Offline("timeout")])
        a = core.send_step(reader(self.db), self.link, self.store, http=srv)
        self.assertEqual((a["sent"], a["retry_s"]), (0, 300))
        self.assertIn("offline", a["error"])
        core.send_step(reader(self.db), self.link, self.store, http=srv)
        b = core.send_step(reader(self.db), self.link, self.store, http=srv)
        self.assertEqual(b["sent"], 2_000)
        self.assertEqual(len(srv.posts), 3)
        self.assertEqual(srv.posts[0]["reviews"], srv.posts[2]["reviews"])

    def test_server_refusals(self):
        r = core.send_step(reader(self.db), self.link, self.store,
                           http=Server([(429, {"error": "slow down: one batch every 20 seconds", "retry_ms": 7_300})]))
        self.assertEqual((r["sent"], r["retry_s"]), (0, 8))
        r = core.send_step(reader(self.db), self.link, self.store,
                           http=Server([(401, {"error": "this add-on isn't paired any more (pair again from the game)"})]))
        self.assertTrue(r["unpaired"])
        self.assertFalse(r["more"])
        r = core.send_step(reader(self.db), self.link, self.store,
                           http=Server([(400, {"error": "your Anki day doesn't match the server's clock"})]))
        self.assertEqual((r["sent"], r["retry_s"]), (0, 600))
        self.assertEqual(self.store.ids(), set())

    def test_store_prunes_old_ids(self):
        self.store.add([NOW - 80 * DAY_MS, NOW - DAY_MS], NOW)
        self.assertEqual(self.store.ids(), {NOW - DAY_MS})


class DayMaths(unittest.TestCase):
    def test_matches_server_and_test_server(self):
        # index.ts: Math.floor((ms / 1000 + off * 60 - roll * 3600) / 86400)
        for ms in (0, 1_796_036_400_000, NOW, at(TODAY, 4) - 1, at(TODAY, 4)):
            for off in (-720, -420, 0, 330, 840):
                for roll in (0, 4, 23):
                    exp = (ms / 1000 + off * 60 - roll * 3600) // 86400
                    self.assertEqual(anki_day(ms, off, roll), int(exp))
                    self.assertEqual(anki_day(day_start_ms(anki_day(ms, off, roll), off, roll), off, roll), anki_day(ms, off, roll))
        self.assertEqual(anki_day(at(TODAY, 4) - 1, OFF, ROLL), TODAY - 1)
        self.assertEqual(anki_day(at(TODAY, 4), OFF, ROLL), TODAY)

    def test_absolute_due(self):
        r = reader(FakeDB())
        self.assertEqual(r.abs_day(SCHED_TODAY), TODAY)
        self.assertEqual(r.abs_day(SCHED_TODAY - 7), TODAY - 7)
        self.assertEqual(r.abs_day(NOW // 1000), TODAY)
        self.assertEqual(r.abs_day(-10 ** 7), 0)


class LinkDay(unittest.TestCase):
    """First link: the server answers count_from_ms = start of the Anki day; sending starts there."""

    def test_pair_sends_collection_hash(self):
        db = FakeDB()
        db.card(2, due=SCHED_TODAY + 3)
        db.rev(at(TODAY, 9), 2)
        r = core.Reader(db, SCHED_TODAY, ROLL, resched_off, "s" * 64, now_ms=NOW, utc_offset_min=OFF, crt=1_700_000_000)
        srv = Server()
        core.pair_step(r, "ABCDEFGH", http=srv)
        coll = srv.posts[0]["coll"]
        self.assertRegex(coll, r"^[0-9a-f]{64}$")
        # Same collection, another profile's salt: same hash. No creation time: no hash sent.
        r2 = core.Reader(db, SCHED_TODAY, ROLL, resched_off, "t" * 64, now_ms=NOW, utc_offset_min=OFF, crt=1_700_000_000)
        self.assertEqual(r2.coll_hash(), coll)
        srv2 = Server()
        core.pair_step(reader(db), "ABCDEFGH", http=srv2)
        self.assertNotIn("coll", srv2.posts[0])

    def test_sends_from_start_of_link_day(self):
        db = FakeDB()
        db.card(7, due=SCHED_TODAY)
        db.rev(at(TODAY - 1, 20), 7)  # yesterday: never sent
        db.rev(at(TODAY, 4, 30), 7)  # today before linking at 2 pm: sent (first link)
        db.rev(NOW + 60_000, 7)  # after linking
        start = day_start_ms(TODAY, OFF, ROLL)
        srv = Server([(200, {"ok": True, "device_key": "d.k", "paired_ms": NOW, "pair_day": TODAY, "count_from_ms": start})])
        link, _ = core.pair_step(reader(db, now=NOW + 120_000), "ABCDEFGH", http=srv)
        self.assertEqual(link["count_from_ms"], start)
        prep = core.prepare_batch(reader(db, now=NOW + 120_000), link, core.SentStore(os.path.join(tempfile.mkdtemp(), "s")))
        self.assertEqual([x["id"] for x in prep["body"]["reviews"]], [at(TODAY, 4, 30), NOW + 60_000])
        # An old server (no count_from_ms) or a re-pair: from pairing only.
        link2 = {"device_key": "d.k", "paired_ms": NOW, "pair_day": TODAY}
        prep2 = core.prepare_batch(reader(db, now=NOW + 120_000), link2, core.SentStore(os.path.join(tempfile.mkdtemp(), "s")))
        self.assertEqual([x["id"] for x in prep2["body"]["reviews"]], [NOW + 60_000])
        # A count_from later than pairing is never trusted past pairing.
        self.assertEqual(core.count_from({"paired_ms": 5, "count_from_ms": 9}), 5)


class QrLink(unittest.TestCase):
    def test_start_and_poll(self):
        q, msg = core.qr_start(http=Server([(200, {"token": "T" * 22, "poll": "P" * 43, "expires_ms": 9})]))
        self.assertIsNone(msg)
        self.assertEqual(q["url"], core.GAME_URL + "?link=" + "T" * 22)
        self.assertEqual(q["poll"], "P" * 43)
        srv = Server([(200, {"waiting": True}), (200, {"ok": True, "code": "abcd2345"}), (404, {"expired": True}),
                      core.Offline("down"), (500, {"error": "x"})])
        self.assertEqual(core.qr_poll("P" * 43, http=srv), ("waiting", None))
        self.assertEqual(srv.posts[0], {"action": "qr_poll", "poll": "P" * 43})
        self.assertEqual(core.qr_poll("P", http=srv), ("code", "ABCD2345"))
        self.assertEqual(core.qr_poll("P", http=srv), ("expired", None))
        self.assertEqual(core.qr_poll("P", http=srv)[0], "error")
        self.assertEqual(core.qr_poll("P", http=srv)[0], "error")
        q, msg = core.qr_start(http=Server([(429, {"error": "too many link codes, wait an hour"})]))
        self.assertIsNone(q)
        self.assertIn("wait an hour", msg)

    def test_qr_matrix(self):
        from stonehaven import qr
        url = "https://stonehaven-spike.vercel.app/?link=AbCdEfGhIjKlMnOpQrStUv"
        m = qr.matrix(url)
        self.assertEqual(len(m), 37)  # version 5
        finder = [[max(abs(x - 3), abs(y - 3)) not in (2, 4) for x in range(7)] for y in range(7)]
        n = len(m)
        self.assertEqual([row[:7] for row in m[:7]], finder)
        self.assertEqual([row[n - 7:] for row in m[:7]], finder)
        self.assertEqual([row[:7] for row in m[n - 7:]], finder)
        self.assertTrue(m[n - 8][8])  # the dark module
        # Pinned: the same symbol (mask 2) as Project Nayuki's qrcodegen, read back by zxing-cpp.
        import hashlib
        bits = "".join("1" if v else "0" for row in m for v in row)
        self.assertEqual(hashlib.sha256(bits.encode()).hexdigest(), "4c005f135cb779a029c9199ea992cf388a99767ae196b52c1d211ca8e3a949ba")
        with self.assertRaises(ValueError):
            qr.matrix("x" * 500)

    def test_mask_choice_matches_reference_encoder(self):
        # Known vectors from Project Nayuki's qrcodegen 1.8 (byte mode, level M, auto mask): the whole symbol,
        # so the mask penalty (ISO 18004 N1-N4) picks the same mask. 600/600 random inputs matched when written.
        import hashlib
        from stonehaven import qr
        vectors = [
            ("tYgj.mUh/Bel31iEl2hpChYgCfrL1s&pNxnyVmihA_.2O76UMFxFkM=_R5Kjp:1vRt-1fjORS_6ilI8ihN5", 6,
             "116df80b759143d481b15e1b3032a945212b3f946734b18b07fae7ffff629a1e"),
            ("https://stonehaven-spike.vercel.app/?link=XSc7Tvo_hBKqFYY_kv5ZJr", 3,
             "8897365c4a642140035a9c4b13e7ceea5eec410d7d56a080d44e19f4119f89e5"),
            ("https://stonehaven-spike.vercel.app/?link=9FHz5r1pY4OjE2jBMptUsG", 4,
             "a1afcf2731054ad95469470d1ba1ee7053cea185df87d7b8cfedb55a2474192b"),
            ("7CmY-uCu3:ZR1zTOlUcR64cXQ?L:ioDnkHIf", 3,
             "6adfd0fb58f4ca278b7c1f01325874e978680fa50016c384cedd2d86ab2eb167"),
            ("https://stonehaven-spike.vercel.app/?link=xIq2HZt_PlJhx2jIclHkCi", 2,
             "4e3683904eda76f69ddc19a5251e03fe14be49a470bb4afa1ddd142cce7dd640"),
            ("p6bR1Iqf=EouHgxzNN=AL5/wIScGebc/y:8F5n3_&Y/NBDRzrZSgqbjG3uhkW/KFLf6x", 4,
             "7826e9fc14def9c6cd43ed6e964cae3c147297cf68bdbbc4cbe655e609465d7c"),
        ]
        for text, _mask, want in vectors:
            bits = "".join("1" if v else "0" for row in qr.matrix(text) for v in row)
            self.assertEqual(hashlib.sha256(bits.encode()).hexdigest(), want, text)


class UpdateNotice(unittest.TestCase):
    """Only a newer published version gives a notice; everything else is silent."""

    def test_manifest_has_a_version(self):
        self.assertIsInstance(core.local_version(), int)
        self.assertGreaterEqual(core.local_version(), 2)

    def test_newer_same_unreachable_malformed(self):
        url = "https://stonehaven-spike.vercel.app/stonehaven.ankiaddon"
        asked = []

        def get(value):
            def f(u):
                asked.append(u)
                if isinstance(value, Exception):
                    raise value
                return value
            return f

        self.assertEqual(core.check_update(get({"version": 3, "url": url}), current=2), {"version": 3, "url": url})
        self.assertEqual(asked, [core.UPDATE_URL])
        self.assertIsNone(core.check_update(get({"version": 2, "url": url}), current=2))  # same
        self.assertIsNone(core.check_update(get({"version": 1, "url": url}), current=2))  # older
        self.assertIsNone(core.check_update(get(core.urllib.error.URLError("offline")), current=2))  # unreachable
        self.assertIsNone(core.check_update(get(TimeoutError()), current=2))
        for bad in (None, [], "x", {"version": "3", "url": url}, {"version": 3}, {"version": True, "url": url},
                    {"version": 3, "url": "http://evil.example/x"}, {"version": 3, "url": 7}):
            self.assertIsNone(core.check_update(get(bad), current=2), bad)  # malformed
        self.assertIsNone(core.check_update(get(ValueError("bad json")), current=2))
        # Real fetch path with an unreachable address: silent None, quickly.
        old = core.UPDATE_URL
        core.UPDATE_URL = "http://127.0.0.1:9/none.json"
        try:
            self.assertIsNone(core.check_update(current=2))
        finally:
            core.UPDATE_URL = old

    def test_once_a_day(self):
        self.assertTrue(core.update_notice_due(None, 1_000_000))
        self.assertFalse(core.update_notice_due(1_000_000 - 3600, 1_000_000))
        self.assertTrue(core.update_notice_due(1_000_000 - 86_400, 1_000_000))
        self.assertTrue(core.update_notice_due("junk", 1_000_000))

    def test_ui_shows_only_on_newer(self):
        # The add-on's callback returns before any UI unless check_update gave a newer version.
        src = open(os.path.join(os.path.dirname(HERE), "stonehaven", "addon.py")).read()
        body = src[src.index("def _check_update():"):src.index("def _update_notice(")]
        self.assertIn("if not new or not mw.col:\n            return", body)
        self.assertIn("_bg(core.check_update, done)", body)
        self.assertNotIn("urlopen", src)  # the network stays in core, on the background thread


class MainThreadNoSqlite(unittest.TestCase):
    """The callback that runs on Anki's main thread does no SQLite I/O; the store is written in the background."""

    def test_send_result_does_no_io(self):
        class Fut:
            def __init__(self, v=None, exc=None):
                self.v, self.exc = v, exc

            def result(self):
                if self.exc:
                    raise self.exc
                return self.v

        real = sqlite3.connect
        calls = []
        sqlite3.connect = lambda *a, **k: calls.append(a) or (_ for _ in ()).throw(AssertionError("SQLite on main thread"))
        try:
            res = core.send_result(Fut({"sent": 3, "error": None}))
            self.assertEqual(res["sent"], 3)
            res = core.send_result(Fut(exc=RuntimeError("boom")))
            self.assertEqual((res["sent"], res["retry_s"]), (0, 300))
            self.assertIn("boom", res["error"])
        finally:
            sqlite3.connect = real
        self.assertEqual(calls, [])

    def test_background_writes_the_store(self):
        db = FakeDB()
        db.card(7, due=SCHED_TODAY)
        db.rev(NOW - 60_000, 7)
        store = core.SentStore(os.path.join(tempfile.mkdtemp(), "s"))
        link = {"device_key": "k", "paired_ms": NOW - DAY_MS, "pair_day": TODAY - 1}
        prep = core.prepare_batch(reader(db), link, store)
        res = core.send_background(prep, store, http=Server())
        self.assertEqual(res["sent"], 1)
        self.assertEqual(store.ids(), {NOW - 60_000})
        # The add-on's main-thread callback only calls send_result and _record (config JSON), never finish_batch.
        src = open(os.path.join(os.path.dirname(HERE), "stonehaven", "addon.py")).read()
        done = src[src.index("        def done(fut):\n            _state[\"busy\"] = False"):]
        done = done[:done.index("_bg(")]
        self.assertIn("core.send_result(fut)", done)
        self.assertNotIn("finish_batch", done)
        self.assertNotIn("store", done.replace("sent-id store", ""))


class AddonVersion(unittest.TestCase):
    """v4+ tells the server its version on every call (pair, snapshot, reviews, report); the
    server keeps it in anki_links.info, so an unset version there means v3 or older."""

    def test_every_sync_call_carries_the_version(self):
        db = FakeDB()
        db.card(2, due=SCHED_TODAY + 3, ivl=12)
        db.rev(NOW - 60_000, 2)
        srv = Server()
        link, _ = core.pair_step(reader(db), "ABCDEFGH", http=srv)
        core.send_step(reader(db), {"device_key": "k", "paired_ms": NOW - DAY_MS, "pair_day": TODAY - 1},
                       core.SentStore(os.path.join(tempfile.mkdtemp(), "s")), http=srv)
        self.assertEqual([p["action"] for p in srv.posts], ["pair", "reviews"])
        for p in srv.posts:
            self.assertEqual(p["addon_version"], core.local_version())
        self.assertGreaterEqual(core.local_version(), 4)

    def test_extra_snapshot_posts_carry_it_too(self):
        first = {"action": "pair", "utc_offset_min": 0, "rollover_hour": 4, "snapshot": []}
        srv = Server(replies=[(200, {"ok": True, "device_key": "d.k", "paired_ms": NOW, "pair_day": TODAY}),
                              (200, {"ok": True, "added": 1})])
        link, msg = core.pair_network(first, [[["h", 2, 2, 1, TODAY]]], http=srv)
        self.assertIsNone(msg)
        self.assertEqual((srv.posts[1]["action"], srv.posts[1]["addon_version"]), ("snapshot", core.local_version()))

    def test_build_batch_takes_an_explicit_version(self):
        db = FakeDB()
        db.rev(NOW - 60_000, 2)
        r = reader(db)
        body, _ = core.build_batch(r, r.revlog_rows(0), TODAY - 1, "k", version=7)
        self.assertEqual(body["addon_version"], 7)


class Report(unittest.TestCase):
    """Tools > "Stonehaven: Report a problem...": the words, the last error and the version."""
    LINK = {"device_key": "dev.key", "last_error": "Can't reach Stonehaven (timed out)", "paired_ms": 1}

    def test_body_has_the_words_last_error_and_version_and_nothing_else(self):
        body = core.report_body(self.LINK, "  my reviews\n didn't count  ", version=4)
        self.assertEqual(body, {"action": "report", "key": "dev.key", "text": "my reviews didn't count",
                                "addon_version": 4, "last_error": "Can't reach Stonehaven (timed out)"})
        self.assertNotIn("last_error", core.report_body({"device_key": "k"}, "x", version=4))
        self.assertEqual(len(core.report_body(self.LINK, "w" * 5000, version=4)["text"]), core.REPORT_MAX)
        self.assertEqual(len(core.report_body(dict(self.LINK, last_error="e" * 900), "x", version=4)["last_error"]), 500)

    def test_nothing_to_send(self):
        self.assertIsNone(core.report_body(self.LINK, "   "))
        self.assertIsNone(core.report_body({}, "it broke"))
        srv = Server()
        self.assertEqual(core.report_step({}, "it broke", http=srv)[0], False)
        self.assertIn("Link Stonehaven first", core.report_step({}, "it broke", http=srv)[1])
        self.assertEqual(core.report_step(self.LINK, "  ", http=srv), (False, "Say what went wrong first."))
        self.assertEqual(srv.posts, [])

    def test_sent_and_thanked(self):
        srv = Server(replies=[(200, {"ok": True, "id": 12})])
        self.assertEqual(core.report_step(self.LINK, "it broke", http=srv), (True, "Thanks, we got it."))
        self.assertEqual(srv.posts[0]["action"], "report")
        self.assertEqual(srv.posts[0]["addon_version"], core.local_version())

    def test_refusals_and_offline_read_as_sentences(self):
        limit = "That's 5 reports from Anki today. Thank you! Send more tomorrow."
        srv = Server(replies=[(429, {"error": limit}), core.Offline("timed out"), (401, {"error": "this add-on isn't linked any more"}),
                              (418, "not json")])
        self.assertEqual(core.report_step(self.LINK, "a", http=srv), (False, limit))
        ok, msg = core.report_step(self.LINK, "a", http=srv)
        self.assertFalse(ok)
        self.assertIn("Can't reach Stonehaven", msg)
        self.assertEqual(core.report_step(self.LINK, "a", http=srv), (False, "this add-on isn't linked any more"))
        self.assertIn("(418)", core.report_step(self.LINK, "a", http=srv)[1])

    def test_never_reads_the_collection(self):
        src = open(os.path.join(os.path.dirname(HERE), "stonehaven", "core.py")).read()
        block = src[src.index("def report_body"):src.index("# ---------------------------------------------------------------- QR linking")]
        for bad in ("reader", "col.", "db.", "revlog", "snapshot"):
            self.assertNotIn(bad, block)

    def test_the_tools_menu_has_the_item(self):
        src = open(os.path.join(os.path.dirname(HERE), "stonehaven", "addon.py")).read()
        setup = src[src.index("def setup():"):]
        self.assertIn('QAction("Stonehaven: Report a problem...", mw)', setup)
        self.assertIn("mw.form.menuTools.addAction(a)", setup)
        self.assertIn("a.triggered.connect(_report)", setup)


if __name__ == "__main__":
    unittest.main()
