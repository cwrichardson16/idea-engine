#!/usr/bin/env bash
# Checks migration 023_revenge_keeps_scout.sql on a LOCAL Supabase stack with 021 applied and
# 022 not (never production), and leaves the stack as it found it (023 and 022 rolled back,
# test rows gone):
#   1. 022 then 023 apply; 022's revenge source is the one production runs; grants unchanged;
#   2. a refused Revenge (shield, online, busy, keep, PvP off, expired, used, a revenge, erased,
#      not mine) leaves my own paid scout scouting, its search_cost, its lease and my shield as
#      they were (verifier T16 on 022);
#   3. a Revenge that goes ahead replaces my scout (void, one open raid) and opens the revenge;
#   4. Revenge on the very player I'm scouting goes (my scout isn't "busy"), and the log says ok;
#   5. a second tap while scouting a revenge look replaces the look; 3 looks still the cap;
#   6. find_match and defense_log untouched; rollback/023 restores 022's exact sources.
# Usage: bash village/supabase/tests/023_revenge_keeps_scout_check.sh supabase_db_<project>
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
[ "$(qp -c "select count(*) from pg_proc where proname = 'defense_log'")" = 0 ] || fail "needs 022 not applied (this test applies and removes it)"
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
    qp < "$HERE/rollback/023_revenge_keeps_scout_down.sql" >/dev/null 2>&1 || true
    qp < "$HERE/rollback/022_defense_log_down.sql" >/dev/null
  fi
}
trap cleanup EXIT

n=0
newp() { # name keep -> sets the variable named <name> to the player's id
  n=$((n + 1)); local U; U=$(printf 'cccc23%02d-0000-4000-8000-0000000000%02d' "$n" "$n")
  ids+=("$U")
  qp -c "insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
         values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', '$U@scout.test', '', '{}', '{}', now(), now());
         insert into public.players (id, display_name, trophies, keep, last_seen, new_until, pvp_on)
           values ('$U', '$1', 100, $2, now() - interval '1 hour', now() - interval '1 day', true);
         update public.players set shield_until = null where id = '$U';
         insert into public.bases (player_id, save_version, keep, plan, gold, grain)
           values ('$U', 1, $2, '[[\"townhall\", $2, 20, 20, 0, 0], [\"goldstorage\", 1, 10, 10, 0, 0]]'::jsonb, 5000, 5000);" >/dev/null
  printf -v "$1" '%s' "$U"
}
done_raid() { # attacker defender [ended N minutes ago] [revenge_of] -> its id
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
src() { qp -c "select md5(prosrc) from pg_proc where proname = '$1'"; }

echo "== 1. apply 022 then 023"
qp < "$HERE/migrations/022_defense_log.sql" >/dev/null
rv22=$(src revenge); rs22=$(src revenge_state); dl22=$(src defense_log); fm=$(src find_match)
# Production's 022 sources (read-only check 2026-12-08): the rollback restores exactly these.
[ "$rv22" = c12d8e1b894889b3224c58afb4eac424 ] || fail "022 revenge differs from production: $rv22"
[ "$rs22" = 13f1275f4c52c94b33df48393fb6cab6 ] || fail "022 revenge_state differs from production: $rs22"
ok "022 here is production's 022"
qp -1 < "$HERE/migrations/023_revenge_keeps_scout.sql" >/dev/null
[ "$(src revenge)" != "$rv22" ] && [ "$(src revenge_state)" != "$rs22" ] || fail "023 changed nothing"
[ "$(qp -c "select has_function_privilege('authenticated', 'public.revenge(uuid)', 'execute')::text
           || has_function_privilege('anon', 'public.revenge(uuid)', 'execute')::text
           || has_function_privilege('authenticated', 'public.revenge_state(public.raids, uuid)', 'execute')::text")" = truefalsefalse ] || fail "grants changed"
ok "023 applies in one transaction; grants as 022 (players call revenge, anon can't, revenge_state internal)"

newp D 5; newp B 5; newp K 5; newp E 5; newp S 5
R=$(done_raid "$B" "$D" 30)
# My paid Find a Match scout on K (search_cost 50), as find_match leaves it.
scout() {
  qp -c "update public.raids set status = 'void', ended_at = now() where attacker = '$D' and status = 'scouting';
         insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, search_cost, lease_until)
         values ('$D', '$K', 'scouting', '[]', 1, 1, 5, 5, 50, now() + interval '80 seconds') returning id" | head -1
}
snap() { qp -c "select status || ' ' || search_cost || ' ' || lease_until || ' ' || coalesce(ended_at::text, '-') from public.raids where id = '$1'"; }

