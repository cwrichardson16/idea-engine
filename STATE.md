# STATE: Stonehaven (progress file; history in STATE-archive.md)

## GOAL (owner 2026-12-02 18:45: "update the overall goal and plan and keep trucking")
Stonehaven is a study game med students actually want: Anki study visibly powers a Clash-style village (camps, multiplayer with bots, heroes), it links in seconds and never breaks Anki. Ship each piece to the private test link only after skeptic SHIP + verifier PASS (standing permission); Alec is the live tester.

## PLAN (in order; details + owner decisions at the end of ROADMAP.md)
1. LIVE NEXT: camps 1–42 (exact Clash numbers) + art phase 1 (own troop/building models). Final verifier running → deploy.
2. Multiplayer S1b screens behind PVP_LIVE=false switch (skeptic re-check running) → merge after step 1 deploys.
3. Per-level looks for every building/wall (branch claude/art-levels a373b80, skeptic running) → verifier → deploy.
4. Study build (branch claude/anki-easy, writer running): free 90 min/day, Pro 180, 1 min = 1 Knowledge, no ramp; chests 10/30/60/90; link day counts in full; QR + auto-popup linking; add-on main-thread write fix; "update available" notice (owner OK 12-02). Needs: skeptic + verifier, then OWNER OK for the production function deploy (and migration if any); new add-on file for Alec.
5. Cards → Lore + XP + hero (owner-approved): tier chests Bronze 100 (20 Lore), Silver 300 (40), Gold 600 (80, free top), Diamond 1,000 (70, Pro), Mythic 1,200 (70, Pro); 1 card = 1 XP uncapped, level L→L+1 costs 50×L; hero unlocks Keep 4, levelled with Lore, no builder timer; honest reviews only ("Again" counts).
6. Anki home-screen panel: village picture, minutes/Knowledge, cards, next chest, level/XP. Plan pressure-tested GO WITH CHANGES: village/ANKI-PANEL-PLAN.md (in-place updates, run last, pass-through clicks, web exports, guards, per-version headless harness).
7. Bots (120, plan in ROADMAP) → turn PVP_LIVE on with S2 shields/referee; then weekly card league + friends leaderboard.
8. Email login (Resend; owner creates the account; nudge at Keep 3). Lightning damages walls. Keep 6–8 pack.
9. List the add-on on AnkiWeb (auto-updates, install by number) when opening to more testers. Public: ask the owner then; needs his AnkiWeb account.
10. Tests must stop creating production accounts; wipe junk accounts before testers (KEEP Conner + Alec).

## KEEPERS (never wipe)
- Conner: player 84f84a2f… (Anki linked 11-30).
- Alec: player fa9d4bc6-aed6-41a5-989e-8d7fc48ddb6d (Anki linked 12-02 18:03 MT; 30-day baseline avg 900 cards, 110 min/day). Granted 90 Knowledge (events 1610, owner_test_grant), to confirm it applied.

## OWNER-ONLY / waiting
- Production function deploy + migration for step 4 (ask when ready).
- `claude setup-token` on the Mac mini (optional).
- Resend account for email login.

## DEPLOY STEPS (since 12-02 no-prod-tests merge)
1. cd village && EXACT=~/Projects/exact PATH="$HOME/.bun/bin:$HOME/.cargo/bin:$PATH" tools/release-build.sh → must print "ok: … talks to https://lqcecndhhmbifrxbexne.supabase.co" (builds target/release-dist).
2. rsync target/release-dist (NEVER target/web-dist) into the deploy folder $D (same excludes as before), vercel deploy --prod --yes (retry once), curl 200.
3. Live gpu_bg.wasm + app.wasm md5 == target/release-dist; live app.wasm contains the prod host; title screen check in Chrome.
4. Never run the old `EXACT_UPDATE_TRUST=production bun exact.mjs web-build` (pollutes target/web-dist with a prod build).

## RULES THAT BIT US
- Heavy tests run on the Mac mini: tools/mini-test.sh <worktree> <args> (one job at a time; killed waiters no longer jam the lock).
- Can't tell a real player from test traffic in prod by a fresh save; identify by Anki link or a code the person gives (mistakes.md 12-02).
- test_secret removed from production anki_config (owner OK 12-02); tests needing test mode use a local stack on the mini.
- SAVE_CONTRACT rule (village/CLAUDE.md). Never supabase db push/reset. Never point the mini at production.

