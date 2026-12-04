#!/usr/bin/env bash
# Checks migration 017_save_sanity.sql on a LOCAL Supabase stack at 001-016 (never production):
#   1. every fixture case (supabase/fixtures/save_sanity_cases.tsv: real kept saves from
#      logic/tests/save_rules.rs, each checked against the game) gets its verdict:
#      pass = stored, no flag; flag:<r> = stored AND flagged r; refuse:<r> = not stored, flagged refused;
#   2. size, contract_newer (p_contract), older_client; a refusal changes nothing (save, events);
#   3. the history ring: a Keep reset sets the good save aside; flagged-after-flagged doesn't;
#      newest 5 kept; save_history_restore puts one back (version bumped, undo row);
#   4. the live client's request through PostgREST (data/src/lib.rs "save" body, with its
#      p_tz and the game's own PvP snapshot): 200 {ok, version, base: ok}; a refusal is HTTP 422
#      and its flag row survives (committed); conflict still answers 200 with the cloud text;
#   5. anon/authenticated can't read the new tables or call the helpers;
#   6. rollback/017_save_sanity_down.sql: put_save back to 010's, tables and jobs gone; 017 re-applied.
# Usage: bash village/supabase/tests/017_save_sanity_check.sh supabase_db_<project> <api_url> <anon_key> <service_role_key>
set -euo pipefail
C=${1:?container name}
API=${2:?api url}
ANON=${3:?anon key}
SERVICE=${4:?service role key}
case "$API" in http://127.0.0.1:*|http://localhost:*) ;; *) echo "refusing: $API is not local"; exit 1 ;; esac
HERE=$(cd "$(dirname "$0")/.." && pwd)
TMP=$(mktemp -d)
qp() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 "$@"; }
pass=0
fail() { echo "FAIL: $*"; exit 1; }
ok() { echo "ok - $1"; pass=$((pass + 1)); }
eq() { # description, sql, expected
  local got; got=$(qp -c "$2" 2>&1) || true
  [ "$got" = "$3" ] || fail "$1: expected [$3], got [$got]"
  ok "$1"
}
[ "$(qp -c "select count(*) from pg_namespace where nspname = 'backup'")" = 1 ] || fail "needs 016 applied"
[ "$(qp -c "select count(*) from pg_class where relname = 'save_flags'")" = 0 ] || fail "017 is already applied; start from 016"
[ "$(qp -c "select count(*) from public.players where id::text not like '%-4000-8000-0000000000__'")" = 0 ] || fail "the database has real players; local test database only"

n=0
newu() { # a fresh test player id, in $U (not in a subshell: n counts)
  n=$((n + 1)); U=$(printf 'cdcdcd%02d-0000-4000-8000-0000000000%02d' "$n" "$n")
  qp -c "insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
         values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', '$U@sanity.test', '', '{}', '{}', now(), now())" >/dev/null
}
as() { # player, sql (PostgREST's role and claims)
  qp -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$1\",\"role\":\"authenticated\",\"iat\":$(date +%s)}'; set local role authenticated; $2; commit;"
}
case_file() { # name -> file with that case's text
  awk -F'\t' -v n="$1" '$1 == n { printf "%s", $3 }' "$HERE/fixtures/save_sanity_cases.tsv" > "$TMP/case.txt"
  [ -s "$TMP/case.txt" ] || fail "no fixture case [$1]"
  echo "$TMP/case.txt"
}
put() { # player, text file, contract, base -> put_save's answer (the text goes in as a psql variable)
  printf "create table if not exists public.tmp_save (t text); truncate public.tmp_save;
          insert into public.tmp_save values (:'t'); grant select on public.tmp_save to authenticated;" | qp -v t="$(cat "$2")" >/dev/null
  as "$1" "select public.put_save((select t from public.tmp_save), $3, $4)" 2>&1
}

echo "== apply 017"
qp -c "select md5(pg_get_functiondef('public.put_save(text,int,int,bigint[],int,jsonb)'::regprocedure))" > "$TMP/put_save_010.sql"
qp < "$HERE/migrations/017_save_sanity.sql" >/dev/null
eq "both cron jobs scheduled" "select string_agg(jobname || ' ' || schedule, ' | ' order by jobname) from cron.job where jobname like 'save-flags-%'" \
  "save-flags-digest 10 15 * * * | save-flags-retention 40 9 * * *"
eq "save_contract_max is the game's SAVE_CONTRACT" "select public.save_contract_max()" \
  "$(grep -o 'pub const SAVE_CONTRACT: u32 = [0-9]*' "$HERE/../logic/src/economy.rs" | grep -o '[0-9]*$')"

