#!/usr/bin/env bash
# Checks migration 022_defense_log.sql on a LOCAL Supabase stack with 021 applied (never
# production), and leaves the stack as it found it (022 rolled back at the end, test rows gone):
#   1. 022 applies; players can call defense_log and revenge, anon can't, nobody calls
#      revenge_state; players still can't read raids directly (RLS, no grants);
#   2. defense_log lists only raids where I'm the defender (newest first, 20 at most), with the
#      attacker's name, stars, %, loot, trophies and Revenge state, and marks them seen
#      (get_state's unseen_defenses drops to 0);
#   3. revenge opens a scouting raid on the attacker's current base (revenge_of set, no Gold
#      cost, my shield ended), only for my own raid (another player's or a bot's: "none");
#   4. once per raid: a second Revenge while one is fighting or done is "used" (also a raced
#      insert, by the unique index); a void look can be retried, 3 looks at most;
#   5. blocked with a reason and NO change (no raid, my shield kept): target shielded, online,
#      under attack, outside the Keep band (021: +-2), PvP off, erased; 12 h passed (expired);
#      a raid that was itself a revenge; before the launch (soon);
#   6. find_match is untouched (same source) and still exempts a done revenge from its 12 h rule;
#   7. rollback/022_defense_log_down.sql removes all of it.
# Usage: bash village/supabase/tests/022_defense_log_check.sh supabase_db_<project>
set -euo pipefail
trap 'echo "FAIL: stopped at line $LINENO"' ERR
DB=${1:?container name}
HERE=$(cd "$(dirname "$0")/.." && pwd)
qp() { docker exec -i "$DB" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
pass=0
fail() { echo "FAIL: $*"; exit 1; }
ok() { echo "ok - $1"; pass=$((pass + 1)); }
case "$(qp -c "select current_setting('cluster_name', true) || inet_server_addr()::text")" in
  *lqcecndhhmbifrxbexne*) fail "refusing: production" ;;
esac
[ "$(qp -c "select count(*) from pg_proc where proname = 'find_match' and prosrc like '%n_near%'")" = 1 ] || fail "needs 021 applied"
[ "$(qp -c "select count(*) from public.players")" = 0 ] || fail "the database has players; local test database only"
if [ "$(qp -c "select count(*) from pg_proc where proname = 'defense_log'")" != 0 ]; then
  qp < "$HERE/rollback/022_defense_log_down.sql" >/dev/null
fi
fm_before=$(qp -c "select md5(prosrc) from pg_proc where proname = 'find_match'")
launch_added=0
if [ "$(qp -c "select count(*) from public.pvp_launch")" = 0 ]; then
  qp -c "insert into public.pvp_launch (launched_at, shield_until, players) values (now() - interval '5 days', now() - interval '2 days', 0)" >/dev/null
  launch_added=1
fi

ids=()
cleanup() {
  for u in "${ids[@]:-}"; do
    [ -n "$u" ] && qp -c "delete from public.raids where attacker = '$u' or defender = '$u'; delete from public.events where player_id = '$u';
                         delete from public.bases where player_id = '$u'; delete from public.players where id = '$u';
                         delete from auth.users where id = '$u';" >/dev/null 2>&1 || true
  done
  qp -c "delete from public.raids where attacker is null and defender is null" >/dev/null 2>&1 || true
  [ "$launch_added" = 1 ] && qp -c "delete from public.pvp_launch" >/dev/null 2>&1 || true
  if [ "$(qp -c "select count(*) from pg_proc where proname = 'defense_log'")" != 0 ]; then
    qp < "$HERE/rollback/022_defense_log_down.sql" >/dev/null
  fi
}
trap cleanup EXIT

