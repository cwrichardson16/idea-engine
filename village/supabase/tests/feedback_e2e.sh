#!/usr/bin/env bash
# Feedback end to end on a LOCAL Supabase stack (never production), through the real HTTP paths:
#  * the game: POST /rest/v1/rpc/file_feedback with a player's token (PostgREST), and the OLD client's
#    POST /rest/v1/bug_reports (still open until 015);
#  * the add-on: the anki function's pair / reviews / report actions with a device key; its version is
#    recorded in anki_links.info (addon_version, addon_seen_ms) only when sent (v4+), and the game's
#    report then carries it; the 'report' action is capped at 5 a day;
#  * notify-feedback served by the stack: refuses without the shared secret, and with it but without
#    Telegram secrets says "not set up" and sends nothing.
# Needs migrations 001-014 and village/supabase/functions in the stack's project. Usage:
#   API_URL=http://127.0.0.1:54321 PUBLISHABLE_KEY=... bash feedback_e2e.sh supabase_db_<project>
set -euo pipefail
C=${1:?container name}
case "${API_URL:-}" in http://127.0.0.1:*|http://localhost:*) ;; *) echo "refusing: API_URL must be a local stack"; exit 1 ;; esac
: "${PUBLISHABLE_KEY:?the publishable key of the stack}"
q() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 -c "$1"; }
js() { python3 -c "import json,sys; d=json.load(sys.stdin); print($1)"; }
B=$(mktemp)
trap 'rm -f "$B"' EXIT
post() { # path, token, body -> prints "status body"
  curl -s -o "$B" -w '%{http_code}' -X POST "$API_URL$1" -H "apikey: $PUBLISHABLE_KEY" \
    -H "authorization: Bearer $2" -H 'content-type: application/json' --data "$3"
  echo " $(cat "$B")"
}
n_ok=0; n_fail=0
check() { # name, expected, got
  if [ "$2" = "$3" ]; then n_ok=$((n_ok + 1)); echo "ok - $1"; else n_fail=$((n_fail + 1)); echo "not ok - $1: expected [$2] got [$3]"; fi
}
[ "$(q "select count(*) from public.players where id::text not like '%-4000-8000-0000000000__'")" -le 5 ] || { echo "FAIL: not a test database"; exit 1; }

