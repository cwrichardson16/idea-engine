#!/bin/bash
# Runs ON THE MINI: a LOCAL Supabase stack (never production) with the migrations in PRODUCTION order for
# the Lore release (LORE-LAUNCH.md): 001-011 (production today), then 013 (the PvP release), then 012
# (this release), with this branch's edge functions. Takes the mini's one-heavy-job lock itself.
#   1. 001-011 by `supabase start`; the 013 rollback check (applies 013, rolls back, re-applies).
#   2. Before 012: 013 launch + bots tests, 010 tests (bots/referee off), raid-check end to end, and
#      test_server.py pre012_case (the new anki function pays no card rewards before 012).
#   3. 012 applied on top of 013 (as production will); its checks (card columns, the event lock, grants).
#   4. After 012: test_server.py (every group, panel and cards included), 013 launch + bots tests and the
#      010 tests again (012 must not disturb PvP), raid-check end to end again.
# Stops the stack. Usage: bash mini_lore_launch_sb.sh <run copy's village dir> <stack folder>
set -u
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:$PATH"
WT=${1:?the run copy of village/, e.g. ~/Projects/runs/agent-x/village}
SB=${2:?a stack folder of this run, e.g. ~/Projects/runs/agent-x-sb}
until mkdir ~/.mini-test.lock 2>/dev/null; do sleep 15; done
P=lore-launch-local
C=supabase_db_$P
cleanup() { (cd "$SB" && supabase stop --project-id $P --no-backup >/dev/null 2>&1); rmdir ~/.mini-test.lock; }
trap cleanup EXIT
mkdir -p "$SB/supabase/migrations" "$SB/supabase/functions"
[ -f "$SB/supabase/config.toml" ] || sed "s/^project_id = .*/project_id = \"$P\"/" ~/Projects/runs/bots-sb/supabase/config.toml > "$SB/supabase/config.toml"
rm -f "$SB"/supabase/migrations/*.sql
for f in "$WT"/supabase/migrations/0{01,02,03,04,05,06,07,08,09,10,11}_*.sql; do cp "$f" "$SB/supabase/migrations/"; done
rsync -a --delete "$WT/supabase/functions/" "$SB/supabase/functions/"
echo "migrations at start: $(ls "$SB/supabase/migrations" | tr '\n' ' ')"
cd "$SB" && supabase stop --project-id $P --no-backup >/dev/null 2>&1
supabase start > start.log 2>&1 || { tail -20 start.log; exit 1; }
eval "$(supabase status -o env 2>/dev/null | grep -E '^(API_URL|PUBLISHABLE_KEY|ANON_KEY)=')"
case "$API_URL" in http://127.0.0.1:*) ;; *) echo "refusing: $API_URL"; exit 1 ;; esac
export API_URL PUBLISHABLE_KEY
echo "stack: $API_URL"
rc=0
q() { docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -At -c "$1"; }
psqlf() { docker exec -i "$C" psql -U supabase_admin -d postgres -X -q -f - < "$1" > "$2" 2>&1; }
report() { # name, output file
  grep -E "^(not ok|# )" "$2"; echo "$1 ok: $(grep -c '^ok' "$2")  not ok: $(grep -c '^not ok' "$2")"
  grep -q "^not ok" "$2" && rc=1
  if grep -qE "^psql:.*error|ERROR:" "$2"; then grep -E "^psql:.*error|ERROR:" "$2" | head -5; rc=1; fi
  return 0
}
pvp_suites() { # label
  psqlf "$WT/supabase/tests/013_launch_test.sql" "$SB/launch-$1.out"; report "013 launch ($1)" "$SB/launch-$1.out"
  psqlf "$WT/supabase/tests/013_bots_test.sql" "$SB/013-$1.out"; report "013 bots ($1)" "$SB/013-$1.out"
  q "update public.bots set active = false; update public.pvp_settings set referee_required = false" >/dev/null
  psqlf "$WT/supabase/tests/010_pvp_test.sql" "$SB/010-$1.out"; report "010 ($1)" "$SB/010-$1.out"
  q "update public.bots set active = true; update public.pvp_settings set referee_required = true" >/dev/null
}
SECRET=$(openssl rand -hex 24)
q "insert into public.anki_config (key, value) values ('test_secret', '$SECRET') on conflict (key) do update set value = excluded.value;" >/dev/null || rc=1
for i in $(seq 1 30); do
  code=$(curl -s -o /dev/null -w '%{http_code}' -X POST "$API_URL/functions/v1/anki" -H "apikey: $ANON_KEY" -H 'content-type: application/json' -d '{}')
  [ "$code" = "400" ] && break
  sleep 2
done
echo "anki function: $code"
srv() { (cd "$WT/anki-addon" && STONEHAVEN_SUPA_URL="$API_URL" STONEHAVEN_SUPA_KEY="$ANON_KEY" ANKI_TEST_SECRET="$SECRET" python3 test_server.py "$@"); }

echo "=== 1. 013 on top of 001-011 (rollback check: apply, roll back, re-apply)"
bash "$WT/supabase/tests/013_bots_rollback_check.sh" "$C" || rc=1
echo "=== 2. before 012"
pvp_suites before012
bash "$WT/supabase/tests/raid_check_e2e.sh" "$C" > "$SB/e2e-before012.out" 2>&1 || { rc=1; tail -20 "$SB/e2e-before012.out"; }
echo "raid-check e2e (before 012): $(tail -1 "$SB/e2e-before012.out")"
q "select 'card columns before 012: ' || count(*) from information_schema.columns where table_name='anki_days' and column_name in ('prior_cards','cards','paid_cards','paid_card_chests');"
srv pre012_case > "$SB/pre012.out" 2>&1 || rc=1
grep -E "^(PASS|FAIL) |passed in" "$SB/pre012.out"
echo "=== 3. apply 012 after 013 (production order); its rollback puts the schema back exactly; re-apply"
dump() { docker exec "$C" pg_dump -U supabase_admin -d postgres --schema-only -n public | grep -v '^--' | grep -v '^\\\(un\)\?restrict' | grep -v '^$'; }
dump > "$SB/before012.sql"
ap() { docker exec -i "$C" psql -U postgres -d postgres -X -q -v ON_ERROR_STOP=1 < "$1"; }
ap "$WT/supabase/migrations/012_cards_lore_xp.sql" || { echo "FAIL: 012 did not apply after 013"; rc=1; }
ap "$WT/supabase/rollback/012_cards_lore_xp_down.sql" || { echo "FAIL: 012 rollback did not run"; rc=1; }
dump > "$SB/after012down.sql"
if diff -u "$SB/before012.sql" "$SB/after012down.sql" > "$SB/rollback012.diff"; then echo "012 rollback: schema identical to before 012"
else echo "FAIL: schema after the 012 rollback differs"; head -40 "$SB/rollback012.diff"; rc=1; fi
ap "$WT/supabase/migrations/012_cards_lore_xp.sql" || { echo "FAIL: 012 did not re-apply"; rc=1; }
# Roll-forward only once anything was paid: with an xp event present the rollback must refuse and change nothing.
q "set session_replication_role = replica; insert into public.events (player_id, kind, n, day) values ('00000000-0000-4000-8000-00000000ffff', 'xp', 1, 1); set session_replication_role = origin;" >/dev/null
if ap "$WT/supabase/rollback/012_cards_lore_xp_down.sql" > "$SB/rollback-refused.out" 2>&1; then echo "FAIL: the 012 rollback ran although a card payout exists"; rc=1
elif grep -q "refusing the 012 rollback" "$SB/rollback-refused.out" && [ "$(q "select count(*) from information_schema.columns where table_name='anki_days' and column_name in ('prior_cards','cards','paid_cards','paid_card_chests')")" = 4 ]; then
  echo "012 rollback refused once a card payout exists (columns kept)"
else echo "FAIL: 012 rollback guard"; cat "$SB/rollback-refused.out"; rc=1; fi
q "delete from public.events where player_id = '00000000-0000-4000-8000-00000000ffff'" >/dev/null
q "select 'anki_days card columns: ' || count(*) from information_schema.columns where table_name='anki_days' and column_name in ('prior_cards','cards','paid_cards','paid_card_chests');
   select 'anki_commit takes the event lock: ' || (pg_get_functiondef('public.anki_commit(uuid,int,jsonb)'::regprocedure) like '%lock_player_events(p_player)%');
   select 'commit/pair_v2 executable by anon: ' || has_function_privilege('anon', 'public.anki_commit(uuid,int,jsonb)', 'execute') || '/' || has_function_privilege('anon', 'public.anki_pair_v2(uuid,text,text,bigint,int,int,int,jsonb,jsonb,jsonb,text,bigint)', 'execute');
   select 'commit/pair_v2 executable by authenticated: ' || has_function_privilege('authenticated', 'public.anki_commit(uuid,int,jsonb)', 'execute') || '/' || has_function_privilege('authenticated', 'public.anki_pair_v2(uuid,text,text,bigint,int,int,int,jsonb,jsonb,jsonb,text,bigint)', 'execute');
   select 'anki_days rls: ' || relrowsecurity from pg_class where relname = 'anki_days';
   select '013 still in place: bots ' || (select count(*) from public.bots) || ', find_match ' || (select count(*) from pg_proc where proname = 'find_match') || ', raid_referee_input ' || (select count(*) from pg_proc where proname = 'raid_referee_input');"
echo "=== 4. after 012"
srv > "$SB/server.out" 2>&1 || rc=1
grep -E "^FAIL |passed in" "$SB/server.out"
pvp_suites after012
bash "$WT/supabase/tests/raid_check_e2e.sh" "$C" > "$SB/e2e-after012.out" 2>&1 || { rc=1; tail -20 "$SB/e2e-after012.out"; }
echo "raid-check e2e (after 012): $(tail -1 "$SB/e2e-after012.out")"
echo "exit $rc"
exit $rc