n=0
newp() { # name keep -> sets the variable named <name> to the player's id
  n=$((n + 1)); local U; U=$(printf 'bbbb22%02d-0000-4000-8000-0000000000%02d' "$n" "$n")
  ids+=("$U")
  qp -c "insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
         values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', '$U@log.test', '', '{}', '{}', now(), now());
         insert into public.players (id, display_name, trophies, keep, last_seen, new_until, pvp_on)
           values ('$U', '$1', 100, $2, now() - interval '1 hour', now() - interval '1 day', true);
         update public.players set shield_until = null where id = '$U';
         insert into public.bases (player_id, save_version, keep, plan, gold, grain)
           values ('$U', 1, $2, '[[\"townhall\", $2, 20, 20, 0, 0], [\"goldstorage\", 1, 10, 10, 0, 0]]'::jsonb, 5000, 5000);" >/dev/null
  printf -v "$1" '%s' "$U"
}
# A finished raid: attacker defender [ended N minutes ago] [revenge_of] -> prints its id
done_raid() {
  qp -c "insert into public.raids (attacker, defender, revenge_of, status, plan, offer_win, offer_lose, att_keep, def_keep, stars,
                                   percent, gold, grain, trophies_att, trophies_def, shield_h, lease_until, ended_at)
         values ($( [ "$1" = null ] && echo null || echo "'$1'" ), '$2', ${4:-null}, 'done', '[]', 20, 10, 5, 5, 2, 55, 300, 200,
                 7, -7, 12, now(), now() - make_interval(mins => ${3:-60})) returning id" | head -1
}
as() { # player sql -> the answer's JSON line
  qp -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$1\",\"role\":\"authenticated\"}'; set local role authenticated;
         $2; commit;" | grep -E '^[{[]' || true
}
reason() { echo "$1" | jq -r 'if .ok then "ok" else .reason end'; }
open_raids() { qp -c "select count(*) from public.raids where attacker = '$1' and status in ('scouting', 'fighting')"; }

echo "== 1. apply 022, grants"
qp < "$HERE/migrations/022_defense_log.sql" >/dev/null
for f in "defense_log()" "revenge(uuid)"; do
  [ "$(qp -c "select has_function_privilege('authenticated', 'public.$f', 'execute')::text")" = true ] || fail "players can't call $f"
  [ "$(qp -c "select has_function_privilege('anon', 'public.$f', 'execute')::text")" = false ] || fail "anon can call $f"
done
ok "players call defense_log and revenge; anon can't"
[ "$(qp -c "select has_function_privilege('authenticated', 'public.revenge_state(public.raids, uuid)', 'execute')::text")" = false ] || fail "revenge_state is callable"
ok "revenge_state is internal"
newp D 5; newp A 5; newp E 5
if qp -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$D\",\"role\":\"authenticated\"}'; set local role authenticated;
          select count(*) from public.raids; commit;" >/dev/null 2>&1; then fail "a player read raids directly"; fi
ok "a player can't select raids directly"

echo "== 2. the log: only my defenses, then seen"
R1=$(done_raid "$A" "$D" 60)
R2=$(done_raid "$E" "$D" 30)
R3=$(done_raid "$D" "$A" 20)   # D attacked A: not in D's defense log
R4=$(done_raid "$A" "$E" 10)   # A attacked E: not D's
qp -c "update public.raids set def_seen = false" >/dev/null
unseen=$(qp -c "select count(*) from public.raids where defender = '$D' and status = 'done' and not def_seen")
[ "$unseen" = 2 ] || fail "setup: D has $unseen unseen"
log=$(as "$D" "select public.defense_log()::text")
[ "$(echo "$log" | jq -r '[.rows[].raid] | join(",")')" = "$R2,$R1" ] || fail "D's log: $log"
ok "D sees exactly its 2 defenses, newest first"
row=$(echo "$log" | jq -c ".rows[] | select(.raid == \"$R1\")")
[ "$(echo "$row" | jq -r '[.name, .stars, .percent, .gold, .grain, .trophies, .revenge] | join(" ")')" = "A 2 55 300 200 -7 ok" ] || fail "row: $row"
ok "a row has name, stars, %, loot, trophies and Revenge ok"
[ "$(echo "$row" | jq -r 'has("plan") or has("drops") or has("attacker")')" = false ] || fail "row leaks: $row"
ok "no plan, drops or attacker id in a row"
[ "$(qp -c "select count(*) from public.raids where defender = '$D' and not def_seen")" = 0 ] || fail "not marked seen"
ok "reading the log marks D's defenses seen"
[ "$(qp -c "select count(*) from public.raids where defender <> '$D' and def_seen")" = 0 ] || fail "marked others' raids seen"
ok "nobody else's raids are marked"
elog=$(as "$E" "select public.defense_log()::text")
[ "$(echo "$elog" | jq -r '[.rows[].raid] | join(",")')" = "$R4" ] || fail "E's log: $elog"
ok "E sees only its own defense"
for i in $(seq 1 22); do done_raid "$A" "$D" $((100 + i)) >/dev/null; done
[ "$(as "$D" "select jsonb_build_array(jsonb_array_length(public.defense_log() -> 'rows'))::text")" = "[20]" ] || fail "not capped at 20"
ok "20 rows at most"
qp -c "delete from public.raids where defender = '$D' and id not in ('$R1', '$R2')" >/dev/null

