#!/usr/bin/env bash
# Checks migration 020_erase_me.sql on a LOCAL Supabase stack with 019 applied (never
# production), and leaves the stack as it found it (020 rolled back at the end):
#   1. 020 applies; anon (and public) can't call erase_me; a call without a player is refused;
#   2. three players (A, B, C) each get a row in EVERY player table (the list is read from
#      the database: every public/backup column player_id, asker, asked, attacker, defender),
#      plus raids between them, a bot raid and a backup snapshot;
#   3. the wrong word ('erase', '') erases nothing; a sign-in from before a restore move is refused;
#   4. A erases: 0 rows for A in every player table and no auth user; B's and C's rows are
#      exactly as before (row-for-row md5), except the shared raids: finished raids with B
#      are kept with A's side blanked, unfinished ones are gone; B's raid events still point
#      at their raid;
#   5. A can't erase B: there is no way to name another player (only auth.uid() counts), and
#      a second call by A's old token changes nothing for B;
#   6. a raid still in play keeps "a defender or a bot" (the check refuses neither); when both
#      players of a finished raid erase, the raid goes; an erase while that player's raid is
#      being scored waits for it (no deadlock) and both finish;
#   7. rollback/020_erase_me_down.sql: no erase_me, attacker NOT NULL again; 020 re-applies.
# Usage: bash village/supabase/tests/020_erase_check.sh supabase_db_<project>
set -euo pipefail
trap 'echo "FAIL: stopped at line $LINENO"' ERR
DB=${1:?container name}
HERE=$(cd "$(dirname "$0")/.." && pwd)
qp() { docker exec -i "$DB" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
pass=0
fail() { echo "FAIL: $*"; exit 1; }
ok() { echo "ok - $1"; pass=$((pass + 1)); }
eq() { # description, sql, expected
  local got; got=$(qp -c "$2" 2>&1) || true
  [ "$got" = "$3" ] || fail "$1: expected [$3], got [$got]"
  ok "$1"
}
[ "$(qp -c "select count(*) from pg_proc where proname = 'friends_board'")" = 1 ] || fail "needs 019 applied"
[ "$(qp -c "select count(*) from pg_proc where proname = 'erase_me'")" = 0 ] || fail "020 is already applied; start from 019"
[ "$(qp -c "select count(*) from public.players")" = 0 ] || fail "the database has players; local test database only"
case "$(qp -c "select current_setting('cluster_name', true) || inet_server_addr()::text")" in
  *lqcecndhhmbifrxbexne*) fail "refusing: production" ;;
esac

users=()
cleanup() {
  for u in "${users[@]:-}"; do
    [ -n "$u" ] && qp -c "delete from public.raids where attacker = '$u' or defender = '$u'; delete from backup.rows where player_id = '$u';
                         delete from public.players where id = '$u'; delete from auth.users where id = '$u';" >/dev/null 2>&1 || true
  done
  qp -c "delete from public.raids where attacker is null; delete from backup.snapshots where kind = 'manual' and counts ? 'erase_test'" >/dev/null 2>&1 || true
  if [ "$(qp -c "select count(*) from pg_proc where proname = 'erase_me'")" != 0 ]; then
    qp < "$HERE/rollback/020_erase_me_down.sql" >/dev/null
  fi
}
trap cleanup EXIT
as() { # player, sql [, iat] -> its result (errors included)
  qp -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$1\",\"role\":\"authenticated\",\"iat\":${3:-$(date +%s)}}'; set local role authenticated; $2; commit;" 2>&1 | grep -v '^\(BEGIN\|COMMIT\|SET\)$' || true
}
anon() { qp -c "begin; set local role anon; $1; commit;" 2>&1 || true; }

