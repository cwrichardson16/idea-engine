# Lore launch: production rollout (branch claude/release-lore)

What ships, on top of the multiplayer release (claude/release-pvp, save v18, PvP live):
- Cards -> Lore + XP + heroes (from claude/lore-hero, without its per-level art): the server turns
  counted Anki cards into daily card chests (Lore) and uncapped XP; the game shows level, XP and Lore,
  the heroes panel, the Dragon Knight (recruit / level with Lore), Dragonfire in single-player raids.
  Save v19 (`#lore,xp[,card_event];key.level,...`). PvP raids take no hero yet (the referee doesn't
  know heroes), so a PvP raid is the same battle as on release-pvp.
- The Anki home-screen panel, add-on v3 (PANEL-SPEC.md, B1 Tidied / B1-d): bar and board, streak,
  village news, See Pro (an explainer; "tell me when" is only noted in the add-on's own config).
- Server: migration 012 (four `anki_days` card columns; new `anki_commit` / `anki_pair_v2`), the
  `anki` function (card rewards behind cards_gate, the panel's fields), raid-check rebuilt from this
  game logic (same results for hero-less raids).

Production project: `lqcecndhhmbifrxbexne`. Never `supabase db push` / `db reset`.
Migration order in production: 001-011 (live), 013 (PvP release), then 012 (this release). 012 and
013 touch different objects (012: `anki_days` columns, `anki_commit`, `anki_pair_v2`; 013: bots and PvP
functions); 012's `anki_commit` keeps 010's `lock_player_events`. Checked on a local stack in exactly
this order (tests below).

Before step 1: PVP-LAUNCH.md steps 1-4 are done and PvP is live (`select max(contract) from
public.saves` = 18; `select count(*) from public.pvp_launch` = 1).

Do the steps in this order. Each step is safe with what is live before it.

## 1. Migration 012 (`supabase/migrations/012_cards_lore_xp.sql`)

Apply the file as one migration named `012_cards_lore_xp` (Supabase MCP `apply_migration`, or the SQL
editor; one script). It is additive: four columns with default 0 (existing rows read 0) and new bodies
for two service-role-only functions. Safe with the live game (v18) and the live `anki` function: that
function sends no card keys and the new commit reads them as 0 and never lowers stored values.

Check after:
- `select column_name, column_default from information_schema.columns where table_name = 'anki_days'
  and column_name in ('prior_cards','cards','paid_cards','paid_card_chests')` → 4 rows, default 0.
- `select pg_get_functiondef('public.anki_commit(uuid,int,jsonb)'::regprocedure) like '%lock_player_events(p_player)%'` → true.
- `has_function_privilege('anon' / 'authenticated', 'public.anki_commit(uuid,int,jsonb)', 'execute')` → false, false
  (same for `anki_pair_v2`); `anki_days` RLS still on; `get_advisors` (security): nothing new.
- The live add-on still sends: a linked player's `anki_days.updated_at` keeps moving.

Rollback: ONLY BEFORE STEP 4 HAS PAID ANYTHING. Once any `xp` or `card_chest` event exists
(`select count(*) from public.events where kind in ('xp','card_chest')` > 0), 012 is ROLL-FORWARD ONLY:
fix on this branch and redeploy, never run the rollback. Why: the rollback drops `paid_cards` /
`paid_card_chests` (what each day has already paid), and re-applying 012 later brings them back as 0, so
the next batch would pay every past day's XP and card chests a second time.

Before any card payout (count = 0): `supabase/rollback/012_cards_lore_xp_down.sql` (one transaction: 010's
`anki_commit` and 011's `anki_pair_v2` verbatim, the four columns dropped). Checked locally: the public
schema dumps exactly as before 012. If step 4 is deployed, roll it back first (its section). This release's
`anki` function would also be safe without the columns: it checks for them on every batch (cards_gate.ts,
never cached), and when the check says no it pays no card rewards and records none as paid, so a check
that fails for a moment only delays a payout to the next batch (tests in cards_gate_test.ts and
cards_gate_payout_test.ts).

## 2. Edge function raid-check (`supabase/functions/raid-check`)

The referee wasm in `referee_wasm.ts` is rebuilt from this branch's game logic (its test checks the
source hash). Hero-less raids replay the same as before: the recorded PvP raid fixture
(`fixtures/raid.json` → `raid.expect.json`, made on release-pvp) gives the same verdict, and the Rust
parity test (`logic/tests/pvp.rs`) passes.
`supabase functions deploy raid-check --project-ref lqcecndhhmbifrxbexne` (JWT verification on).

Check after: `OPTIONS …/functions/v1/raid-check` → 200; `POST` with `{}` and the publishable key, no
player token → 401; function logs: no boot error; the next flagged-raid query (PVP-LAUNCH.md "daily
checks") shows no new `referee_mismatch`.

Rollback: redeploy raid-check from release-pvp
(`git checkout origin/claude/release-pvp -- village/supabase/functions/raid-check`, deploy, then restore
the branch's copy). Either version judges hero-less raids the same.

## 3. The game (release build of this branch), and with it add-on v3

ASK THE OWNER FIRST about add-on v3 (PANEL-SPEC.md: "ask owner before publishing add-on v3"). The
release folder carries `/stonehaven.ankiaddon` and `/stonehaven-addon.json` (version 3); once deployed,
every installed add-on shows "A new Stonehaven version is ready" within a day.
- Owner says yes: deploy the folder as built.
- Owner says not yet: before deploying, put the live v2 files back into the folder
  (`curl -fsSo target/release-dist/stonehaven.ankiaddon https://stonehaven-spike.vercel.app/stonehaven.ankiaddon`,
  same for `stonehaven-addon.json`; check it says `"version": 2`), then deploy. Ship v3 later by
  redeploying a release build.

`cd village && EXACT=~/Projects/exact PATH="$HOME/.bun/bin:$HOME/.cargo/bin:$PATH" tools/release-build.sh`
→ must print `ok` (it runs `tools/check-build-url.sh target/release-dist`). Deploy that folder with the
usual steps (STATE.md "DEPLOY STEPS": rsync release-dist, never web-dist; `vercel deploy --prod`; live
`app.wasm` / `gpu_bg.wasm` md5 = release-dist; title screen).

What players see: saves move to v19 (Lore, XP, heroes: none yet, nothing else changes); the Study panel
shows level, XP, Lore and today's card chests; the heroes panel (Dragon Knight from Keep 4, recruited with
Lore). No card rewards yet: those start at step 4.

Check after:
- Live `app.wasm` md5 equals `target/release-dist/app.wasm`; `tools/check-build-url.sh target/release-dist` ok.
- In Chrome: title, Play, the village loads; Study panel shows Level 1 and 0 Lore for a fresh village;
  Attack → Find a Match still works (PvP unchanged).
- `select max(contract) from public.saves` = 19 as players save; no player stuck on "couldn't load".

Rollback: careful, saves are v19 after the first save. The v18 build can't read a v19 save (it refuses it
and never uploads over it, so nothing is lost, but those players see "couldn't load"). So:
- within minutes (`select count(*) from public.saves where contract = 19` = 0): redeploy the release-pvp dist;
- after that: roll forward (fix on this branch, release build, deploy). Steps 1, 2 and 4 don't need undoing.
  (Step 1 is roll-forward only once step 4 has paid anything; see step 1.)

## 4. Edge function anki (`supabase/functions/anki`)

An old (v18) tab still open is fine: the release-pvp game only reads the event kinds it knows
(`data/src/lib.rs` EVENT_KINDS), so it leaves `xp` and `card_chest` events unapplied, and the v19 game
pays them when that player reloads.

`supabase functions deploy anki --no-verify-jwt --project-ref lqcecndhhmbifrxbexne` (as live: SPEC-3
"verify_jwt = false"; the function checks the device key / player token itself).
From now on counted cards pay XP (`xp` events) and the day's card chests (`card_chest` events: Bronze 100,
Silver 300, Gold 600; Diamond 1,000 and Mythic 1,200 for Pro), and every `reviews` reply carries the
panel's fields (level/XP, wallet, builders, Dragon Knight, streak, village news). Read-only, filtered
to the paired player.

Check after:
- `POST …/functions/v1/anki` with `{}` → 400 (bad request, not a boot error); logs clean.
- A linked tester studies a few cards: `select kind, n from public.events where player_id = '<tester>'
  and kind in ('xp','card_chest') order by id desc limit 5` shows xp rows; `anki_days.paid_cards` grows.
- The game applies them: the tester's save moves to more XP (and Lore after 100 cards).

Rollback: redeploy the release-pvp `anki` function (`git checkout origin/claude/release-pvp --
village/supabase/functions/anki`, deploy, restore). Card rewards stop; events already written stay and
the game still applies them. Add-on v3 then shows only what the old reply sends (minutes, chests,
cards); its other parts stay hidden. Leave 012 in place (step 1: roll-forward only once anything was paid).

## Tests behind this (branch claude/release-lore)

- Rust (`bun exact.mjs test-rust`): save.rs (frozen v17, v18 from release-pvp untouched, new v19;
  v17 → v18 → v19 migrations; a v18 save decodes and gains no Lore/XP/hero), heroes.rs (Lore, XP,
  Dragon Knight, the card-event cursor), pvp.rs (referee parity), bots.rs, the rest.
- Page: `app.test.contract`; `pvp.test.contract` with `STONEHAVEN_PVP_TEST=1`.
- Deno: `deno test --allow-read supabase/functions` (anki engine + cards + cards_gate + panel view and
  news; raid-check with the rebuilt referee).
- Local stack in production order (mini, `supabase/tests/mini_lore_launch_sb.sh`): 001-011, the 013
  rollback check, 013 launch/bots and 010 suites, raid-check end to end, test_server.py `pre012_case`
  (no card pay before 012); 012 applied after 013, its rollback (schema identical) and re-apply; then
  test_server.py (every group: cards, panel streak/news, re-pair, cheats, queue, QR), the PvP suites
  and raid-check end to end again.
- Add-on: `python3 -m unittest discover -s anki-addon/tests` (panel, glue, core); the panel screenshot
  from a stub reply checked against the approved mockup (`tests/test_panel_shot.py`); real Anki
  2.1.50, 2.1.66, 23.12.1, 24.11, 25.9.5 offscreen (`anki-addon/harness/mini_harness.sh`).
