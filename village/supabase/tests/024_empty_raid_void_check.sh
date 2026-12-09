#!/usr/bin/env bash
# Checks migration 024_empty_raid_void.sql on a LOCAL Supabase stack with 023 applied and 024 not
# (never production), and leaves the stack as it found it (024 rolled back, test rows gone):
#   1. before: finish_raid_referee is 013's (production's md5); 024 applies; grants unchanged;
#   2. a begun ('fighting') raid finished with only a surrender is void: {ok, void}, status void
#      (marked no_drops), both players' trophies and shields untouched, no defense for the defender
#      (no done raid, no event); a repeat answer says void;
#   2b. once a day: a second no-drop raid by the same attacker inside 24 hours is scored (a
#      defeat: done, trophies taken); once the first void is over 24 hours old, one voids again;
#      another player's void doesn't count against this one (their first voids);
#   3. a begun raid with one troop drop is still scored (done), as before;
#   4. the hole a hand-made client had (skip begin_raid, finish a 'scouting' raid with no drops,
#      voided every time by 013): the first is void and marked no_drops; a second inside 24 hours
#      is a defeat (trophies taken); and it uses the day's one for a begun raid too;
#   5. rollback/024 restores 013's exact source and its grants.
# Usage: bash village/supabase/tests/024_empty_raid_void_check.sh supabase_db_<project>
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
src() { qp -c "select md5(prosrc) from pg_proc where proname = '$1'"; }
grants() { qp -c "select coalesce(array_to_string(proacl, ','), '') from pg_proc where proname = '$1'"; }
[ "$(qp -c "select count(*) from pg_proc where proname = 'revenge'")" = 1 ] || fail "needs 023 applied"
[ "$(src finish_raid_referee)" = 4d5c7a15b70096c2e33276eb40e30f9d ] || fail "finish_raid_referee isn't 013's (production's) body; is 024 already applied?"
g0=$(grants finish_raid_referee)