## LOG (newest last)
- 12-02 18:45 STATE reset to goal + plan; older log moved to STATE-archive.md.
- 12-02 18:52 Camps+art verifier PARTLY: rust 269/0, contract [], live play PASS (models, training, camps 3/14, animations, console clean, 844 troop bar swipe OK); full page suite NOT RUN (stale mini lock 18:21–18:50, cleared; self-matching pgrep fixed). Its queued page-suite job is now in line; deploy waits for it.
- 12-02 19:10 First live saves after migration 010 confirmed (Alec, 9 saves by 18:04). HANDOFF.md acted on → HANDOFF-done.md. Started writer: stop tests creating production accounts (test builds must not point at prod).
- 12-02 19:20 Art-levels skeptic SHIP pending test-rust; Ballista L2/L3 too alike → writer fixing. Mac mini UNREACHABLE since ~19:15 (ping 0%, ssh timeout; earlier load 50). All queued mini jobs stalled (page-suite rerun bw99r7976, writers' tests).
- 12-02 19:45 no-prod-tests 1a5ed99: cause = prod URL hard-coded in village/data/src/lib.rs; now only EXACT_UPDATE_TRUST=production builds use prod (others → stonehaven.invalid); new release-build.sh builds to target/release-dist (DEPLOY STEPS CHANGE after merge: use it + check-build-url.sh). Page suite still owed (mini down). After merge with mp-s1b drop its shipped_builds_talk_to_production test. test_server.py prod writes: writer fixing.
- 12-02 20:00 anki-easy fe8ea7b done (90/180 no ramp, link day + collection hash, QR popup own encoder 5-min token + confirm, main-thread fix, update notice, migration 011, anki_links.pro default false). deno 9/9, addon 31+3, local stack 103/104 (expectation fixed). Rust/page tests owed (mini down). Skeptic running. Rollout needs OWNER OK: migration 011 → anki function → game build → addon files.
- 12-02 20:15 anki-easy skeptic SHIP (Pro not client-settable, QR token 128-bit single-use, confirm present, migration additive+RLS, caps flat 90/180, main-thread fix real). Fixing: 12 h link-day window cap, durable cross-account claim table, QR mask penalty + MIT credit. Then verifier (needs mini) → owner OK for prod rollout.
- 12-02 20:30 anki-easy aff03bc: 12 h window cap, anki_claims table, QR scoring = qrcodegen 600/600 + MIT credit. Server tests (test_server) + game tests owed on mini (down).
- 12-02 20:22 Mini back (owner logged in). Jobs resumed: test web running. mini-test caps cargo at 6 jobs. Health logger (cron on mini) NOT installed — needs owner OK (persistent config). Owner-only hardening: Tailscale as system daemon, auto-restart on freeze (sudo).
- 12-02 20:35 art-levels c993db5 test-rust PASS on mini (skeptic SHIP). Merge after camps+art deploy, then verifier. Camps+art page suite re-queued (scratchpad/web3.log).
- 12-02 21:00 no-prod-tests e69df46: test_server refuses non-local URLs; mini page suite 76/1 — fail 'A battle shows HP bars ... visible shots' (no shots drawn), likely from camps/art merge (base branch). Mini wasm: 0 prod mentions. Waiting for camps+art suite (web3.log) to confirm before deploy.
- 12-02 21:10 Camps+art page suite on mini: 76/1, same fail 'HP bars ... visible shots'. Deploy blocked until claude/fix-shots-test lands + reruns. Asked owner whether art phase 1 should ship with camps.
- 12-02 21:25 fix-shots-test 45f3d6c merged (test setup: camp 1 Ballista out of range of the Dev drop; check moved to 15 s, checks unchanged; groups pass on mini). Camps ready; deploy held per owner (no art live) pending camps-only decision.
- 12-02 21:35 no-prod-tests merged (skeptic SHIP: release build → prod, dev/test → stonehaven.invalid, test_server refuses non-local). Deploy steps updated above. When merging mp-s1b: keep this branch's check-build-url.sh, drop shipped_builds_talk_to_production, rewrite 15 prod mocks in pvp.test.contract to stonehaven.invalid.
- 12-02 21:45 S1b fresh skeptic SHIP (switch gates all paths; override can't leak; v18 popup ok; rust 276/0 on mini). Writer merging S1b into claude/merge-s1b with the known conflict resolutions + full tests.
- 12-02 21:55 Gemini level sheets done (Ballista/Mint/Keep × A/B) in village/artifacts/level-sheets; picker page https://claude.ai/artifact/TVZTiVDzZU3MuUczktY4LK. Helper wrongly deleted one owner Downloads file (restored lower-quality copy); logged.
- 12-02 22:10 Security flag on study verifier ('mass delete') checked: only rsync --delete into its own new mini run folder ~/Projects/runs/anki-verify-sb; prod URL appears only as mocked page-test answers (no network). No real deletes. merge-s1b 04f200a local: rust 279/0, contract [], dev URL ok; page tests running.
- 12-02 22:20 merge-s1b merged (cc4f64b): rust 279/0, contract [], app page 77/0, dev URL ok. pvp page tests need STONEHAVEN_PVP_TEST=1 at build; mini-test.sh now forwards it (rerun on mini in progress, log scratchpad/pvp-mini.log).
- 12-02 22:25 anki-easy verifier PARTLY: server 106/106 local; link-day/limits/QR real outcome PASS; FAIL rust qr-link-before-signin test; branch behind (missing shots fix, no-prod-tests, 010). Cross-player same-ms timestamp refuses rows. Writer fixing on claude/anki-easy. Real Anki add-on UI not yet checked.
- 12-02 22:30 pvp page tests on mini with STONEHAVEN_PVP_TEST=1: 3/3 pass.
- 12-02 22:50 anki-easy 3a87373 fixed (QR tap held through sign-in; dup rule = same review not same ms; anki_claims unique per player; merged local base incl. mp-s1b; save stays v18): rust 280/0, contract [], app page 79/0, server 108/108 local. Skeptic running; then ASK owner for prod rollout. Owner chose Keep hall→castle; writer drafting level stories for all buildings + troops (LEVEL-STORIES.md).
- 12-02 23:00 anki-easy skeptic SHIP (011 additive, RLS closed, QR safe, old add-on keeps working, prod anki_reviews only 257 rows so index lock trivial). READY: ask owner for prod rollout (011 → anki fn → release build → add-on files → tell Alec). Level stories for all 20 buildings + 7 troops (77fa6fe), page https://claude.ai/artifact/6JbwzV1zk8A6ApzYyjcEhM awaiting owner markup.
- 12-02 23:15 OWNER: 'ok go live' for study rules. Rollout agent doing migration 011 + anki function (backup to scratchpad/anki-fn-backup). Separate agent building art-free claude/release-study from the live commit; then release-build + deploy game + add-on files; then draft Alec text.
- 12-02 23:35 PROD: migration 011 applied; anki fn v5 deployed (verify_jwt off). Counts unchanged (links 2, reviews 257, events 9); Conner 10001+1, Alec 97+7 unchanged. Backup scratchpad/anki-fn-backup (from c03454c). Next: release-study game build + deploy + add-on files.
- 12-02 23:50 DEPLOYED study rules game: claude/release-study ddc6834 (live 26ec54c + study; no art/camps/mp). v=ac569d58ac51f8eb; live md5 app ee7c7fa3, gpu 85528108, ankiaddon 982fb970, addon.json aa2df8c5 (version 2) all == local; check-build-url ok; title screen loads in Chrome (console: font.registration.timeout only). Backup of previous deploy dir: scratchpad/spike-before-study. NEXT: owner sends Alec update text; hero/Lore; art waves.
- 12-02 23:55 OWNER: hold the Alec add-on update text until the Anki home-screen panel is done (one reinstall). His old add-on keeps working with the live server (skeptic-confirmed). Starting Lore/XP/hero (server+game) and Anki panel (add-on) builders in separate worktrees.
- 12-03 00:25 Owner: panel plan good; leave rank/friends/clan off the panel for now (slot hidden until league/clans exist).
- 12-03 00:40 OWNER: push camps live as-is (no finale tweak) once claude/release-camps tests pass. Deploy per DEPLOY STEPS (rsync release-dist, keep add-on v2 files).
- 12-03 00:15 DEPLOYED camps release claude/release-camps (ddc6834 + camps, no art) v=bbbe30e32ae05f66, save v17, add-on v2; backup scratchpad/spike-before-camps. Lore-hero ed91e51 done (rust 289, page 82, server 126; save v19; mig 012 back-pays XP/Lore) → needs skeptic+verifier then owner OK. Anki panel 024d611 v3 done: live game can't run in Anki (no WebGPU in Anki's browser on any version) → panel + open-in-browser.
- 12-03 00:30 lore-hero skeptic BLOCK: old client skips xp/card_chest but advances last_event → lost XP/Lore; fn-before-012 double pays; 012 dropped lock_player_events; no_gap flag hits honest heavy days. Sent to builder. Rollout order when fixed: 012 → game → fn.
- 12-03 00:45 Bots done claude/mp-bots dc59106 (120 bots, mig 013 + rollback, rust 288, page 77+3, SQL 102+156; names 'Resident NNNN'). Launch builder making claude/release-pvp from release-camps + s1b + bots, auditing D2–D7 + launch shield, PVP_LIVE=true, PVP-LAUNCH.md. Then skeptic + verifier, then deploy (owner pre-approved).
- 12-03 01:00 lore-hero fixes pushed dbf78a2 (engine 32, server 134, rust 290, page 82); skeptic re-check running.
- 12-03 01:10 lore-hero skeptic re-check SHIP at dbf78a2 (order: 012 → game → anki fn). Verifier running on local stack. NOTE: lore-hero sits on eloquent-goodall (has rejected art) → its release must be rebuilt on top of release-pvp (save v18→v19) without art.
- 12-03 01:25 Art wave 1 done (63 levels, 51c651e), gallery https://claude.ai/artifact/P9eTeH5pBKZRedzKSYNRYo. My read: stories coherent; quality degrades through chained edits; max levels not grand. Proposed: chained set = blueprint, redraw each level fresh HQ + grander top levels. Awaiting owner. Waiting on: lore verifier, PvP launch builder; owner panel pick (A/B/C).
- 12-03 01:35 lore-hero VERIFIER PASS (chests/XP/Lore/back-pay once; Keep4 recruit+level, Keep3 none). Skeptic SHIP + verifier PASS → ready; needs owner OK; release must sit on release-pvp (v18→v19), order 012 → game → anki fn. Stray folder idea-engine/richardson@richardsons-mac-minirojects (bad rsync target) exists — ask owner before deleting.
- 12-03 01:45 release-pvp 94eea7d built (D2–D7 audited, launch shield NEW, raid-check fn, clawback, weekly promotion; rust 291, page 79+3, SQL launch 98/bots 102/010 156, e2e PASS). Independent skeptic running; then verifier; then deploy per PVP-LAUNCH.md (owner pre-approved). Then lore release on top (owner OK asked).
- 12-03 01:55 release-pvp independent skeptic SHIP (013 safe, shield atomic, bot loot matches rules (343k explained), raid-check rejects forgery, old clients safe). Verifier running on local stack. Then deploy per PVP-LAUNCH.md (owner pre-approved): 013 → raid-check fn → game → pvp_launch_shield().
- 12-03 01:40 ART: owner prefers wave-1 style over keep-v2/v3 (both stopped). Complaint: Keep, Barracks, Farm stay basic. Round 2 running (brief village/artifacts/level-art/round2/BRIEF.md): keep early wave-1 levels, redo late levels bigger/grander, crisp. Loop: I review strips (scratchpad strip.html → headless chrome), redo weak levels, then gallery to owner. PvP verifier still running (no report yet).
- 12-03 01:50 pvp VERIFIER PARTLY: all a–f pass; issues: Next fallback picks bots from ANY Keep (K5 got K8 1.69M), defender shield badge showed 0 vs 14h DB, attacker loot-landing unchecked. Builder resumed to fix; then skeptic delta + verifier re-run before flip. Panel designs reopened for owner (A/B/C).
- 12-03 02:00 Owner: redraw all art incl. troops ('you know what I'm looking for'). Plan R3–R8 appended to village/artifacts/level-art/round2/BRIEF.md.
- 12-03 02:02 OWNER OK: lore-hero goes live AFTER multiplayer (rebuild on release-pvp, 012→game→anki fn, re-verify the combined build). Junk folder deleted.
- 12-03 02:10 Panel: owner picked B1 Tidied (scratchpad/panel-b-variants). Content options B1-a..d at scratchpad/panel-b1-options/ opened for owner.
- 12-03 02:20 Panel: owner leaning B1-c/B1-d + Pro upsells; mockups P1 Quiet / P2 Clear at scratchpad/panel-b1-pro/ opened. Pro purchase flow = money → ask before building; 'See Pro' → coming-soon page until then.
- 12-03 02:25 Panel design LOCKED → village/PANEL-SPEC.md (B1 look, B1-d content + news badge, locked Pro chests always on, no 'missed' upsell copy, always-on See Pro button). Build after PvP lands, on top of combined release (pvp + lore).
- 12-03 02:40 pvp fixes at 3388dce (band ±1 + recycle, shield badge real bug fixed, loot-to-storage test; rust 293, app 79, pvp 3, bots 110, e2e PASS). Skeptic on delta running → then verifier re-run of b/d/f + loot → deploy (pre-approved). Panel: before/after B1-c/B1-d + locked chests + See Pro at scratchpad/panel-b1-cd-pro shown; owner to pick c or d.
- 12-03 03:00 Art R2 done (committed). My review: Keep + Barracks grow clearly; weak: Farm L9≈L8, early near-duplicates (Keep L2/L3, Barracks L4–6, Farm L4–6). Gallery published. Panel: locked 90–180 min added to B1-d (scratchpad/panel-b1d-180) shown.
- 12-03 03:05 pvp delta skeptic SHIP at 3388dce. Verifier re-run started (b,d,g + quick a,c,f). If PASS → deploy per PVP-LAUNCH.md (pre-approved).
- 12-03 03:10 OWNER: B1-d + locked 180 FINAL. Overnight standing permission to merge+deploy (after SHIP+PASS). Queue in HANDOFF.md.
- 12-03 03:50 Art weak-spot fixes done+committed; strips3 review: good; Farm L11/L12 windmill now shorter than L9/L10 → redo. Next art agent: Farm L11/12 + R3.
- 12-03 04:40 Art: Farm L11/12 redone, Ballista L1–9 done; Gemini hit usage limit (Ballista L10, Mint, Treasury left). Retry art after ~5h window (≈08:30).
- 12-03 05:00 release-lore 9087b61 built (lore w/o art + panel B1-d v3; rust 303, app 82, pvp 3, deno 47, addon 67, Anki 2.1.50–25.9.5 PASS, stack 011→013→012 ok). Panel screenshot matches mockup (I checked). Skeptic running; then verifier; then deploy after PvP live.
- 12-03 05:25 release-lore skeptic BLOCK: (1) gate failure drops card events but commits paid_cards → lost XP/chests; (2) 012 rollback+reapply double pays. Builder fixing. 012/raid-check/game steps fine; anki fn step blocked until fixed.
- 12-03 05:55 release-lore fixes 416a11d; skeptic re-check SHIP. Verifier running (local stack prod order, lore a/b/c + pvp-after-012 + panel + Anki render + v18→v19).
- 12-03 06:05 PvP deploy agent: 013 NOT applied yet (list_migrations shows up to 011). Agent staging 013 in prod schema deploy_stage.chunks (266KB too big for one tool call); its execute_sql call on chunk 6 has hung ~35 min (maybe a permission prompt). Asked for status. CLEANUP LATER: drop schema deploy_stage once 013 applied.
- 12-03 06:15 release-lore VERIFIER PASS a–k at 416a11d (prod-order stack, panel in real Anki 24.11). 2 small fixes requested: panel gold ignores unapplied raid loss; hero text 'joins your raids' → campaign. Then delta skeptic + quick re-check (i).
- 12-03 06:40 release-lore 2cff6b6 (panel gold minus raid loss; hero text campaign). Delta skeptic SHIP. Quick verifier re-check running. PvP deploy agent resumed from chunk 6 (smaller chunks + md5 check).
- 12-03 07:00 release-lore 2cff6b6: skeptic SHIP + verifier PASS (exact head). READY to deploy after PvP live, per village/LORE-LAUNCH.md in worktree agent-ad05a85848ea88c2b.
