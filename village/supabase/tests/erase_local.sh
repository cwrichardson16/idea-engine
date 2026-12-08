#!/usr/bin/env bash
# "Erase my data" end to end over HTTP against a LOCAL Supabase stack with 020 applied (never
# production): the same calls the game makes (data/src/lib.rs). Makes two players (Ada, Bea)
# through the stack's auth admin API, signs Ada in with her password, saves a village with
# put_save, links friends and a raid between them, then erases Ada with POST
# /rest/v1/rpc/erase_me {"p_confirm":"ERASE"} and checks: 0 rows for Ada in every player
# table, her sign-in is refused, her old token can't save a new village, Bea is untouched and
# keeps the raid. Then anon is refused over HTTP. Deletes Bea at the end.
# Usage: SUPA_URL=http://127.0.0.1:<port> SUPA_KEY=<local publishable key> \
#        SUPA_SERVICE_KEY=<local service role key> bash supabase/tests/erase_local.sh supabase_db_<project>
set -euo pipefail
trap 'echo "FAIL: stopped at line $LINENO"' ERR
DB=${1:?container name, e.g. supabase_db_erase-local}
case "${SUPA_URL:-}" in
  http://127.0.0.1:*|http://localhost:*) ;;
  *) echo "refusing: SUPA_URL must be a local stack"; exit 1 ;;
esac
: "${SUPA_KEY:?the publishable key of the local stack}"
: "${SUPA_SERVICE_KEY:?the service role key of the local stack}"
q() { docker exec -i "$DB" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 -c "$1"; }
fail() { echo "FAIL: $*"; exit 1; }
ok() { echo "ok - $1"; }
[ "$(q "select count(*) from pg_proc where proname = 'erase_me'")" = 1 ] || fail "needs 020 applied"
[ "$(q "select count(*) from public.players")" = 0 ] || fail "the database has players; local test database only"

mk() { # email password -> id
  curl -sf -X POST "$SUPA_URL/auth/v1/admin/users" -H "apikey: $SUPA_SERVICE_KEY" -H "authorization: Bearer $SUPA_SERVICE_KEY" \
    -H 'content-type: application/json' -d "{\"email\":\"$1\",\"password\":\"$2\",\"email_confirm\":true}" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])'
}
signin() { # email password -> "status body"
  curl -s -o /tmp/erase_local_body -w '%{http_code}' -X POST "$SUPA_URL/auth/v1/token?grant_type=password" -H "apikey: $SUPA_KEY" \
    -H 'content-type: application/json' -d "{\"email\":\"$1\",\"password\":\"$2\"}"
}
rpc() { # token fn json -> "status" (body in /tmp/erase_local_body)
  curl -s -o /tmp/erase_local_body -w '%{http_code}' -X POST "$SUPA_URL/rest/v1/rpc/$2" -H "apikey: $SUPA_KEY" \
    -H "authorization: Bearer $1" -H 'content-type: application/json' -d "$3"
}
gone() { q "delete from public.raids where attacker in (select id from auth.users where email like 'erase-%@local.test') or defender in (select id from auth.users where email like 'erase-%@local.test'); delete from auth.users where email like 'erase-%@local.test'" >/dev/null; }
gone
trap 'gone' EXIT

A=$(mk erase-ada@local.test erase-local-pw-ada)
B=$(mk erase-bea@local.test erase-local-pw-bea)
[ "$(signin erase-ada@local.test erase-local-pw-ada)" = 200 ] || fail "Ada signs in"
TA=$(python3 -c 'import json; print(json.load(open("/tmp/erase_local_body"))["access_token"])')
[ "$(signin erase-bea@local.test erase-local-pw-bea)" = 200 ] || fail "Bea signs in"
TB=$(python3 -c 'import json; print(json.load(open("/tmp/erase_local_body"))["access_token"])')
ok "Ada and Bea signed in over HTTP"
# A real v23 village (the save-rules fixture's first legit case).
SAVE=$(head -1 "$(dirname "$0")/../fixtures/save_sanity_cases.tsv" | cut -f3)
BODY=$(SAVE="$SAVE" python3 -c 'import json,os; print(json.dumps({"p_text": os.environ["SAVE"], "p_contract": 23, "p_base": 0, "p_event_ids": []}))')
for t in "$TA" "$TB"; do
  [ "$(rpc "$t" put_save "$BODY")" = 200 ] || fail "put_save: $(cat /tmp/erase_local_body)"
  grep -q '"ok" *: *true' /tmp/erase_local_body || fail "put_save: $(cat /tmp/erase_local_body)"
  [ "$(rpc "$t" friends_board '{}')" = 200 ] || fail "friends_board: $(cat /tmp/erase_local_body)"
