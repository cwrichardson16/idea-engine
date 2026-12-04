#!/usr/bin/env bash
# Checks migration 016_backups.sql on a LOCAL Supabase database at 001-014 (never production):
#   1. seed three players (saves through put_save, events, a base, an Anki link); apply 016;
#   2. a backup runs (the function, and pg_cron itself on a one-minute job) and copies every row;
#   3. health: ok when fresh, stale (and backup.check() fails) at 26 hours;
#   4. restore one player after a bad save: save, base, link, events back; the other player untouched;
#      an open game's next put_save gets a conflict carrying the restored save; the undo snapshot works;
#   5. restore all; 6. retention deletes snapshots older than 14 days (and their rows), keeps newer;
#   7. anon / authenticated / service_role can't read or call anything in backup (SQL and REST);
#   8. rollback/016_backups_down.sql: public schema identical, jobs gone; 016 re-applied.
# Usage: bash village/supabase/tests/016_backups_check.sh supabase_db_<project> [api_url anon_key]
set -euo pipefail
C=${1:?container name, e.g. supabase_db_backups-local}
API=${2:-}
ANON=${3:-}
HERE=$(cd "$(dirname "$0")/.." && pwd)
TMP=$(mktemp -d)
qp() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
dump() { docker exec "$C" pg_dump -U supabase_admin -d postgres --schema-only -n public | grep -v '^--' | grep -v '^\\\(un\)\?restrict' | grep -v '^$'; }
pass=0
fail() { echo "FAIL: $*"; exit 1; }
eq() { # description, sql, expected
  local got; got=$(qp -c "$2" 2>&1) || true
  [ "$got" = "$3" ] || fail "$1: expected [$3], got [$got]"
  echo "ok - $1"; pass=$((pass + 1))
}
refused() { # description, role, sql
  if docker exec -i "$C" psql -U postgres -d postgres -X -q -At -c "begin; set local role $2; $3; commit;" > "$TMP/r.out" 2>&1; then
    fail "$1: $2 was allowed: $(cat "$TMP/r.out")"
  fi
  grep -q "permission denied" "$TMP/r.out" || fail "$1: expected permission denied, got $(cat "$TMP/r.out")"
  echo "ok - $1"; pass=$((pass + 1))
}

[ "$(qp -c "select count(*) from information_schema.columns where table_name = 'bug_reports' and column_name = 'kind'")" = 1 ] || fail "needs 014 applied"
[ "$(qp -c "select count(*) from pg_namespace where nspname = 'backup'")" = 0 ] || fail "016 is already applied; start from 014"
[ "$(qp -c "select count(*) from public.players where id::text not like '%-4000-8000-0000000000__'")" = 0 ] || fail "the database has real players; local test database only"

A=bcbcbc01-0000-4000-8000-000000000001
B=bcbcbc02-0000-4000-8000-000000000002
G=bcbcbc03-0000-4000-8000-000000000003  # deleted after the backup
as() { # player, sql (PostgREST's role and claims)
  qp -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$1\",\"role\":\"authenticated\"}'; set local role authenticated; $2; commit;"
}
for U in $A $B $G; do
  qp -c "insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
         values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', '$U@backup.test', '', '{}', '{}', now(), now())" >/dev/null
done
as $A "select public.put_save('v2|A good save', 7, 0)" >/dev/null
as $A "select public.put_save('v2|A good save 2', 7, 1)" >/dev/null
as $B "select public.put_save('v2|B save', 7, 0)" >/dev/null
as $G "select public.put_save('v2|G save', 7, 0)" >/dev/null
qp >/dev/null <<SQL
update public.players set trophies = 120, keep = 3, display_name = 'Alice' where id = '$A';
insert into public.events (player_id, kind, n, applied) values ('$A', 'review', 5, true), ('$A', 'review', 2, false), ('$B', 'review', 9, true);
insert into public.bases (player_id, save_version, keep, plan, gold, grain) values ('$A', 2, 3, '[["keep",3,0,0,0,0]]', 500, 400);
insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour, baseline, info)
  values ('$A', 1700000000000, 19000, -420, 4, '{"reviews": 11}', '{"addon_version": 5}');
