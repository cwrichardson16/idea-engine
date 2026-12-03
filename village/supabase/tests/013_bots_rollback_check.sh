#!/usr/bin/env bash
# Checks migration 013_bots.sql and rollback/013_bots_down.sql on a LOCAL
# Supabase database at migration 010/011/012 (never production): 013 applied,
# a bot raid written, the rollback run; the public schema must then dump
# exactly as before 013. Leaves 013 applied again at the end, ready for
# tests/013_bots_test.sql.
# Usage: bash village/supabase/tests/013_bots_rollback_check.sh supabase_db_<project>
set -euo pipefail
C=${1:?container name, e.g. supabase_db_bots-local}
HERE=$(cd "$(dirname "$0")/.." && pwd)
TMP=$(mktemp -d)
qp() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
q() { docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
dump() { docker exec "$C" pg_dump -U supabase_admin -d postgres --schema-only -n public | grep -v '^--' | grep -v '^\\\(un\)\?restrict' | grep -v '^$'; }
fail() { echo "FAIL: $*"; exit 1; }

[ "$(q -c "select count(*) from pg_proc where proname = 'find_match'")" = 1 ] || fail "needs 010 applied"
[ "$(q -c "select count(*) from pg_class where relname = 'bots'")" = 0 ] || fail "013 is already applied; start from 010-012"
[ "$(q -c "select count(*) from public.players")" = 0 ] || fail "the database has players; local test database only"

dump > "$TMP/before.sql"
echo "apply 013"
qp < "$HERE/migrations/013_bots.sql"
[ "$(q -c "select count(*) from public.bots")" = 120 ] || fail "120 bots expected"

U=eeeeeeee-0000-4000-8000-000000000001
q <<SQL
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
  values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', 'rb@bots.test', '', '{}', '{}', now(), now());
SQL
# The launch step (D4) opens find_match; it gives every player the 3-day shield.
q -c "select public.pvp_launch_shield()" >/dev/null
q -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$U\",\"role\":\"authenticated\"}'; set local role authenticated;
      select public.put_save(p_text => 'v', p_contract => 17, p_base => 0, p_snapshot => '{\"v\":1,\"keep\":2,\"gold\":100,\"grain\":100,\"plan\":[[\"townhall\",2,20,20,0,0]]}'::jsonb);
      select public.find_match(); commit;" >/dev/null
[ "$(q -c "select count(*) from public.raids where bot is not null")" = 1 ] || fail "a bot raid expected"
# A weekly promotion row and a refused player finish, so the rollback meets launch data too.
q -c "update public.pvp_launch set launched_at = now() - interval '8 days'; select public.bots_weekly();" >/dev/null
[ "$(q -c "select count(*) from public.bot_weeks")" = 1 ] || fail "a weekly promotion row expected"

echo "roll back"
qp < "$HERE/rollback/013_bots_down.sql"
dump > "$TMP/after.sql"
if ! diff -u "$TMP/before.sql" "$TMP/after.sql" > "$TMP/diff.txt"; then
  cat "$TMP/diff.txt"; fail "schema after rollback differs from before 013"
fi
echo "rollback: schema identical to before 013"
q -c "delete from auth.users where id = '$U'"

echo "re-apply 013"
qp < "$HERE/migrations/013_bots.sql"
[ "$(q -c "select count(*) from public.bots")" = 120 ] || fail "120 bots expected after re-apply"
echo PASS
