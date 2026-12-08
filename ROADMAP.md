# Roadmap: good art + testers playing a robust Clash-like game (v2, 2026-11-28)

**Status 2026-12-08 (notes chat; checked against main + prod):** this is the original plan plus the owner decisions log at the end; current progress is in STATE.md. Done and live: steps 1, 3, 4 (now the 90/180-minute study design from 12-02, not the v3 queue-cleared rules), 5.4, 5.5, 5.6, 6 (PvP + 120 bots), 7 and 10 (walls), plus extras (hero/Lore, Anki panel, feedback, backups, save checks, base edit, friends board, QA sweep fixes with defense log + Revenge 12-08). Step 8 art: painted art is in the game, but the owner says the look doesn't fit together and direction is unsettled (ART chat). Step 11: part 1 live 12-07 (privacy note, Erase my data, tester guide/invite/screener/survey drafts); roster, in-game exit survey panel, restore cleanup and pre-launch wipe not built. Built and live but their done-checks are still open: 4.5, 5, 5.2 and 5.3 (owner phone check / thumbs-up never recorded) and 9 (live is a 5-card info guide; the owner phone runs and phone home framing are open). Step 2: iPhone passed 11-30 (iPhone 16 Pro); desktop throttled load ~10.5s on 12-07 (older build 72f0122, over the 10s bar; qa/PERF-PLAN.md); Android, phone load and fps never checked. Phase P not started. Budget is no longer $0: owner may buy packs up to $40 himself.

v1 merged ROADMAP-DRAFT.md + the gameplay and art reviews. v2 takes every finding (blocking and should-fix) from ROADMAP-REVIEW-2-PRODUCT.md and ROADMAP-REVIEW-2-TECH.md. $0 budget. The link is never shared until Conner's final go.

The playtest must answer Conner's question: do students study more and keep coming back? So measurement, the survey, erase and data wipe are built before anyone plays, not after.

## Steps