echo "== 2. a refused Revenge leaves my scout alone"
refused() { # label expected raid setup-sql restore-sql [revenge rows expected]
  [ -n "$4" ] && qp -c "$4" >/dev/null
  qp -c "update public.players set shield_until = now() + interval '3 hours' where id = '$D'" >/dev/null
  local sc before g; sc=$(scout); before=$(snap "$sc")
  g=$(as "$D" "select public.revenge('$3')::text")
  [ "$(reason "$g")" = "$2" ] || fail "$1: $g"
  [ "$(snap "$sc")" = "$before" ] || fail "$1: my scout changed: $before -> $(snap "$sc")"
  [ "$(open_raids "$D")" = 1 ] || fail "$1: open raids $(open_raids "$D")"
  [ "$(qp -c "select count(*) from public.raids where attacker = '$D' and revenge_of is not null")" = "${6:-0}" ] || fail "$1: a revenge row was made"
  [ "$(qp -c "select shield_until > now() from public.players where id = '$D'")" = t ] || fail "$1: my shield ended"
  [ -n "$5" ] && qp -c "$5" >/dev/null
  qp -c "update public.players set shield_until = null where id = '$D'" >/dev/null
  ok "$1: $2; my scout (scouting, 50 Gold, same lease) and shield untouched"
}
refused "target shielded" shield "$R" "update public.players set shield_until = now() + interval '2 hours' where id = '$B'" "update public.players set shield_until = null where id = '$B'"
refused "target online" online "$R" "update public.players set last_seen = now() where id = '$B'" "update public.players set last_seen = now() - interval '1 hour' where id = '$B'"
refused "target under attack" busy "$R" "insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until) values ('$E', '$B', 'scouting', '[]', 1, 1, 5, 5, now() + interval '1 minute')" "delete from public.raids where attacker = '$E' and defender = '$B' and status = 'scouting'"
refused "target attacking" busy "$R" "insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until) values ('$B', '$E', 'scouting', '[]', 1, 1, 5, 5, now() + interval '1 minute')" "delete from public.raids where attacker = '$B' and defender = '$E' and status = 'scouting'"
refused "target 3 Keeps away" keep "$R" "update public.bases set keep = 8 where player_id = '$B'" "update public.bases set keep = 5 where player_id = '$B'"
refused "target has PvP off" off "$R" "update public.players set pvp_on = false where id = '$B'" "update public.players set pvp_on = true where id = '$B'"
refused "12 hours passed" expired "$R" "update public.raids set ended_at = now() - interval '12 hours 1 minute' where id = '$R'" "update public.raids set ended_at = now() - interval '30 minutes' where id = '$R'"
R0=$(done_raid "$D" "$B" 40)
RR=$(done_raid "$B" "$D" 20 "'$R0'")
refused "a revenge raid" revenge "$RR" "" ""
RG=$(done_raid null "$D" 20)
refused "attacker erased" gone "$RG" "" ""
RX=$(done_raid "$B" "$E" 20)
refused "not my defense" none "$RX" "" ""
RU=$(done_raid "$E" "$D" 20)
qp -c "insert into public.raids (attacker, defender, revenge_of, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until, ended_at)
       values ('$D', '$E', '$RU', 'done', '[]', 1, 1, 5, 5, now(), now())" >/dev/null
refused "already used" used "$RU" "" "" 1
qp -c "delete from public.raids where revenge_of = '$RU'" >/dev/null
# The exact verifier T16 case: 022 voided the scout here.
refused "T16 (shielded target)" shield "$R" "update public.players set shield_until = now() + interval '1 hour' where id = '$B'" "update public.players set shield_until = null where id = '$B'"

