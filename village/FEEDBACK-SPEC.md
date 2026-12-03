# In-game feedback (owner approved 2026-12-03 ~10:25)
Owner OKs: lightbulb button in top corner next to settings; instant notify for "broken" during testing (daily digest later); new prod table + private screenshot storage (prod schema OK given in chat).
Players: owner, Alec now; 10-30 med-school classmates soon. Phones landscape only. UI style B.

## Player flow
Lightbulb (corner, near settings) -> game pauses, screenshot taken BEFORE panel opens -> panel: Something's broken / I have an idea / This could be better; text box; screenshot preview + "include screenshot" (default on); Send -> "Thanks, we got it". Works offline? (queue + retry).

## Auto-attached
build version (app.wasm v=), player id, keep level, current screen, device/browser/UA, screen size, GPU adapter info, save contract, Anki linked? + add-on version, last ~50 console warnings/errors (ring buffer), last ~20 player actions. NEVER card contents.

## Storage / server
Table public.feedback (id, player_id, kind, text, meta jsonb, shot_path, created_at, status). RLS: insert own only; no select for players. Private storage bucket feedback-shots (insert own path only, no public read). Insert via edge function or RPC with rate limit (e.g. 10/day/player), size caps (text 2k chars, meta 32KB, shot <= 1.5MB, PNG/JPEG only).
Notify owner: instant for "broken" (email via Resend once set up; until then ?), daily digest of all.
Anki add-on: Tools menu "Report a problem" sends add-on log tail + version via same endpoint.

## Open questions for review
- Capturing a WebGPU canvas screenshot in Exact engine (preserveDrawingBuffer / engine API?).
- Notification channel before Resend exists.
- Abuse/spam, privacy of screenshots (may show other players' names/bases), retention.

## AFTER PRESSURE TEST (2026-12-03 ~10:40) — plan of record
Reviewer findings (CONFIRMED): bug_reports table + "Report a bug" box + offline queue already exist (001/004 migrations, app.contract:906, cloud.rs) → EXTEND it, no new table. Engine can't capture the WebGPU canvas or the DOM HUD for players (captureCanvas is 2D-only) → screenshot needs engine work (phase 2). No log buffer exists; all actions pass lib.rs:872 → cheap action log. Insert rule has no rate limit → security-definer RPC file_feedback, 10/day/player, drop direct insert. Game client is one request at a time → screenshots later via separate upload endpoint, <400KB. No notification path exists → new Telegram bot (owner creates via BotFather) + notify edge function from DB webhook. Add-on has no log, only last_error → new 'report' action on anki function (device key, 5/day).
Phase 1: lightbulb + 3 kinds + text + auto-context (build, keep, screen, gpuTier, screen size, contract, anki status, last 20 actions) + the save (lets us replay their exact village) + rate limit + Telegram notify + add-on report + 90-day retention.
Phase 2: real screenshot (engine change: WebGPU readback + DOM overlay compose), separate upload.
