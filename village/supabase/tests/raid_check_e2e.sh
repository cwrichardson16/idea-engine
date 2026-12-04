#!/usr/bin/env bash
# The raid referee end to end on a LOCAL Supabase stack (never production):
# a real player (made by the join function) raids a bot through the REST
# RPCs, then finishes through the raid-check edge function served by the
# stack's edge runtime (the wasm referee). The server must score the raid
# by the referee, not by the client's (forged) claim, once.
# Needs migrations 001-011 + 013 and village/supabase/functions in the
# stack's project. Usage:
#   API_URL=http://127.0.0.1:54321 PUBLISHABLE_KEY=... bash raid_check_e2e.sh supabase_db_<project>
set -euo pipefail
C=${1:?container name}
case "${API_URL:-}" in http://127.0.0.1:*|http://localhost:*) ;; *) echo "refusing: API_URL must be a local stack"; exit 1 ;; esac
: "${PUBLISHABLE_KEY:?the publishable key of the stack}"
q() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 -c "$1"; }
fail() { echo "FAIL: $*"; exit 1; }
js() { python3 -c "import json,sys; d=json.load(sys.stdin); print($1)"; }
post() { # path, token, body -> prints "status body"
  curl -s -o /tmp/rc_body.$$ -w '%{http_code}' -X POST "$API_URL$1" -H "apikey: $PUBLISHABLE_KEY" \
    -H "authorization: Bearer $2" -H 'content-type: application/json' --data "$3"
  echo " $(cat /tmp/rc_body.$$)"
}
trap 'rm -f /tmp/rc_body.$$' EXIT

[ "$(q "select count(*) from public.players where id::text not like '%-4000-8000-0000000000__'")" -le 5 ] || fail "not a test database"
q "select public.pvp_launch_shield()" >/dev/null
q "update public.pvp_settings set referee_required = true"

echo "a player, made by join"
R=$(post /functions/v1/join "$PUBLISHABLE_KEY" '{}')
[ "${R%% *}" = 200 ] || fail "join: $R"
EMAIL=$(echo "${R#* }" | js 'd["email"]'); PW=$(echo "${R#* }" | js 'd["password"]')
R=$(post "/auth/v1/token?grant_type=password" "$PUBLISHABLE_KEY" "{\"email\":\"$EMAIL\",\"password\":\"$PW\"}")
TOKEN=$(echo "${R#* }" | js 'd["access_token"]')
ME=$(echo "${R#* }" | js 'd["user"]["id"]')
echo "player $ME (shield after join: $(q "select coalesce(shield_until::text, 'none') from public.players where id = '$ME'"))"
SNAP='{"v":1,"keep":3,"gold":5000,"grain":5000,"plan":[["townhall",3,20,20,0,0]],"walls":[],"traps":[],"levels":{"troops":{"fighter":2,"archer":2}}}'
# A real kept village (017's save checks refuse text the game can't read).
TEXT=$(awk -F'\t' '$1 == "legit fresh village" { print $3 }' "$(dirname "$0")/../fixtures/save_sanity_cases.tsv")
R=$(post /rest/v1/rpc/put_save "$TOKEN" "{\"p_text\":\"$TEXT\",\"p_contract\":18,\"p_base\":0,\"p_snapshot\":$SNAP}")
[ "$(echo "${R#* }" | js 'd.get("base")')" = ok ] || fail "put_save: $R"

echo "find a bot (Keep 3) and begin"
BOT=$(q "select id from public.bots where keep = 3 order by id limit 1")
q "update public.bots set active = (id = $BOT); update public.bot_state set shield_until = null, debt_gold = 0, debt_grain = 0"
R=$(post /rest/v1/rpc/find_match "$TOKEN" '{"p_skip":[]}')
RAID=$(echo "${R#* }" | js 'd["raid"]') || fail "find_match: $R"
R=$(post /rest/v1/rpc/begin_raid "$TOKEN" "{\"p_raid\":\"$RAID\"}")
[ "$(echo "${R#* }" | js 'd["ok"]')" = True ] || fail "begin_raid: $R"
q "update public.raids set fight_at = now() - interval '3 minutes' where id = '$RAID'"

# A forged claim: 3 stars, every building, but only 3 Spearmen at the map's edge.
N=$(q "select count(*) from public.raids r, jsonb_array_elements(r.plan) e join public.pvp_kinds k on k.kind = e ->> 'kind' and k.scores where r.id = '$RAID'")
ALL=$(python3 -c "print(','.join(str(i) for i in range($N)))")
RESULT="{\"stars\":3,\"percent\":100,\"steps\":2000,\"destroyed\":[$ALL],\"loot\":[],\"sprung\":[],\"drops\":[{\"at\":100,\"troop\":\"fighter\",\"x\":0,\"z\":0},{\"at\":103,\"troop\":\"fighter\",\"x\":0,\"z\":0},{\"at\":106,\"troop\":\"fighter\",\"x\":0,\"z\":0}]}"

echo "a player can't finish with their own result"
R=$(post /rest/v1/rpc/finish_raid "$TOKEN" "{\"p_raid\":\"$RAID\",\"p_result\":$RESULT}")
[ "$(echo "${R#* }" | js 'd["reason"]')" = referee ] || fail "finish_raid: $R"
echo "no token: refused"
R=$(post /functions/v1/raid-check "" "{\"raid\":\"$RAID\",\"result\":$RESULT}")
[ "${R%% *}" = 401 ] || fail "raid-check without a token: $R"

echo "raid-check"
T0=$(python3 -c 'import time; print(time.time())')
R=$(post /functions/v1/raid-check "$TOKEN" "{\"raid\":\"$RAID\",\"result\":$RESULT}")
T1=$(python3 -c 'import time; print(time.time())')
echo "  -> $R ($(python3 -c "print(round(($T1-$T0)*1000))") ms)"
[ "${R%% *}" = 200 ] || fail "raid-check: $R"
[ "$(echo "${R#* }" | js 'd["ok"]')" = True ] || fail "raid-check: $R"
ROW=$(q "select judged_by || ' ' || stars || ' ' || percent || ' ' || array_to_string(flags, ',') from public.raids where id = '$RAID'")
echo "  raid row: $ROW"
[ "$(echo "$ROW" | cut -d' ' -f1)" = referee ] || fail "not judged by the referee: $ROW"
echo "$ROW" | grep -q referee_differs || fail "the forged claim wasn't flagged: $ROW"
[ "$(echo "$ROW" | cut -d' ' -f2)" -lt 3 ] || fail "3 stars from 3 Spearmen at the edge: $ROW"
R2=$(post /functions/v1/raid-check "$TOKEN" "{\"raid\":\"$RAID\",\"result\":$RESULT}")
[ "$(echo "${R2#* }" | js 'd.get("repeat")')" = True ] || fail "a repeat: $R2"
[ "$(q "select count(*) from public.events where raid_id = '$RAID' and kind in ('loot_gold','loot_grain') and n > 0")" \
  = "$(echo "${R#* }" | js '(d["gold"] > 0) + (d["grain"] > 0)')" ] || fail "loot events not once"

q "update public.bots set active = true"
q "delete from auth.users where id = '$ME'"
echo PASS