echo "== 3. a Revenge that goes ahead replaces my scout"
sc=$(scout)
g=$(as "$D" "select public.revenge('$R')::text")
[ "$(reason "$g")" = ok ] || fail "revenge: $g"
[ "$(qp -c "select status from public.raids where id = '$sc'")" = void ] || fail "scout not replaced"
[ "$(open_raids "$D")" = 1 ] || fail "open raids"
[ "$(qp -c "select defender = '$B' and revenge_of = '$R' and search_cost = 0 from public.raids where attacker = '$D' and status = 'scouting'")" = t ] || fail "revenge row"
ok "my scout goes void, the revenge on B is my one open raid, free"
qp -c "update public.raids set status = 'void', ended_at = now() where attacker = '$D' and status = 'scouting'" >/dev/null

echo "== 4. Revenge on the player I'm scouting"
RS=$(done_raid "$S" "$D" 15)
sc=$(qp -c "insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, search_cost, lease_until)
            values ('$D', '$S', 'scouting', '[]', 1, 1, 5, 5, 50, now() + interval '80 seconds') returning id" | head -1)
[ "$(as "$D" "select public.defense_log()::text" | jq -r ".rows[] | select(.raid == \"$RS\") | .revenge")" = ok ] || fail "log says not ok"
ok "the log offers Revenge on S while I scout S"
g=$(as "$D" "select public.revenge('$RS')::text")
[ "$(reason "$g")" = ok ] || fail "revenge on my scout's target: $g"
[ "$(qp -c "select status from public.raids where id = '$sc'")" = void ] && [ "$(open_raids "$D")" = 1 ] || fail "not replaced"
ok "it goes ahead and replaces the scout (one open raid)"
qp -c "update public.raids set status = 'void', ended_at = now() where attacker = '$D' and status = 'scouting'" >/dev/null
qp -c "insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until)
       values ('$E', '$K', 'scouting', '[]', 1, 1, 5, 5, now() + interval '1 minute')" >/dev/null
RK=$(done_raid "$K" "$D" 15)
[ "$(reason "$(as "$D" "select public.revenge('$RK')::text")")" = busy ] || fail "someone else's scout on K isn't busy"
ok "someone else's scout on the target still makes it busy"
qp -c "delete from public.raids where attacker = '$E' and defender = '$K'" >/dev/null

echo "== 5. second tap while scouting a revenge look"
as "$D" "select public.revenge('$RK')::text" >/dev/null
first=$(qp -c "select id from public.raids where attacker = '$D' and status = 'scouting'")
g=$(as "$D" "select public.revenge('$RK')::text")
[ "$(reason "$g")" = ok ] || fail "second tap: $g"
[ "$(qp -c "select status from public.raids where id = '$first'")" = void ] && [ "$(open_raids "$D")" = 1 ] || fail "second tap"
ok "a second tap replaces the look"
as "$D" "select public.revenge('$RK')::text" >/dev/null
qp -c "update public.raids set status = 'void', ended_at = now() where attacker = '$D' and status = 'scouting'" >/dev/null
[ "$(reason "$(as "$D" "select public.revenge('$RK')::text")")" = used ] || fail "4th look"
ok "3 looks, then used"

echo "== 6. untouched, and rollback"
[ "$(src find_match)" = "$fm" ] && [ "$(src defense_log)" = "$dl22" ] || fail "find_match or defense_log changed"
ok "find_match and defense_log unchanged"
qp -1 < "$HERE/rollback/023_revenge_keeps_scout_down.sql" >/dev/null
[ "$(src revenge)" = "$rv22" ] && [ "$(src revenge_state)" = "$rs22" ] || fail "rollback isn't 022"
[ "$(qp -c "select has_function_privilege('authenticated', 'public.revenge(uuid)', 'execute')::text")" = true ] || fail "grant lost"
ok "rollback restores 022's exact sources and grants"
echo "PASS: $pass checks"