player() { # -> "token id"
  local r e p t
  r=$(post /functions/v1/join "$PUBLISHABLE_KEY" '{}')
  e=$(echo "${r#* }" | js 'd["email"]'); p=$(echo "${r#* }" | js 'd["password"]')
  t=$(post "/auth/v1/token?grant_type=password" "$PUBLISHABLE_KEY" "{\"email\":\"$e\",\"password\":\"$p\"}")
  echo "$(echo "${t#* }" | js 'd["access_token"]') $(echo "${t#* }" | js 'd["user"]["id"]')"
}
pair() { # token, extra json fields -> device key
  local r code
  r=$(post /functions/v1/anki "$1" '{"action":"make"}')
  code=$(echo "${r#* }" | js 'd["code"]')
  r=$(post /functions/v1/anki "$PUBLISHABLE_KEY" "{\"action\":\"pair\",\"code\":\"$code\",\"utc_offset_min\":0,\"rollover_hour\":4,\"snapshot\":[]$2}")
  echo "${r#* }" | js 'd.get("device_key", "NONE")'
}

echo "== the game's report, through PostgREST"
read -r TOKEN ME <<<"$(player)"
R=$(post /rest/v1/rpc/file_feedback "$TOKEN" '{"p_kind":"idea","p_text":"more walls","p_meta":{"keep":2,"screen":"village","actions":["play","buy"]},"p_save":"v2|1|t@1"}')
check "file_feedback answers 200 {ok, id}" "200 True" "${R%% *} $(echo "${R#* }" | js 'd["ok"]')"
check "stored with the client meta and the server's view" "idea|2|game|false|" \
  "$(q "select kind || '|' || (meta->>'keep') || '|' || (meta->>'source') || '|' || (meta#>>'{server,anki_linked}') || '|' || coalesce(meta#>>'{server,addon_version}', '') from public.bug_reports where player_id = '$ME'")"
R=$(post /rest/v1/rpc/file_feedback "$PUBLISHABLE_KEY" '{"p_kind":"idea","p_text":"anon"}')
check "anon can't file (no token)" "401" "${R%% *}"
R=$(post /rest/v1/rpc/file_feedback "$TOKEN" "{\"p_kind\":\"broken\",\"p_text\":\"$(printf 'a%.0s' $(seq 1 2001))\"}")
check "2,001 characters: 400 with a sentence" "400 Keep it under 2,000 characters" "${R%% *} $(echo "${R#* }" | js 'd["message"]')"
R=$(post /rest/v1/bug_reports "$TOKEN" "{\"player_id\":\"$ME\",\"text\":\"old client box\",\"save\":\"v2|1|x@1\"}")
check "the old client's POST /rest/v1/bug_reports still answers 201" "201" "${R%% *}"
check "and reads as broken" "broken" "$(q "select kind from public.bug_reports where text = 'old client box'")"
curl -s -o "$B" -w '%{http_code}' "$API_URL/rest/v1/bug_reports?select=id" -H "apikey: $PUBLISHABLE_KEY" -H "authorization: Bearer $TOKEN" > "$B.code"
check "a player reads no reports over REST" "200 []" "$(cat "$B.code") $(cat "$B")"
rm -f "$B.code"

echo "== the add-on's version and report"
read -r T2 P2 <<<"$(player)"
OLDKEY=$(pair "$T2" "")
check "an old add-on (no version) pairs" "yes" "$([ "$OLDKEY" != NONE ] && echo yes || echo no)"
check "and leaves the version unset (v3 or older)" "unset" "$(q "select coalesce(info->>'addon_version', 'unset') from public.anki_links where player_id = '$P2'")"
R=$(post /functions/v1/anki "$PUBLISHABLE_KEY" "{\"action\":\"report\",\"key\":\"$OLDKEY\",\"text\":\"old add-on report\"}")
check "an old-style report (no version) is filed" "200" "${R%% *}"
check "still unset after it" "unset" "$(q "select coalesce(info->>'addon_version', 'unset') from public.anki_links where player_id = '$P2'")"

KEY=$(pair "$T2" ',"addon_version":4')
check "v4 pairs, version recorded at pairing" "4" "$(q "select info->>'addon_version' from public.anki_links where player_id = '$P2'")"
q "update public.anki_links set info = info - 'addon_version' - 'addon_seen_ms' where player_id = '$P2'" >/dev/null
DAY=$(python3 -c "import time; print(int((time.time() - 4*3600) // 86400))")
R=$(post /functions/v1/anki "$PUBLISHABLE_KEY" "{\"action\":\"reviews\",\"key\":\"$KEY\",\"anki_day\":$DAY,\"utc_offset_min\":0,\"rollover_hour\":4,\"reviews\":[],\"due_list\":[],\"held_list\":[],\"past_due\":[],\"addon_version\":4}")
check "a reviews sync is answered (not a server error)" "yes" "$([ "${R%% *}" -lt 500 ] && echo yes || echo "no: $R")"
check "the sync records the version" "4" "$(q "select info->>'addon_version' from public.anki_links where player_id = '$P2'")"
check "and when it was seen (within a minute)" "t" "$(q "select abs((info->>'addon_seen_ms')::bigint - (extract(epoch from now()) * 1000)::bigint) < 60000 from public.anki_links where player_id = '$P2'")"
check "other info keys kept" "0" "$(q "select info->>'snapshot_cards' from public.anki_links where player_id = '$P2'")"
R=$(post /functions/v1/anki "$PUBLISHABLE_KEY" "{\"action\":\"snapshot\",\"key\":\"$KEY\",\"snapshot\":[],\"addon_version\":5}")
check "a snapshot call records a newer version" "5" "$(q "select info->>'addon_version' from public.anki_links where player_id = '$P2'")"
R=$(post /rest/v1/rpc/file_feedback "$T2" '{"p_kind":"broken","p_text":"from the game"}')
check "the game's report carries the add-on version and Anki linked" "true|5" \
  "$(q "select (meta#>>'{server,anki_linked}') || '|' || (meta#>>'{server,addon_version}') from public.bug_reports where player_id = '$P2' and text = 'from the game'")"

R=$(post /functions/v1/anki "$PUBLISHABLE_KEY" "{\"action\":\"report\",\"key\":\"$KEY\",\"text\":\"  sync\\n fails \",\"last_error\":\"timed out\",\"addon_version\":5}")
check "report: 200 {ok, id}" "200 True" "${R%% *} $(echo "${R#* }" | js 'd["ok"]')"
check "stored as broken with source, version and last error" "broken|sync fails|anki-addon|5|timed out" \
  "$(q "select kind || '|' || text || '|' || (meta->>'source') || '|' || (meta->>'addon_version') || '|' || (meta->>'last_error') from public.bug_reports where player_id = '$P2' and text = 'sync fails'")"
for i in 3 4 5; do post /functions/v1/anki "$PUBLISHABLE_KEY" "{\"action\":\"report\",\"key\":\"$KEY\",\"text\":\"r$i\",\"addon_version\":5}" >/dev/null; done
R=$(post /functions/v1/anki "$PUBLISHABLE_KEY" "{\"action\":\"report\",\"key\":\"$KEY\",\"text\":\"sixth\",\"addon_version\":5}")
check "the sixth add-on report in a day: 429 with a sentence" "429 That's 5 reports from Anki today. Thank you! Send more tomorrow." "${R%% *} $(echo "${R#* }" | js 'd["error"]')"
R=$(post /functions/v1/anki "$PUBLISHABLE_KEY" '{"action":"report","key":"00000000-0000-0000-0000-000000000000.nope","text":"x"}')
check "a wrong device key: 401" "401" "${R%% *}"
R=$(post /functions/v1/anki "$PUBLISHABLE_KEY" "{\"action\":\"report\",\"key\":\"$KEY\",\"text\":\"   \"}")
check "an empty report: 400" "400" "${R%% *}"

echo "== notify-feedback served locally (no real Telegram)"
R=$(post /functions/v1/notify-feedback "$PUBLISHABLE_KEY" '{"mode":"test"}')
case "${R%% *}" in 401|500) check "without the shared secret it refuses" refused refused ;; *) check "without the shared secret it refuses" refused "${R%% *}" ;; esac
R=$(curl -s -w ' %{http_code}' -X POST "$API_URL/functions/v1/notify-feedback" -H 'content-type: application/json' --data '{"mode":"test"}')
check "no JWT needed (the database calls it); with its secret unset it refuses everyone and says so" \
  '{"error":"not set up: NOTIFY_FEEDBACK_SECRET missing"} 500' "$R"

q "delete from auth.users where id in ('$ME', '$P2')" >/dev/null
echo "feedback e2e ok: $n_ok  not ok: $n_fail"
[ "$n_fail" = 0 ]
