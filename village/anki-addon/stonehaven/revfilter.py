"""The one revlog filter (ROADMAP step 4 "Same-filter test", ANTICHEAT.md v3 "Measurement").

Used by BOTH the 30-day baseline sent at pairing and the live batches the
add-on posts, and by test_server.py. It matches the server's raw filter in
village/supabase/functions/anki/engine.ts:
    r.type <= 2 && r.ease > 0 && r.time_ms >= FLOOR_MS  ->  raw_ms += min(time_ms, 30 s)

Standard library only; never imports Anki.
"""

FLOOR_MS = 1_500  # reviews under 1.5 s are worth nothing
CARD_CAP_MS = 30_000  # each review is worth at most 30 s
TYPES = (0, 1, 2)  # learn, review, relearn (3 filtered/cram, 4 manual, 5 rescheduled never count)
MAX_TIME_MS = 3_600_000  # the server refuses rows with a larger time as malformed


def anki_day(ms, utc_offset_min, rollover_hour):
    """The player's Anki day of an epoch-ms time (same maths as the server's ankiDay)."""
    return (ms // 1000 + utc_offset_min * 60 - rollover_hour * 3600) // 86400


def day_start_ms(day, utc_offset_min, rollover_hour):
    """First epoch ms of Anki day `day`."""
    return (day * 86400 - utc_offset_min * 60 + rollover_hour * 3600) * 1000


def counts(row):
    """True when a revlog row counts as raw study (type 0/1/2, answered, >= 1.5 s)."""
    return row["type"] in TYPES and row["ease"] > 0 and row["time_ms"] >= FLOOR_MS


def worth_ms(row):
    """Milliseconds a counted row is worth (capped at 30 s); 0 when it doesn't count."""
    return min(row["time_ms"], CARD_CAP_MS) if counts(row) else 0


def daily(rows, utc_offset_min, rollover_hour):
    """{anki_day: (reviews, ms)} over the rows that pass the filter.

    `rows` are dicts with at least id (epoch ms), type, ease, time_ms; either raw
    revlog rows or the exact rows a batch posts (card ids hashed or not).
    """
    out = {}
    for r in rows:
        if not counts(r):
            continue
        d = anki_day(r["id"], utc_offset_min, rollover_hour)
        n, ms = out.get(d, (0, 0))
        out[d] = (n + 1, ms + min(r["time_ms"], CARD_CAP_MS))
    return out
