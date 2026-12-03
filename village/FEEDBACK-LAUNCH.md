# Feedback launch: production rollout (branch claude/feedback)

What ships (FEEDBACK-SPEC.md, "AFTER PRESSURE TEST — plan of record", phase 1):
- Game: a lightbulb beside Settings opens a panel (Something's broken / I have an idea / This could be
  better, a text box, Send, "Thanks, we got it"). Nothing pauses. The report is queued and sent when
  signed in; offline it waits and retries by itself every 15 s. It carries the save (as the old bug box did)
  and a small `meta`: build, Keep level, screen, GPU tier, screen size, save contract, cloud step and the
  last 20 action NAMES (no arguments, no typed text, never card contents). Settings' old "Report a bug"
  box is now a "Send feedback" button that opens the same panel. Save format unchanged (v20).
- Server: migration 014 (bug_reports gets kind / meta / status / notified_at; `file_feedback` RPC; a guard
  on every insert: 10 a day per player, 5 of them from the Anki add-on, 2,000 characters, server-set time;
  a ping to notify-feedback for 'broken'; a daily digest job; 90-day retention; `anki_addon_seen`).
- Edge functions: `notify-feedback` (new: Telegram alert now for broken, daily digest for the rest) and
  `anki` (new `report` action; records the add-on's version in `anki_links.info`).
- Anki add-on v4: Tools > "Stonehaven: Report a problem...", and it sends its version on every call
  (so `anki_links.info.addon_version` unset = v3 or older).

Production project: `lqcecndhhmbifrxbexne`. Never `supabase db push` / `db reset`. Never print
TELEGRAM_BOT_TOKEN, TELEGRAM_CHAT_ID or the shared secret.

Do the steps in this order. Each step is safe with what is live before it.

## 0. Before

- `list_migrations` ends at 013; `select max(contract) from public.saves` = 20.
- `select name from pg_available_extensions where name in ('pg_cron', 'pg_net')` → both (free tier has them).
- Retention deletes reports older than 90 days from the first 09:30 UTC run. Look first:
  `select count(*) from public.bug_reports where at < now() - interval '90 days'`. If any should be kept,
  export them now (SQL editor → download CSV of `select * from public.bug_reports`).
- TELEGRAM_BOT_TOKEN and TELEGRAM_CHAT_ID are already set (`supabase secrets list --project-ref
  lqcecndhhmbifrxbexne` shows the names, never the values).

## 1. The shared secret (function secret + Vault)

The database calls notify-feedback with a shared secret header; the function refuses everyone else.
Make one and put it in both places without printing it (needs the database connection string from the
dashboard, Settings → Database, in `DB_URL`):

```
S=$(openssl rand -hex 32)
supabase secrets set NOTIFY_FEEDBACK_SECRET="$S" --project-ref lqcecndhhmbifrxbexne
psql "$DB_URL" -v s="$S" -c "select vault.create_secret(:'s', 'notify_feedback_secret')"
psql "$DB_URL" -c "select vault.create_secret('https://lqcecndhhmbifrxbexne.supabase.co/functions/v1/notify-feedback', 'notify_feedback_url')"
unset S
```

Check: `select name from vault.secrets where name like 'notify_feedback_%'` → 2 rows (names only).
Rollback: `delete from vault.secrets where name like 'notify_feedback_%'` and
`supabase secrets unset NOTIFY_FEEDBACK_SECRET`. Without them nothing is sent and reports still file.

## 2. Edge function notify-feedback (`supabase/functions/notify-feedback`)

`supabase functions deploy notify-feedback --project-ref lqcecndhhmbifrxbexne --no-verify-jwt`
(the database calls it without a user's JWT; the shared secret is its lock).

Check after:
- `curl -s -X POST https://lqcecndhhmbifrxbexne.supabase.co/functions/v1/notify-feedback -d '{"mode":"test"}'`
  → 401 `{"error":"who are you?"}` (no secret: refused). Function logs: no boot error.
- Send one test alert: see "Send one test alert" below (needs step 3 for the SQL way).

Rollback: `supabase functions delete notify-feedback --project-ref lqcecndhhmbifrxbexne`. Pings then get
404 and are dropped; reports still file.

## 3. Migration 014 (`supabase/migrations/014_feedback.sql`)

Apply the file as one migration named `014_feedback` (Supabase MCP `apply_migration`, or the SQL editor;
one script). Additive: four columns with defaults (old rows read 'broken' / '{}' / 'new'), new functions,
two triggers, two cron jobs. The live game (old client) keeps working: its direct insert is still allowed
(now capped by the guard). The live `anki` function doesn't call anything new.

Check after:
- `select column_name, column_default from information_schema.columns where table_name = 'bug_reports'
  and column_name in ('kind','meta','status','notified_at')` → 4 rows.
- `select jobname, schedule from cron.job where jobname like 'feedback-%'` → feedback-digest `0 15 * * *`
  (8 am Utah), feedback-retention `30 9 * * *`.
- `select has_function_privilege('authenticated', 'public.file_feedback(text,text,jsonb,text)', 'execute'),
  has_function_privilege('anon', 'public.file_feedback(text,text,jsonb,text)', 'execute'),
  has_function_privilege('authenticated', 'public.feedback_ping(jsonb)', 'execute'),
  has_function_privilege('authenticated', 'public.anki_addon_seen(uuid,int,bigint)', 'execute')`
  → true, false, false, false.
- `select policyname, cmd from pg_policies where tablename = 'bug_reports'` → only "file a bug", INSERT.
- `get_advisors` (security): nothing new.
- Send one test alert (below) → it arrives in Telegram.

Rollback: `supabase/rollback/014_feedback_down.sql` (one transaction; the public schema dumps exactly as
before 014, checked locally). It drops kind / meta / status / notified_at WITH their data (text and saves
stay); export first if the metadata matters. pg_net and pg_cron stay installed (harmless).
If step 5 is live, roll the game back first (the new client calls `file_feedback`).

## 4. Edge function anki (`supabase/functions/anki`)

`supabase functions deploy anki --project-ref lqcecndhhmbifrxbexne` (deploy it the way it is deployed
today; nothing about its JWT setting changes). New: the `report` action and recording `addon_version`.
Old add-ons (v3) send no version and no reports: everything they do works as before (test_server.py: 138/138
on the new function).

Check after: `POST …/functions/v1/anki` with `{"action":"report","key":"x.y","text":"t"}` and the publishable
key → 401 "this add-on isn't linked any more"; a linked tester keeps syncing (`anki_days.updated_at` moves).
Rollback: redeploy the function from main (`git checkout origin/main -- village/supabase/functions/anki`,
deploy, restore the branch's copy).

## 5. The game (release build), and with it add-on v4

ASK THE OWNER FIRST (production deploy), and separately about publishing add-on v4: the release folder
carries `/stonehaven.ankiaddon` and `/stonehaven-addon.json` (version 4); once deployed, every installed
add-on shows "A new Stonehaven version is ready" within a day.
- Owner says yes to v4: deploy the folder as built.
- Not yet: before deploying, put the live v3 files back into the folder
  (`curl -fsSo target/release-dist/stonehaven.ankiaddon https://stonehaven-spike.vercel.app/stonehaven.ankiaddon`,
  same for `stonehaven-addon.json`; check it says `"version": 3`).

`cd village && EXACT=~/Projects/exact PATH="$HOME/.bun/bin:$HOME/.cargo/bin:$PATH" tools/release-build.sh`
→ must print `ok`. Deploy with the usual steps (STATE.md "DEPLOY STEPS": rsync release-dist, never
web-dist; `vercel deploy --prod`; live `app.wasm` md5 = release-dist).

Check after (in Chrome, then on a phone held sideways):
- The lightbulb is beside the gear; it opens the panel; pick "I have an idea", type "launch check", Send →
  "Thanks, we got it". Then `select kind, text, meta from public.bug_reports order by id desc limit 1` →
  idea, the text, and meta with `build` = the commit, `keep`, `screen`, `gpu_tier`, `screen_size`,
  `save_contract` 20, `actions`, `source` game, `server.anki_linked`.
- Send one "Something's broken" ("launch check, ignore") → a Telegram message within a minute.
- Ideas wait for the 8 am digest (or run it now: `select public.feedback_ping('{"mode":"digest"}')`).
Rollback: redeploy the previous release folder (the old client uses the old insert, still open).

## 6. Later: 015, the RPC as the only way in. DO NOT APPLY until no pre-feedback client can be open (forced reload by version)

**DO NOT APPLY until no pre-feedback client can be open (forced reload by version).** The game has no
forced reload by version today, so this step waits for one to ship (a minimum build the server names;
an older tab reloads itself). A quiet period is not enough: a tab left open for a week is still an old client.

Why it matters: after 015 the old client's direct insert gets 401/403. The old cloud.rs (2d0eb17,
lines 186-191 and 415-423) reads that as a sign-in failure, signs in again, re-sends the same report and
gets 401/403 again, forever. It never gets back to uploading the save, so that player's village stops
saving to the cloud. Until 015 is applied, 014's guard trigger caps the old path (2,000 characters,
10 a day, server-stamped), so leaving it open is safe.

When the forced reload has shipped and had time to land (`select count(*) from public.bug_reports
where at > now() - interval '2 days' and meta = '{}'` → 0, no old-client reports lately): move
`supabase/deferred/015_feedback_rpc_only.sql` into `supabase/migrations/` and apply it as
`015_feedback_rpc_only`. It drops the "file a bug" policy and the direct insert/update/delete grants.
Check: `select count(*) from pg_policies where tablename = 'bug_reports'` → 0; a new report from the game
still files. Rollback: `supabase/rollback/015_feedback_rpc_only_down.sql`.

## Send one test alert

After steps 1-3, in the SQL editor (or MCP `execute_sql`):
```
select public.feedback_ping('{"mode":"test"}');            -- returns a request id (null: Vault not set up)
select status_code, content::text from net._http_response order by id desc limit 1;  -- a few seconds later
```
→ 200 `{"ok":true,"sent":1}` and Telegram shows "✅ Stonehaven feedback alerts work. (test message)".
503 "not set up: TELEGRAM_… missing" names a missing secret; 401 means the Vault secret and the function's
NOTIFY_FEEDBACK_SECRET differ (redo step 1); 502 is Telegram's answer (wrong chat id, bot blocked).

## Day to day

- Read reports: `select id, at, kind, status, text, meta from public.bug_reports order by id desc`.
  Mark them: `update public.bug_reports set status = 'fixed' where id = …` ('new', 'seen', 'fixed', 'wontfix').
- Replay a village: the report's `save` is the device's kept save (`v2|ms|town@wall`), as before.
- A broken alert that failed (Telegram down) has `notified_at` null and goes out in the next digest.
- Which add-on players run: `select info->>'addon_version', count(*) from public.anki_links group by 1`
  (null = v3 or older).

## Tests (local stack and mocks only; never production)

- `supabase/tests/mini_feedback_sb.sh` on the mini: 014 over 001-013 (an old report survives as broken),
  `014_feedback_test.sql` (RPC, caps, rate limit, RLS, notify ping, retention, add-on version), the rollback
  (schema identical), 015 and its rollback, `feedback_e2e.sh` (the game's RPC and the old insert over HTTP,
  the anki function's version and report, notify-feedback's refusals), and test_server.py.
- `deno test supabase/functions/notify-feedback` (Telegram mocked), `deno test supabase/functions/anki`.
- `python3 -m unittest discover -s anki-addon/tests`.
- `tools/mini-test.sh . test-rust` and `tools/mini-test.sh . test web app.test.contract` (the "Feedback:" tests).
