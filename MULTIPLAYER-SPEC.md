# MULTIPLAYER-SPEC: ROADMAP step 6, classic async PvP (v1, 2026-12-02)

Planning only. Nothing here is built, migrated or deployed. Branch work, never main. Production DB DDL waits for Conner's OK (see "Owner OK").
Rules follow the owner decision of 2026-12-01 (ROADMAP line 22): **classic Clash PvP** — 12/14/16 h shields by destruction, trophies every raid, 20% storage loot at Keep 1–6 with Clash's caps. This replaces the row's older "10% loot, 8 h shield"; the step-6 done-check text ("an 8 h shield") is updated to match the owner's rule, not weakened.
Rules source: village/CLASH-NUMBERS-COMBAT.md sections 9–11 (Clash wiki revisions cited there). Screens: village/CLASH-REFERENCE.md sections 6–7.

## Goal
Tester A taps Attack → Find a Match, scouts a real tester's village, raids it with the existing battle sim, and keeps loot the **server** worked out; B loses that loot exactly once, gets a shield, sees it in a defense log, can take revenge; both see trophies and a top-10. No tester can read another's save, take loot twice, or mint more than Clash's per-raid caps.

## 1. Clash's rules to Keep 8, in our names
Names: Town Hall = Keep, Gold = Gold, Elixir = Grain, Gems = Crowns, Gold Storage = Treasury, Elixir Storage = Granary, Gold Mine = Mint, Elixir Collector = Farm, Army Camp = Muster Ground. No Dark Elixir (no 3rd resource until the Keep 6–8 pack; its 6% / 75% rules wait for it).

**1.1 Loot available from storages** (CLASH-NUMBERS-COMBAT 9.1; wiki Template:Loot_Availability rev 2025-11-24). Per storage (the Keep counts as one): min(A, B) where A = held × Keep % (floor) and B = that storage's share of the total × cap (rounded as in 9.1).

| Defender Keep | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| % of stored Gold / Grain | 20 | 20 | 20 | 20 | 20 | 20 | 18 | 16 |
| Cap per resource | 500 | 1,700 | 20,000 | 100,000 | 200,000 | 200,000 | 360,000 | 480,000 |

Stored Gold/Grain is split evenly over the Treasuries/Granaries and the Keep; the Keep's share pays only when the Keep is destroyed; storages pay bit by bit as they take damage (what `battle.rs` already does per target).
**1.2 Mints and Farms**: 50% of what they hold, no cap beyond their own capacity (9.2). No Clan Castle Treasury (no clans).
**1.3 Keep difference multiplier** on 1.1 + 1.2 (9.3): defender 4+ higher 200%, 3 higher 175%, 2 higher 150%, 1 higher 120%, same 100%, 1 lower 80%, 2 lower 50%, 3 lower 25%, 4+ lower 5%.
**1.4 Search / Next cost** in Gold, per attacker Keep (9.4; wiki Multiplayer_Battles rev 2026-09-01): 5, 10, 50, 100, 150, 250, 350, 550. Paid on Find a Match and every Next.
**1.5 Matchmaking** (section 10 [classic]; wiki Trophies rev 2026-05-02): by trophies (within ~600), Keep as close as possible. Never: yourself, a shielded village, someone online or already being attacked.
**1.6 Trophies** (section 10 [classic], with the Mar 2025 star split the wiki documents). Gap d = defender − attacker trophies, clamped to ±600.
- Win offer W = clamp(22 + round(21·d/600), 1, 44); lose offer L = clamp(7 − round(6·d/600), 1, 14). (Fits the two points the wiki gives: equal = 22/7, defender 600 higher = 43/1; caps are the post-Mar 2025 44 offered / 14 gained on a defence, CLASH-NUMBERS-COMBAT section 10.)
- Attacker gains: 1 star = 1 (2 if W ≥ 30), 2 stars = round(W/3), 3 stars = W. The defender loses the same. 0 stars: attacker loses L, defender gains L. Never below 0. Start at 0. No leagues (cut in ROADMAP).
**1.7 Shields** (section 11 [classic]; wiki Shield rev 2026-03-29, retired section): defender gets a shield when destruction ≥ 30%: 30–59% = 12 h, 60–89% = 14 h, 90–100% = 16 h. New village: 3 days (owner 2026-12-01). Finding a match while shielded asks to confirm and ends the shield (classic "attacking cuts it" [K]). Single-player camps never touch shields. Guard (15 min after a shield ends) = later slice, optional.
**1.8 Revenge** (section 11; CLASH-REFERENCE 7): from the defense log, 12 h window from the end of the attack, against the attacker's current base; normal loot/trophy rules; not allowed on a revenge raid; blocked while the target is shielded, online or under attack (classic), button shows when it reopens. Clash's [now] "top-up to what you lost" is not used (classic).
**1.9 Battle**: unchanged `battle.rs` (30 s scouting, 3:00 clock from the first drop, stars at 50% / Keep / 100%). Star Bonus and league bonus: cut for the playtest.

