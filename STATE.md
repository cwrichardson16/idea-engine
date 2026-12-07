# STATE: Stonehaven (progress file; older log in STATE-archive.md)
Notes checked against origin/main, git and prod (read-only) on 2026-12-07 by the notes chat.

## GOAL (owner 2026-12-02)
Stonehaven is a study game med students actually want: Anki study visibly powers a Clash-style village (camps, multiplayer with bots, heroes), it links in seconds and never breaks Anki. Ship each piece to the private test link only after skeptic SHIP + verifier PASS (standing permission). Alec is the live tester.

## LIVE NOW (checked 12-07)
- Game: main 117ae3c (UI nits on top of friends board), site stonehaven-spike.vercel.app. Save contract 23; prod save_contract_max() = 23.
- Prod migrations applied: 011, 013, 012, 014, 016, 017, 018, 019. Held: 015 (needs forced reload by version). Pending: 020_erase_me (ship kit).
- Prod rows: 48 players (2 keepers + 46 kept on purpose, see CLAUDE.md), 120 bots.
- Shipped since 12-02: study rules (90/180 min), camps 1–42, multiplayer + bots, hero/Lore/XP + Anki panel v3, onboarding + install page, troop stats, feedback, UI-B screens, Dragon Knight to L60, painted menu art, Dragon Roost, fix-batch-1, daily backups, server save checks, painted buildings + polish, base edit + layouts, junk wipe, friends board, UI nits.

## IN FLIGHT / NEXT (build chat)
1. Ship kit (ROADMAP step 11 part 1) on claude/ship-kit: privacy note, Erase my data (020_erase_me), tester guide/invite/screener/survey drafts. Then: verifier → 020 to prod → deploy → merge; owner reviews drafts (he sends nothing via agents).
2. Village HUD-B restyle (owner approved 12-04, not started).
3. Lightning damages walls; phone home framing (deferred after 2 failed tries).
4. Later: clans, more heroes (Plague Doctor K6, Huntress/Archmage K8), weekly card league.

## OWNER-ONLY / HELD
- Email login: owner said LATER (needs a domain + Resend account).
- AnkiWeb listing, payments/Pro: held.
- Art direction: not settled; the ART chat owns it.
- Add-on version tracking + Alec's reinstall: the ANKI chat owns it.

## KEEPERS (never wipe)
Conner 84f84a2f-532f-4e0f-bf8b-1353832e7b71, Alec fa9d4bc6-aed6-41a5-989e-8d7fc48ddb6d. Also the other 46 player rows (opponent bases, owner 12-04) and the 120 bots.

## DEPLOY (current)
1. `village/tools/release-build.sh` → target/release-dist (never web-dist); it runs the save-contract gate.
2. `tools/stonehaven-deploy.sh <release-dist>` → must print LIVE OK (md5 of app.wasm, gpu_bg.wasm and add-on files match live).
3. If village/logic/src changed: redeploy raid-check and keep `deno test --allow-read supabase/functions/raid-check` (from village/) at 9/9.
4. Any SAVE_CONTRACT bump: its save-rules migration goes to prod BEFORE the client.

## RULES THAT BIT US
- Heavy tests on the Mac mini via tools/mini-test.sh, one job at a time; never kill a waiting mini-test.sh.
- Can't tell a real player from test traffic by a fresh save; identify by Anki link or a code the person gives.
- Before any bulk delete, trace every reader of the rows (opponent bases were nearly wiped 12-04).
- Vercel can return without going live: only trust LIVE OK from the deploy script.

