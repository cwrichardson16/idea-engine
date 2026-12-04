#!/usr/bin/env bash
# Checks migration 019_friends_board.sql on a LOCAL Supabase stack with 018 applied
# (never production), and leaves the stack as it found it (019 rolled back at the end):
#   1. 019 applies; players can't read or write the friends tables directly (RLS, no grants);
#      anon can't call the functions; the internal helpers aren't callable by players;
#   2. codes: one per player, 6 characters from the alphabet, stable across asks;
#   3. add by code -> a pending ask; the asked player sees a name only, no numbers; accept ->
#      both see each other's trophies, Keep and study minutes; a stranger sees neither;
#      adding back a code that already asked you makes you friends at once; self, unknown;
#   4. study minutes: the last 7 Anki days of credited_ms only;
#   5. remove (and decline) drops the link both ways; the numbers are gone again;
#   6. rate limit: 10 tries an hour, then "slow" (no lookup made);
#   7. put_save is untouched (same definition before and after);
#   8. rollback/019_friends_board_down.sql leaves no friend table or function; 019 re-applies.
# Usage: bash village/supabase/tests/019_friends_check.sh supabase_db_<project>
set -euo pipefail
C=${1:?container name}
HERE=$(cd "$(dirname "$0")/.." && pwd)
qp() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
pass=0
fail() { echo "FAIL: $*"; exit 1; }
ok() { echo "ok - $1"; pass=$((pass + 1)); }
eq() { # description, sql, expected
  local got; got=$(qp -c "$2" 2>&1) || true
  [ "$got" = "$3" ] || fail "$1: expected [$3], got [$got]"
  ok "$1"
}
[ "$(qp -c "select count(*) from pg_proc where proname = 'save_layout_spots_max'")" = 1 ] || fail "needs 018 applied"
[ "$(qp -c "select count(*) from pg_class where relname = 'friend_codes'")" = 0 ] || fail "019 is already applied; start from 018"
[ "$(qp -c "select count(*) from public.players where id::text not like '%-4000-8000-0000000000__'")" -le 1 ] || fail "the database has real players; local test database only"

n=0
users=()
newu() { # display name -> $U
  n=$((n + 1)); U=$(printf 'cdcd19%02d-0000-4000-8000-0000000000%02d' "$n" "$n")
  users+=("$U")
  qp -c "insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
         values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', '$U@friends.test', '', '{}', '{}', now(), now());
         insert into public.players (id, display_name) values ('$U', '$1')" >/dev/null
}
cleanup() {
  for u in "${users[@]:-}"; do
    [ -n "$u" ] && qp -c "delete from public.players where id = '$u'; delete from auth.users where id = '$u';" >/dev/null 2>&1 || true
  done
  if [ "$(qp -c "select count(*) from pg_class where relname = 'friend_codes'")" != 0 ]; then
    qp < "$HERE/rollback/019_friends_board_down.sql" >/dev/null
  fi
}
trap cleanup EXIT
as() { # player, sql -> its result (errors included)
  qp -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$1\",\"role\":\"authenticated\",\"iat\":$(date +%s)}'; set local role authenticated; $2; commit;" 2>&1 | grep -v '^\(BEGIN\|COMMIT\|SET\)$' || true
}
anon() { qp -c "begin; set local role anon; $1; commit;" 2>&1 || true; }
board() { as "$1" "select public.friends_board()"; }
PUT_BEFORE=$(qp -c "select md5(string_agg(pg_get_functiondef(oid), '' order by oid)) from pg_proc where proname = 'put_save'")

echo "== 1. apply 019; tables closed to players"
qp < "$HERE/migrations/019_friends_board.sql" >/dev/null
eq "three friend tables, RLS on" "select string_agg(relname || ':' || relrowsecurity, ',' order by relname) from pg_class where relname in ('friend_codes', 'friends', 'friend_tries')" \
  "friend_codes:true,friend_tries:true,friends:true"