echo "== 3. revenge"
[ "$(reason "$(as "$E" "select public.revenge('$R1')::text")")" = none ] || fail "E avenged D's raid"
ok "another player's raid: none"
[ "$(open_raids "$E")" = 0 ] || fail "E got a raid"
qp -c "update public.players set shield_until = now() + interval '5 hours' where id = '$D'" >/dev/null
got=$(as "$D" "select public.revenge('$R1')::text")
[ "$(reason "$got")" = ok ] || fail "revenge: $got"
[ "$(echo "$got" | jq -r '[.name, .cost, .revenge, (.plan | length > 0)] | join(" ")')" = "A 0 true true" ] || fail "answer: $got"
ok "D's revenge on A opens: A's base, no cost"
raid=$(echo "$got" | jq -r .raid)
[ "$(qp -c "select attacker = '$D' and defender = '$A' and revenge_of = '$R1' and status = 'scouting' and search_cost = 0 from public.raids where id = '$raid'")" = t ] || fail "raid row"
ok "the raid row: D on A, revenge_of the raid, scouting"
[ "$(qp -c "select shield_until is null from public.players where id = '$D'")" = t ] || fail "shield kept"
ok "attacking ended D's shield"

echo "== 4. once per raid"
qp -c "update public.raids set status = 'fighting', fight_at = now(), lease_until = now() + interval '4 minutes' where id = '$raid'" >/dev/null
if as "$D" "select public.revenge('$R1')::text" >/dev/null 2>&1; then
  [ "$(qp -c "select count(*) from public.raids where revenge_of = '$R1'")" = 1 ] || fail "second revenge while fighting"