SQL

dump > "$TMP/before.sql"
echo "== apply 016"
qp < "$HERE/migrations/016_backups.sql" >/dev/null
eq "both cron jobs scheduled" "select string_agg(jobname || ' ' || schedule || ' ' || command, ' | ' order by jobname) from cron.job where jobname like 'backup-%'" \
  "backup-daily 0 10 * * * select backup.daily() | backup-health 0 16 * * * select backup.check()"
eq "health before any backup: not ok" "select backup.health() ->> 'ok'" "false"

echo "== a backup runs"
eq "daily() takes snapshot 1, deletes nothing" "select backup.daily()::text" '{"deleted": 0, "snapshot": 1}'
eq "every live row copied" "select (select counts from backup.snapshots where id = 1) = jsonb_build_object(
    'players', (select count(*) from public.players), 'saves', (select count(*) from public.saves),
    'bases', (select count(*) from public.bases), 'events', (select count(*) from public.events),
    'anki_links', (select count(*) from public.anki_links), 'anki_days', (select count(*) from public.anki_days))
  and (select count(*) from backup.rows where snap_id = 1 and tbl = 'saves') = 3" "t"
eq "the save text is in the backup" "select row ->> 'text' from backup.rows where snap_id = 1 and tbl = 'saves' and player_id = '$A'" "v2|A good save 2"
eq "health ok after a backup" "select backup.health() ->> 'ok'" "true"

# pg_cron itself runs a job (a one-minute copy of the daily command), then it's removed.
qp -c "select cron.schedule('backup-cron-proof', '* * * * *', \$\$select backup.take('manual')\$\$)" >/dev/null
for i in $(seq 1 30); do
  [ "$(qp -c "select count(*) from cron.job_run_details d join cron.job j on j.jobid = d.jobid where j.jobname = 'backup-cron-proof' and d.status = 'succeeded'")" -ge 1 ] && break
  sleep 5
done
qp -c "select cron.unschedule('backup-cron-proof')" >/dev/null
eq "pg_cron ran a backup job and it succeeded" "select count(*) > 0 from backup.snapshots where kind = 'manual'" "t"
qp -c "delete from backup.snapshots where kind = 'manual'" >/dev/null

echo "== health goes stale at 26 hours"
qp -c "update backup.snapshots set taken_at = now() - interval '26 hours 1 minute' where id = 1" >/dev/null
eq "health not ok at 26h" "select backup.health() ->> 'ok'" "false"
if qp -c "select backup.check()" > "$TMP/check.out" 2>&1; then fail "backup.check() passed on a stale backup"; fi
grep -q "backup is stale" "$TMP/check.out" || fail "backup.check(): $(cat "$TMP/check.out")"
echo "ok - backup.check() fails when stale (cron marks the run failed)"; pass=$((pass + 1))
qp -c "update backup.snapshots set taken_at = now() - interval '25 hours' where id = 1" >/dev/null
eq "health ok at 25h" "select backup.health() ->> 'ok'" "true"

echo "== restore one player"
# A bad release: A's save is corrupted, a review is applied into it, the base and the link are lost.
as $A "select public.put_save('v2|CORRUPT', 7, 2, (select array_agg(id) from public.events where player_id = '$A' and not applied))" >/dev/null
qp -c "update public.players set trophies = 0 where id = '$A'; delete from public.bases where player_id = '$A'; delete from public.anki_links where player_id = '$A';" >/dev/null
as $B "select public.put_save('v2|B later save', 7, 1)" >/dev/null
qp -c "delete from auth.users where id = '$G'" >/dev/null
eq "A is corrupt before the restore" "select text || ' v' || version from public.saves where player_id = '$A'" "v2|CORRUPT v3"
eq "restore_player(A)" "select backup.restore_player('$A') - 'undo_snapshot' - 'player'" \
  '{"restored": ["players", "saves", "bases", "anki_links"], "from_snapshot": 1, "events_reapplied": 0, "events_unapplied": 1}'
