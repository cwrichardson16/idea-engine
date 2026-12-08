# Stonehaven — proposed next steps (2026-12-03, for pressure test)
Context: solo founder; testers = owner + brother Alec (med students). Live: study rules + camps. Deploying now: multiplayer (release-pvp), then hero/Lore + Anki panel v3 (release-lore). Art round 2 in progress (owner loves it), not in game yet.
Proposed order after the two deploys:
1. Hand owner the held Alec add-on update text (owner sends).
2. Email login (players currently tied to one device/browser; must-have before inviting more people).
3. Put round-2 level art into the game (per-level building looks), once the full gallery is approved.
4. Friends leaderboard (panel slot hidden until it exists).
5. Clans (chat, troop donation, shared streaks).
6. Pro purchase via Stripe (See Pro is "coming soon"; owner decides price/timing).
7. More heroes (Plague Doctor K6, Huntress/Archmage K8).
8. AnkiWeb public listing (owner OK).
Housekeeping: 1,392 player rows, nearly all test junk; wipe all but the two keepers (owner OK; affects matchmaking/leaderboards).

## AGREED ORDER after pressure test (2026-12-03 ~05:30)
1. Deploy PvP + Lore (in flight; CLI login fixed).
2. Junk-row wipe by allow-list (keepers excluded by id), JSON backup first — OWNER OK needed (delete).
3. Email login + Resend for sending — OWNER OK needed (new account with Resend).
4. Daily backup export of saves/players/events.
5. First-run guide + "your device can't run this" check + one-page add-on install guide.
6. AnkiWeb listing — OWNER OK (public). Add-on can't self-update, so this moves up.
7. Server-side sanity checks on saves (caps by Keep, currency vs time) — before any ranking.
8. Round-2 art into game; then opt-in friends leaderboard ranked on server numbers only.
Later: clans, Pro/Stripe, more heroes. Privacy note for study data before leaderboard.
OWNER 2026-12-03 ~05:40: YES junk wipe (allow-list, backup first), YES Resend for login emails, NO AnkiWeb yet ("I want to test it first").

## STATUS 2026-12-08 (notes chat, checked against main + prod)
1 done (PvP 12-03, Lore 12-03). 2 done (junk wipe 12-04; 48 players left: 2 keepers + 46 kept rows, 44 seeded opponent bases + 2 returners). 3 email login: owner said LATER (needs a domain). 4 done (daily backups, migration 016). 5 done (onboarding live 12-03). 6 AnkiWeb: held. 7 done (save checks, migration 017). 8 friends board done (migration 019); painted art went in but art direction was reopened (ART chat). Ship kit part 1 live 12-07 (020 on prod). QA sweep (78 findings) worked through in fix waves 1–3 + 3b, live 12-08 (021–023 on prod, main 7d723e1). Next: the final QA re-sweep and its fixes (STATE IN FLIGHT item 0); the owner reads the ship-kit drafts in parallel; then STATE IN FLIGHT items 2–4. Clans and Pro/Stripe stay later or held.