eq "no policies on them" "select count(*) from pg_policies where tablename in ('friend_codes', 'friends', 'friend_tries')" "0"
newu "Ada Lovelace"; A=$U
newu "Bea Barton"; B=$U
newu "Cal Stranger"; S=$U
for t in friend_codes friends friend_tries; do
  got=$(as "$A" "select count(*) from public.$t")
  case "$got" in *"permission denied"*) ok "a player can't read $t" ;; *) fail "read $t: [$got]" ;; esac
done
got=$(as "$A" "insert into public.friends (asker, asked, accepted_at) values ('$A', '$B', now())")
case "$got" in *"permission denied"*) ok "a player can't write a friendship directly" ;; *) fail "insert: [$got]" ;; esac
for f in "friends_board()" "friend_add('AAAAAA')" "friend_accept('$A')" "friend_remove('$A')"; do
  got=$(anon "select public.$f")
  case "$got" in *"permission denied"*) ok "anon can't call $f" ;; *) fail "anon $f: [$got]" ;; esac
done
for f in "friend_code_of('$B')" "friend_week_minutes('$B')" "friend_today('$B')" "friend_lock_pair('$A', '$B')"; do
  got=$(as "$A" "select public.$f")
  case "$got" in *"permission denied"*) ok "a player can't call $f" ;; *) fail "$f: [$got]" ;; esac
done

echo "== 2. codes"
CA=$(board "$A" | python3 -c 'import json,sys; print(json.load(sys.stdin)["code"])')
CB=$(board "$B" | python3 -c 'import json,sys; print(json.load(sys.stdin)["code"])')
[[ "$CA" =~ ^[ABCDEFGHJKMNPQRSTUVWXYZ23456789]{6}$ ]] || fail "code [$CA]"
ok "a code is 6 characters from the alphabet ($CA)"
[ "$(board "$A" | python3 -c 'import json,sys; print(json.load(sys.stdin)["code"])')" = "$CA" ] || fail "code changed"
ok "the code is stable across asks"
[ "$CA" != "$CB" ] || fail "two players share a code"
ok "two players, two codes"
eq "one code row per player" "select count(*) from public.friend_codes where player_id in ('$A', '$B')" "2"

echo "== 3. add, accept, privacy"
qp -c "update public.players set trophies = 120, keep = 3 where id = '$A'; update public.players set trophies = 340, keep = 5 where id = '$B'; update public.players set trophies = 999, keep = 8 where id = '$S'" >/dev/null
r=$(as "$A" "select public.friend_add('${CA}')"); [ "$r" = '{"ok": false, "reason": "self"}' ] || fail "self: [$r]"; ok "your own code: self"
r=$(as "$A" "select public.friend_add('zzzz22')"); [ "$r" = '{"ok": false, "reason": "unknown"}' ] || fail "unknown: [$r]"; ok "an unknown code: unknown"
r=$(as "$A" "select public.friend_add('$(echo "$CB" | tr 'A-Z' 'a-z' | sed 's/^\(...\)/\1-/')')")
[ "$r" = '{"ok": true, "name": "Bea Barton", "state": "asked"}' ] || fail "add: [$r]"
ok "add by code (lower case, a dash) asks Bea"
r=$(as "$A" "select public.friend_add('$CB')"); [ "$r" = '{"ok": true, "name": "Bea Barton", "state": "asked"}' ] || fail "again: [$r]"; ok "adding again stays one ask"
eq "one link row" "select count(*) from public.friends" "1"
b=$(board "$B")
echo "$b" | python3 -c '
import json,sys; j=json.load(sys.stdin)
assert [r["name"] for r in j["rows"]] == ["Bea Barton"], j
assert j["incoming"] == [{"id": "'"$A"'", "name": "Ada Lovelace"}], j
assert set(j["incoming"][0]) == {"id", "name"}, j' || fail "B's board while asked: $b"
ok "asked: Bea sees Ada's name only, no numbers, and isn't ranked against her yet"
a=$(board "$A")
echo "$a" | python3 -c '
import json,sys; j=json.load(sys.stdin)
assert len(j["rows"]) == 1 and j["outgoing"][0]["name"] == "Bea Barton" and set(j["outgoing"][0]) == {"id", "name"}, j' || fail "A's board while asked: $a"
ok "asked: Ada sees her ask waiting, no numbers"
r=$(as "$S" "select public.friend_accept('$A')"); [ "$r" = '{"ok": false, "reason": "none"}' ] || fail "stranger accept: [$r]"; ok "a stranger can't accept an ask meant for Bea"
r=$(as "$A" "select public.friend_accept('$B')"); [ "$r" = '{"ok": false, "reason": "none"}' ] || fail "self accept: [$r]"; ok "Ada can't accept her own ask"
r=$(as "$B" "select public.friend_accept('$A')"); [ "$r" = '{"ok": true, "state": "friends"}' ] || fail "accept: [$r]"; ok "Bea accepts"
for who in "$A" "$B"; do
  board "$who" | python3 -c '