eq "A's save is back, version bumped past the live one" "select text || ' v' || version from public.saves where player_id = '$A'" "v2|A good save 2 v4"
eq "A's trophies, base and link are back" "select (select trophies from public.players where id = '$A') || ' ' || (select gold from public.bases where player_id = '$A') || ' ' || (select baseline::text from public.anki_links where player_id = '$A')" '120 500 {"reviews": 11}'
eq "the review applied into the bad save is pending again" "select string_agg(n || ':' || applied, ',' order by id) from public.events where player_id = '$A'" "5:true,2:false"
eq "B untouched" "select text || ' v' || version from public.saves where player_id = '$B'" "v2|B later save v2"
eq "an open game's next save (base 3) gets a conflict with the restored save" \
  "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$A\",\"role\":\"authenticated\"}'; set local role authenticated; select public.put_save('v2|stale tab', 7, 3) ->> 'text'; commit;" "v2|A good save 2"
eq "a pre-restore snapshot holds the corrupt save" "select row ->> 'text' from backup.rows r join backup.snapshots s on s.id = r.snap_id where s.kind = 'pre-restore' and r.tbl = 'saves' and r.player_id = '$A'" "v2|CORRUPT"
U1=$(qp -c "select id from backup.snapshots where kind = 'pre-restore'")
eq "undo: restore_player(A, pre-restore snapshot) brings the corrupt save back" "select backup.restore_player('$A', $U1) ->> 'events_reapplied'; select text from public.saves where player_id = '$A'" "1
v2|CORRUPT"
eq "undo: the review the corrupt save already holds is applied again (not granted twice)" "select string_agg(n || ':' || applied, ',' order by id) from public.events where player_id = '$A'" "5:true,2:true"
got=$(qp -c "select backup.restore_player('bcbcbc09-0000-4000-8000-000000000009')" 2>&1 | head -1) || true
[ "$got" = "ERROR:  player bcbcbc09-0000-4000-8000-000000000009 is not in backup 1" ] || fail "missing player: $got"
echo "ok - a player missing from the backup is refused"; pass=$((pass + 1))
eq "the latest daily/manual snapshot is the default (pre-restore ones are not)" "select backup.pick(null)" "1"

echo "== restore all"
# An event made after the snapshot, applied into the live save: after a restore it is pending.
as $B "select public.put_save('v2|B later save 2', 7, 2)" >/dev/null
qp -c "insert into public.events (player_id, kind, n, applied) values ('$B', 'review', 4, true)" >/dev/null
EV() { qp -c "select string_agg(player_id::text || n || ':' || applied, ',' order by id) from public.events where player_id in ('$A', '$B')"; }
BEFORE=$(EV)
eq "restore_all()" "select backup.restore_all() - 'undo_snapshot'" \
  '{"saves": 2, "players": 2, "from_snapshot": 1, "events_reapplied": 0, "events_unapplied": 2, "skipped_deleted_accounts": 1}'
eq "after restore_all: A's review and B's newer review are pending, the rest as in the backup" "select string_agg(n || ':' || applied, ',' order by id) from public.events where player_id in ('$A', '$B')" "5:true,2:false,9:true,4:false"
UA=$(qp -c "select id from backup.snapshots where kind = 'pre-restore' order by id desc limit 1")
eq "undo restore_all re-applies the 2 events the undo snapshot had applied" "select backup.restore_all($UA) ->> 'events_reapplied'" "2"
eq "undo round trip: every event's applied flag is exactly as before restore_all" "select '$(EV)' = '$BEFORE'" "t"
eq "undo round trip: saves as before restore_all" "select string_agg(text, ',' order by text) from public.saves where player_id in ('$A', '$B')" "v2|B later save 2,v2|CORRUPT"
qp -c "select backup.restore_all()" >/dev/null
eq "A and B both back to the backup" "select string_agg(text, ',' order by text) from public.saves where player_id in ('$A', '$B')" "v2|A good save 2,v2|B save"