echo "== 1. every fixture case"
while IFS=$'\t' read -r -u 3 name want text; do
  newu
  printf '%s' "$text" > "$TMP/c.txt"
  got=$(put "$U" "$TMP/c.txt" 22 0)
  flags=$(qp -c "select coalesce(string_agg(reason || ':' || refused, ',' order by reason), '') from public.save_flags where player_id = '$U'")
  stored=$(qp -c "select count(*) from public.saves where player_id = '$U'")
  case "$want" in
    pass) [ "$got" = '{"ok": true, "base": null, "version": 1}' ] && [ "$stored" = 1 ] && [ -z "$flags" ] || fail "$name: [$got] stored=$stored flags=[$flags]" ;;
    flag:*) [ "$got" = '{"ok": true, "base": null, "version": 1}' ] && [ "$stored" = 1 ] && [ "$flags" = "${want#flag:}:false" ] || fail "$name: [$got] stored=$stored flags=[$flags]" ;;
    refuse:*) r=${want#refuse:}
      [ "$got" = "{\"ok\": false, \"message\": \"save refused: $r\", \"refused\": \"$r\"}" ] && [ "$stored" = 0 ] && [ "$flags" = "$r:true" ] || fail "$name: [$got] stored=$stored flags=[$flags]" ;;
  esac
  ok "$want: $name"
done 3< "$HERE/fixtures/save_sanity_cases.tsv"

echo "== 2. size, contract, older client; a refusal changes nothing"
LEGIT=$(case_file "legit v22 village"); cp "$LEGIT" "$TMP/legit.txt"; LEGIT=$TMP/legit.txt
FRESH=$(case_file "legit fresh village"); cp "$FRESH" "$TMP/fresh.txt"; FRESH=$TMP/fresh.txt
GOLD=$(case_file "gold far over every cap"); cp "$GOLD" "$TMP/gold.txt"; GOLD=$TMP/gold.txt
HERO=$(case_file "Dragon Knight 60 at Keep 5"); cp "$HERO" "$TMP/hero.txt"; HERO=$TMP/hero.txt
python3 -c "import sys; open(sys.argv[1],'w').write('v2|1|' + '1,'*60000 + '1@1')" "$TMP/big.txt"
newu
[ "$(put "$U" "$TMP/big.txt" 22 0)" = '{"ok": false, "message": "save refused: size", "refused": "size"}' ] || fail "size"
ok "size: a 120 KB upload is refused"
[ "$(put "$U" "$LEGIT" 23 0)" = '{"ok": false, "message": "save refused: contract_newer", "refused": "contract_newer"}' ] || fail "p_contract 23"
ok "contract_newer: p_contract above the server's"
[ "$(put "$U" "$LEGIT" 22 0)" = '{"ok": true, "base": null, "version": 1}' ] || fail "legit after refusals"
ok "the same player's legit save then goes in"
qp -c "insert into public.events (player_id, kind, n) values ('$U', 'review', 3)" >/dev/null
EV=$(qp -c "select id from public.events where player_id = '$U'")
as "$U" "select public.put_save((select t from public.tmp_save), 19, 1, array[$EV]::bigint[])" > "$TMP/r.out" 2>&1
grep -q '"refused": "older_client"' "$TMP/r.out" || fail "older client: $(cat "$TMP/r.out")"
ok "older_client: a contract-19 build over a contract-22 save is refused"
eq "the refused upload changed nothing (version, contract, event still pending)" \
  "select s.version || ' ' || s.contract || ' ' || e.applied from public.saves s, public.events e where s.player_id = '$U' and e.id = $EV" "1 22 false"
eq "refusals are flagged with a count and the day" \
  "select string_agg(reason || ' n=' || n || ' refused=' || refused, ', ' order by reason) from public.save_flags where player_id = '$U'" \
  "contract_newer n=1 refused=true, older_client n=1 refused=true, size n=1 refused=true"

echo "== 3. the history ring"
newu; v=0
put "$U" "$LEGIT" 22 $v >/dev/null; v=1
eq "a clean save: no history" "select count(*) from public.save_history where player_id = '$U'" "0"
put "$U" "$LEGIT" 22 $v >/dev/null; v=2
eq "clean over clean: no history, no flag" "select (select count(*) from public.save_history where player_id = '$U') || ' ' || (select count(*) from public.save_flags where player_id = '$U')" "0 0"
[ "$(put "$U" "$FRESH" 22 $v)" = '{"ok": true, "base": null, "version": 3}' ] || fail "reset stored"; v=3
eq "a Keep reset (a fresh village) is stored, flagged keep_down, the good save set aside" \
  "select (select string_agg(reason, ',' order by reason) from public.save_flags where player_id = '$U') || ' | ' ||
          (select version || ' ' || why || ' ' || (text = (select t from public.tmp_save)) from public.save_history where player_id = '$U')" \
  "keep_down | 2 keep_down false"
eq "the set-aside save is the legit village" "select text from public.save_history where player_id = '$U'" "$(cat "$LEGIT")"
H=$(qp -c "select id from public.save_history where player_id = '$U'")
eq "save_history_restore answers" "select public.save_history_restore('$U', $H) - 'undo'" '{"ok": true, "version": 4, "restored": '"$H"'}'
eq "it put the set-aside save back, version bumped, the reset kept as its undo" \
  "select (select version || ' ' || (text = (select text from public.save_history where id = $H)) from public.saves where player_id = '$U') || ' ' || (select count(*) from public.save_history where player_id = '$U' and why = 'before restore of #$H')" \
  "4 true 1"
v=4
put "$U" "$GOLD" 22 $v >/dev/null; v=5
put "$U" "$HERO" 22 $v >/dev/null; v=6
eq "clean -> flagged sets the clean one aside; flagged -> flagged does not" \
  "select string_agg(why, ' / ' order by id) from public.save_history where player_id = '$U'" \
  "keep_down / before restore of #$H / gold_over_cap"
for i in 1 2 3 4; do
  put "$U" "$FRESH" 22 $v >/dev/null; v=$((v + 1))
  put "$U" "$LEGIT" 22 $v >/dev/null; v=$((v + 1))
done
eq "the ring keeps the newest 5" "select count(*) || ' ' || max(version) from public.save_history where player_id = '$U'" "5 $((v - 2))"
eq "repeats count on one row per reason and day" "select n from public.save_flags where player_id = '$U' and reason = 'keep_down'" "5"

KEGS=$(case_file "8 more Powder Kegs than Keep 5 allows"); cp "$KEGS" "$TMP/kegs.txt"; KEGS=$TMP/kegs.txt
newu
put "$U" "$KEGS" 22 0 >/dev/null
put "$U" "$FRESH" 22 1 >/dev/null
eq "31 buildings down to 5 (-80%): flagged shrink, the bigger village set aside" \
  "select (select string_agg(reason, ',' order by reason) from public.save_flags where player_id = '$U') || ' | ' || (select why from public.save_history where player_id = '$U')" \
  "count_over_keep,keep_down,shrink | keep_down,shrink"

echo "== 4. the live client's request through PostgREST"
curl_json() { # method path token body -> "status body"
  curl -s -o "$TMP/body" -w '%{http_code}' -X "$1" "$API$2" -H "apikey: $ANON" -H "Authorization: Bearer $3" -H 'Content-Type: application/json' --data-binary @"$4"
  printf ' %s' "$(cat "$TMP/body")"
}
EMAIL="sanity$(date +%s)@sanity.test"; PW="pw-$(date +%s)-local"
printf '{"email":"%s","password":"%s","email_confirm":true}' "$EMAIL" "$PW" > "$TMP/u.json"
curl -s -X POST "$API/auth/v1/admin/users" -H "apikey: $SERVICE" -H "Authorization: Bearer $SERVICE" -H 'Content-Type: application/json' --data-binary @"$TMP/u.json" > "$TMP/user.json"
RU=$(python3 -c "import json,sys; print(json.load(open(sys.argv[1]))['id'])" "$TMP/user.json")
printf '{"email":"%s","password":"%s"}' "$EMAIL" "$PW" > "$TMP/s.json"
TOKEN=$(curl -s -X POST "$API/auth/v1/token?grant_type=password" -H "apikey: $ANON" -H 'Content-Type: application/json' --data-binary @"$TMP/s.json" | python3 -c "import json,sys; print(json.load(sys.stdin)['access_token'])")
body() { # text file, contract, base, events json, snapshot file|"" -> body file (data/src/lib.rs "save")
  python3 - "$@" > "$TMP/req.json" <<'PY'
import json, sys
text, contract, base, events, snap = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), json.loads(sys.argv[4]), sys.argv[5]
b = {"p_text": open(text).read(), "p_contract": contract, "p_base": base, "p_event_ids": events, "p_tz": -420}
if snap:
    b["p_snapshot"] = json.loads(open(snap).read())
print(json.dumps(b))
PY
  echo "$TMP/req.json"
}
R=$(curl_json POST /rest/v1/rpc/put_save "$TOKEN" "$(body "$LEGIT" 22 0 '[]' "$HERE/fixtures/save_sanity_snapshot.json")")
[ "$R" = '200 {"ok": true, "base": "ok", "version": 1}' ] || fail "client save: $R"
ok "the game's save + its own PvP snapshot: $R"
eq "stored byte for byte, the base matches" "select text = '$(cat "$LEGIT")' from public.saves where player_id = '$RU'" "t"
eq "the base is the game's snapshot (Keep 5)" "select keep || ' ' || save_version from public.bases where player_id = '$RU'" "5 1"
R=$(curl_json POST /rest/v1/rpc/put_save "$TOKEN" "$(body "$LEGIT" 19 1 '[]' "")")
case "$R" in "422 "*'"refused": "older_client"'*) ;; *) fail "client refusal: $R" ;; esac
ok "a refusal answers HTTP 422 (the game keeps its village and retries): ${R:0:60}..."
eq "and its flag row was committed" "select reason || ' ' || refused from public.save_flags where player_id = '$RU'" "older_client true"
eq "the save is untouched" "select version || ' ' || contract from public.saves where player_id = '$RU'" "1 22"
R=$(curl_json POST /rest/v1/rpc/put_save "$TOKEN" "$(body "$GOLD" 22 0 '[]' "")")
case "$R" in '200 {"ok": false, "text": "v2|'*'"version": 1, "conflict": true}') ;; *) fail "conflict: ${R:0:120}" ;; esac
ok "a stale base still answers 200 conflict with the cloud save"
R=$(curl_json POST /rest/v1/rpc/put_save "$TOKEN" "$(body "$GOLD" 22 1 '[]' "$HERE/fixtures/save_sanity_snapshot.json")")
[ "$R" = '200 {"ok": true, "base": "ok", "version": 2}' ] || fail "flagged save: $R"
ok "a suspicious save is stored as before: $R"