fi
ok "while the revenge is fighting no second one opens"
qp -c "update public.raids set status = 'done', ended_at = now() where id = '$raid'" >/dev/null
[ "$(reason "$(as "$D" "select public.revenge('$R1')::text")")" = used ] || fail "revenge after done"
ok "done: used"
[ "$(echo "$(as "$D" "select public.defense_log()::text")" | jq -r ".rows[] | select(.raid == \"$R1\") | .revenge")" = used ] || fail "log state"
ok "the log says used"
if qp -c "insert into public.raids (attacker, defender, revenge_of, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until)
          values ('$D', '$A', '$R1', 'scouting', '[]', 1, 1, 5, 5, now() + interval '1 minute')" >/dev/null 2>&1; then
  fail "a second live revenge row was accepted"
fi
ok "the unique index refuses a second live revenge (races)"
# Void looks: a revenge ended before its first drop can be tried again, 3 looks in all.
qp -c "update public.players set last_seen = now() - interval '1 hour' where id in ('$D', '$E')" >/dev/null
for i in 1 2 3; do
  g=$(as "$D" "select public.revenge('$R2')::text")
  [ "$(reason "$g")" = ok ] || fail "look $i: $g"
  qp -c "update public.raids set status = 'void', ended_at = now() where attacker = '$D' and status = 'scouting'" >/dev/null
done
[ "$(reason "$(as "$D" "select public.revenge('$R2')::text")")" = used ] || fail "4th look"
ok "3 void looks, then used"
# Next semantics: a second Revenge tap while scouting the first replaces it (one open raid).
R5=$(done_raid "$E" "$D" 5)
as "$D" "select public.revenge('$R5')::text" >/dev/null
as "$D" "select public.revenge('$R5')::text" >/dev/null
[ "$(open_raids "$D")" = 1 ] || fail "two open raids"
[ "$(qp -c "select count(*) from public.raids where revenge_of = '$R5' and status = 'void'")" = 1 ] || fail "first look not void"
ok "a second tap while scouting replaces the look (one open raid)"
qp -c "update public.raids set status = 'void', ended_at = now() where attacker = '$D' and status = 'scouting'" >/dev/null

echo "== 5. blocked, with a reason, changing nothing"
blocked() { # label expected raid setup-sql restore-sql
  [ -n "$4" ] && qp -c "$4" >/dev/null
  qp -c "update public.players set shield_until = now() + interval '3 hours' where id = '$D'" >/dev/null
  local before; before=$(qp -c "select count(*) from public.raids")
  local g; g=$(as "$D" "select public.revenge('$3')::text")
  [ "$(reason "$g")" = "$2" ] || fail "$1: $g"
  [ "$(qp -c "select count(*) from public.raids where status <> 'void'")" -le "$before" ] || fail "$1: a raid was made"
  [ "$(open_raids "$D")" = 0 ] || fail "$1: open raid"
  [ "$(qp -c "select shield_until > now() from public.players where id = '$D'")" = t ] || fail "$1: my shield ended"
  [ -n "$5" ] && qp -c "$5" >/dev/null
  qp -c "update public.players set shield_until = null where id = '$D'" >/dev/null
  ok "$1: $2, my shield kept"
}
newp B 5
R6=$(done_raid "$B" "$D" 30)
blocked "target shielded" shield "$R6" "update public.players set shield_until = now() + interval '2 hours' where id = '$B'" "update public.players set shield_until = null where id = '$B'"
blocked "target online" online "$R6" "update public.players set last_seen = now() where id = '$B'" "update public.players set last_seen = now() - interval '1 hour' where id = '$B'"
blocked "target under attack" busy "$R6" "insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until) values ('$E', '$B', 'scouting', '[]', 1, 1, 5, 5, now() + interval '1 minute')" "delete from public.raids where attacker = '$E' and defender = '$B' and status = 'scouting'"
blocked "target attacking" busy "$R6" "insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until) values ('$B', '$E', 'scouting', '[]', 1, 1, 5, 5, now() + interval '1 minute')" "delete from public.raids where attacker = '$B' and defender = '$E' and status = 'scouting'"
blocked "target 3 Keeps away (021 band)" keep "$R6" "update public.bases set keep = 8 where player_id = '$B'; update public.bases set keep = 4 where player_id = '$D'" "update public.bases set keep = 5 where player_id in ('$B', '$D')"
blocked "target has PvP off" off "$R6" "update public.players set pvp_on = false where id = '$B'" "update public.players set pvp_on = true where id = '$B'"
blocked "12 hours passed" expired "$R6" "update public.raids set ended_at = now() - interval '12 hours 1 minute' where id = '$R6'" "update public.raids set ended_at = now() - interval '30 minutes' where id = '$R6'"
R7=$(done_raid "$B" "$D" 20 "'$R3'")
blocked "a revenge raid can't be avenged" revenge "$R7" "" ""
blocked "before the launch" soon "$R6" "create table public.t022_keep_launch as select * from public.pvp_launch; delete from public.pvp_launch" "insert into public.pvp_launch select * from public.t022_keep_launch; drop table public.t022_keep_launch"
R8=$(done_raid null "$D" 20)
blocked "attacker erased" gone "$R8" "" ""
[ "$(reason "$(as "$D" "select public.revenge('$R6')::text")")" = ok ] || fail "R6 should be open again after the restores"
ok "with every block lifted, the same raid opens"
qp -c "update public.raids set status = 'void', ended_at = now() where attacker = '$D' and status = 'scouting'" >/dev/null

echo "== 6. find_match untouched"
[ "$(qp -c "select md5(prosrc) from pg_proc where proname = 'find_match'")" = "$fm_before" ] || fail "find_match changed"
ok "find_match's source is unchanged"
qp -c "update public.raids set status = 'done', ended_at = now() where id = '$raid'" >/dev/null
[ "$(qp -c "select count(*) from public.raids x where x.id = '$raid' and x.status = 'done'
             and x.revenge_of is null and x.ended_at > now() - interval '12 hours'")" = 0 ] || fail "a done revenge counts for the 12 h rule"
ok "a done revenge stays outside find_match's 12 h same-pair rule"

echo "== 7. rollback"
qp < "$HERE/rollback/022_defense_log_down.sql" >/dev/null
[ "$(qp -c "select count(*) from pg_proc where proname in ('defense_log', 'revenge', 'revenge_state')")" = 0 ] || fail "functions left"
[ "$(qp -c "select count(*) from pg_class where relname = 'raids_one_revenge'")" = 0 ] || fail "index left"
ok "rollback removes the functions and the index"
echo "PASS: $pass checks"