## 2. Server design (Supabase lqcecndhhmbifrxbexne, migration `010_pvp.sql`)
Live schema read 2026-12-02 (list_tables/list_migrations): 9 migrations (init … visits_playtest); `players` has 1,173 rows but `saves` only 151 (most are starter accounts that never saved: matchmaking must skip them); `players.shield_until` exists, unused; `events(kind, n ≥ 0, applied)` is the client-applied ledger, already idempotent on the client through `Town.study.last_event` (cloud.rs:486).

**2.1 Tables** (RLS on, **no select policies** on the new ones: read only through RPCs)
- `players` + `trophies int not null default 0 check (trophies >= 0)`, `last_seen timestamptz` (set by get_state/put_save), `keep int` (from the base), `shield_until` now used, `pvp_on boolean default true` (roster/test flag).
- `bases(player_id pk, save_version, keep, plan jsonb, gold, grain, updated_at)`: the defender-facing snapshot. Written only inside `put_save` (new optional `p_base` arg) in the same transaction as the save, so it always matches a save version.
- `raids(id uuid pk default gen_random_uuid(), attacker, defender, revenge_of uuid null, status text check in ('scouting','fighting','done','void'), plan jsonb, offer_win, offer_lose, att_keep, def_keep, stars, percent, gold, grain, trophies_att, trophies_def, shield_h, drops jsonb, sprung int[], flags text[], lease_until, started_at, ended_at)`; index (defender, ended_at), (attacker, ended_at). **Locks**: unique partial index `raids_one_open_defender on raids(defender) where status in ('scouting','fighting')` and the same on `attacker` (one open raid each side).
- `events` gains `raid_id uuid null` and four kinds: `loot_gold`, `loot_grain` (attacker +n), `lost_gold`, `lost_grain` (defender −n, floored at 0 on apply), plus `trap` (n = trap building id, defender's `sprung` list). n stays ≥ 0; the kind carries the sign.

**2.2 The base snapshot (`p_snapshot`)** (named so because the live `put_save` already has an int `p_base` = the save version it builds on, 009_visits_playtest.sql:64): made by the same Rust code that makes the save (`plans_from_town`, extended), at the same moment, as compact JSON `{v:1, keep, plan:[[kind,level,x,z,gold,grain],…], walls, traps, levels}`. Choice: a sidecar from the client instead of parsing the save in SQL (the ROADMAP tech note's "server extracts the buildings section"). Why: the save format is Rust-owned and on SAVE_CONTRACT 17; a SQL parser would break on every bump. The sidecar has its own `v`. Server checks on put_save: keep 1–8, ≤ Clash's building counts per Keep, gold/grain ≤ the Keep's storage cap, coordinates on the 44 grid; a bad base is refused (save still accepted, player simply not matchable).

**2.3 RPCs** (all `security definer`, `set search_path = ''`, `auth.uid()` required, revoked from public/anon, granted to authenticated)
- `find_match(p_skip uuid[])` → one opponent: raid id, display name, keep, trophies, plan with **per-target loot already computed by the server** (1.1–1.3, minus any unapplied `lost_*` events so stale snapshots can't be robbed twice), offer W/L. Picks: has a base, `pvp_on`, not me, not shielded, `last_seen` older than 3 min, no open raid on them, seen in the last 7 days, not `moved_at`; then nearest trophies (±600), then nearest Keep; random among the best 5. Excludes any defender I raided in the last 12 h (anti-feeding; revenge exempt). Candidate pick reads `players … for update skip locked`, then inserts the `raids` row status `scouting`; a unique-index conflict (another attacker won the race) moves to the next candidate. Scouting lease 90 s (30 s scout + 60 s network slack). Ends my shield. Records the Next cost (client deducts the Gold; see 2.5).
- `begin_raid(p_raid)` at the first drop: status `fighting`, lease = server now + 3:00 clock + 90 s slack (the client clock can drift; a finish after the lease is refused because settle_expired already scored it). From here a quit or crash counts (Clash).
- `finish_raid(p_raid, p_result jsonb)`: p_result = stars, percent, destroyed target indexes, loot per target, drop log `[[tick, troop|spell, x, z],…]`, sprung traps. **Idempotent**: only `attacker = me and status in ('scouting','fighting')` changes anything; a repeat returns the stored result. Server validates (section 3), computes loot (≤ per-target allotment, Keep share only if Keep destroyed), trophies (1.6), shield (1.7), writes the row, updates both `players.trophies`, sets defender `shield_until = greatest(existing, now()+h)`, inserts the five event kinds, all tagged with `raid_id`. Before inserting it takes `pg_advisory_xact_lock(hashtext(player_id))` for each player (the existing Anki event writer in 007 gets the same lock), so a player's event ids commit in id order. One transaction, `for update` on the raid and both player rows (fixed id order to avoid deadlock).
- `settle_expired()` (called at the start of find_match and get_state; no cron needed): `scouting` past lease → `void`; `fighting` past lease → 0 stars, 0 loot, attacker loses L, defender gains L.
- `my_log()` → last 20 raids where I'm attacker or defender: opponent name + keep, time, stars, %, loot, trophies, revenge open/until. Never the plan or the other's events.
- `revenge(p_raid)` → like find_match but for that raid's attacker, 12 h window, not on a revenge row, blocked with a reason when shielded/online/busy.
- `top10()` → display_name, keep, trophies (pvp_on players only), ties by earliest.
- `get_state` additionally returns trophies, shield_until, unseen defense count; `put_save` takes a new optional `p_snapshot jsonb default null` (the existing int `p_base` is untouched).

**2.4 What user B can and can't read of A** (RLS + RPC shape): B gets A's display name, Keep, trophies and base plan (kinds, levels, positions, loot allotments, walls, traps' positions because the sim needs them; the HUD hides traps as Clash does) only for a raid B holds, plus name/keep/trophies in top10 and logs. B can never read A's save text, events, Anki tables, pairing, restore codes, other people's raids, `bases` directly, or write anything of A's: loot moves only through `finish_raid`.

**2.5 What stays client-trusted (and why it's OK)**: the whole village economy is client-side today (put_save accepts any save). So PvP anti-cheat aims at: a cheater can't hurt another player beyond Clash's rules, can't mint more than the per-raid caps, and can't apply loot twice. The Next cost and troop spending are deducted by the client; skipping them only hurts the cheater's honesty, never another player.

## 3. Anti-cheat: validating a client-reported raid
**Can the sim be replayed on the server?** `battle.rs` is pure whole-number maths with no randomness ("the same drops always give the same fight"); its inputs are the plan (server-stored in `raids.plan`), the attacker's troop/spell levels (from the attacker's base sidecar, clamped to the Keep's maxima) and the drop log. So yes in principle. Two blockers to check first: it `use exact_game::*` (derives) so a wasm build may pull the engine in, and Supabase edge functions have a ~2 s CPU limit per request (free plan) for up to 5,400 ticks with pathing. Decision:
- **Thin slice (always)**: server-side plausibility + server-computed loot. Checks: raid is mine, in lease, status open; every tick ≤ 30 s + 180 s at 30 Hz; drops' housing ≤ my Muster Ground capacity at my Keep and troop kinds unlocked at my Keep; destroyed indexes exist in the plan; percent = destroyed scoring buildings / scoring buildings (recomputed, client value ignored); stars recomputed from percent + Keep destroyed; loot per target ≤ allotment and a destroyed target may claim its full allotment, a standing one ≤ allotment × (1 − 1/plan count) (bit-by-bit); totals ≤ 1.1–1.3 caps. Anything failing → clamped and a flag in `raids.flags`.
- **Plainly: until S5 lands (and for good if S5 falls back to the audit), loot follows the client's reported destroyed list.** A modified client can claim buildings it never hit, up to the caps. Damage limits: (a) the claimed destroyed set must be affordable: sum of their HP ≤ the dropped army's total DPS × ticks fought (from `troop_stats`, server table) and every claim needs ticks ≥ the nearest drop's walking time to it; (b) per-attacker daily PvP loot cap = 3 × the per-raid cap (1.1) of their Keep; (c) the 12 h same-pair rule. Over any limit → clamped + flagged. **Claw-back**: a service-role-only SQL function `clawback_raid(raid_id)` inserts `clawback_gold/grain` events (attacker −, floored at 0) and `refund_gold/grain` events (defender +, capped by storage) and reverses the trophy change; run by the agent only with the owner's OK per raid (D7).
- **Referee (slice S5)**: a `village/referee` crate re-runs the battle from (plan, levels, drops) and its stars/percent/loot replace the client's. Spike first (S0): build it to wasm for a Deno edge function `raid-finish`; pass = ≤ 5 MB and a 180 s worst-case replay ≤ 1 s CPU. If it passes, `finish_raid` is called through the edge function (service role), which writes the referee's result. If it fails, fallback: the same crate runs natively as a daily audit the agent runs during the playtest (`bun exact.mjs replay`, app.json commands) over yesterday's raids; mismatches are flagged in the daily report and Conner decides any claw-back (D7). With the edge referee the client never decides loot; with the audit it does until the claw-back.

## 4. Client (Rust world + Contract HUD; one writer)
- **data crate** (`data/src/lib.rs`): new asks `match`, `begin`, `finish`, `log`, `revenge`, `top10`; `EVENT_KINDS` += loot_gold, loot_grain, lost_gold, lost_grain, trap (today it drops everything else). get_state returns each event's `raid_id`, and the event line becomes `id:kind:n:day:raid` (old 4-field lines still parse). `put_save` ask carries the base sidecar.
- **fight.rs**: a PvP raid's end does **not** call `Town::record_raid` (fight.rs:433, economy.rs:1077 credits camp loot locally); it shows the server's `finish_raid` reply and credits nothing. The attacker's loot arrives only as `loot_*` events.
- **cloud.rs**: event apply (existing last_event guard, plus a per-raid guard: `Town` keeps the last 32 applied raid ids, and a raid event whose `raid_id` is already there is skipped while one that is not is applied even if its id ≤ `last_event`; so an event committed late can't be skipped by cloud.rs:486's `id <= last_event` rule) adds loot with storage caps, subtracts losses with a floor at 0, re-marks sprung traps; a pending `finish` (raid id + result) is kept in the page's persisted Cloud state (not the Town save) and retried until the server answers, so a reload never loses a raid.
- **Screens** (CLASH-REFERENCE S11–S15, our names and art, every button works or says "soon"):
  1. Attack menu: left parchment map (exists), right **Find a Match** with its Gold cost; shield warning confirm.
  2. Searching: cloud wipe (exists from 5.3).
  3. **Scout**: opponent name, Keep, trophies; available loot Gold/Grain; "Win +W / Lose −L"; 30 s countdown; **Next** (cost) and **End** (no penalty before the first drop).
  4. Raid: existing battle HUD; loot counts up; Surrender after first drop.
  5. **Result**: Victory/Defeat, stars filling, %, loot, trophies ±, troops used, Return Home.
  6. **"You were raided"** popup on load/poll: who, stars, %, loot lost, trophies, shield length; button to the log.
  7. **Battle log**: Defense / Attack tabs, rows as in 7 of CLASH-REFERENCE (no replay, no share), **Revenge** button with its time left or the reason it's blocked; badge for unseen defences on the left HUD button.
  8. HUD: trophy tile top-left (opens top-10), shield chip top-centre with time left (replaces the fixed "Shield: none").
  9. **Top-10**: rank, name, Keep, trophies; my row highlighted even if outside the 10.
- Shield, trophies and the log live on the server; the HUD reads them from get_state (60 s poll, never mid-raid).

## 5. Save safety (SAVE_CONTRACT)
One SAVE_CONTRACT bump: the per-raid guard (last 32 applied raid ids) is a new `Town` save field, so 17→18 (or the current number +1), a migration (old saves start with an empty list) and the 17 frozen string added to `old_saves_decode`. Everything else stays server-side: trophies, shields, the raid ledger; the sprung-traps list already exists (since v9); the snapshot is derived, not decoded. Checks: `old_saves_decode`, `decode_clamps_not_refuses`, `failed_load_never_uploads` stay green; new: an unreadable save never uploads a base (so it's never raidable); a save restored from a conflict doesn't re-apply a raid event.

## 6. Tests (matching ROADMAP step 6, with the owner's classic numbers)
- Rust (`logic/tests/pvp.rs`, `data` unit tests): the data crate passes the five raid event kinds; applying the same raid's events twice changes Gold/Grain once; a raid event with an id below `last_event` but an unseen `raid_id` is still applied once (late commit); the attacker of a PvP raid gains its loot exactly once (no `record_raid` credit, one `loot_*` event); a save from before the bump decodes with an empty raid-id list; a loss bigger than what's left floors at 0; loot table 1.1–1.3 for every Keep pair 1–8 (golden numbers from section 1); trophy formula at d = −600, 0, +600 for 0–3 stars; shield hours at 29/30/59/60/89/90/100%; base sidecar round-trips through `plans_from_town`; referee replay of a recorded raid equals the live result (fixed drops → same stars, %, loot).
- `small_pool_has_targets`: 10 players all shielded each still have ≥ 3 targets with loot. Camps now pay once (owner 2026-12-01), so "camps count" no longer covers it: needs owner decision D2 (practice copies) or this check fails by design.
- SQL (pgTAP-style script run as two test users): B can read only name/keep/trophies/plan of A, only via RPCs and only for B's raid; B can't select `bases`, `raids`, A's `saves`/`events`; direct insert/update on events/raids/players refused; `finish_raid` twice → one set of events; two finishes racing → one wins; **two `find_match` calls racing (two psql connections as two test users, each holding its transaction open) against a pool of one defender → exactly one raid row open, the other gets the next candidate or none**; the 12 h same-pair rule (A raids B, B's shield cleared by hand, A's next find_match never returns B; revenge still can); the daily loot cap and the affordability check clamp a forged destroyed list; `clawback_raid` reverses one raid once; expired leases settle as specified; a shielded/online/busy player is never matched; starter accounts (no base) never matched; `get_advisors` security clean.
- Chrome, two profiles (A and B, fresh accounts, release build on the private link): A finds B, scouts, raids; B (open, not raiding) sees "you were raided", a 12/14/16 h shield matching the %, and the loot loss **once** within 90 s without reload; reload keeps it; B takes revenge on A; both logs list both raids; top-10 shows both trophy counts. Screenshots at 844×390 and 1440×812, plus the raids/events rows by SQL.
- Page tests (`test web`): scout → Next charges Gold; result screen; raided popup; log tabs; revenge disabled reason; top-10.
- Reviews: skeptic on the migration + RPCs (high risk: money-like loot, auth), verifier on the two-profile flow. Clean up test accounts after (SQL count = 0).

## 7. Build order (thin slice first; each ends with tests + Chrome + commit)
- **S0 Referee spike** (0.5 d): wasm build + CPU measurement; decides edge vs nightly audit. No DB.
- **S1a Server** (0.75 d): migration 010 written (bases, raids + locks, trophies col, event kinds + raid_id, put_save p_snapshot, find_match, begin/finish, settle_expired, get_state additions, plausibility checks) and its SQL test suite incl. the races; applied only after D1.
- **S1b Client** (0.75 d): data asks, raid-id guard (SAVE_CONTRACT bump), no local credit on PvP, Find a Match → raid → result → B's loss + "you were raided". Two-profile Chrome proof.
- **S2 Rules** (0.5 d): trophies, shields (incl. 3-day starter, ending own shield), Next cost, scout countdown, online/busy locks.
- **S3 Log + revenge** (0.5 d).
- **S4 Top-10 + HUD tiles** (0.25 d).
- **S5 Referee wired** (0.5–1 d): edge function or nightly audit per S0.
- **S6 Small pool** (0.5 d): owner D2 choice, abandoned filter, `small_pool_has_targets`.
- **S7 Hardening** (0.5 d): SQL-as-B suite, advisors, skeptic + verifier, STATE evidence.
Total ≈ 4.5–5 agent-days (ROADMAP estimate 4–5).

## 8. Owner OK needed
- **D1 Production DDL**: migration 010 (and 011 if the referee needs columns) on lqcecndhhmbifrxbexne, the only (production) project. The agent shows the SQL and the SQL-test plan first; no `db push`/`db reset`; applied only after "yes".
- **D2 Small pool**: with 10 testers, shields and online locks often leave nobody to raid. Default proposal: when fewer than 3 real targets, Find a Match offers a **practice copy** of a recent real base (shielded players included), loot generated by the server at the same rules, nothing taken from the owner, no trophies for the defender (like Clash's [now] unranked battles). Alternative: let the check fail and accept empty searches.
- **D3 Online lock**: classic Clash never matches someone online; with 10 testers that shrinks the pool further. Default on, 3 min.
- **D4** Starting 3-day shield also given to existing test accounts on the day PvP turns on. Default yes.
- **D5** Trophy curve is a fit to two published points (1.6); OK to use and tune from the playtest.
- **D7 Client-reported loot until the referee**: before S5 (and for the whole playtest if S5 falls back to the nightly audit) a hacked client can claim loot up to the limits in section 3. OK to accept that with the limits + flags, and to run `clawback_raid` on a flagged raid only after your yes each time? Alternative: hold PvP until the edge referee passes.
- **D8 Edge function deploy**: deploying `raid-finish` (S5) to the production project is a production deploy; asks first.
- **D9 Production deletes**: removing test accounts/raids after the two-profile test (and any claw-back writes) changes production data; the agent shows the exact rows first and asks.
- **D6** Deploying S1–S7 to the private link uses the standing deploy permission (skeptic SHIP + verifier PASS); DDL still asks (D1).

## 9. Risks (each with its check)
- Edge CPU too small for the replay → S0 measures; fallback audit.
- Stale snapshot robbed twice → allotments subtract unapplied `lost_*`; test.
- Alt-account feeding (fake rich base raided by a friend) → per-raid caps (1.1), same attacker→defender loot at most once per 12 h, flag in daily report; test.
- Defender spent the Gold before the event lands → floor at 0; test (ROADMAP tech amendment).
- Two attackers on one base → lease lock; race test.
- Lost finish on reload → persisted pending finish + retry; Chrome reload test mid-result.
- Save-format bump breaks bases → sidecar has its own version; decode test.
- Trap positions visible in the network payload → accepted (Clash sends the layout too); HUD hides them.
- Empty pool / abandoned accounts (1,173 players vs 151 saves) → base required + 7-day seen filter; `small_pool_has_targets`.

## 10. One simpler alternative and why it isn't better
**Copy-only raids**: A raids a copy of B's base with server-generated loot; B loses nothing, no shields, no revenge (Clash's current unranked battles). Half the server work (no loss events, locks or leases). Not chosen because the owner picked classic rules on 2026-12-01 (defenders lose loot, shields, revenge, trophies both ways), and without stakes there's no reason to defend or come back, which is the playtest's question. It survives as the small-pool fallback (D2).
