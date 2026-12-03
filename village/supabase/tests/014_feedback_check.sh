#!/usr/bin/env bash
# Checks migration 014_feedback.sql on a LOCAL Supabase database at 001-013 (never production):
#   1. a report filed the old way before 014 (it must survive 014 as 'broken');
#   2. 014 applied; tests/014_feedback_test.sql (RPC, caps, rate limit, RLS, notify, retention);
#   3. rollback/014_feedback_down.sql: the public schema dumps exactly as before 014; re-apply 014;
#   4. deferred/015_feedback_rpc_only.sql: the old direct insert is refused, the RPC still works;
#      its rollback lets the old insert in again; 015 left rolled back (as production will be at first).
# Usage: bash village/supabase/tests/014_feedback_check.sh supabase_db_<project>
set -euo pipefail
C=${1:?container name, e.g. supabase_db_feedback-local}
HERE=$(cd "$(dirname "$0")/.." && pwd)
TMP=$(mktemp -d)
qp() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
q() { docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
dump() { docker exec "$C" pg_dump -U supabase_admin -d postgres --schema-only -n public | grep -v '^--' | grep -v '^\\\(un\)\?restrict' | grep -v '^$'; }
fail() { echo "FAIL: $*"; exit 1; }
rc=0

[ "$(q -c "select count(*) from pg_class where relname = 'bots'")" = 1 ] || fail "needs 013 applied"
[ "$(q -c "select count(*) from information_schema.columns where table_name = 'bug_reports' and column_name = 'kind'")" = 0 ] || fail "014 is already applied; start from 013"
[ "$(q -c "select count(*) from public.players where id::text not like '%-4000-8000-0000000000__'")" = 0 ] || fail "the database has real players; local test database only"

U=fbfbfb99-0000-4000-8000-000000000099
as_player() { # sql, as player U (PostgREST's role and claims)
  q -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$U\",\"role\":\"authenticated\"}'; set local role authenticated; $1; commit;"
}
q <<SQL >/dev/null
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
  values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', 'old@feedback.test', '', '{}', '{}', now(), now());
insert into public.players (id) values ('$U') on conflict do nothing;
SQL
as_player "insert into public.bug_reports (player_id, text, save) values ('$U', 'filed before 014', 'v2|1|x@1')" >/dev/null

dump > "$TMP/before.sql"
echo "== apply 014"
qp < "$HERE/migrations/014_feedback.sql" >/dev/null
[ "$(q -c "select kind || '/' || status || '/' || meta::text from public.bug_reports where text = 'filed before 014'")" = 'broken/new/{}' ] \
  || fail "a report from before 014 should read as broken/new/{}"
echo "an old report reads as broken, new, no meta"

echo "== 014 tests"
docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -f - < "$HERE/tests/014_feedback_test.sql" > "$TMP/test.out" 2>&1 || true
grep -E "^(not ok|# )" "$TMP/test.out" || true
echo "014 tests ok: $(grep -c '^ok' "$TMP/test.out")  not ok: $(grep -c '^not ok' "$TMP/test.out")"
grep -q '^not ok' "$TMP/test.out" && rc=1
if grep -qE "^psql:.*error|ERROR:" "$TMP/test.out"; then grep -E "^psql:.*error|ERROR:" "$TMP/test.out" | head -5; rc=1; fi
[ "$(grep -c '^ok' "$TMP/test.out")" -ge 50 ] || { echo "FAIL: too few tests ran"; tail -20 "$TMP/test.out"; rc=1; }

echo "== roll back 014"
qp < "$HERE/rollback/014_feedback_down.sql" >/dev/null
dump > "$TMP/after.sql"
if ! diff -u "$TMP/before.sql" "$TMP/after.sql" > "$TMP/diff.txt"; then
  cat "$TMP/diff.txt"; fail "schema after the 014 rollback differs from before 014"
fi
echo "rollback: schema identical to before 014"
[ "$(q -c "select count(*) from cron.job where jobname like 'feedback-%'")" = 0 ] || fail "rollback left a cron job"
[ "$(q -c "select count(*) from public.bug_reports where text = 'filed before 014'")" = 1 ] || fail "rollback lost a report"
as_player "insert into public.bug_reports (player_id, text) values ('$U', 'old client after rollback')" >/dev/null || fail "old insert after rollback"
echo "old client's insert works after the rollback; reports kept"

echo "== re-apply 014, then 015 (RPC only)"
qp < "$HERE/migrations/014_feedback.sql" >/dev/null
qp < "$HERE/deferred/015_feedback_rpc_only.sql" >/dev/null
if as_player "insert into public.bug_reports (player_id, text) values ('$U', 'after 015')" > "$TMP/015.out" 2>&1; then
  fail "after 015 the old direct insert still works"
fi
grep -q "permission denied" "$TMP/015.out" || { cat "$TMP/015.out"; fail "after 015 expected permission denied"; }
echo "015: the old direct insert is refused (permission denied)"
as_player "select public.file_feedback('idea', 'after 015')" >/dev/null || fail "after 015 the RPC must still work"
[ "$(q -c "select kind from public.bug_reports where text = 'after 015'")" = idea ] || fail "RPC row after 015"
echo "015: file_feedback still files"
qp < "$HERE/rollback/015_feedback_rpc_only_down.sql" >/dev/null
as_player "insert into public.bug_reports (player_id, text) values ('$U', 'after 015 rollback')" >/dev/null || fail "old insert after the 015 rollback"
echo "015 rollback: the old direct insert works again"
dump > "$TMP/with014.sql"
qp < "$HERE/deferred/015_feedback_rpc_only.sql" >/dev/null
qp < "$HERE/rollback/015_feedback_rpc_only_down.sql" >/dev/null
dump > "$TMP/with014b.sql"
diff -u "$TMP/with014.sql" "$TMP/with014b.sql" > /dev/null || fail "015 + its rollback changed the schema"
echo "015 + rollback: schema identical"

q -c "delete from auth.users where id = '$U'" >/dev/null
[ $rc = 0 ] && echo PASS || echo FAIL
exit $rc