## LOG (newest last; 12-02 to 12-04 ~11:25 moved to STATE-archive.md on 12-07)
- 12-04 ~11:35 OWNER: village art doesn't fit together (painted semi-realistic buildings vs smooth 3D defences/trees vs chunky cartoon HUD/DK; pale checker ground). Owner leaning SLEEK CARTOON; I agree. Style test running (variants A chunky-bright, B sleek-flat; artifact 'Stonehaven Art Style Test'). Hold the 3D Spearman trial and any new building art until he picks. Keep: era growth + edit-neighbour-level method + hinged-card engine path.
- 12-04 ~11:45 JUNK WIPE: dry run 1392 accts = 2 keepers + 1344 junk + 46 maybe (44 seeded Keep3-8 in <11 min, 2 returners). OWNER: some accounts were made ON PURPOSE as multiplayer opponent bases → the 44 are keepers; skeptic now checking matchmaking pool before any delete. NOTHING DELETED. Files scratchpad/junk/. | BASE-EDIT built (claude/base-edit fe8f72a; SAVE_CONTRACT 23; migration 018_layouts_save_rules.sql must go to prod BEFORE client deploy). Skeptic running.
- 12-04 ~12:00 JUNK WIPE DONE (owner OK): deleted 1,344 test logins in one txn (guards passed). Prod now users 48 / players 48 / saves 48 / bots 120 / keepers 2. Backup + list + delete.sql kept at ~/Backups/stonehaven-junk-wipe-2026-12-04 (restore.sql, shield trigger disabled during restore). | ART: owner HATED style A and B; variants C (glossy 3D cartoon like DK) + D (hand-painted fantasy) being made into same artifact https://claude.ai/artifact/MDfJPakey4vZxV2rRW1d7b. Owner also wants research on ready-made uniform art packs (free or paid; buying needs his OK) — running. | Domain+email: owner said LATER. | BASE-EDIT: skeptic SHIP; verifier running (dist scratchpad/release-dist-edit, fe8f72a767). On PASS: apply 018_layouts_save_rules.sql to prod FIRST (one txn + schema_migrations), verify save_contract_max()=23, then deploy client, raid-check, merge.
- 12-04 ~12:10 OWNER: wants ready-made uniform art. Budget: free or up to $40 for a pack (owner buys; I never pay). Running: (1) pack galleries + test village per pack (KayKit/Quaternius/Kenney, CC0 downloads approved) → artifact 'Stonehaven Art Packs'; (2) hero/troop/dragon pack research. Research pick so far: KayKit (CC0, chunky cartoon, one gradient texture, rigged chars; gaps: level variants, ballista/defences, traps, dragon).
- 12-04 ~12:35 OWNER art target: MIDDLE between kids-cartoony and adult (≈ Clash spot: chunky, colourful, heroic, not babyish). Current DK too cartoony; hero replaceable. Plan: when pack villages (packs/villages/) + C/D (style-test/mock-C/D) land → build ONE 'Stonehaven Art Spectrum' artifact placing every option on a 1–5 kids→grown-up scale with village mock + buildings + characters + phone crop + cost/gaps. | Base-edit: verifier PARTLY (4 UI issues: tray badges clipped, 667 text cut, bubbles/Z pile in edit mode, layouts window scroll at 667) → builder fixing.
- 12-04 ~13:10 ART pages for owner: spectrum https://claude.ai/artifact/7DxexqVss7d7Xk6KujnaSV ; packs https://claude.ai/artifact/LXF93cPdJg9DjLKqdvG24s ; C/D https://claude.ai/artifact/MDfJPakey4vZxV2rRW1d7b. Scores (1 toy–5 grown-up): Kenney 1, KayKit 2, current 2, A 2, B 2.5, D 3, C 3.5, Quaternius 4. My rec: D hand-painted. Waiting on owner pick.
- 12-04 ~13:25 LIVE: base edit mode + 3 layouts (base-edit c3a10871ee → main b2afe8f). 018_layouts_save_rules applied to prod FIRST (save_contract_max=23, put_save grant ok, 0 refused); client deployed (md5 MATCH, LIVE OK try 1); raid-check redeployed (401). Skeptic SHIP; verifier PASS r2 (moves/undo/tray/remove-all/wall row/layouts/cloud v23/v22 refused/raid). Nit: at 667 with a wall selected, Save button ~5px past right edge (still tappable) → follow-up. Owner on art: 'c looks fine' (C glossy 3D).
- 12-04 ~13:30 OWNER ART PICK: MIX = C clean glossy 3D-render shapes + D warmer colours/detail (Clash-middle). Now: style guide (village/artifacts/level-art/STYLE-GUIDE-CD.md on claude/art-cd) + Keep L1–8 for owner OK → artifact 'Stonehaven Keep – New Style'. Then all buildings/defences/walls/trees/ground; then characters (Quaternius heroic or ≤$40 pack) in matching look.
- 12-04 ~13:50 OWNER FINAL ART PICK: KayKit pack (cartoony, CC0, real 3D buildings + matching rigged characters). Supersedes the C+D painted mix (my framing error: I offered only AI options; owner thought we'd picked a pack). Plan: KAYKIT-PLAN.md mapping every building kind/level, defences, walls, traps, trees, ground, troops/heroes/dragon to KayKit pieces + gaps; then in-engine trial (dev build, local only) with real screenshots for owner OK; then full rollout. Paid extras (~$30) only if owner buys.
- 12-04 ~14:20 Sketchfab gap shortlist (CC-BY, credit needed; not downloaded): dragon=Quaternius Ultimate Monsters (CC0); ballista=anton.engdahl Medieval Ballista Low Poly; traps=allvis Armadilha + warcool bomb; siege=baodai Catapult Animation; mage tower=VitSh Tower of the Wizard; anti-air=nunesands Crossbow Tower (AVOID 'Air difence TH4' = Clash copy). Forwarded to KayKit planner. Asset-sources Chrome survey running.
- 12-04 ~14:35 Asset sources survey (Chrome): https://claude.ai/artifact/7WGKubSs9iHnCqa1oCRKng . Top: Kenney Castle Kit (CC0: ballista/catapult/trebuchet/ram/siege tower) + Tower Defense Kit (anti-air); KayKit Medieval Hexagon EXTRA $4.99 (sale); Humble GameDev Market Epic RPG Audio $20 tier (ends ~12-14); Quaternius Dragon CC0 + Ultimate Fantasy RTS (upgrade stages); Sonniss GDC 2026 + Kenney audio (free SFX). Suggested buys total $37.92 (owner buys).
- 12-04 ~14:50 OWNER: dislikes KayKit Hexagon + the audio buy (no purchase made); feels Gemini art 'too complex'; suggested altering Clash buildings → DECLINED (copyright; Clash = style reference in words only). KayKit trial PAUSED (claude/kaykit WIP). New test: Gemini 'simple and chunky' (3–5 big forms, bold roofs, minimal detail, reads at 100px) at 2 simplicity levels → artifact 'Stonehaven Simple Style'.
- 12-04 ~15:05 Friends board built: claude/friends-board 5eca391a76 (stamp clean), builder skeptic SHIP, tests green (sql 48/48, rust 385, web 145, raid-check 9/9). 019 NOT on prod. Independent verifier running; on PASS: apply 019 (one txn) → deploy dist → merge.
- 12-04 ~15:10 Simple style test done: https://claude.ai/artifact/TGUt4roNEtneyTaVLxyCwX (S1 very simple vs S2 simple+detail; files scratchpad/style-test/simple/, PROMPTS.md). Helper + I prefer S2. Weak: trees face camera, S2 wall brown tint, barracks roof purple-ish. Awaiting owner pick.
- 12-04 ~15:50 FRIENDS BOARD LIVE: 019 applied to prod (one txn), dist 5eca391a76 deployed LIVE OK (md5 MATCH), raid-check redeployed (401 no-auth), merged main f115a72. Verifier PASS (minor: own trophy tile 0 vs board 210 since PvP off; no message on Add without 019 — moot now). Owner rejected S1/S2 ('none yet'): wants it more like Clash, or open theme beyond kingdom. Next: Clash-feel study + 2 alt themes.
- 12-04 ~16:40 Art round 3 ready: https://claude.ai/artifact/T2JTcpC6P4En9Zi1ztJ5X6 (A Clash-feel kingdom, B wizard academy, C tropical island; files scratchpad/style-test/clash-feel/, STUDY.md). Helper: A strongest, B most distinctive. Flag: A's L1 hall too close to reference starter hall → redesign if A chosen. Helper slip: a pasted text mentioning Clash went into one Gemini chat (still in owner's Gemini history); a public share link was made and deleted. UI nits: skeptic SHIP, verifier running.
- 12-04 ~16:55 UI nits LIVE (dae2f190bf, LIVE OK md5 MATCH; skeptic SHIP + verifier PASS); merged main. Owner base MAXED on prod (save v508: Keep 8, 296 bldgs max, 225 walls L8, research L5, 6M gold/grain, Lore 2000, Knowledge 3709 unchanged, Dragon Knight L60; backup ~/Backups/stonehaven-max-owner-2026-12-04; branch claude/owner-max 16378c1 unmerged). Alec: studying ~2h/day, rewards pending until he opens game (209 Knowledge, 1136 XP, 9+9 chests). OWNER: art round 3 'horrible'; he's handling ART IN A NEW CHAT — this session stops art work.
- 12-04 ~17:00 Next step: ROADMAP 11 ship kit part 1 (privacy note + Erase my data w/ 020_erase_me + tester guide/invite/screener/exit survey drafts). Builder on claude/ship-kit. Onboarding (item 5) already live 12-03.
- 12-07 ship-kit builder died on network error at 754f67a; resumed. HANDOFF rewritten.
- 12-07 Owner splitting work into chats: ART chat (looks), ANKI chat (v4 panel check, server-side addon_version storage, update notice, Alec reinstall — Alec's 427 uploads in 4 days carry no addon_version → likely old add-on), NOTES chat (docs cleanup; must not delete newest 20 STATE lines). THIS chat = game build + releases (ship kit now).
- 12-07 NOTES chat: checked notes vs origin/main + prod (read-only). STATE trimmed (log 12-02..12-04 ~11:25 → STATE-archive.md), header rewritten to current live state; CLAUDE.md fixed (notes live on this branch only, deploy-script site folder in /private/tmp, village/ paths, 46 kept player rows); ROADMAP/NEXT-PLAN/GOAL-LOOP status lines; memory + shelf mistakes.md updated.