echo "== 1. apply 020; who may call it"
qp < "$HERE/migrations/020_erase_me.sql" >/dev/null
got=$(anon "select public.erase_me('ERASE')")
case "$got" in *"permission denied"*) ok "anon can't call erase_me" ;; *) fail "anon: [$got]" ;; esac
eq "public has no execute" "select has_function_privilege('public', 'public.erase_me(text)', 'execute')::text" "false"
eq "anon has no execute" "select has_function_privilege('anon', 'public.erase_me(text)', 'execute')::text" "false"
got=$(qp -c "begin; set local role authenticated; select public.erase_me('ERASE'); commit;" 2>&1 || true)
case "$got" in *"not signed in"*) ok "authenticated without a player is refused" ;; *) fail "no sub: [$got]" ;; esac
got=$(qp -c "begin; set local \"request.jwt.claims\" = '{\"role\":\"service_role\"}'; set local role service_role; select public.erase_me('ERASE'); commit;" 2>&1 || true)
case "$got" in *"denied"*|*"not signed in"*) ok "service_role without a player is refused" ;; *) fail "service: [$got]" ;; esac
eq "erase_me is security definer, search_path empty" \
  "select prosecdef::text || ':' || array_to_string(proconfig, ',') from pg_proc where proname = 'erase_me'" "true:search_path=\"\""

echo "== 2. three players with a row in every player table"
n=0
newu() { # display name -> $U
  n=$((n + 1)); U=$(printf 'eeee20%02d-0000-4000-8000-0000000000%02d' "$n" "$n")
  users+=("$U")
  qp -c "insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
         values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', '$U@erase.test', '', '{}', '{}', now(), now());
         insert into public.players (id, display_name, trophies, keep) values ('$U', '$1', 100 * $n, 3)" >/dev/null
}
seed() { # player, number (keeps ids apart)
  local U=$1 k=$2 h hc; h=$(printf '%032x' "$k"); hc=$(printf '%064x' "$k")
  qp -c "
  insert into public.saves (player_id, contract, text) values ('$U', 23, 'save-$k');
  insert into public.save_history (player_id, version, contract, text, saved_at, why) values ('$U', 1, 23, 'old-$k', now(), 'test');
  insert into public.save_flags (player_id, reason, refused) values ('$U', 'test', false);
  insert into public.bases (player_id, save_version, keep, plan, gold, grain) values ('$U', 1, 3, '[]', 10, 10);
  insert into public.events (player_id, kind, n, source) values ('$U', 'knowledge', 5, 'anki');
  insert into public.visits (player_id, day) values ('$U', 20000);
  insert into public.survey (player_id, answers) values ('$U', '{\"q\":1}');
  insert into public.bug_reports (player_id, text, kind) values ('$U', 'bug from $k', 'idea');
  insert into public.restore_codes (player_id, salt, code_hash) values ('$U', 's', 'h$k');
  insert into public.friend_codes (player_id, code) values ('$U', 'ERASE$(echo BCD | cut -c$k)');
  insert into public.friend_tries (player_id, ok) values ('$U', true);
  insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour) values ('$U', 1, 20000, 0, 4);
  insert into public.anki_devices (player_id, salt, key_hash) values ('$U', 's', 'k$k');
  insert into public.anki_batches (player_id, device_id, received_ms) select '$U', id, 1 from public.anki_devices where player_id = '$U';
  insert into public.anki_budget (player_id, arrival_day) values ('$U', 20000);
  insert into public.anki_cards (player_id, card, origin) values ('$U', '$h', 'snapshot');
  insert into public.anki_claims (player_id, id, coll, type, ease, time_ms, ivl, claimed_ms) values ('$U', $k, '$hc', 1, 3, 9000, 5, 1);
  insert into public.anki_codes (player_id, salt, code_hash, expires_ms) values ('$U', 's', 'a$k', 1);
  insert into public.anki_colls (coll, player_id, first_ms) values ('$hc', '$U', 1);
  insert into public.anki_days (player_id, day, credited_ms) values ('$U', 20000, 600000);
  insert into public.anki_due (player_id, day, card) values ('$U', 20000, '$h');
  insert into public.anki_qr (token_hash, poll_hash, who, created_ms, expires_ms, player_id) values ('t$k', 'p$k', 'ip', 1, 2, '$U');
  insert into public.anki_reviews (player_id, id, card, type, ease, time_ms, ivl, last_ivl, day, received_ms, batch) values ('$U', $k, '$h', 1, 3, 9000, 5, 2, 20000, 1, 1);
  insert into public.anki_week_chests (player_id, day) values ('$U', 20000);" >/dev/null
}
newu "Ada Erase"; A=$U; seed "$A" 1
newu "Bea Keep"; B=$U; seed "$B" 2
newu "Cal Keep"; CC=$U; seed "$CC" 3
raid() { # attacker, defender|-, bot|-, status -> id
  local d=null b=null
  [ "$2" != - ] && d="'$2'"; [ "$3" != - ] && b=$3
  qp -c "insert into public.raids (attacker, defender, bot, status, plan, att_levels, drops, offer_win, offer_lose, att_keep, def_keep, lease_until, stars, gold, grain)
         values ('$1', $d, $b, '$4', '[{\"kind\":\"townhall\"}]', '{\"knight\":2}', '[{\"t\":1}]', 20, 5, 3, 3, now() + interval '5 minutes', 2, 300, 200) returning id" | head -1
}
R_AB=$(raid "$A" "$B" - done)       # A raided B: B keeps it
R_BA=$(raid "$B" "$A" - done)       # B raided A: B keeps it
R_ABOT=$(raid "$A" - 1 done)        # A raided a bot: goes
R_CA=$(raid "$CC" "$A" - fighting)   # C is raiding A now: goes
R_AC=$(raid "$A" "$CC" - scouting)   # A is scouting C: goes
R_BC=$(raid "$B" "$CC" - done)       # not A's: untouched
qp -c "insert into public.events (player_id, kind, n, source, raid_id) values
         ('$B', 'lost_gold', 300, 'pvp', '$R_AB'), ('$B', 'loot_gold', 300, 'pvp', '$R_BA'),
         ('$A', 'loot_gold', 300, 'pvp', '$R_AB'), ('$A', 'lost_gold', 300, 'pvp', '$R_BA')" >/dev/null
