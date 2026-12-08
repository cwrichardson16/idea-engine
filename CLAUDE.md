# Stonehaven (idea-engine)

Clash-style medieval village game powered by real Anki study, for med students. The game is in `village/` (Exact engine: Rust world plus `app.contract` UI; read `village/CLAUDE.md` from main before touching it: `git show origin/main:village/AGENTS.md`; the copy in this checkout is old). The Anki add-on is in `village/anki-addon/`. Testers: Conner (owner) and his brother Alec.

## Start here
- Progress: `STATE.md` (newest lines at the bottom) and `HANDOFF.md`. Plan: `ROADMAP.md`, `GOAL-LOOP.md`, `NEXT-PLAN.md`.
- Several chats run in parallel, each owning one area: **build/releases**, **art**, **Anki add-on**, **notes cleanup**. Stay in your lane, append to `STATE.md` (never rewrite another chat's newest lines), and work on your own branch or worktree.
- The notes (this file, STATE, HANDOFF, ROADMAP, NEXT-PLAN, GOAL-LOOP, STATE-archive) and `tools/stonehaven-deploy.sh` live in this main checkout, on branch `claude/eloquent-goodall-rrq9xv`. `main` has OLD copies of STATE, HANDOFF, HANDOFF-done, ROADMAP and GOAL-LOOP (stopped 11-28 to 12-02); ignore those. Edit the notes here, not in a worktree. Code, builds and deploys come from a worktree of `origin/main`; the `village/` folder in this checkout is old 12-02 code, so never build or deploy from it.

## Production (live game)
- Supabase prod is `lqcecndhhmbifrxbexne`. Read with `supabase db query --linked --project-ref lqcecndhhmbifrxbexne "<sql>"`. **Never** `supabase db push` or `db reset`.
- Migrations: apply in ONE transaction, then record the row in `supabase_migrations.schema_migrations`, only after a skeptic SHIP plus a verifier PASS.
- Deploy the game only with `tools/stonehaven-deploy.sh <release-dist>` (it checks md5s; rerun it if it doesn't print LIVE OK). Its site folder is `~/Projects/stonehaven-site` (Vercel project stonehaven-spike); backups land beside it as `stonehaven-site-backup-*`. `STONEHAVEN_SITE_DIR` overrides it. If `village/logic/src` changed, redeploy the `raid-check` function and keep `deno test --allow-read supabase/functions/raid-check` (run from `village/`) at 9/9.
- Save safety: SAVE_CONTRACT rules in `village/CLAUDE.md`. Prod `save_contract_max()` must be ≥ the build's contract (`village/tools/check-save-contract.sh`; `release-build.sh` runs it). Ship a contract bump's save-rules migration to prod before the client.
- Never point tests or a browser at prod. Load release builds only on 127.0.0.1 with prod hosts blocked. Don't press Play on the live game.
- **Keepers, never wipe:** Conner `84f84a2f-532f-4e0f-bf8b-1353832e7b71`, Alec `fa9d4bc6-aed6-41a5-989e-8d7fc48ddb6d`. The 120 rows in `public.bots` and the other 46 `players` rows kept at the 12-04 wipe (44 seeded opponent bases + 2 that came back, maybe real people) stay too. Before any bulk delete, trace every reader of the rows.

## Heavy jobs
- Builds and test suites run on the mac mini via `tools/mini-test.sh <worktree> <job>`, one heavy job at a time.

## Always ask Conner first
- Messages to anyone (he texts Alec himself), deleting any prod account or `players`/`auth.users` row (even a test one an agent made), the AnkiWeb listing (on hold), money, payments or Pro (on hold), and purchases (he buys packs himself, at most $40).
- Standing OK, after skeptic SHIP plus verifier PASS: game deploys, prod migrations, edge functions, the add-on file on the site, and merging release branches.

## Art
- The ART chat owns art; after the 12-07 restart the approach (Gemini or a free/paid kit, about $40 max; owner 12-07: no hiring) and theme (need not be medieval) are open. Purchases and contacting anyone are Conner's call. Never copy, trace or edit Clash of Clans art, and never put Clash's or Supercell's name in a prompt; describe qualities in words. Art direction is NOT settled: ready-made packs and several Gemini rounds were rejected.

## How to report
- Conner doesn't read code. Plain English, no `>` quote blocks, and evidence for "done".
- Phones are landscape only (844x390, 667x375).