done
ok "both saved a village and have a friend code"
q "insert into public.friends (asker, asked, accepted_at) values ('$A', '$B', now());
   insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until, stars, gold)
     values ('$B', '$A', 'done', '[]', 20, 5, 3, 3, now(), 2, 300);
   insert into public.anki_days (player_id, day, credited_ms) values ('$A', 20000, 600000), ('$B', 20000, 600000);
   insert into public.visits (player_id, day) values ('$A', 20000)" >/dev/null

echo "== the wrong word, then anon"
[ "$(rpc "$TA" erase_me '{"p_confirm":"erase"}')" = 200 ] || fail "wrong word status"
grep -q '"reason" *: *"confirm"' /tmp/erase_local_body || fail "wrong word: $(cat /tmp/erase_local_body)"
ok "the wrong word erases nothing"
st=$(rpc "$SUPA_KEY" erase_me '{"p_confirm":"ERASE"}')
case "$st" in 401|403|404) ok "anon (the publishable key alone) is refused: HTTP $st" ;; *) fail "anon: HTTP $st $(cat /tmp/erase_local_body)" ;; esac

echo "== Ada erases"
[ "$(rpc "$TA" erase_me '{"p_confirm":"ERASE"}')" = 200 ] || fail "erase: $(cat /tmp/erase_local_body)"
python3 -c '
import json; j=json.load(open("/tmp/erase_local_body"))
assert j["ok"] is True and j["auth_user"] is True and j["raids_kept"] == 1, j
print("ok - erase_me answered:", json.dumps({k: v for k, v in j["erased"].items() if v}))'
left=$(q "select string_agg(format('%s.%s', table_schema, table_name), ' ') from information_schema.columns c join information_schema.tables t using (table_schema, table_name)
          where c.table_schema in ('public', 'backup') and t.table_type = 'BASE TABLE' and c.data_type = 'uuid'
            and (c.column_name in ('player_id', 'asker', 'asked', 'attacker', 'defender') or (c.table_name = 'players' and c.column_name = 'id'))")
for t in $left; do
  for col in $(q "select string_agg(column_name, ' ') from information_schema.columns where table_schema || '.' || table_name = '$t' and data_type = 'uuid' and column_name in ('player_id', 'asker', 'asked', 'attacker', 'defender', 'id')"); do
    [ "$t.$col" = "public.raids.id" ] && continue
    n=$(q "select count(*) from $t where $col = '$A'")
    [ "$n" = 0 ] || fail "$t.$col still has $n rows for Ada"
  done
done
ok "0 rows for Ada in every player table"
[ "$(q "select count(*) from auth.users where id = '$A'")" = 0 ] || fail "Ada's auth user"
ok "Ada's auth user is gone"
[ "$(signin erase-ada@local.test erase-local-pw-ada)" = 400 ] || fail "Ada can still sign in"
ok "Ada's password no longer signs in"
st=$(rpc "$TA" put_save "$BODY")
[ "$st" != 200 ] || fail "Ada's old token saved a village: $(cat /tmp/erase_local_body)"
[ "$(q "select count(*) from public.saves where player_id = '$A'")" = 0 ] || fail "a save came back"
ok "Ada's old token can't bring a village back (HTTP $st)"
[ "$(q "select count(*) from public.saves where player_id = '$B'")" = 1 ] || fail "Bea's save"
[ "$(q "select count(*) from public.anki_days where player_id = '$B'")" = 1 ] || fail "Bea's study"
[ "$(q "select count(*) from public.raids where attacker = '$B' and defender is null and gold = 300")" = 1 ] || fail "Bea's raid"
[ "$(rpc "$TB" friends_board '{}')" = 200 ] || fail "Bea's board"
python3 -c 'import json; j=json.load(open("/tmp/erase_local_body")); assert len(j["rows"]) == 1, j' || fail "Bea still sees Ada"
ok "Bea keeps her save, study and the raid; Ada is off her board"
echo "== erase_local passed"