import json,sys; j=json.load(sys.stdin)
rows = {r["name"]: (r["keep"], r["trophies"], r["study"]) for r in j["rows"]}
assert rows == {"Ada Lovelace": (3, 120, 0), "Bea Barton": (5, 340, 0)}, j
assert [r["name"] for r in j["rows"]] == ["Bea Barton", "Ada Lovelace"], j
assert j["incoming"] == [] and j["outgoing"] == [], j' || fail "friends' board for $who"
done
ok "friends: both see both, ranked by trophies (Bea 340, Ada 120), with Keep levels"
board "$S" | python3 -c '
import json,sys; j=json.load(sys.stdin)
assert [r["name"] for r in j["rows"]] == ["Cal Stranger"] and j["incoming"] == [] and j["outgoing"] == [], j' || fail "stranger's board"
ok "a stranger sees only themself"
CS=$(board "$S" | python3 -c 'import json,sys; print(json.load(sys.stdin)["code"])')
r=$(as "$S" "select public.friend_add('$CA')"); [ "$r" = '{"ok": true, "name": "Ada Lovelace", "state": "asked"}' ] || fail "S asks A: [$r]"
r=$(as "$A" "select public.friend_add('$CS')"); [ "$r" = '{"ok": true, "name": "Cal Stranger", "state": "friends"}' ] || fail "add back: [$r]"
ok "adding back the code of someone who asked you makes you friends at once"
board "$B" | python3 -c '
import json,sys; j=json.load(sys.stdin)
assert sorted(r["name"] for r in j["rows"]) == ["Ada Lovelace", "Bea Barton"], j' || fail "friend of a friend"
ok "a friend's friend isn't on your board"
# Two players adding each other's codes at the same moment: one link, and they end up friends.
newu "Eve Same"; E=$U
newu "Fay Time"; F=$U
CE=$(board "$E" | python3 -c 'import json,sys; print(json.load(sys.stdin)["code"])')
CF=$(board "$F" | python3 -c 'import json,sys; print(json.load(sys.stdin)["code"])')
# Hold the pair's lock from a session, so both adds queue behind it, then let them go together.
HOLD=$(mktemp); ( qp -c "select pg_advisory_lock(hashtext('friend_cap:' || least('$E'::uuid, '$F'::uuid)::text)); select pg_sleep(2)" >/dev/null ) &
sleep 0.5
as "$E" "select public.friend_add('$CF')" > "$HOLD.e" &
as "$F" "select public.friend_add('$CE')" > "$HOLD.f" &
wait
eq "simultaneous adds: one link" "select count(*) from public.friends where '$E' in (asker, asked)" "1"
eq "simultaneous adds: friends" "select count(*) from public.friends where '$E' in (asker, asked) and accepted_at is not null" "1"
states=$(cat "$HOLD.e" "$HOLD.f" | python3 -c 'import json,sys; print(",".join(sorted(json.loads(l)["state"] for l in sys.stdin if l.strip())))')
[ "$states" = "asked,friends" ] || fail "simultaneous add replies: [$states]"
ok "simultaneous adds: one is told asked, the other friends (never two asks)"
rm -f "$HOLD" "$HOLD.e" "$HOLD.f"

echo "== 4. study minutes: the last 7 Anki days"
T=$(qp -c "select floor((extract(epoch from now()) - 4 * 3600) / 86400)::int")
qp -c "insert into public.anki_days (player_id, day, credited_ms) values
         ('$B', $T, 1800000), ('$B', $T - 6, 600000), ('$B', $T - 7, 6000000), ('$B', $T + 1, 6000000)" >/dev/null
