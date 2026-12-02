session: 2450836a-499e-482d-919d-4a3f50256f74
Stamped 2026-12-02 14:45 MT.
LIVE: app v=75876114db3fa346, gpu_bg.wasm md5 09404d6b (pack + camp walls + path cache, SAVE 17). Prod DB has migration 010_pvp (applied 17:25 UTC); no live save seen since (check saves.updated_at > 17:25 UTC next time owner plays).
Mid-flight:
- Camps: claude/camps-full merged into working branch (c06c872), skeptic SHIP; VERIFIER running (full test-rust incl path_cache, camps page tests, live attack camps 3/14/42). On PASS → deploy per standing permission (deploy steps + check both app.wasm and gpu_bg.wasm md5 live vs local).
- Multiplayer S1b writer (worktree agent-a5edbc4cf83d7deb7, branch claude/mp-s1b 5dfd456 + uncommitted) resumed after network outage; on report → skeptic → verifier → deploy (PvP UI gated on get_state pvp block, which is now live).
- Art writer (worktree agent-a050193b2fc231057, claude/art-pack): 8 approved models + phase 2 per-level looks for every building and wall (LEVEL-LOOKS.md). Told to hold heavy builds until verifier finishes. Had staged deletions of art/*.glb — told to verify or restore.
- Mac mini: on Tailscale as richardsons-mac-mini; username is "richardson". Owner setting up SSH key: command `ssh-copy-id richardson@richardsons-mac-mini` in Terminal. Then: check tools, clone repo, move per-level looks job (phase 2) there.
Queue: bots (120, plan in ROADMAP end) → email login (Resend, nudge Keep 3) ; lightning damages walls after camps ; tests must stop creating prod accounts ; wipe junk accounts before testers (keep Conner + Alec).
Owner pending: nothing blocking.
