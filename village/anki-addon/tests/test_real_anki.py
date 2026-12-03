"""The add-on's reads against a REAL Anki collection (scratch, in a temp folder).

Skipped unless the `anki` library imports. Run with Anki's own Python:

    PYTHONPATH=/Applications/Anki.app/Contents/Resources/app_packages \
      /Applications/Anki.app/Contents/Frameworks/Python.framework/Versions/3.13/bin/python3.13 \
      -m unittest discover -s village/anki-addon/tests -p 'test_real_anki.py' -v

It makes notes, answers cards through Anki's scheduler (real revlog rows), builds
a filtered deck, then checks the add-on reads the real schema correctly and that
reading changes nothing in the collection.
"""
import hashlib
import os
import sys
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from stonehaven import core, revfilter  # noqa: E402

try:
    from anki.collection import Collection
except ImportError:  # not running under Anki's Python
    Collection = None


def fingerprint(col):
    h = hashlib.sha256()
    for t in ("cards", "revlog", "notes", "decks", "config", "col"):
        try:
            for row in col.db.all(f"select * from {t} order by 1"):
                h.update(repr(row).encode())
        except Exception:
            pass
    return h.hexdigest()


@unittest.skipIf(Collection is None, "needs Anki's Python (import anki)")
class RealAnki(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = tempfile.mkdtemp()
        col = cls.col = Collection(os.path.join(cls.dir, "collection.anki2"))
        model = col.models.by_name("Basic")
        deck = col.decks.id("Stonehaven test")
        for i in range(12):
            n = col.new_note(model)
            n["Front"], n["Back"] = f"q{i}", f"a{i}"
            col.add_note(n, deck)
        col.decks.select(deck)
        # answer 8 new cards Good twice (learning -> review), via the real scheduler
        for _ in range(16):
            card = col.sched.getCard()
            if card is None:
                break
            card.timer_started = time.time() - 6  # a 6 s answer
            col.sched.answerCard(card, 3)
        cls.reviewed = col.db.scalar("select count() from revlog")
        # a filtered deck (rescheduling off) pulling in some review cards
        review_ids = col.db.list("select id from cards where queue = 2 limit 2")
        cls.review_ids = review_ids
        if review_ids:
            col.sched.set_due_date(review_ids, "0")  # make them due today (adds type 4 rows)
            fid = col.decks.new_filtered("Cram")
            dyn = col.decks.get(fid)
            dyn["resched"] = False
            dyn["terms"] = [["deck:\"Stonehaven test\" is:due", 100, 0]]
            col.decks.save(dyn)
            col.sched.rebuild_filtered_deck(fid)
        cls.fid = fid if review_ids else None

    @classmethod
    def tearDownClass(cls):
        cls.col.close()

    def reader(self):
        col = self.col

        def resched_off(did):
            d = col.decks.get(did, default=False)
            return bool(d and d.get("dyn") and not d.get("resched", True))

        return core.Reader(col.db, col.sched.today, col.get_config("rollover", 4), resched_off, "salt" * 16)

    def test_reads_real_schema_without_changes(self):
        self.assertGreater(self.reviewed, 0)
        before = fingerprint(self.col)
        r = self.reader()
        snap = r.snapshot()
        base = r.baseline()
        due, held = r.due_today()
        rows = r.revlog_rows(0)
        past = r.due_on(r.today - 1)
        self.assertEqual(fingerprint(self.col), before, "reading changed the collection")
        self.assertEqual(r.today, revfilter.anki_day(int(time.time() * 1000), r.off, r.roll))
        # snapshot = every non-new card, due days absolute and near today
        non_new = self.col.db.scalar("select count() from cards where type != 0")
        self.assertEqual(len(snap), non_new)
        self.assertTrue(all(abs(c["due_day"] - r.today) < 400 for c in snap), snap)
        self.assertEqual(len(base), 30)
        self.assertEqual(len(rows), self.col.db.scalar("select count() from revlog"))
        self.assertTrue(all(x["time_ms"] >= 1500 for x in rows if x["type"] <= 2))
        self.assertIn(4, {x["type"] for x in rows})  # the set-due-date rows
        self.assertIsInstance(past, list)
        # filtered deck with rescheduling off: its cards are held, not due
        self.assertIsNotNone(self.fid, "no review cards to put in a filtered deck")
        if self.fid:
            in_fd = self.col.db.list("select id from cards where did = ?", self.fid)
            self.assertTrue(in_fd)
            self.assertEqual(set(held), {r.h(c) for c in in_fd})
            self.assertFalse(set(held) & set(due))
            odues = self.col.db.all("select due, odue, odid from cards where did = ?", self.fid)
            for d, odue, odid in odues:
                self.assertTrue(odid)
                self.assertEqual(r.card_due(d, odue, odid), r.today)  # set_due_date "0" -> today by odue
        # every card answered today is in today's due list (reviewed-today union)
        today_cids = self.col.db.list("select distinct cid from revlog where type in (0,1,2) and id >= ?",
                                      revfilter.day_start_ms(r.today, r.off, r.roll))
        held_cids = set(self.col.db.list("select id from cards where odid != 0"))
        self.assertTrue({r.h(c) for c in today_cids if c not in held_cids} <= set(due))

    def test_collection_hash_from_real_crt(self):
        """The add-on reads col.crt (addon.py _reader) and hashes it with the first review id, read-only."""
        before = fingerprint(self.col)
        crt = self.col.crt
        self.assertIsInstance(crt, int)
        r = core.Reader(self.col.db, self.col.sched.today, 4, lambda d: False, "a" * 64, crt=crt)
        r2 = core.Reader(self.col.db, self.col.sched.today, 4, lambda d: False, "b" * 64, crt=crt)
        h = r.coll_hash()
        self.assertRegex(h, r"^[0-9a-f]{64}$")
        self.assertEqual(h, r2.coll_hash())  # another profile's salt, same collection
        first = self.col.db.scalar("select min(id) from revlog")
        self.assertEqual(h, hashlib.sha256(f"stonehaven-coll:{crt}:{first}".encode()).hexdigest())
        self.assertEqual(fingerprint(self.col), before)

    def test_today_counts_match_ankis_own(self):
        """The shared filter vs Anki's own count of today's reviews (types 0-2 with time >= 1.5 s)."""
        r = self.reader()
        start = revfilter.day_start_ms(r.today, r.off, r.roll)
        ours = revfilter.daily(r.revlog_rows(start), r.off, r.roll).get(r.today, (0, 0))
        anki_n = self.col.db.scalar(
            "select count() from revlog where id >= ? and type in (0,1,2) and ease > 0 and time >= 1500", start)
        anki_ms = self.col.db.scalar(
            "select coalesce(sum(min(time, 30000)), 0) from revlog where id >= ? and type in (0,1,2) and ease > 0 and time >= 1500", start)
        self.assertEqual(ours, (anki_n, anki_ms))
        self.assertGreater(anki_n, 0)
        self.assertEqual(self.col.sched.day_cutoff * 1000, revfilter.day_start_ms(r.today + 1, r.off, r.roll))


if __name__ == "__main__":
    unittest.main()