r=$(board "$A" | python3 -c 'import json,sys; print({r["name"]: r["study"] for r in json.load(sys.stdin)["rows"]}["Bea Barton"])')
[ "$r" = 40 ] || fail "study minutes: [$r]"
ok "Bea's study: 30 today + 10 six days ago = 40 (not 8 days ago, not tomorrow)"
qp -c "insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour) values ('$B', 0, 0, 840, 0)" >/dev/null 2>&1 \
  || qp -c "insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour, version) values ('$B', 0, 0, 840, 0, 0)" >/dev/null
T2=$(qp -c "select floor((extract(epoch from now()) + 840 * 60) / 86400)::int")
eq "a linked player's own day boundary counts" "select public.friend_today('$B')" "$T2"

echo "== 5. remove"
r=$(as "$A" "select public.friend_remove('$B')"); [ "$r" = '{"ok": true, "removed": 1}' ] || fail "remove: [$r]"
board "$B" | python3 -c '
import json,sys; j=json.load(sys.stdin)
assert [r["name"] for r in j["rows"]] == ["Bea Barton"], j' || fail "after remove"
ok "removed: Bea no longer sees Ada's numbers (and Ada not Bea's)"
r=$(as "$B" "select public.friend_add('$CA')"); [ "$(echo "$r" | python3 -c 'import json,sys; print(json.load(sys.stdin)["state"])')" = asked ] || fail "re-ask: [$r]"
r=$(as "$A" "select public.friend_remove('$B')"); [ "$r" = '{"ok": true, "removed": 1}' ] || fail "decline: [$r]"
eq "declining an ask removes it" "select count(*) from public.friends where '$B' in (asker, asked)" "0"

echo "== 6. rate limit"
newu "Dan Guess"; D=$U
for i in $(seq 1 10); do as "$D" "select public.friend_add('QQQQQ$((i % 8 + 2))')" >/dev/null; done
r=$(as "$D" "select public.friend_add('$CA')"); [ "$r" = '{"ok": false, "reason": "slow"}' ] || fail "11th try: [$r]"
ok "the 11th code in an hour is refused: slow (even a right one)"
eq "the refused try made no lookup row" "select count(*) from public.friend_tries where player_id = '$D'" "10"
eq "and no ask" "select count(*) from public.friends where asker = '$D'" "0"
qp -c "update public.friend_tries set at = now() - interval '2 hours' where player_id = '$D'" >/dev/null
for i in $(seq 1 10); do as "$D" "select public.friend_add('QQQQQ$((i % 8 + 2))')" >/dev/null; done
qp -c "update public.friend_tries set at = now() - interval '2 hours' where player_id = '$D'" >/dev/null
r=$(as "$D" "select public.friend_add('$CA')"); [ "$r" = '{"ok": false, "reason": "slow"}' ] || fail "20 wrong a day: [$r]"
ok "20 wrong codes in a day: slow for the rest of the day"

echo "== 7. put_save untouched"
eq "put_save's definition is the same as before 019" "select md5(string_agg(pg_get_functiondef(oid), '' order by oid)) from pg_proc where proname = 'put_save'" "$PUT_BEFORE"

echo "== 8. rollback, re-apply"
qp < "$HERE/rollback/019_friends_board_down.sql" >/dev/null
eq "rolled back: no friend tables" "select count(*) from pg_class where relname in ('friend_codes', 'friends', 'friend_tries')" "0"
eq "rolled back: no friend functions" "select count(*) from pg_proc where proname like 'friend%'" "0"
eq "rolled back: put_save as before" "select md5(string_agg(pg_get_functiondef(oid), '' order by oid)) from pg_proc where proname = 'put_save'" "$PUT_BEFORE"
qp < "$HERE/migrations/019_friends_board.sql" >/dev/null
eq "re-applied: friends_board is back" "select count(*) from pg_proc where proname = 'friends_board'" "1"
echo "== $pass checks passed (019 is rolled back again on exit)"
