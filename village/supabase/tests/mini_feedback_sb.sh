#!/bin/bash
# Runs ON THE MINI: a LOCAL Supabase stack (never production) for the feedback release (FEEDBACK-LAUNCH.md).
# Takes the mini's one-heavy-job lock itself (the same lock tools/mini-test.sh uses).
#   1. 001-013 (production today) by `supabase start`, with this branch's edge functions
#      (notify-feedback served without JWT checks, as production deploys it).
#   2. tests/014_feedback_check.sh: 014 applied over an old-style report, its tests, its rollback
#      (schema identical), re-applied, and 015 (RPC only) + its rollback.
#   3. tests/feedback_e2e.sh: the game's RPC and the old client's insert over HTTP, the add-on's version
#      and report through the anki function, notify-feedback's refusals.
#   4. test_server.py (every group): the anki function still pays and links as before.
# Stops the stack. Usage: bash mini_feedback_sb.sh <run copy's village dir> <stack folder>
set -u
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
WT=${1:?the run copy of village/, e.g. ~/Projects/runs/agent-x/village}
SB=${2:?a stack folder of this run, e.g. ~/Projects/runs/agent-x-sb}
until mkdir ~/.mini-test.lock 2>/dev/null; do sleep 15; done
P=feedback-local
C=supabase_db_$P
cleanup() { (cd "$SB" && supabase stop --project-id $P --no-backup >/dev/null 2>&1); rmdir ~/.mini-test.lock; }
trap cleanup EXIT
mkdir -p "$SB/supabase/migrations" "$SB/supabase/functions"
if [ ! -f "$SB/supabase/config.toml" ]; then
  sed "s/^project_id = .*/project_id = \"$P\"/" ~/Projects/runs/bots-sb/supabase/config.toml > "$SB/supabase/config.toml"
  printf '\n[functions.notify-feedback]\nverify_jwt = false\n' >> "$SB/supabase/config.toml"
fi
rm -f "$SB"/supabase/migrations/*.sql
for f in "$WT"/supabase/migrations/0{01,02,03,04,05,06,07,08,09,10,11,12,13}_*.sql; do cp "$f" "$SB/supabase/migrations/"; done
rsync -a --delete "$WT/supabase/functions/" "$SB/supabase/functions/"
echo "migrations at start: $(ls "$SB/supabase/migrations" | tr '\n' ' ')"
cd "$SB" && supabase stop --project-id $P --no-backup >/dev/null 2>&1
supabase start > start.log 2>&1 || { tail -20 start.log; exit 1; }
eval "$(supabase status -o env 2>/dev/null | grep -E '^(API_URL|PUBLISHABLE_KEY|ANON_KEY)=')"
case "$API_URL" in http://127.0.0.1:*) ;; *) echo "refusing: $API_URL"; exit 1 ;; esac
PUBLISHABLE_KEY=${PUBLISHABLE_KEY:-$ANON_KEY}
export API_URL PUBLISHABLE_KEY
echo "stack: $API_URL"
rc=0
q() { docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -At -c "$1"; }

echo "=== 1. 014 on top of 001-013: apply, tests, rollback, re-apply, 015"
bash "$WT/supabase/tests/014_feedback_check.sh" "$C" || rc=1

SECRET=$(openssl rand -hex 24)
q "insert into public.anki_config (key, value) values ('test_secret', '$SECRET') on conflict (key) do update set value = excluded.value;" >/dev/null || rc=1
for i in $(seq 1 30); do
  code=$(curl -s -o /dev/null -w '%{http_code}' -X POST "$API_URL/functions/v1/anki" -H "apikey: $ANON_KEY" -H 'content-type: application/json' -d '{}')
  [ "$code" = "400" ] && break
  sleep 2
done
echo "anki function: $code"

echo "=== 2. end to end over HTTP"
bash "$WT/supabase/tests/feedback_e2e.sh" "$C" || rc=1

echo "=== 3. test_server.py (the anki function's existing behaviour)"
(cd "$WT/anki-addon" && STONEHAVEN_SUPA_URL="$API_URL" STONEHAVEN_SUPA_KEY="$ANON_KEY" ANKI_TEST_SECRET="$SECRET" python3 test_server.py) > "$SB/server.out" 2>&1 || rc=1
grep -E "^FAIL |passed in" "$SB/server.out"
echo "exit $rc"
exit $rc
