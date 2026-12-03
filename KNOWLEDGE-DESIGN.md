# Knowledge earning design

## CURRENT: owner decision 2026-12-02 18:30 (ROADMAP "study limits and Anki linking"); built on claude/anki-easy
This replaces everything below (the 2026-12-01 proposals: taper, ramp, Keep multiplier, 180 free / 480 Pro). The older text stays for history.
- Limits: free = 90 counted study minutes a day, from the first day, no ramp. Pro = 180. 1 counted minute = 1 Knowledge (free at most 90 a day, Pro 180). The same limit is the 24 h sliding window (no 24 h span holds more than 90 / 180 counted minutes) and the backfill budget is 2 × the limit per arrival day. Anti-cheat rules unchanged (30 s per-card cap, 1.5 s floor, ledger rules, pattern flags).
- Where: `DAY_CAP_MIN = 90`, `PRO_DAY_CAP_MIN = 180`, `capMin(pro)` in village/supabase/functions/anki/engine.ts; the old `rampMin` is gone (the `ramp_min` column now stores the day's limit).
- Pro: one flag, `anki_links.pro` (boolean, default false, migration 011). Nothing sets it yet (no purchases); free is the default everywhere. The engine reads it per player (`Input.pro`), `state` returns `cap_min` and `pro`.
- Chests at 10, 30, 60, 90 counted minutes (the last = the free limit) plus the queue-cleared chest; power hours 1 per 30 min, at most 4 (free reaches 3).
- In game: the study panel says "Every counted minute is 1 Knowledge, up to N minutes a day" from the server's `cap_min`.
- The link day counts: on a player's FIRST link, reviews from the start of that Anki day count (under the day's limit), but never more than 12 h before pairing (the add-on reports its own time zone). Older days stay refused (`before_pairing`). A re-pair of the same account, or any account linking a collection another account ever linked, counts only from the pairing time. The add-on sends `coll` = SHA-256(collection creation time + first review id) at pairing; `anki_colls` remembers every (collection, player) pair forever. Belt and braces for an edited add-on: link-day rows whose revlog id another player holds are refused (`claimed`); every credited link-day row is kept in `anki_claims` (revlog id + collection hash), which a re-pair never clears. Because the snapshot is taken after the morning's reviews, the engine judges a snapshot card whose first row is before pairing by that row's own `last_ivl`, and a first-ever learning answer there counts against the 50 new cards a day.
- Easy linking: when Anki opens unlinked, the add-on pops a "Link Stonehaven" window with a QR code (own pure-Python encoder; its mask scoring mirrors Project Nayuki's MIT qrcodegen and picks the same mask, notice in qr.py). The QR holds `https://stonehaven-spike.vercel.app/?link=<token>`: a one-time token, 5 minutes. Scanning opens the game, which asks "Link this Anki to your village?"; on Link it claims the token for that phone's signed-in account (single use). The add-on polls with a separate secret, gets a pairing code once, and pairs exactly as with a typed code. The typed code (Tools > Stonehaven > Link with a code) and the menu stay.

Owner goals (Conner's words, paraphrased only where marked):
- Knowledge should feel generous and good early, still helpful later, and later players "wish they had a little more each day".
- Each Keep level should raise how much Knowledge you can get a day ("if i go to keep 2 i have x amount more knowledge i can get a day").
- Testers (med students etc.) put down HOURS of study a day; "1 per 1 minute and after 1 hour they've studied all they can" is too quick, and early progression too fast.
- Pro plan = no cap on Knowledge per day, but it must be real studying.
- Never sell Knowledge directly; Crowns (gems) are sold for money later. Limits get confirmed in the playtest.
- Owner earlier chose: match Clash numbers exactly for now; Knowledge can buy missing resources and finish timers (same as Crowns).

Proposal:
1. Earning (free): real Anki study minutes, counted by the existing anti-cheat rules (ANTICHEAT.md: 30 s per-card cap, 1.5 s floor, ledger checks), up to ~3 h a day (raises the current 120-min cap).
2. Rate with taper, at Keep 1: 0.5 Knowledge/min for the first hour (30), 0.25/min for hours 2–3 (+30) → ~60/day for 3 h.
3. Keep multiplier: × (1 + 0.25 × (Keep − 1)) → Keep 4 ≈ 105/day, Keep 8 ≈ 165/day for 3 h.
4. Pro: the 0.25/min (× Keep) rate continues past 3 h, with a safety ceiling ~8 h/day against bots.
5. Spending: 1 Knowledge = 1 Crown everywhere (Clash gem curves: finish-now anchors 1 min=1, 1 h=20, 1 d=260, 1 wk=1,000; resources 100=1, 1k=5, 10k=25, 100k=125, 1M=600, 10M=3,000).
6. Target bar: an hour of study ≈ skips 2–3 hours of waiting at any Keep; a heavy studier moves noticeably faster than a non-studier without skipping whole Keep levels. Tuned by seven_day_sim, confirmed by playtest minutes.
7. Existing study rewards stay: chests at 10/30/60/90 credited minutes (scaled by Keep), power hours (1 per 30 min, max 4/day, 2× production), queue-cleared chest, streak.

## v2 (after round 1: reviewer A math, reviewer B cheat/cost)
Changes:
a. Server stays minutes-based: it credits "study Knowledge units" exactly as today's ledger (1 unit per credited minute) and never knows Keep. The GAME converts each arriving study event once, at the Keep level when the event is applied (events are applied once; economy.rs event ids). No re-pay on Keep upgrade. Holding back a sync to apply at a higher Keep is possible but costs the player the Knowledge meanwhile and is bounded by the backfill budget; accepted and documented.
b. Rate: Knowledge = units × r(minute-in-trailing-24h) × (1 + 0.25 × (Keep − 1)), r = 0.5 for the first 60 credited minutes in the trailing 24 h window, 0.25 after (taper uses the same trailing 24 h window as the cap, so a rollover split doesn't reset it).
c. Cap and ramp: DAY_CAP_MIN 120 → 180 (free). New ramp: ramp_min = min(cap, 90 + 15 × d) where d = completed study days (≥10 credited min) since pairing, so 90 on day 1, 180 by day 7. Pro: cap 480 (8 h safety), same ramp shape to 480 (90 + 15×d up to 180, then +30/day). Backfill budget stays 2 × ramp_min.
d. Flags: no_gap threshold 3 h → 4 h without a 5-min break; spike flag fires only above max(3 × median, cap_min) so an honest day inside the cap never trips it.
e. Bar restated (owner goal "more per day each Keep" + "helpful but wanting more"): first study hour skips ≈ 2 h at Keep 1 rising to ≈ 7 h at Keep 8; a full free 3 h day ≈ 10–20% of a day's total mason time at Keep 6–8; a 3 h studier reaches each Keep noticeably faster than a non-studier but never skips a Keep level in a day. seven_day_sim gets 0 / 1 h / 3 h free / 5 h Pro profiles, Crown-priced resource buying and skips on the Clash curve (replacing KNOWLEDGE_SECONDS=300).
f. Chests: pay a % of the current Keep's storage cap instead of fixed × Keep, so they don't fade late (tuned in the sim).
g. Early-game triviality comes from START_GEMS 250 buying resources (Clash-identical) more than study; bounded by storage caps and the Keep-upgrade gate (chunk 4). No change.
h. Owner items to re-accept: the auto-answer floor at the new caps (10–29 s bot passes metronome: free ≈ 60–165/day, Pro ≈ 135–371/day at Keep 1–8; needs 554 / 1,477 due cards); Pro raising Knowledge earned = selling more Knowledge (owner already chose Pro uncapped).
i. Checks to update: GOAL-LOOP item 4 wording, engine.ts DAY_CAP_MIN/WINDOW/ramp, index.ts cap_min, test_server.py 120-based asserts; add Pro entitlement (later, with money).

## v2.1 (round 2, reviewer A)
- Bar wording: "never skips a whole Keep level in a day" applies from Keep 4 up. Keep 1–3 is allowed to go fast (owner: first Keeps should go by very fast; Keep 1→3 costs only 6–22 Crowns-worth).
- Chests: start values 5 / 10 / 15 / 20% of the current Keep's storage cap for the 10 / 30 / 60 / 90-minute chests (queue-cleared = the 30-minute one); tuned by the sim.

## v2.2 (round 2, reviewer B)
- Taper moves to the SERVER: engine.ts computes tapered units per day (0.5 per credited minute for the first 60 credited minutes in the trailing 24 h window, 0.25 after; stored as half-units/integers so payouts stay monotone `k - paid_knowledge`). Study events keep the format `id:kind:n:day`; the game applies only the Keep multiplier, once per event id.
- Spike flag compares RAW minutes (rawMs) against 3 × the 14-day raw median (median > 15 min), not credited minutes, so it can still fire on a surge.
- Owner re-accepts BOTH: the bot floor at new caps AND the faster ramp's early farming per forged/re-paired account (cumulative capped minutes 7 days 600 → 945; 23 days 2,340 → 3,825 free / 7,275 Pro; re-pair restarts at 90).
- Known pre-existing gap (ship kit, step 11): the server doesn't validate Knowledge/Crowns in saves.

## v2.3 (round 3, reviewer B)
- Taper on ARRIVAL ORDER: the server keeps a running ledger of tapered units already paid with their credit timestamps; each newly credited minute pays 0.5 if fewer than 60 credited minutes were already PAID inside its trailing 24 h window, else 0.25. Recomputing a past day never re-rates minutes already paid, and late rows can't pull an earlier day back into the 0.5 band beyond 60 paid minutes per window.
- Spike: fire only when raw minutes > max(3 × 14-day raw median, cap_min) (median > 15 min). An honest day inside the cap never trips it; a surge above the cap still does.
- Tapered units go out as a NEW event kind (e.g. 'study2', n = half-units); the old 'study' kind keeps its meaning, so events pending at deploy are read at the right scale (no save-contract change for events).

## v2.4 (round 4) — FINAL
- Old kind name is "knowledge" (economy.rs:1817). New kind "study2". Rollout rule: ship the game that understands "study2" first; the server sends "study2" only to clients whose sync request says they support it (version flag), else keeps sending "knowledge". Never drop an event an old client can't read.

## Owner decision (2026-12-01)
ACCEPTED both risks (bot floor at 3 h free / 8 h Pro; faster ramp) for the playtest: "if we're getting that issue, that's great, 'cause that means people are playing it". Keep 3 h free / 8 h Pro. Knowledge stays helpful late but never speeds anyone through high Keeps (costs grow far faster than the Keep multiplier).
Cheap mitigations to add (add-on + server, before public launch; first two in the playtest if small):
1. Answer pattern: real study has misses (Again ~5–20%); flag days/accounts with near-100% Good over many cards and days.
2. Fresh giant decks: credit from cards created in the last few days counts less; flag huge new decks.
3. Add-on sees installed add-ons: flag known auto-answer add-ons.
4. Server outlier list for the owner: top earners vs their own baseline, for manual review.
Not doing: a self-reported "student type" selector (cheaters pick the max; the personal-baseline checks already adapt to each person).
