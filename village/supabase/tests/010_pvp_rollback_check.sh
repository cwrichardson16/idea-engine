#!/usr/bin/env bash
# Checks rollback/010_pvp_down.sql on a LOCAL Supabase database that is at
# migration 009 (never production): an old client's save, then 010 applied,
# PvP data written, the rollback run; the public schema must then dump exactly
# as before 010, the old client's save must be intact and the old RPCs must work.
# Usage: bash village/supabase/tests/010_pvp_rollback_check.sh supabase_db_<project>
set -euo pipefail
C=${1:?container name, e.g. supabase_db_mp-s1a-local}
HERE=$(cd "$(dirname "$0")/.." && pwd)
TMP=$(mktemp -d)
# Migrations and the rollback run as postgres, as they do on Supabase.
qp() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
q() { docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
dump() { docker exec "$C" pg_dump -U supabase_admin -d postgres --schema-only -n public | grep -v '^--' | grep -v '^\\\(un\)\?restrict' | grep -v '^$'; }
fail() { echo "FAIL: $*"; exit 1; }

if [ "$(q -c "select count(*) from pg_proc where proname = 'find_match'")" != 0 ]; then
  fail "the database already has 010 applied; start from 001-009"
fi
if [ "$(q -c "select count(*) from public.players")" != 0 ]; then
  fail "the database has players; local test database only"
fi

U1=11111111-0000-4000-8000-000000000001  # an old client, before 010
U2=22222222-0000-4000-8000-000000000001  # PvP players after 010
U3=33333333-0000-4000-8000-000000000001
claims() { echo "{\"sub\":\"$1\",\"role\":\"authenticated\"}"; }
as() { # as <uid> <sql>: runs one statement as that player
  q -c "begin; set local \"request.jwt.claims\" = '$(claims "$1")'; set local role authenticated; $2; commit;" | grep -v '^\(BEGIN\|SET\|COMMIT\)$'
}

q <<SQL
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
  select u::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', u || '@rollback.test', '', '{}', '{}', now(), now()
  from unnest(array['$U1', '$U2', '$U3']) u;
SQL
as "$U1" "select public.put_save(p_text => 'old village text', p_contract => 17, p_base => 0, p_tz => -420)" >/dev/null
q -c "insert into public.events (player_id, kind, n, source, day) values ('$U1', 'review', 5, 'anki', 1)"
BEFORE_SAVE=$(q -c "select md5(text) || ':' || version || ':' || contract from public.saves where player_id = '$U1'")
dump > "$TMP/before.sql"

echo "applying 010"
qp < "$HERE/migrations/010_pvp.sql"
SNAP='{"v":1,"keep":3,"gold":30000,"grain":30000,"plan":[["townhall",3,20,20,0,0],["goldstorage",1,10,10,0,0],["cannon",1,15,15,0,0]],"walls":[],"traps":[],"levels":{"troops":{"fighter":1}}}'
for u in "$U2" "$U3"; do
  as "$u" "select public.put_save(p_text => 'pvp village', p_contract => 17, p_base => 0, p_snapshot => '$SNAP'::jsonb)" >/dev/null
done
q -c "update public.players set last_seen = now() - interval '10 minutes' where id = '$U3'"
RAID=$(as "$U2" "select public.find_match() ->> 'raid'")
[ -n "$RAID" ] || fail "no match found while writing PvP data"
as "$U2" "select public.begin_raid('$RAID')" >/dev/null
q -c "update public.raids set fight_at = now() - interval '3 minutes' where id = '$RAID'"
as "$U2" "select public.finish_raid('$RAID', '{\"steps\":3000,\"destroyed\":[0,1,2],\"loot\":[[0,3000,0],[1,3000,0]],\"drops\":[{\"at\":0,\"troop\":\"fighter\",\"x\":18,\"z\":18}]}'::jsonb) ->> 'stars'" >/dev/null
echo "PvP rows written: raids=$(q -c 'select count(*) from public.raids') bases=$(q -c 'select count(*) from public.bases') raid events=$(q -c 'select count(*) from public.events where raid_id is not null')"

echo "rolling back"
qp < "$HERE/rollback/010_pvp_down.sql"
dump > "$TMP/after.sql"
if ! diff -u "$TMP/before.sql" "$TMP/after.sql"; then fail "the public schema after the rollback differs from before 010"; fi
echo "ok - public schema after rollback == before 010 ($(wc -l < "$TMP/after.sql") lines)"

[ "$(q -c "select md5(text) || ':' || version || ':' || contract from public.saves where player_id = '$U1'")" = "$BEFORE_SAVE" ] || fail "old save changed"
echo "ok - the old client's save is intact"
STATE=$(as "$U1" "select public.get_state(p_tz => -420)")
echo "$STATE" | grep -q '"text": "old village text"' || fail "old get_state: $STATE"
echo "$STATE" | grep -q '"kind": "review"' || fail "old get_state lost the event: $STATE"
echo "ok - old get_state(p_tz) returns the save and its events"
PUT=$(as "$U1" "select public.put_save('old village text 2', 17, 1, '{}', -420)")
echo "$PUT" | grep -q '"ok": true' || fail "old put_save: $PUT"
echo "ok - old put_save (5 args) saves: $PUT"
q -c "select public.anki_commit('$U1', 0, '{}'::jsonb)" >/dev/null
echo "ok - anki_commit (007 body) still runs"
[ "$(q -c "select count(*) from pg_proc where proname like 'pvp%' or proname in ('find_match','begin_raid','finish_raid','settle_expired','lock_player_events')")" = 0 ] || fail "010 functions left"
echo "ok - no 010 functions left"
echo "PvP events kept as plain rows: $(q -c "select count(*) from public.events where kind in ('loot_gold','loot_grain','lost_gold','lost_grain','trap')")"

q -c "delete from auth.users where email like '%@rollback.test'"
rm -rf "$TMP"
echo "PASS"