echo "== a NOT NULL DEFAULT column added after the snapshot"
qp -c "alter table public.bases add column flair text not null default 'plain'; alter table public.anki_links add column tier int not null default 1; alter table public.saves add column note text not null default '';" >/dev/null
qp -c "delete from public.bases where player_id = '$A'; delete from public.anki_links where player_id = '$A';" >/dev/null
eq "restore_player still restores base and link (new columns take defaults)" "select backup.restore_player('$A', 1) -> 'restored'; select flair || ' ' || (select tier from public.anki_links where player_id = '$A') from public.bases where player_id = '$A'" '["players", "saves", "bases", "anki_links"]
plain 1'
eq "restore_all still succeeds" "select backup.restore_all(1, true) ->> 'players'" "2"
qp -c "alter table public.bases drop column flair; alter table public.anki_links drop column tier; alter table public.saves drop column note;" >/dev/null

echo "== retention: 14 days"
qp >/dev/null <<SQL
insert into backup.snapshots (kind, taken_at) values ('daily', now() - interval '15 days'), ('daily', now() - interval '13 days');
insert into backup.rows (snap_id, tbl, player_id, row)
  select s.id, 'saves', '$A', '{}' from backup.snapshots s where s.taken_at < now() - interval '12 days';
SQL
OLD=$(qp -c "select id from backup.snapshots where taken_at < now() - interval '14 days'")
eq "daily() deletes the 15-day-old snapshot only" "select backup.daily() ->> 'deleted'" "1"
eq "its rows are gone too; the 13-day one and its rows stay" "select (select count(*) from backup.rows where snap_id = $OLD) || ' ' || (select count(*) from backup.snapshots where taken_at between now() - interval '14 days' and now() - interval '12 days') || ' ' || (select count(*) from backup.rows r join backup.snapshots s on s.id = r.snap_id where s.taken_at between now() - interval '14 days' and now() - interval '12 days')" "0 1 1"

echo "== nobody else can read it"
for R in anon authenticated service_role; do
  refused "$R can't read backup.rows" $R "select count(*) from backup.rows"
  refused "$R can't call backup.health()" $R "select backup.health()"
  refused "$R can't call backup.restore_all()" $R "select backup.restore_all()"
done
if [ -n "$API" ]; then
  code=$(curl -s -o "$TMP/rest.out" -w '%{http_code}' "$API/rest/v1/rows?select=row" -H "apikey: $ANON" -H "Accept-Profile: backup")
  [ "$code" = 406 ] || fail "REST with Accept-Profile: backup answered $code: $(cat "$TMP/rest.out")"
  echo "ok - REST refuses the backup schema ($code: $(head -c 120 "$TMP/rest.out"))"; pass=$((pass + 1))
fi

echo "== rollback"
qp < "$HERE/rollback/016_backups_down.sql" >/dev/null
dump > "$TMP/after.sql"
diff -u "$TMP/before.sql" "$TMP/after.sql" || fail "public schema after the 016 rollback differs from before 016"
echo "ok - rollback: public schema identical to before 016"; pass=$((pass + 1))
eq "rollback removed the jobs and the schema" "select (select count(*) from cron.job where jobname like 'backup-%') + (select count(*) from pg_namespace where nspname = 'backup')" "0"
qp < "$HERE/migrations/016_backups.sql" >/dev/null
eq "016 re-applies cleanly" "select count(*) from cron.job where jobname like 'backup-%'" "2"
echo "all $pass checks passed"