qp -c "insert into public.friends (asker, asked, accepted_at) values ('$A', '$B', now()), ('$CC', '$A', null), ('$B', '$CC', now())" >/dev/null
qp -c "select backup.take('manual')" >/dev/null
qp -c "update backup.snapshots set counts = counts || '{\"erase_test\":1}' where id = (select max(id) from backup.snapshots)" >/dev/null

# Every column that names a player, in every public/backup table (read from the database).
COLS=$(qp -c "select string_agg(format('%I.%I:%I', table_schema, table_name, column_name), ' ' order by 1)
              from information_schema.columns c join information_schema.tables t using (table_schema, table_name)
              where c.table_schema in ('public', 'backup') and t.table_type = 'BASE TABLE' and c.data_type = 'uuid'
                and (c.column_name in ('player_id', 'asker', 'asked', 'attacker', 'defender') or (c.table_name = 'players' and c.column_name = 'id'))")
count_for() { # player -> "table.col=n ..." for every player column
  local out=""
  for tc in $COLS; do out+="$tc=$(qp -c "select count(*) from ${tc%%:*} where ${tc##*:} = '$1'") "; done
  echo "$out"
}
missing=$(for tc in $COLS; do [ "$(qp -c "select count(*) from ${tc%%:*} where ${tc##*:} = '$A'")" = 0 ] && echo "${tc%%:*}" || true; done | sort -u | tr '\n' ' ')
[ -z "$missing" ] || fail "the seed misses tables (add them to the seed): $missing"
ok "A has rows in every player table ($(echo $COLS | wc -w | tr -d ' ') player columns)"
digest() { # player -> md5 of all of their rows except the raids they share with A
  local out=""
  for tc in $COLS; do
    t=${tc%%:*}; c=${tc##*:}
    [ "$t" = "public.raids" ] && continue
    # A link with A is A's row too (it goes); everything else of theirs must stay.
    w="$c = '$1'"; [ "$t" = "public.friends" ] && w="$w and asker <> '$A' and asked <> '$A'"
    out+="$t.$c:$(qp -c "select coalesce(md5(string_agg(to_jsonb(x)::text, '|' order by to_jsonb(x)::text)), '-') from $t x where $w") "
  done
  echo "$out"
}
B_BEFORE=$(digest "$B"); C_BEFORE=$(digest "$CC")
R_BC_BEFORE=$(qp -c "select md5(to_jsonb(r)::text) from public.raids r where id = '$R_BC'")

echo "== 3. the wrong word, and an old sign-in"
for w in "erase" "" "ERASE " ; do
  r=$(as "$A" "select public.erase_me('$w')")
  [ "$r" = '{"ok": false, "reason": "confirm"}' ] || fail "word [$w]: [$r]"
done
r=$(as "$A" "select public.erase_me(null)"); [ "$r" = '{"ok": false, "reason": "confirm"}' ] || fail "null word: [$r]"
eq "the wrong word erased nothing" "select count(*) from public.saves where player_id = '$A'" "1"
ok "'erase', '', 'ERASE ' and null are refused (reason confirm)"
qp -c "update public.players set moved_at = now() where id = '$A'" >/dev/null
r=$(as "$A" "select public.erase_me('ERASE')" "$(( $(date +%s) - 3600 ))")
case "$r" in *"moved to another device"*) ok "a sign-in from before a restore move can't erase" ;; *) fail "old sign-in: [$r]" ;; esac
eq "still there" "select count(*) from public.players where id = '$A'" "1"

echo "== 4. A erases"
r=$(as "$A" "select public.erase_me('ERASE')" "$(( $(date +%s) + 5 ))")
echo "$r" | python3 -c '
import json,sys; j=json.load(sys.stdin)
assert j["ok"] is True and j["auth_user"] is True, j
e=j["erased"]
assert e["players"] == 1 and e["saves"] == 1 and e["backup.rows"] >= 1 and e["raids"] == 3 and e["friends"] == 2, e
assert j["raids_kept"] == 2, j' || fail "erase answer: $r"
ok "erase_me answers ok, auth user gone, 3 raids deleted, 2 kept for B"
left=$(count_for "$A" | tr ' ' '\n' | grep -v '=0$' | grep . || true)
[ -z "$left" ] || fail "rows left for A: $left"
ok "0 rows for A in every player table"
eq "A's auth user is gone" "select count(*) from auth.users where id = '$A'" "0"
eq "A's sessions/identities are gone" "select (select count(*) from auth.identities where user_id = '$A') + (select count(*) from auth.sessions where user_id = '$A')" "0"
[ "$(digest "$B")" = "$B_BEFORE" ] || fail "B's rows changed: $(diff <(echo "$B_BEFORE" | tr ' ' '\n') <(digest "$B" | tr ' ' '\n') || true)"
ok "B's rows are byte-for-byte as before"
[ "$(digest "$CC")" = "$C_BEFORE" ] || fail "C's rows changed"
ok "C's rows are byte-for-byte as before"
eq "B raided A: kept, A's side blanked (defender, base plan)" \
  "select (defender is null)::text || ':' || plan::text || ':' || stars || ':' || gold || ':' || (attacker = '$B')::text from public.raids where id = '$R_BA'" "true:[]:2:300:true"
eq "A raided B: kept, A's side blanked (attacker, army, drops)" \
  "select (attacker is null)::text || ':' || att_levels::text || ':' || coalesce(drops::text, 'null') || ':' || (defender = '$B')::text || ':' || gold from public.raids where id = '$R_AB'" "true:{}:null:true:300"
eq "the bot raid and the unfinished raids are gone" "select count(*) from public.raids where id in ('$R_ABOT', '$R_CA', '$R_AC')" "0"
eq "a raid between B and C is untouched" "select md5(to_jsonb(r)::text) from public.raids r where id = '$R_BC'" "$R_BC_BEFORE"
eq "B's raid events still point at their raids" "select count(*) from public.events where player_id = '$B' and raid_id in ('$R_AB', '$R_BA')" "2"
eq "B and C's friendship is untouched" "select count(*) from public.friends where asker = '$B' and asked = '$CC'" "1"

echo "== 5. A can't erase B"
eq "erase_me takes no player argument" "select pg_get_function_arguments(oid) from pg_proc where proname = 'erase_me'" "p_confirm text"
r=$(as "$A" "select public.erase_me('ERASE')" "$(( $(date +%s) + 5 ))")
echo "$r" | python3 -c '
import json,sys; j=json.load(sys.stdin)
assert j["ok"] is True and all(v == 0 for v in j["erased"].values()) and j["raids_kept"] == 0 and j["auth_user"] is False, j' || fail "second call: $r"
ok "A's old token again: nothing to erase, nothing else touched"
[ "$(digest "$B")" = "$B_BEFORE" ] || fail "B's rows changed after the second call"
ok "B's rows still as before"
as "$A" "delete from public.saves where player_id = '$B'; delete from public.players where id = '$B'" >/dev/null
eq "A deleting B's rows directly removes nothing (refused or filtered by RLS)" \
  "select (select count(*) from public.saves where player_id = '$B') || ':' || (select count(*) from public.players where id = '$B')" "1:1"

echo "== 6. live raids still need a defender or a bot"
got=$(qp -c "insert into public.raids (attacker, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until) values ('$B', 'fighting', '[]', 1, 1, 1, 1, now())" 2>&1 || true)
case "$got" in *"raids_defender_or_bot"*) ok "a live raid with neither defender nor bot is refused" ;; *) fail "check: [$got]" ;; esac

echo "== 6b. both players of a raid erase; an erase during a raid being scored"
newu "Dot Both"; D=$U
newu "Eve Both"; E=$U
R_ED=$(raid "$E" "$D" - done)
r=$(as "$D" "select public.erase_me('ERASE')")
case "$r" in *'"raids_kept": 1'*) ok "D erases: the raid is kept for E" ;; *) fail "D: [$r]" ;; esac
r=$(as "$E" "select public.erase_me('ERASE')")
case "$r" in *'"raids_kept": 0'*) ok "E erases too: nobody to keep it for" ;; *) fail "E: [$r]" ;; esac
eq "the raid of two erased players is gone" "select count(*) from public.raids where id = '$R_ED'" "0"
newu "Fay Fight"; F=$U
newu "Gus Gone"; G=$U
R_FG=$(raid "$F" "$G" - fighting)
# Session 1 scores the raid the way pvp_score does: the raid row, a pause, then both players' rows.
qp -c "begin; select 1 from public.raids where id = '$R_FG' for update; select pg_sleep(2);
       select 1 from public.players where id in ('$F', '$G') order by id for update;
       update public.raids set status = 'done', stars = 1, ended_at = now() where id = '$R_FG'; commit;" >/tmp/erase_check_s1 2>&1 &
