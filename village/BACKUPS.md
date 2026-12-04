# Stonehaven backups (runbook)

Production project `lqcecndhhmbifrxbexne` is on the free plan: `supabase backups list` reports
`pitr_enabled: false` and no backups (checked 2026-12-04). So the database keeps its own,
from migration `supabase/migrations/016_backups.sql`.

## What runs

- **10:00 UTC daily** (pg_cron `backup-daily`): `backup.daily()` copies every row of `players`,
  `saves`, `bases`, `events`, `anki_links` and `anki_days` into `backup.rows` (jsonb, one
  consistent moment), then deletes snapshots older than 14 days.
- **16:00 UTC daily** (pg_cron `backup-health`): `backup.check()` fails the run when the newest
  daily snapshot is 26 hours old or more (visible in `cron.job_run_details`).
- Not backed up: `anki_cards`/`anki_reviews`/`anki_due` (large, rebuilt from Anki by the add-on),
  `raids` and `bug_reports` (logs), secrets (`anki_devices`, `restore_codes`, `anki_codes`).
- Size: about 0.8 MB per snapshot at 1,392 players, ~12 MB kept. It grows with players.
- Only the database owner can see it: the `backup` schema isn't exposed by the API and anon,
  authenticated and service_role have no access (tested).

Every command below runs as-is from `village/` (it is read-only unless it says restore).
`Q` is short for `supabase db query --linked --project-ref lqcecndhhmbifrxbexne`.

## Is it working?

    supabase db query --linked --project-ref lqcecndhhmbifrxbexne "select backup.health()"

`ok: true` means the newest daily snapshot is under 26 hours old. List them:

    Q "select id, kind, taken_at, counts, bytes from backup.snapshots order by taken_at desc"

Did the jobs run?

    Q "select j.jobname, d.status, d.start_time, d.return_message from cron.job_run_details d join cron.job j using (jobid) where j.jobname like 'backup-%' order by d.start_time desc limit 6"

## Before a risky release

    Q "select backup.take('manual')"

A manual snapshot is what restores use by default until the next daily one.

## Restore one player

Find the player id (by name, or by the sign-in email):

    Q "select id, display_name, trophies from public.players where display_name ilike '%name%'"

See what the backup holds for them first (optional):

    Q "select s.id, s.taken_at, r.tbl, r.row from backup.rows r join backup.snapshots s on s.id = r.snap_id where r.player_id = '<id>' and r.tbl in ('saves', 'players') order by s.taken_at desc"

Restore from the newest daily/manual snapshot (one command, one transaction):

    Q "select backup.restore_player('<id>')"

or from a named snapshot: `select backup.restore_player('<id>', <snapshot id>)`.

What it does: the save (version bumped, so an open game gets a conflict and loads the restored
save), the PvP base, name/level/trophies/keep/pvp_on, and every reward event applied since the
snapshot is marked pending again so the player gets it back. Their Anki link is put back only if
it is missing; add `, null, true` to overwrite it too (`restore_player('<id>', null, true)`).
Nothing is deleted: a save made after the snapshot by a player who had none then is kept.

## Restore everyone

    Q "select backup.restore_all()"

restore_all overwrites every player's progress made since the snapshot; the undo snapshot (below) can reverse it.

or `select backup.restore_all(<snapshot id>)`. One transaction: all players or none. It reports
how many players and saves were restored and how many accounts were deleted since (skipped).

## Undo a restore

Every restore first takes a `pre-restore` snapshot and returns its id as `undo_snapshot`:

    Q "select backup.restore_player('<id>', <undo_snapshot>)"     -- or restore_all(<undo_snapshot>)

## Copy a snapshot off the database

The backups live in the same database: if the project itself is lost, so are they. To keep one
elsewhere (e.g. before a big migration):

    supabase db query --linked --project-ref lqcecndhhmbifrxbexne -o json "select tbl, player_id, row from backup.rows where snap_id = <id>" > snapshot-<id>.json

Keep that file out of git (it holds player data).

## Applying 016 to production (needs Conner's OK)

Apply the file as one migration named `016_backups` (Supabase MCP `apply_migration`, or the SQL
editor wrapped in `begin; … commit;` plus the `supabase_migrations.schema_migrations` row). It
only adds the `backup` schema and two cron jobs; no player table changes. Then:

    Q "select backup.daily()"     -- the first snapshot now, not tomorrow
    Q "select backup.health()"    -- ok: true

Rollback: `supabase/rollback/016_backups_down.sql` (removes the jobs and the schema, with every
snapshot). Local check: `bash supabase/tests/016_backups_check.sh supabase_db_<local project> [api_url anon_key]`
on a local stack at 001-014.
