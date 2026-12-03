# PvP launch: production rollout (branch claude/release-pvp)

What ships: multiplayer S1b (save v18), 120 bot villages, and the launch pieces of
migration 013 (launch shield, new-village shield, server replay "raid-check", claw-back,
weekly bot promotion), with `PVP_LIVE = true` in the game. No art, no Lore/hero, no Anki
panel. Owner pre-approved turning PvP on after skeptic + verifier pass (ROADMAP D1-D9).

Production project: `lqcecndhhmbifrxbexne`. Never `supabase db push` / `db reset`.
Migration 012 (Lore) is NOT in production and 013 does not need it.

Do the steps in this order. Each step is safe on its own with the game that is live
before it: until step 4 nobody can raid.

## 1. Migration 013 (`supabase/migrations/013_bots.sql`)

Apply the file as one migration named `013_bots` (Supabase MCP `apply_migration`, or the
SQL editor; it is one script, all or nothing).

Safe with the live game (save v17, PvP off): `find_match` answers `soon` until step 4,
`finish_raid` answers `referee` (nobody calls it), `get_state` / `put_save` are unchanged.

Check after:
- `select count(*) from public.bots` = 120; `select count(*) from public.bot_state` = 120.
- `select count(*) from public.pvp_launch` = 0; `select referee_required from public.pvp_settings` = true.
- `select count(*) from public.bot_weeks` = 0.
- `get_advisors` (security): no new errors; the new tables have RLS on and no policies.
- Live game still loads and saves (one save row's `updated_at` moves).

Rollback: run `supabase/rollback/013_bots_down.sql` (one transaction; puts back 010's
`find_match`, `pvp_score`, `pvp_raid_plan`, `finish_raid`, drops everything 013 added).
Checked locally by `supabase/tests/013_bots_rollback_check.sh` (schema identical to before).
ONLY before step 3. Once the PvP game is live, rolling 013 back would reopen raids with no
launch gate and drop the referee's functions, so every raid's end would fail and time out as
a loss. After step 3: first close PvP (`delete from public.pvp_launch;`, step 4's rollback)
and ship the `PVP_LIVE = false` build (step 3's rollback), then roll 013 back if still needed.

## 2. Edge function raid-check (`supabase/functions/raid-check`)

Owner D8. `supabase functions deploy raid-check --project-ref lqcecndhhmbifrxbexne`
(JWT verification on, the default). It carries the referee as wasm
(`referee_wasm.ts`, built by `tools/build-referee-wasm.sh`; its test fails if the game
logic changed since the build: rebuild and redeploy whenever logic/src changes).

Check after:
- `curl -X OPTIONS https://lqcecndhhmbifrxbexne.supabase.co/functions/v1/raid-check` → 200.
- `curl -X POST …/functions/v1/raid-check -H 'apikey: <publishable>' -d '{}'` → 401 (no player token).
- Function logs: no boot error (the wasm instantiates at start).

Rollback: `supabase functions delete raid-check --project-ref lqcecndhhmbifrxbexne`
(nothing calls it before step 3).

## 3. The game (release build of this branch)

`cd village && EXACT=~/Projects/exact PATH="$HOME/.bun/bin:$HOME/.cargo/bin:$PATH" tools/release-build.sh`
→ must print `ok`; it builds `target/release-dist` (with the Anki add-on files, still version 2).
Deploy that folder with the usual steps (STATE.md "DEPLOY STEPS": rsync release-dist, never
web-dist; `vercel deploy --prod`; live `app.wasm` / `gpu_bg.wasm` md5 = release-dist; title screen).

What players see: saves move to v18 (the per-raid guard), saves carry the base snapshot
(rows appear in `public.bases`), and Find a Match shows; tapping it says
"Raids between players open soon" until step 4.

Check after:
- Live `app.wasm` md5 equals `target/release-dist/app.wasm`; `tools/check-build-url.sh target/release-dist` ok.
- In Chrome: the title screen, Play, the village loads; Attack → Find a Match → "open soon".
- `select count(*) from public.bases` grows as players save; `select max(contract) from public.saves` = 18.

Rollback: careful, saves are v18 after the first save. The v17 build can't read a v18 save
(it refuses it and never uploads over it, so nothing is lost, but those players see the
"couldn't load" screen). So:
- within minutes of the deploy (no v18 saves yet: `select count(*) from public.saves where contract = 18` = 0):
  redeploy the previous release dist;
- after that: roll forward instead: the same branch with `PVP_LIVE = false` in
  `logic/src/pvp.rs` (still save v18), release build, deploy. Have this build ready before step 3.

## 4. The launch step (D4): opens PvP

Once, from the SQL editor or the MCP as service role:

    select public.pvp_launch_shield();

It records the launch time and gives every existing player a shield to launch + 3 days
(a longer shield is kept). It is idempotent: running it again changes nothing and returns
the first launch's numbers (`"already": true`). The shield runs from the recorded launch
time, not from when the migration or the game deployed. From now on a new player's row
starts with its own 3-day shield, and `find_match` matches (real players first, bots when
fewer than 3 real targets, D2).

Check after:
- The call returns `"already": false` and `players` = `select count(*) from public.players`.
- `select count(*) from public.players where shield_until is null or shield_until < (select shield_until from public.pvp_launch)` = 0.
- One raid from a keeper test account (Conner's) in Chrome: Find a Match offers a village
  (a bot while everyone is shielded), raid it, the result screen shows the server's answer; then
  `select judged_by, flags, stars, percent, gold, grain from public.raids order by started_at desc limit 1`
  → `judged_by = referee`, no `no_referee` flag.
- raid-check logs: each call well under the 2 s CPU limit.

Rollback (close PvP again without touching anything else): `delete from public.pvp_launch;`
→ `find_match` answers `soon` again; shields already given stay (harmless). Running the
launch step again later starts a NEW launch time and new 3-day shields.

## After launch: daily checks

- Flagged raids: `select id, attacker, judged_by, flags, gold, grain from public.raids where status = 'done' and ended_at > now() - interval '1 day' and (flags && array['no_referee','referee_mismatch','loot','daily','bad_drop','clock'])`.
  `referee_differs` alone means the client's own count differed from the replay (the replay won).
- Claw-back (D7 backup), only with the owner's yes per raid: `select public.clawback_raid('<raid id>');`
  (once per raid; reverses loot via clawback/refund events and the trophy changes; a bot's debt is forgiven).
- Weekly bot promotion: `select * from public.bot_weeks order by week` (one row a week, Keep 1→2, 2→3, … 7→8 in turn).
- Fair band: bot matches stay within the attacker's Keep ±1 (Next recycles the bot shown longest ago,
  never wider): `select r.att_keep, r.def_keep, count(*) from public.raids r where r.bot is not null and r.started_at > now() - interval '1 day' and abs(r.att_keep - r.def_keep) > 1 group by 1, 2;`
  should be empty (unless a Keep has no active bot within ±1; then the nearest Keep with one).
- If raid-check is down, raids end as timed-out losses after their lease: redeploy the function.
  `update public.pvp_settings set referee_required = false` lets `finish_raid` judge client results
  again (010's limits), but the launch game always calls raid-check, so this lever is for tests only.

## Tests behind this (branch claude/release-pvp)

- Rust (`bun exact.mjs test-rust`): `logic/tests/pvp.rs` (ship switch on, test override on/off,
  "soon", referee parity with a played raid), `bots.rs`, `save.rs` (v18).
- Page: `app.test.contract`, `pvp.test.contract` (`STONEHAVEN_PVP_TEST=1`).
- Local stack (mini, `supabase/tests/mini_pvp_launch_sb.sh`): 013 rollback check,
  `013_launch_test.sql`, `013_bots_test.sql`, `010_pvp_test.sql`, `raid_check_e2e.sh`
  (real edge runtime, wasm referee).
- Deno: `deno test --allow-read supabase/functions/raid-check`.