S1=$!
sleep 0.5
r=$(as "$G" "select public.erase_me('ERASE')")
wait "$S1" || fail "the scoring session failed: $(cat /tmp/erase_check_s1)"
case "$r" in *'"ok": true'*) ok "G's erase during the scoring waited and finished (no deadlock)" ;; *) fail "G: [$r]" ;; esac
eq "the scored raid is kept for F, G blanked" "select status || ':' || (defender is null)::text || ':' || (attacker = '$F')::text from public.raids where id = '$R_FG'" "done:true:true"

# A backup being taken while the erase runs: the erase waits for it, then deletes its copy too.
newu "Hal Backup"; H=$U
qp -c "begin; select backup.take('manual'); select pg_sleep(2);
       update backup.snapshots set counts = counts || '{\"erase_test\":1}' where id = (select max(id) from backup.snapshots); commit;" >/tmp/erase_check_s2 2>&1 &
S2=$!
sleep 0.5
r=$(as "$H" "select public.erase_me('ERASE')")
wait "$S2" || fail "the backup session failed: $(cat /tmp/erase_check_s2)"
case "$r" in *'"ok": true'*) ok "H's erase during a backup finished" ;; *) fail "H: [$r]" ;; esac
eq "no copy of H left in the backup taken meanwhile" "select count(*) from backup.rows where player_id = '$H'" "0"

echo "== 7. rollback, re-apply"
qp < "$HERE/rollback/020_erase_me_down.sql" >/dev/null
eq "no erase_me after rollback" "select count(*) from pg_proc where proname = 'erase_me'" "0"
eq "attacker NOT NULL again" "select is_nullable from information_schema.columns where table_name = 'raids' and column_name = 'attacker'" "NO"
eq "the blanked raids went with it" "select count(*) from public.raids where id in ('$R_AB', '$R_BA')" "0"
eq "B's raid events stay (raid_id null)" "select count(*) from public.events where player_id = '$B' and kind in ('lost_gold', 'loot_gold') and raid_id is null" "2"
qp < "$HERE/migrations/020_erase_me.sql" >/dev/null
eq "020 re-applies" "select count(*) from pg_proc where proname = 'erase_me'" "1"
echo "== 020_erase_check: $pass passed"
