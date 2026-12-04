#!/usr/bin/env bash
# The friends board end to end: the real web build against a LOCAL Supabase stack with
# migration 019 (never production). Makes two players (Ada, Bea) through the stack's
# auth admin API, gives them known friend codes, trophies and study minutes, runs
# friends_local.test.contract (Ada asks Bea by code, Bea accepts, Ada sees the ranking
# and removes Bea), then checks the database: no link left, both saved villages, and
# put_save never touched by friends. Deletes both players at the end.
# Usage (from village/):
#   STONEHAVEN_SUPA_URL=http://127.0.0.1:<port> STONEHAVEN_SUPA_KEY=<local publishable key> \
#   SUPA_SERVICE_KEY=<local service role key> bash supabase/tests/friends_local.sh supabase_db_<project>
set -euo pipefail
C=${1:?container name, e.g. supabase_db_friends-local}
case "${STONEHAVEN_SUPA_URL:-}" in
  http://127.0.0.1:*|http://localhost:*) ;;
  *) echo "refusing: STONEHAVEN_SUPA_URL must be a local stack"; exit 1 ;;
esac
: "${STONEHAVEN_SUPA_KEY:?the publishable key of the local stack}"
: "${SUPA_SERVICE_KEY:?the service role key of the local stack}"
export STONEHAVEN_SUPA_URL STONEHAVEN_SUPA_KEY
q() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 -c "$1"; }
fail() { echo "FAIL: $*"; exit 1; }
[ "$(q "select count(*) from pg_proc where proname = 'friends_board'")" = 1 ] || fail "needs 019 applied"
[ "$(q "select count(*) from public.players")" -le 2 ] || fail "the database has other players; local test database only"

mk() { # email password -> id
  curl -sf -X POST "$STONEHAVEN_SUPA_URL/auth/v1/admin/users" -H "apikey: $SUPA_SERVICE_KEY" -H "authorization: Bearer $SUPA_SERVICE_KEY" \
    -H 'content-type: application/json' -d "{\"email\":\"$1\",\"password\":\"$2\",\"email_confirm\":true}" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])'
}
gone() { q "delete from auth.users where email in ('friends-ada@local.test', 'friends-bea@local.test')" >/dev/null; }
gone
trap gone EXIT
A=$(mk friends-ada@local.test friends-local-pw-ada)
B=$(mk friends-bea@local.test friends-local-pw-bea)
T=$(q "select floor((extract(epoch from now()) - 4 * 3600) / 86400)::int")
q "insert into public.players (id, display_name, trophies) values ('$A', 'Ada Local', 120), ('$B', 'Bea Local', 340)
     on conflict (id) do update set display_name = excluded.display_name, trophies = excluded.trophies;
   insert into public.friend_codes (player_id, code) values ('$A', 'ADAAA2'), ('$B', 'BEAAA3');
   insert into public.anki_days (player_id, day, credited_ms) values ('$B', $T, 1800000), ('$B', $T - 3, 900000), ('$B', $T - 9, 9000000)" >/dev/null
echo "players: Ada $A, Bea $B"
PUT_BEFORE=$(q "select md5(string_agg(pg_get_functiondef(oid), '' order by oid)) from pg_proc where proname = 'put_save'")

bun exact.mjs test web supabase/tests/friends_local.test.contract

echo "== the database after"
[ "$(q "select count(*) from public.friends")" = 0 ] || fail "a link is left after remove"
echo "ok - Bea was removed: no friends row left"
[ "$(q "select count(*) from public.friend_tries where player_id = '$A' and ok")" = 1 ] || fail "Ada's one code try"
echo "ok - Ada's add was one counted try"
[ "$(q "select count(*) from public.saves where player_id in ('$A', '$B')")" = 2 ] || fail "both villages saved"
echo "ok - both villages saved as usual"
[ "$(q "select md5(string_agg(pg_get_functiondef(oid), '' order by oid)) from pg_proc where proname = 'put_save'")" = "$PUT_BEFORE" ] || fail "put_save changed"
echo "ok - put_save untouched"
echo "== friends_local passed"
