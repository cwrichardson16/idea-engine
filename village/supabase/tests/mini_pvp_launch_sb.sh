#!/bin/bash
# Runs ON THE MINI: a LOCAL Supabase stack (never production) in
# ~/Projects/runs/pvp-launch-sb with migrations 001-011 (no 012) and this
# branch's edge functions; then the 013 rollback check (which applies 013),
# the launch tests, the bots tests, the 010 tests (bots and referee switched
# off: 010's rules), and the raid-check end to end through the edge runtime.
# Stops the stack. Usage: bash mini_pvp_launch_sb.sh <run copy's village dir>
set -u
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:$PATH"
WT=${1:?the run copy of village/, e.g. ~/Projects/runs/agent-x/village}
until mkdir ~/.mini-test.lock 2>/dev/null; do sleep 15; done
SB=~/Projects/runs/pvp-launch-sb
P=pvp-launch-local
C=supabase_db_$P
cleanup() { (cd "$SB" && supabase stop --project-id $P --no-backup >/dev/null 2>&1); rmdir ~/.mini-test.lock; }
trap cleanup EXIT
mkdir -p "$SB/supabase/migrations" "$SB/supabase/functions"
[ -f "$SB/supabase/config.toml" ] || sed "s/^project_id = .*/project_id = \"$P\"/" ~/Projects/runs/bots-sb/supabase/config.toml > "$SB/supabase/config.toml"
rm -f "$SB"/supabase/migrations/*.sql
for f in "$WT"/supabase/migrations/0{01,02,03,04,05,06,07,08,09,10,11}_*.sql; do cp "$f" "$SB/supabase/migrations/"; done
rsync -a --delete "$WT/supabase/functions/" "$SB/supabase/functions/"
ls "$SB/supabase/migrations" | tr '\n' ' '; echo
cd "$SB" && supabase stop --project-id $P --no-backup >/dev/null 2>&1
supabase start > start.log 2>&1 || { tail -20 start.log; exit 1; }
eval "$(supabase status -o env 2>/dev/null | grep -E '^(API_URL|PUBLISHABLE_KEY)=')"
case "$API_URL" in http://127.0.0.1:*) ;; *) echo "refusing: $API_URL"; exit 1 ;; esac
export API_URL PUBLISHABLE_KEY
echo "stack: $API_URL"
rc=0
psqlf() { docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -f - < "$1" > "$2" 2>&1; }
report() { # name, output file
  grep -E "^(not ok|# )" "$2"; echo "$1 ok: $(grep -c '^ok' "$2")  not ok: $(grep -c '^not ok' "$2")"
  grep -q "^not ok" "$2" && rc=1
  grep -iE "^psql:.*error|ERROR:" "$2" | head -5
  return 0
}
echo "=== 013 rollback check (applies 013)"
bash "$WT/supabase/tests/013_bots_rollback_check.sh" "$C" || rc=1
echo "=== 013 launch tests"
psqlf "$WT/supabase/tests/013_launch_test.sql" "$SB/launch.out"; report launch "$SB/launch.out"
echo "=== 013 bots tests"
psqlf "$WT/supabase/tests/013_bots_test.sql" "$SB/013.out"; report 013 "$SB/013.out"
echo "=== 010 tests after 013 (bots and the referee switched off: 010's rules)"
docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -At -c "update public.bots set active = false; update public.pvp_settings set referee_required = false"
psqlf "$WT/supabase/tests/010_pvp_test.sql" "$SB/010.out"; report 010 "$SB/010.out"
docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -At -c "update public.bots set active = true; update public.pvp_settings set referee_required = true"
echo "=== raid-check end to end (edge runtime + wasm referee)"
bash "$WT/supabase/tests/raid_check_e2e.sh" "$C" || { rc=1; docker logs --tail 30 supabase_edge_runtime_$P 2>&1 | tail -30; }
echo "exit $rc"
exit $rc