echo "== 5. access"
for t in save_flags save_history save_kinds save_limits save_keeps save_hero_caps; do
  R=$(curl -s -o /dev/null -w '%{http_code}' "$API/rest/v1/$t?select=*" -H "apikey: $ANON" -H "Authorization: Bearer $TOKEN")
  B=$(curl -s "$API/rest/v1/$t?select=*" -H "apikey: $ANON" -H "Authorization: Bearer $TOKEN")
  case "$R $B" in "200 []"|4*) ;; *) fail "authenticated reads $t: $R $B" ;; esac
done
ok "a player can't read flags, history or rules"
for f in save_parse save_flags_of save_history_restore save_contract_max; do
  R=$(curl -s -o /dev/null -w '%{http_code}' -X POST "$API/rest/v1/rpc/$f" -H "apikey: $ANON" -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' -d '{}')
  case "$R" in 4*) ;; *) fail "authenticated calls $f: $R" ;; esac
done
ok "a player can't call the helpers"
R=$(curl -s -o /dev/null -w '%{http_code}' "$API/rest/v1/save_history?select=*" -H "apikey: $SERVICE" -H "Authorization: Bearer $SERVICE")
[ "${R:0:1}" = 4 ] || fail "service role reads save_history: $R"
R=$(curl -s "$API/rest/v1/save_flags?select=id,reason&player_id=eq.$RU" -H "apikey: $SERVICE" -H "Authorization: Bearer $SERVICE")
case "$R" in *older_client*) ;; *) fail "service role (notify-feedback) reads flags: $R" ;; esac
ok "service role (notify-feedback) reads flags, not history"

echo "== 6. rollback"
qp < "$HERE/rollback/017_save_sanity_down.sql" >/dev/null
eq "put_save is 010's again" "select md5(pg_get_functiondef('public.put_save(text,int,int,bigint[],int,jsonb)'::regprocedure))" "$(cat "$TMP/put_save_010.sql")"
eq "tables, helpers and jobs gone" "select (select count(*) from pg_class where relname in ('save_flags','save_history','save_kinds','save_limits','save_keeps','save_hero_caps'))
  + (select count(*) from pg_proc where proname in ('save_parse','save_flags_of','save_flag','save_history_restore','save_contract_max'))
  + (select count(*) from cron.job where jobname like 'save-flags-%')" "0"
qp < "$HERE/migrations/017_save_sanity.sql" >/dev/null
eq "017 re-applies after the rollback" "select public.save_contract_max() > 0" "t"
qp -c "drop table if exists public.tmp_save" >/dev/null
echo "PASS: $pass checks"