ids=()
cleanup() {
  for u in "${ids[@]:-}"; do
    [ -n "$u" ] && qp -c "delete from public.raids where attacker = '$u' or defender = '$u'; delete from public.events where player_id = '$u';
                         delete from public.bases where player_id = '$u'; delete from public.players where id = '$u';
                         delete from auth.users where id = '$u';" >/dev/null 2>&1 || true
  done
  if [ "$(src finish_raid_referee)" != 4d5c7a15b70096c2e33276eb40e30f9d ]; then
    qp < "$HERE/rollback/024_empty_raid_void_down.sql" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT

n=0
newp() { # name -> sets the variable named <name> to the player's id
  n=$((n + 1)); local U; U=$(printf 'dddd24%02d-0000-4000-8000-0000000000%02d' "$n" "$n")
  ids+=("$U")
  qp -c "insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
         values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', '$U@void.test', '', '{}', '{}', now(), now());
         insert into public.players (id, display_name, trophies, keep, last_seen, new_until, pvp_on)
           values ('$U', '$1', 100, 3, now() - interval '1 hour', now() - interval '1 day', true);
         update public.players set shield_until = null where id = '$U';
         insert into public.bases (player_id, save_version, keep, plan, gold, grain)
           values ('$U', 1, 3, '[[\"townhall\", 3, 20, 20, 0, 0], [\"goldstorage\", 1, 10, 10, 0, 0]]'::jsonb, 5000, 5000);" >/dev/null
  printf -v "$1" '%s' "$U"
}
raid() { # attacker defender status -> its id
  qp -c "insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until, fight_at, att_levels)
         values ('$1', '$2', '$3', '[{\"kind\":\"townhall\",\"level\":3,\"x\":20,\"z\":20,\"gold\":300,\"grain\":300}]', 20, 10, 3, 3,
                 now() + interval '200 seconds', case when '$3' = 'fighting' then now() - interval '40 seconds' end,
                 '{\"troops\":{\"fighter\":1}}') returning id" | head -1
}
finish() { # raid attacker result-json
  qp -c "select public.finish_raid_referee('$1', '$2', '$3'::jsonb, null)"
}
state() { qp -c "select status || '|' || coalesce(result ->> 'void', '') from public.raids where id = '$1'"; }
tro() { qp -c "select trophies || '|' || coalesce(shield_until::text, '') from public.players where id = '$1'"; }
events() { qp -c "select count(*) from public.events where player_id = '$1'"; }

echo "== 1. apply 024"
qp < "$HERE/migrations/024_empty_raid_void.sql" >/dev/null
[ "$(src finish_raid_referee)" != 4d5c7a15b70096c2e33276eb40e30f9d ] || fail "024 didn't change finish_raid_referee"
[ "$(grants finish_raid_referee)" = "$g0" ] || fail "grants changed: $(grants finish_raid_referee) vs $g0"
ok "024 applies; finish_raid_referee replaced, grants unchanged ($g0)"

echo "== 2. begun, nothing sent: void"
newp A; newp D
a0=$(tro "$A"); d0=$(tro "$D"); e0=$(events "$D")
R=$(raid "$A" "$D" fighting)
out=$(finish "$R" "$A" '{"stars":0,"percent":0,"steps":0,"destroyed":[],"loot":[],"drops":[{"at":900,"surrender":true}],"sprung":[]}')
[ "$(echo "$out" | jq -c .)" = '{"ok":true,"void":true}' ] || fail "surrender-only answer: $out"
[ "$(state "$R")" = "void|no_drops" ] || fail "status: $(state "$R")"
[ "$(tro "$A")" = "$a0" ] && [ "$(tro "$D")" = "$d0" ] || fail "trophies/shields moved: $(tro "$A") $(tro "$D")"
[ "$(events "$D")" = "$e0" ] || fail "the defender got an event"
[ "$(qp -c "select count(*) from public.raids where defender = '$D' and status = 'done'")" = 0 ] || fail "a defense was recorded"
ok "surrender with nothing sent: void (no_drops), trophies and shields unchanged, no defense"
out=$(finish "$R" "$A" '{"stars":0,"percent":0,"steps":0,"destroyed":[],"loot":[],"drops":[],"sprung":[]}')
[ "$(echo "$out" | jq -r .reason)" = void ] || fail "a repeat after void: $out"
ok "a repeat answer after the void says void"

echo "== 2b. once a day"
EMPTY='{"stars":0,"percent":0,"steps":0,"destroyed":[],"loot":[],"drops":[],"sprung":[]}'
R2=$(raid "$A" "$D" fighting)
out=$(finish "$R2" "$A" "$EMPTY")
[ "$(qp -c "select status from public.raids where id = '$R2'")" = done ] || fail "a second no-drop raid inside 24 h wasn't scored: $out $(state "$R2")"
[ "$(qp -c "select trophies from public.players where id = '$A'")" -lt "${a0%%|*}" ] || fail "the second one took no trophies: $(tro "$A") vs $a0"
ok "a second no-drop raid inside 24 hours is a defeat (scored, trophies taken)"
qp -c "update public.raids set ended_at = now() - interval '25 hours' where attacker = '$A' and status = 'void'" >/dev/null
R5=$(raid "$A" "$D" fighting)
out=$(finish "$R5" "$A" "$EMPTY")
[ "$(echo "$out" | jq -c .)" = '{"ok":true,"void":true}' ] || fail "a void after 24 h: $out"
[ "$(state "$R5")" = "void|no_drops" ] || fail "status after 24 h: $(state "$R5")"
ok "once the last void is over 24 hours old, a no-drop raid voids again"
newp B; newp E
RB=$(raid "$B" "$E" fighting)
out=$(finish "$RB" "$B" "$EMPTY")
[ "$(echo "$out" | jq -c .)" = '{"ok":true,"void":true}' ] || fail "B's void: $out"
qp -c "update public.raids set ended_at = now() - interval '25 hours' where attacker = '$A' and status = 'void'" >/dev/null
R6=$(raid "$A" "$D" fighting)
out=$(finish "$R6" "$A" "$EMPTY")
[ "$(echo "$out" | jq -c .)" = '{"ok":true,"void":true}' ] || fail "another player's void counted against A: $out"
ok "another player's void doesn't count against this one"

echo "== 3. begun with a troop: scored as before"
R3=$(raid "$A" "$D" fighting)
out=$(finish "$R3" "$A" '{"stars":0,"percent":0,"steps":100,"destroyed":[],"loot":[],"drops":[{"at":10,"troop":"fighter","x":0,"z":0}],"sprung":[]}')
[ "$(qp -c "select status from public.raids where id = '$R3'")" = done ] || fail "a raid with a drop wasn't scored: $out"
ok "a begun raid with a drop is scored (done)"

echo "== 4. scouting (begin_raid skipped), no drops: counted too"
qp -c "delete from public.raids where attacker = '$A'" >/dev/null
a4=$(qp -c "select trophies from public.players where id = '$A'")
R4=$(raid "$A" "$D" scouting)
out=$(finish "$R4" "$A" "$EMPTY")
[ "$(echo "$out" | jq -c .)" = '{"ok":true,"void":true}' ] || fail "the first scouting no-drop finish: $out"
[ "$(state "$R4")" = "void|no_drops" ] || fail "the scouting void isn't marked: $(state "$R4")"
[ "$(qp -c "select trophies from public.players where id = '$A'")" = "$a4" ] || fail "the scouting void took trophies"
ok "the first scouting no-drop finish is void and marked no_drops (it counts)"
R7=$(raid "$A" "$D" scouting)
out=$(finish "$R7" "$A" "$EMPTY")
[ "$(qp -c "select status from public.raids where id = '$R7'")" = done ] || fail "a second scouting no-drop finish inside 24 h wasn't scored: $out $(state "$R7")"
[ "$(qp -c "select trophies from public.players where id = '$A'")" -lt "$a4" ] || fail "the second scouting one took no trophies"
ok "a second scouting no-drop finish inside 24 hours is a defeat (scored, trophies taken)"
R8=$(raid "$A" "$D" fighting)
out=$(finish "$R8" "$A" '{"stars":0,"percent":0,"steps":0,"destroyed":[],"loot":[],"drops":[{"at":900,"surrender":true}],"sprung":[]}')
[ "$(qp -c "select status from public.raids where id = '$R8'")" = done ] || fail "a begun surrender after a scouting void wasn't scored: $out"
ok "a scouting void uses the day's one: a begun surrender after it is a defeat"

echo "== 5. rollback"
qp < "$HERE/rollback/024_empty_raid_void_down.sql" >/dev/null
[ "$(src finish_raid_referee)" = 4d5c7a15b70096c2e33276eb40e30f9d ] || fail "rollback source: $(src finish_raid_referee)"
[ "$(grants finish_raid_referee)" = "$g0" ] || fail "rollback grants"
ok "rollback restores 013's exact source and grants"
echo "PASS: $pass checks"