| # | Step | Why | Agent-days |
|---|---|---|---|
| 1 | Economy + combat fixes (mines hold hours, building HP by level, troop levels, defenses retuned, camps scale and refill daily) + save safety + the balance sim with a fixed player strategy | Loop runs dry after session 1; raids are easy 3-stars; a retune today can wipe a village | 2–2.5 |
| 2 | Art spike: Keep, Mint, one animated KayKit troop, one defense through the release web build; size + load test; Conner opens it on his iPhone and one Android phone | Find engine, art and phone problems first | 1–1.5 |
| 3 | Readable battles: HP bars + visible shots only (hit/death animations move to step 8) | Players need to see what's happening; animations need the step-8 troops | 0.5 |
| 4 | Anki link per ANTICHEAT.md (v3: minutes + queue cleared, owner decision 2026-11-28) + measurement (visits, raw daily minutes and counts, playtest_daily view) + add-on packaging/install + periodic re-fetch + chest retune + "counted X of Y minutes" | The hook testers sign up for, and the numbers that answer the question | 5.5 |
| 5.6 | Owner feedback 2026-12-01 (live build): (a) masons live in their own Mason's Lodge huts like Clash's builder huts (start with 2 huts, Z over idle hut; not inside the Keep); (b) BUY WHAT YOU'RE MISSING: tapping a red "Need N more" (upgrade confirm, Build list, tiles) opens a popup "Buy N gold for X Crowns or Y Knowledge"; finish-now offers Crowns OR Knowledge; Store Resources tab works (fill 10%/50%/full storage) for Crowns or Knowledge; default rate 1 Knowledge = 1 Crown, re-checked by seven_day_sim (study ≥15% bar, and no Keep jump that skips the game); (c) early income: single-player campaign expanded to Clash's early goblin-map levels with their loot (one-time), obstacles (trees/rocks) to clear for small gold/Crown drops (achievements: LATER per owner) | Owner: "defeated the first two single player and now I'm out of materials"; wants to spend study (Knowledge) on progress | 1.5–2 |
| 4.5 | Look + layout pass (owner direction 2026-11-30): landscape; edge HUD like the picked target (village/reference/chosen-look.png); floating diorama island + dressed edges (trees, rocks, river); warm light, closer camera; collect/bounce/smoke details; never-stuck economy fix (start with Mint + Farm, Keep trickle, free first producer, `never_stuck` test) | Conner: current look "horrible"; he picked the target; new players soft-locked | 2–3 |
| 5 | Move buildings | Basic base-building expectation | 0.5–1 |
| 5.2 | Smooth + fits the phone (owner 2026-11-30, diagnosis in STATE 23:55): cap render scale, cut hidden forest + merge river/checker, idle redraw off, phone quality tier, finger-locked pan, Keep z-fight fix; HUD fits iPhone portrait+landscape with safe areas | Owner: "hitchy and glitchy on phone", "doesn't fit on the phone" | 1–1.5 |
| 5.3 | Clash screens (CLASH-REFERENCE.md, crown-and-clan-howto.md): (per owner's Clash video, artifacts/research/clash-tutorial-video.md) Build button bottom-right with masons "x/y" tag opens a right-side list of buildings (in progress, Suggested, Other; red price when short; x/y built, "At limit"); a separate tabbed Store for Crowns/offers; upgrade confirm window (before→after stats, unlocks, cost+time), "Finish now?" and "All masons busy" dialogs; new building appears lifted near the Keep with ✓/✗ above it, range ring for defences; floating "Name / Level N" over construction with timer bar, scaffold, mason on site; count-up numbers + icons flying to bars; button squash, panels slide, windows pop, cloud wipe into battle; results stars fill one by one; tap a building (owner 2026-11-30, Clash screenshot): name + level float above it, green footprint + 4 arrows on the ground (drag it right away to move), bottom-centre row of big square buttons: Info, Upgrade (cost on the button, "Need N more" when short), plus its own action (Collect/Train/Research; walls: Select row, Rotate row); tap empty ground to close; upgrade confirm with before/after + cancel/refund; under-construction = real building + fence + timer bar + builder; tappable builder list; collect bubbles, Zzz, Collect all; every button works or says "soon" | Owner: "none of the buttons even do anything", wants Clash's shop and construction look | 2–3 |
| 5.4 | Early-game pacing (owner 2026-12-01: troop training stays CLASSIC — costs Grain + takes time, classic Clash training costs/times; map 44 tiles like Clash; "match theirs exactly, they nailed it" — Clash's numbers for times, costs, production, storage and loot at Keep 1–5; tweak later once mechanics are solved): Clash's exact build/upgrade times for EVERY building and Keep level (owner 2026-12-01: "match their times exactly"; artifacts/research/clash-early-times.md, extend to Keep 5); attacking is the main gold source like Clash (owner) — raid loot from camps (and PvP in step 6) tuned against Clash's single-player/goblin-map and multiplayer loot so attacking clearly out-earns mines, Clash's exact Mint/Farm rates (200/h at L1, per CLASH-NUMBERS-ECONOMY.md; supersedes the earlier 400/h idea), 750 start gold, ready bubble at 2%, Keep trickle 60/h kept as the never-stuck floor; SAVE_CONTRACT 6→7 + migration; seven_day_sim retuned so 30 min/day study still gives ≥15% | Owner: "first 2 town halls should go by very fast", "grain and coin go so slow" | 1 |
| 5.5 | Progression Keep 1–5 (owner direction 2026-11-30, PROGRESSION-DRAFT.md): new building/troop/trap unlocks per Keep level, Keep-upgrade gate (everything placed), walls as individual 1×1 pieces that join up like the reference game, with per-level limits (drag lines, free+instant place, gold upgrades; absorbs step 10 + Ram), traps (hidden, free re-arm), Scholar's Hall research paid in Gold/Grain, Champion's Hall + first champion, Chapel spells; all ground (fliers from Keep 6); character models for new troops | Conner: every building has a purpose; Clash-like progression; testers start on Keep 1–5 | 6–9 |
| 6 | (OWNER 2026-12-01: classic Clash PvP rules — 12/14/16 h shields by destruction, trophies every raid, 20% storage loot at Keep 1–6 + caps per CLASH-NUMBERS-COMBAT.md; replaces '10% loot, 8 h shield') Lean async PvP with its server work (raids table, trophies, opponent list + top-10 RPCs, skip abandoned accounts, game handles 'raid' events), 10% loot, 8 h shield, revenge, defense log; camps stay the main raid supply | The Clash core | 4–5 |
| 7 | Trebuchet (splash defense) — folded into 5.5 (Keep 3) | Defense variety | 0 |
| 8 | Art pass 2 (owner 2026-11-30): every building has its own look at EVERY level (8 versions each, each more impressive than the last; walls too), villagers walking around the village, troop character models + ~5 animations each incl. hit/death, sounds/particles. Base set is the custom Blender set (village/tools/blender/) | Owner: "a level 1 gold mine shouldn't look the same as a level 2"; wants life in the village | 5–7 |
| 9 | Tutorial + phone layout (landscape 844×390 is the main phone target, like Clash; video ideas: guide character, dim + pointing hand, HUD revealed piece by piece, seconds-long timers with guided Finish now, live mini-defence in first 30 s) | Testers play with no help, on phones | 1.5–2 |
| 10 | Walls — folded into 5.5. Then Keep 6–8 content (fliers + anti-air, rest of PROGRESSION-DRAFT.md) built while testers play Keep 1–5 | Owner: learn from testers on 1–5 while building 6–8 | after P starts |
| 11 | Ship kit: exit survey, "erase my data", pre-launch wipe script, tester roster, tester guide + invite + screener, verifier on the live link | Clean data, testers' rights; then Conner's final go | 2.5 |
| P | Run the playtest (7–8 calendar days, see below) | The goal can only be checked while testers play | ~0.5/day |

Total build ≈ 25–29 agent-days (27–32 with walls), plus cold-build wall time (25–46 min each), plus the 7–8 day playtest run.

Overrun rule: when a step reaches 1.5× its estimate, stop and report to Conner with "cut / continue / trim".

## Done-checks (fixed now; the builder may add checks but never weaken one without telling Conner)

Every step also needs: `bun exact.mjs test-rust` green, `contract build --json` = [], skeptic review with no confirmed issue left, commit + push to the branch, evidence pointer in STATE.md.

**Step 1: economy, combat, save safety, balance sim**
- Save safety (tests in test-rust):
  - `old_saves_decode`: frozen save strings from every past format (v1, army, campaign, study, current v4, and every new format added later) all decode; building count and x/z positions match the frozen expectation.
  - `decode_clamps_not_refuses`: a save with gold over the new cap, banked amount over `holds`, a missing or extra troop entry, an extra or missing camp star, and a level over `max_level` decodes, with each value clamped and vectors padded or truncated.
  - `failed_load_never_uploads`: a corrupt save string leaves the stored text untouched, shows an error, and no `put_save` is queued (dirty stays false for 10 simulated minutes).
- SAVE_CONTRACT rule (written into village/CLAUDE.md in this step): any change to a number that `valid()` or `decode` reads (caps, holds, housing, max_count, size, max_level, troop or camp count) must bump SAVE_CONTRACT, add a migration from the old version, and add the old format's frozen string to `old_saves_decode` before it ships. This applies during the test week too.
- Economy numbers (tests): every mine and collector holds between 2 h and 12 h of production at every level; `building_hp(kind, level)` at level 8 is at least 3× level 1; camps refill once per Anki day (4 am rollover test).
- Balance sim (test `seven_day_sim`), fixed strategy: the builder upgrades the cheapest eligible building, collects every 4 h, plays 3 sessions a day at 8 am / 1 pm / 8 pm; run with 0 and with 30 credited minutes a day (v3: 30 Knowledge, the 10 and 30 minute chests, the queue-cleared chest, 1 power hour). The attacker trains a full army and drops it in 3 equal groups on the side nearest the Keep. Pass bars:
  - Keep level: day 1 = 2–3, day 3 = 3–5, day 7 = 5–7; never max (8) by day 7.
  - With 30 credited minutes a day, at least 15% more total upgrade levels by day 7 than without.
  - No dead end: in every 24 h window there is an upgrade the player can afford or one finishing.
  - Level-matched raids (50 seeded fights per day-7 base): average stars between 1.0 and 2.0, 3-star rate ≤ 20%.
- Chrome: a save made before step 1 loads after it with the same buildings (screenshot).

**Step 2: art spike + real phones**
- `bun exact.mjs web-build --release` (production trust) succeeds.
- Test `asset_budget`: baked ASSETS ≤ 2 MB gzip total; animated troop clips stripped to ≤ 5.
- Load time ("first play"): release build on a static server, Chrome with cache disabled (cold cache), DevTools network "Fast 4G" and 4× CPU throttling, fresh profile. Measured from navigation to the village visible and a tap selecting the Keep: ≤ 10 s. Record the number.
- Chrome screenshot: Keep, Mint, the animated troop walking, one defense, all rendered.
- Real phones (Conner, about 5 min): opens the spike link on his iPhone in Safari and on one Android phone in Chrome. Reports for each: renders yes/no, fps (dev overlay), seconds to the village, OS version. Pass = renders on both, ≥ 20 fps, ≤ 15 s on his phone network.
- If the iPhone fails: the engine has no WebGL fallback and we don't build one. Stop and Conner decides: (a) Android/desktop-only testers, screener says so; (b) ask the Exact engine owner for a fallback and wait; (c) another route he picks.

**Step 3: readable battles**
- Test: for a fixed battle seed, stars, % and loot are identical before and after this step (damage timing stays in battle.rs).
- Page test: during a battle, every damaged troop and building shows an HP bar whose fill equals its battle.rs HP fraction (±5%); each ranged attack spawns a visible shot.
- Chrome screenshot at 390×844 mid-battle: at least 1 HP bar and 1 shot visible.

**Step 4: Anki link + measurement** (v3: minutes + queue cleared, owner decision 2026-11-28; rules in ANTICHEAT.md "v3")
- A script posting exactly like the add-on, against the deployed function (v3 fix after skeptic, owner decision 2026-11-28). Fixtures are realistic so no pattern flag fires: times cycle through 8, 10, 12, 14, 16, 20, 22, 24, 26, 28 s (mean 18 s); about 10% of review rows are Again (lapses on cards with interval ≥ 2 days, all credited); a 6-minute break after every 25 reviews; intervals grow on Good/Easy. The "ramp 120" player has 22 completed review days of 60 credited minutes each (7-day Again rate 10%).
  - Ramp 120: 100 credited reviews (the cycle above, 1,800 s) give exactly 30 Knowledge, the 10 and 30 minute chests, and 1 power hour.
  - Ramp 120: 100 credited reviews cycling 6, 10, 14, 18, 22, 26, 28, 45, 60, 90 s (30% at the cap, under the 40% idling bar) give exactly 35 Knowledge (2,140 credited s after the 30 s cap; 53 without it).
  - 100 reviews of 1,200 ms give 0 Knowledge.
  - Ramp 120: 500 credited reviews (the 18 s cycle, 9,000 s = 150 min, breaks as above) give exactly 120 Knowledge, all 4 chests and 4 power hours. The same post on a fresh pairing (ramp 60) gives exactly 60 Knowledge and 2 power hours.
  - Flagged cases (each must show the flag and 50% of the capped credit; flags don't stack): metronome, 100 reviews all 18,000 ms → 1,800 s → 15 Knowledge; idling, 100 reviews with raw times cycling 31 to 90 s (all at the cap) → 3,000 s → 25 Knowledge; low Again, 7 days of 50 reviews each (18 s cycle) with no Again → days 1 to 6 give 15 Knowledge each, day 7 is flagged and gives 7; no gap, ramp 120, 620 reviews (18 s cycle) with no break over 3 minutes (186 min) → capped at 120 → 60 Knowledge.
  - every case in ANTICHEAT.md's cheat table and its v3 queue-cleared table has a script case with the outcome the table states (refused, capped, not cleared or flagged).
- Queue cleared script cases: 20 due, all 20 reviewed → cleared + bonus chest; 20 due, 19 reviewed + 1 suspended after listing → not cleared; the due list omits 5 of 20 server-surely-due cards → not cleared + flag; "set due date" on a due card → not cleared; 1,500 due all reviewed with minutes capped at 120 → still cleared; nothing due on either side → no bonus chest, streak frozen (and a 4th frozen day in 7 breaks it); a day with 10 credited minutes but not cleared keeps the streak; a day-learning card cleared by a type 0 row counts; an over-limit new card or imported scheduled card reviewed on time does not block clearing; a filtered-deck card is judged by `odue`, and moving surely-due cards into a no-reschedule filtered deck over the allowance → not cleared; phone rows for 3 past days arriving in one late sync turn those days queue cleared and the recomputed streak extends through them (v3 fix after skeptic).
- Same-filter test: one Python function filters revlog rows for both the 30-day baseline and live posts (types 0, 1, 2; 1.5 s floor; seconds = min(time, 30 s); credited or not). A unit test on one fixture of revlog rows gets the same count AND the same seconds both ways.
- Server stores raw filtered daily numbers (`raw_daily(player_id, day, raw_reviews, raw_seconds, credited_reviews, credited_seconds, due_count, cleared)`) for every post, credited or not, next to credited events. The baseline has per-day counts and minutes.
- `visits(player_id, day)` table, upserted once per Anki day (4 am local) on `get_state`/`put_save`. `playtest_daily` view: per player per day, visited, raw minutes, raw reviews, credited minutes, queue cleared, baseline median minutes and baseline median reviews. Proven on seeded fake data: 3 fake players × 7 days; the view's D1/D2/D7 activity and raw-vs-baseline rows (minutes and counts) match a fixture file exactly; then the seed is deleted (query shows 0 seeded rows).
- Chest retune (default; Conner may veto in one line): tiers 10 / 30 / 60 / 90 credited minutes plus the queue-cleared chest; daily cap `min(120, ramp_min)` with `ramp_min = min(120, 60 + 15 × min(d, 2) + 1.5 × max(d − 2, 0))`, d = completed past review days (before today) with ≥ 10 credited minutes; today's study never raises today's ramp (60 on day 1 → 75 → 90 on day 3, 120 on day 23 after 22 review days). Test: sim player with 90+ credited minutes a day gets the top tier on day 3 and every day after, and a 120-minute player reaches the 120 cap on day 23 (after 22 review days), not before. ANTICHEAT.md updated to match (done in v3).
- Study panel shows "counted X of Y minutes", whether the queue is cleared (or how many due cards remain), and the reason for any gap (page test).
- Periodic re-fetch: every 60 s while not in a battle. Chrome: with the game open, a scripted post appears as Knowledge within 90 s with no reload.
- Packaging: a script builds `stonehaven.ankiaddon`, served from the private link (no AnkiWeb listing without Conner's go).
- Real Anki (Conner, once): installs desktop Anki on this Mac (new app, ask first) and the add-on; pairs using a code shown on a phone-sized game window; does 1 real review. Evidence: screenshot + SQL row in raw_daily and events, Knowledge up on the deployed link. If Conner has AnkiMobile/AnkiDroid: 1 phone review counts after a desktop sync. Windows install: checked only if Conner or a tester has a Windows PC; otherwise listed as untested in the guide.

**Step 4.5: look + layout pass** (owner direction 2026-11-30; target image village/reference/chosen-look.png, Gemini concept C1)
- Landscape on phones (iPhone Safari + desktop Chrome); HUD only on the edges: top-left level + name + trophies, top-centre builders + shield, top-right four resource bars with icons (Gold, Grain, Crowns, Knowledge), left round buttons, bottom-left Attack, bottom-right Shop; nothing overlaps at 844×390 and 1440×812 (page test + screenshots).
- The village is a floating square island with dirt sides over a sky, filling most of the screen; edges dressed with trees, rocks and a river; warm light and soft shadows; camera closer than today.
- Side-by-side screenshot vs the target goes to a fresh reviewer (art match notes) and then to Conner for a thumbs-up on his phone.
- Never stuck: a new village starts with a Mint and a Farm; the Keep trickles a little Gold and Grain forever; the first Mint/Farm is free if you own none; test `never_stuck` tries every spend order of the starting resources and passes only if a troop can be trained within 10 minutes of play. Any save-number change follows SAVE_CONTRACT.
- Walls move from stretch (step 10) to planned.

**Step 5: move buildings**
- Owner feedback 2026-11-30 (iPhone): camera pan feels smooth, but placing/moving a building is choppy and tap-only. Done means: press-and-drag a building (or a new one from the shop) with a finger, it follows the finger smoothly with a green/red footprint, release to drop; same in Chrome with the mouse. Checked on Conner's iPhone.
- OWNER FLOW 2026-12-01 (replaces free press-and-drag): tap building → Move + Upgrade buttons; Move → building lifts at once, green/red footprint; drag it; ✓ places (disabled on red), ✗ returns it; lifting the finger never drops it; Shop buildings arrive lifted with ✓ (buy+place) / ✗ (no charge); dragging an unselected building pans.
- Tests: move to a free tile succeeds; to a blocked tile is refused; save round trip keeps the new x/z; a building mid-upgrade keeps its timer after a move.
- Chrome screenshots before/after a move, and after reload.

**Step 5.2: smooth + fits the phone**
- Done means: Mac Chrome full-size ≥ 55 fps median while dragging (rAF timing, before 13–28 fps); engine per-frame triangles and objects at least halved; 0 coplanar overlaps in every glb (scan script); HUD fully visible at 390×844, 844×390 and Conner's iPhone; Conner says it feels smooth on his iPhone.

**Step 5.3: Clash screens**
- Done means: each item in the step-5.3 row works in Chrome at 844×390 and 1440×812 (screenshots), page tests for shop tab switch, upgrade confirm/cancel refund, construction timer shown; no HUD button that does nothing; Conner's thumbs-up.

**Step 6: async PvP**
- Migrations: `raids` table, `players.trophies`, SECURITY DEFINER RPCs `list_opponents` (≤ 10 near level, excludes self, shielded, abandoned starter accounts and non-roster accounts once the roster exists) and `top10`; raid loot computed on the server from the save head (10% of storage, capped).
- Rust test: data/src/lib.rs passes `raid` events (today it drops everything but `review`); applying the same raid id twice changes loot once.
- SQL as user B: can read only display name + layout of opponents through the RPC, never A's save text, events, pairing or raids; loot changes only via the raid RPC.
- Test `small_pool_has_targets`: 10 players all shielded, each still has ≥ 3 targets with loot (camps count).
- Chrome, two profiles: A raids B; B sees "you were raided", a 12/14/16 h shield (by destruction %, Clash classic per MULTIPLAYER-SPEC) and the loot loss once, within 90 s without reload; revenge works; defense log lists the raid; top-10 shows both trophies.

**Step 7: trebuchet**
- Test: one shot damages ≥ 2 troops inside its splash radius and none outside; `seven_day_sim` still passes. Chrome screenshot.

**Step 8: art pass**
- Tool: glTF-Transform via node (present). Blender only if Conner installs it (owner item, ask once); icons are rendered in-engine otherwise.
- Tests: every kind × level 1–8 resolves to a real model; baked bounds fit the tile footprint ±10%; ASSETS ≤ 2 MB gzip; each troop ≤ 5 clips incl. hit and death; hit/death are cosmetic (step 3's fixed-seed result unchanged); grep finds no Clash/Supercell names.
- Load time re-measured the step-2 way: ≤ 10 s.
- Fixed screenshot set (village Keep 1, village Keep 7, battle mid-fight, result screen, study panel, shop; desktop + 390×844 = 12 shots) scored by a fresh reviewer against a one-page style sheet: no shot rated "fails". Then Conner's thumbs-up on the set.
- `CREDITS.md` lists every CC0 source.

**Step 9: tutorial + phone layout**
- Page test: a fresh profile finishes the tutorial with no dev buttons in ≤ 15 taps.
- Page test at 390×844: no HUD element overlaps another or leaves the screen; tap targets ≥ 44 px.
- Conner: runs the tutorial on his iPhone and the Android phone (screenshot each).

**Step 10: walls (stretch)**
- Tests: troops path around or attack walls when blocked; `seven_day_sim` still passes. Chrome screenshot.

**Step 11: ship kit**
- Exit survey panel, opens from day 7 or a guide link. 3 questions: (1) "Did you do more Anki reviews this week because of the game? less / same / more", (2) "Would you keep playing next week? yes / maybe / no", (3) "What made you open it, or stop opening it?" (free text). Page test: answers land in `survey`.
- "Erase my data" button: deletes the player's rows in every table and the auth user. Live proof: SQL row counts for that id = 0 in all tables.
- Restore claim deletes (or marks abandoned) the claiming device's starter account. Test + SQL.
- Pre-launch wipe script: removes test, abandoned and starter accounts. Evidence: query shows only Conner's own accounts left.
- `testers` roster (player_id, label T01–T10); restore claims update it; `playtest_daily` counts roster players only.
- Tester guide: supported phones/browsers (from step 2), add-on install with screenshots, pairing from a phone, phone reviews count after desktop sync, how to erase. Invite text and screener for Conner (below).
- Verifier on the live link runs GOAL-LOOP.md finish line 3.

## Conner's jobs (owner-only)
- Before or during step 2: open the spike on iPhone + Android (5 min). Decide if the iPhone fails.
- Step 4: OK to install desktop Anki on this Mac, then install the add-on and do 1 real review. Optional: 1 phone Anki review.
- Step 8: OK on Blender (or skip it); thumbs-up on the screenshot set.
- Recruiting (during steps 9–11): send the invite to 10 testers. Screener (written by the agent in step 11): desktop Anki that syncs daily; a phone that passed step 2 (or a laptop); about 20+ minutes of Anki a day for 30 days so a baseline exists (v3: minutes + queue cleared, owner decision 2026-11-28); exam dates in the test week. Set up a group chat for a daily nudge.
- Final go before the link is shared.

## Phase P: run the playtest (after Conner's go)
- Day 0: wipe script run, roster filled, each tester paired (raw baseline present) or listed as unpaired.
- Daily (agent): query `playtest_daily` and `bug_reports`; send Conner a plain-English report (who visited, raw and credited minutes vs baseline, raw reviews for context, queue-cleared days, new bugs) (v3: minutes + queue cleared, owner decision 2026-11-28); take a `pg_dump` backup to the private scratch area (free-plan backups unverified).
- Hotfix rule: redeploying the live link is a production deploy, so ask Conner (or use a standing OK he gives for bug fixes). Any rules/number change follows the SAVE_CONTRACT rule and passes `old_saves_decode` before redeploy.
- Day 2: check-in with Conner: anyone not returning, anything broken, decide early.
- Day 7: survey prompt. Day 8: final readout.
- Success lines (exact): active on day 7 = a `visits` row on the tester's 7th Anki day, target ≥ 5 of 10; study = raw filtered daily minutes (types 0/1/2, ≥ 1.5 s, each review capped at 30 s) vs the same filter's 30-day baseline median minutes, target median at or above baseline; credited minutes, raw review counts and queue-cleared days reported alongside (v3: minutes + queue cleared, owner decision 2026-11-28). Unpaired testers reported separately, not as zero. n = 10 with no control group: a directional signal, said so in the readout.

## Cut, limits, risks
- Cut for the test: leagues and trophy matchmaking, obstacles, streak-earned 3rd builder, visual replays, clans, spells.
- Accepted limits: chunky faceted low-poly style; the Lancer may become a foot Knight; no push notifications on web; a numbers change needs a redeploy (Exact tables are baked), so "tuning without a release" means a quick redeploy under the hotfix rule.
- Risks and their checks: empty raid list (`small_pool_has_targets`); week-1 balance (`seven_day_sim` bars); Anki friction (real-Anki check + guide); iPhone WebGPU (step 2 phone check, Conner's call if it fails); lost progress (save safety tests).

## Round 3 amendments (product reviewer SHIP)
- Visits and raw minutes/counts use the player's Anki day: the game sends its UTC offset with get_state/put_save (or a `p_tz` arg); a review counts on the day it was done (revlog timestamp), not the day it arrived.
- Baseline medians (minutes and counts) use all 30 days, including zero-study days (v3: minutes + queue cleared, owner decision 2026-11-28).
- Phone fps bar: if a mid-range Android is under 20 fps, first retry at the engine's lower quality setting before calling it a fail (the engine's starter runs ~16 fps on a Pixel 5). If no on-screen fps counter exists, step 2 adds one behind dev mode.
- Daily database backup needs the database password: a Conner item (or rely on the free plan's backups if confirmed).

## Round 3 amendments (technical reviewer SHIP)
- Phone smoothness: the game itself shows an fps number in dev mode (release builds strip engine overlays); otherwise judge by eye.
- Playtest backup: a daily JSON export via SQL (pg_dump isn't installed), unless Conner provides the database password.
- Step 6 test: a defender's loot loss floors at 0 when they already spent the gold.
- Step 6: opponents see only the base layout, so the server extracts the buildings section from the save (extra work, counted in step 6).

Status: both reviewers SHIP after 3 rounds (2026-11-28). Awaiting Conner's approval to start the loop.

## Later decision (after the playtest): free vs premium study limits
Conner's idea (2026-11-28): free tier limits how much study speeds you up, premium is unlimited; generous early so players get invested. Agent's view: don't paywall study credit (contradicts "study is a boost, never a gate; Knowledge never sold"); instead taper for everyone (e.g. full credit to 60 min, half after) and sell things around studying (3rd builder, cosmetics, study pass premium track, extra training slot, stats report). The playtest has no purchases; the daily report shows how often testers hit 60 / 90 / 120 credited minutes so the limit can be set from data.
Update (Conner, 2026-11-28): leading option = free players can study without limit; streaks, chests, queue-cleared and stats always count; only the daily KNOWLEDGE credit has a ceiling (generous, e.g. 60 credited min, set above most testers' playtest usage); premium raises it to the anti-cheat maximum (120 min), not "unlimited". Playtest: everyone at 120; the daily report shows each tester's share of days over 60 / 90 min to set the free cap.
Update (Conner, 2026-12-01): Knowledge should feel generous early, still help late, and later leave players wishing for a bit more each day. PRO = no daily Knowledge ceiling (still real-study rules: per-card cap, floor, spacing, ledger checks). Free = a daily ceiling set from playtest data. Agent's flagged concern (one line, owner decides): the 120-min cap is also anti-cheat; with none, an idle/auto-answer bot can farm all day, so keep the per-card rules + flags and consider a very high safety ceiling no real person hits (e.g. 8 h). Curve mechanism: Knowledge buys at a fixed Crown rate while Clash costs grow ~100x from Keep 2 to Keep 8, so the same daily Knowledge feels huge early and modest late with no extra rule.
Proposal (agent, 2026-12-01, pending owner OK): Knowledge stays 1 per studied minute (honest 'minutes' number); what it buys scales with Keep: 1 Knowledge = 1 + 0.25 × (Keep − 1) Crowns of value (Keep 1 = 1, Keep 4 = 1.75, Keep 8 = 2.75). Target bar for seven_day_sim: an hour of study ≈ a full early upgrade at Keep 1–3 and ≈ 20–30% of a typical upgrade at Keep 8; tune the 0.25 from the sim. Rate read at spend time.
OWNER (2026-12-01) replaces the proposal above: the DAILY Knowledge you can earn rises with each Keep level. Build it as: counted study minutes keep the same daily ceiling (free cap from playtest; anti-cheat rules unchanged), Knowledge per counted minute rises with Keep (default 1 + 0.25 × (Keep − 1): Keep 1 = 60/h, Keep 8 = 165/h), so the daily max rises with Keep; Knowledge spends at a flat 1 Crown. Keep upgrade window shows 'Knowledge per day: A → B'. Tune the step with seven_day_sim bars above.
Rate note (2026-12-01, owner: '60/hr seems really quick'): agent recommends setting the rate by a target, not a guess: 1 hour of study ≈ skipping 2–3 hours of waiting at every Keep (≈ 30–40 Crowns/h early on the Clash curve), i.e. start near 0.5 Knowledge/min at Keep 1, rising with Keep; storage caps + Keep gates bound the early game anyway. seven_day_sim gets this bar; the playtest confirms. Pending owner OK.
Owner (2026-12-01): testers will study HOURS a day; a 60-min free ceiling at 1/min is too quick and too short. Agent proposal (pending OK): count up to ~3 h/day on free (raise the anti-cheat 120-min cap; per-card rules stay), lower rate with taper: Keep 1 = 0.5 Knowledge/min for the first hour, 0.25/min for hours 2–3 (≈60/day for 3 h), × Keep multiplier (1 + 0.25×(Keep−1)); Pro: taper rate continues past 3 h (safety ceiling ~8 h). Daily target: a full study day ≈ skips a few hours of waiting. Playtest measures real minutes to tune.
Owner (2026-12-01): start like Clash. New village = Keep 1, 1 Mason's Lodge, 1 Mint (already producing), obstacles (ruined Clan Castle later/never), 750 gold, 250 Crowns, 3-day shield (with PvP). The 2nd Lodge is free in the Build list. Tutorial (step 9) follows Clash's order, mostly the same with our names: place a Ballista (the first defense), place the free 2nd Lodge, build a Farm, Granary, Treasury, Barracks; "Finish now" for 1 Crown once; a tutorial raid paying 500 gold + 500 grain; then the single-player map. Mostly the same, our own words and art.
Owner (2026-12-01): trained troops visibly idle/walk around the Muster Ground (like Clash's army camp) so you see the army is full; troop design needs work (doesn't love current soldiers) → art step 8 troop models first priority (Gemini concepts → owner picks).
Owner (2026-12-01): the in-game buildings "look nothing like" the Build-list pictures, and he likes the pictures more. Art step 8 rule: the painted icons in village/assets/icons/b-*.png (with reference/chosen-look.png) ARE the target; each 3D model is rebuilt to match its icon (shape, roof colour, materials, proportions), checked side by side (icon vs in-game render, same angle) by a fresh reviewer and the owner. Proposed order: after 5.6, do art step 8 for buildings first (they're on screen all the time), then troops (owner picks concepts).
Owner (2026-12-01), art step 8: 8 looks per building, each level a visible step in a story (e.g. Mint: pile of coins → wishing well → … → a gold works). Method: Gemini makes ONE sheet per building with all 8 levels side by side in the painted icon style (one image keeps style consistent), 2–3 sheet options per building; owner picks; the chosen sheet becomes the target for 8 icons + 8 models (shared parts so the download stays small); side-by-side check per level. Start with the buildings seen most (Keep, Mint, Farm, Lodge, Barracks, Ballista).
ORDER (owner, 2026-12-01): finish 5.6 chunk A → 5.6 chunk B (obstacles + parchment single-player map) → step 6 multiplayer (classic PvP) → art step 8 (icons as target, 8-level story sheets, troops).
Owner (2026-12-01): single-player camp loot pays ONCE like Clash (replaces the daily-refill done-check; owner told). Partial loot as damage + unlock by winning (Keep is a recommendation) = Clash per 'match exactly'.

### Owner decision 2026-12-01 (late): copy Clash's building counts per Keep — ORDER
Source of counts: village/CAMPAIGN-HARDER.md (Clash TH1–8 tables vs ours). Order agreed:
1. NOW: map polish (full screen, road, forts) + hurry troop training with Crowns/Knowledge + real Bowman arrows + harder camps (walls from camp 2, traps from 4, something new every 2–3 camps; walls kept beatable without a wall breaker).
2. KEEP 2–5 PACK (before multiplayer): Goblin-style looter troop (Keep 2), Wall Breaker (Keep 3), first flying troop + Air Defense (Keep 4), Mage Tower + Wizard troop (Keep 5), Spell Factory + Lightning (Keep 5), air bombs (Keep 5). Troops unlock per Barracks level like Clash. Then raise camp walls to the full plan.
3. Step 6 MULTIPLAYER.
4. KEEP 6–8 PACK with the art step: Hidden Spire (Tesla), Powder Tower (Bomb Tower), Air Sweeper, Healer, Dragon, Skeleton trap, seeking air mine, 3rd resource + its barracks.
5. LATER: heroes (Hero Hall), Clan Castle (needs clans), squads/Blacksmith.

### Owner decision 2026-12-02 ~01:00 (overnight run)
- OVERNIGHT DEPLOYS AUTHORIZED for the night of 12-01→12-02: deploy to stonehaven-spike after BOTH skeptic SHIP and verifier PASS on that build (still never share the link; never to testers; production DB schema still asks).
- Mac stays awake (owner handles it).
- Gemini OK for the new Keep 2–5 pack pieces (design sheet in Gemini → Blender model, painted target style). Big re-art of existing buildings/troops stays in the art step (owner unsure; recommendation given: hold, do new pieces in the target style).
- Overnight order: finish 5.6c (+ troop models, collect bubble) → owner checks live → Keep 2–5 pack piece by piece (Goblin looter K2, Wall Breaker K3, flyer + Air Defense K4 → real AD in camps 14+, Mage Tower + Wizard K5 → real towers in camps, Spell Factory + Lightning + air bombs K5) → multiplayer if time.

### Owner decision 2026-12-02 ~07:05: standing deploy permission
"deploy permission is always ok": deploy to the private test link (stonehaven-spike) whenever a build has skeptic SHIP + verifier PASS — no need to ask, any time of day. Still never share the link; once testers have the link, confirm with the owner before the first redeploy during the playtest (GOAL-LOOP rule) unless he says this covers it. Production DB schema/DDL still asks.

### Owner decision 2026-12-02 ~09:40: classic training and brewing stay
"lets keep it for now": troops and spells keep the classic way (Grain cost + training/brewing time, with Finish-now), not current Clash's free/instant. Revisit later only if the owner raises it.

### Owner decisions 2026-12-02 ~16:30: multiplayer D1–D9
D1 apply 010: YES (applied). D2 practice copies when < 3 real targets: YES. D3 never match players active in last 3 min: YES. D4 3-day shield for existing players at PvP launch: YES. D5 fitted trophy curve: YES. D6 PvP deploys under standing permission: YES. D7 loot cap + clawback kept as backup behind the server replay: YES ("fine with it"). D8 deploy the raid-check edge function to prod: YES. D9 test accounts: KEEP them (don't delete). Owner idea: "we prob need to create a whole bunch of fake multiplayer accounts" → a pool of bot villages across Keep 1–8 so raiding always has targets (pull spec S6 small-pool forward, right after S1b).
Owner 2026-12-02: bot villages get NO tag (look like real players). Harder camps: "as long as troop and defence health, damage and amount match Clash we're good" → defence stats verified equal to the wiki (Cannon, Archer Tower, Mortar, Air Defense, Wizard Tower: HP, damage, cost, time, Keep levels; counts per Keep match). Fix = fill each camp to the full Clash defence/trap/wall count and levels for its Keep, no hand-tuned nerfs.
Owner 2026-12-02 (final): single-player camps match Clash's single-player campaign maps EXACTLY in building types, counts and levels (from the wiki); our own varied but hard layouts; no Clash names/art.
Owner 2026-12-02: campaign maps may exceed the Keep's caps (levels/counts above what that TH allows) — copy them exactly anyway; camp tests must NOT assert Keep caps, only equality to the campaign table.
Owner 2026-12-02 ~18:00: email login YES (Stonehaven ID: optional email 6-digit code via Supabase Auth, instant start kept, restore code kept), email via Resend (owner creates the account), "protect your village" nudge at Keep 3. Design sheets 15–22 APPROVED as-is → art step (Blender models). Names kept: Cutpurse, Sapper, Balloonist, Skyguard, Mage Tower, Chapel, Thunderbolt, Sky Keg. Lightning damages walls (as in Clash; verify value vs wiki). Brother may get the link; standing deploy OK covers him; mark his account keep before any wipe.
Queue: S1b → bots → email login (after S1b, both touch cloud.rs) ; camps → lightning-walls (both touch battle) ; art step now (art only).
Owner 2026-12-02: every upgradable building AND walls get a distinct look per level, following Clash's pattern (material progression + added parts + milestone silhouettes), our own designs. Art writer phase 2; LEVEL-LOOKS.md.
Owner 2026-12-02: bots = 120 (≈15/Keep 1–8, extra at 2–5), 5 player types (maxed/rushed/half-done/wall-lazy/farmer), 6 layout styles mirrored/rotated/shuffled with a no-duplicate-layout test, varied loot/trophies/fantasy names, no tag, loot refills, shield after raid, never attack. Slow upgrades YES (my rec, owner deferred): one small upgrade every few days within their Keep; ~1 bot/week promotes to next Keep and a fresh low bot replaces it so the per-Keep spread stays even. Junk test accounts cleared before testers (keep Conner + Alec); tests must stop creating prod accounts.

## Owner decision 2026-12-02 18:30: study limits and Anki linking (THE design)
- Free: 90 counted study minutes a day, from day one, no ramp. Pro: 180. 1 counted minute = 1 Knowledge (free max 90/day, Pro 180).
- Chests at 10, 30, 60, 90 minutes (last chest = the free limit).
- On first link, reviews from earlier that same Anki day count (under the day's limit); older days stay refused.
- Easier linking: Anki pops a "Link Stonehaven" window on start until linked, showing a QR code; scanning it with the phone opens the game and links (one-time, short-lived). Typed code stays as a fallback.
- Removed the test_secret row from production anki_config (owner OK). Tests must never need it on production.

## Owner decision 2026-12-02 19:00: cards → Lore chests + uncapped XP (proposal numbers pending final OK)
- Material name: Lore. Lore comes ONLY from daily card tier chests: Bronze 100, Silver 300, Gold 600 (free tops out here), Diamond 1,000, one more tier at 1,200 (Pro only). So effective Lore cap = 600 cards free / 1,200 Pro.
- XP: 1 card = 1 XP, uncapped; levels the player (badge, leaderboard, small level-up rewards). Leaderboard/league uncapped.
- Hero (levelled with Lore, no builder timer): unlock at Keep 4 (Clash's is TH7; ours tops at Keep 8, so earlier keeps cards meaningful). Owner left the unlock to Claude.
- Proposed XP curve: level L→L+1 costs 50×L cards (cumulative 25·L·(L−1)).
- Alec baseline (30 d): avg 900 cards/day, median 926, max 2,478; 300+ on 26 d, 600+ on 22, 1,000+ on 13.
- Order: current study build (90/180, link day, QR) → hero + Lore chests + XP → league/leaderboard after bots.
- Owner 2026-12-02: add a Stonehaven panel on Anki's home screen (village picture, minutes/Knowledge, cards, next chest, level/XP) — only if it loads reliably; plan in village/ANKI-PANEL-PLAN.md, pressure-tested before building. Owner approved the Lore chest amounts and XP curve as proposed.

## Owner feedback 2026-12-02 20:40: per-level art rejected ("officially horrible")
- Colour-swaps per level are not enough: Clash buildings change visibly in SHAPE and PARTS per level.
- Start simpler at level 1 and add complexity level by level, mirroring how much Clash adds per level (study Clash's progression; our own designs, never copied art).
- The approved painted shop icons (Mint, Farm, Treasury, Granary, Mason's Lodge, Barracks, Muster Ground, Ballista, Watchtower) are the look he likes; in-game models should match that style.
- claude/art-levels is ON HOLD (do not merge/deploy).
- Owner 2026-12-02 20:55: the painted SHOP ICONS are the target look ("what I thought we were building towards"). Do NOT go live with art (art phase 1 + art-levels held). Take per-level design to Gemini: art step 8 method (one Gemini sheet per building, all levels side by side in the shop-icon style, 2–3 options, owner picks), now guided by village/LEVEL-PROGRESSION-RESEARCH.md. Start: Ballista, Mint, Keep.
- Owner 2026-12-02 22:40: current sheets feel random. Ballista B and Mint A are the better directions; neither Keep option liked. Plan: written level stories first (village/LEVEL-STORIES.md), owner approves, then Gemini chained one-level-at-a-time edits. Open Qs: Keep hall→castle vs tower→castle; what he likes most in the shop icons.
- Owner 2026-12-02 23:05: doesn't want to read stories; I pick good stories, generate, show artifact. Wave 1 Gemini chained art running (Keep, Ballista, Mint, Farm, Treasury, Barracks) → village/artifacts/level-art/<b>/L<n>.png; then waves 2–3 (rest + troops), gallery artifact.
- Owner 2026-12-03 00:05: heroes approved. Roster: Dragon Knight (Keep 4; melee; baby dragon grows with level; ability Dragonfire), Plague Doctor (Keep 6, healer), Huntress or Archmage (Keep 8, ranged), Stone Gargoyle (later, flyer). Each levelled with Lore, own ability. Art via Gemini chained per level (dragon grows hatchling→mount).
- Owner 2026-12-03 00:15: wants the real base inside Anki 'if at all possible'. Panel builder told: game-styled panel + 'Open my village' button (live game in its own Anki window) + feasibility test of the live game in Anki's QtWebEngine per version and an iframe-in-deck-screen behind an OFF flag.
- Owner 2026-12-03 00:20: panel fallback content OK'd: level/XP, minutes of 90 + chest ticks, cards → next tier, wallet (gold/grain/crowns/Knowledge/Lore), builder-free nudge, friends/clan weekly rank (after league/clans), Open my village button. Needs: friends/clans feature on roadmap (after bots + league).
- OWNER 2026-12-03 00:50: PRE-APPROVED turning PvP on for everyone (PVP_LIVE=true deploy) once bots + D2–D7 (no-snipe 3 min, 3-day launch shield, trophy curve, server replay + loot cap/clawback) are built AND skeptic SHIP + verifier PASS on that exact build. Tell owner when flipped.
