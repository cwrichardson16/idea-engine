#!/usr/bin/env bash
# Checks migration 025_bot_layouts.sql on a LOCAL Supabase stack with 024 applied and 025 not
# (never production), and leaves the stack as it found it (025 rolled back):
#   1. before: 120 bots with 013's seed layouts (production's md5 on 2026-12-10);
#   2. 025 applies in one transaction; after it: still 120 bots, the same ids (md5), every other
#      column of public.bots and all of public.bot_state unchanged (md5), all 120 layouts changed,
#      the backup table holds the 120 old layouts exactly and is closed to anon/authenticated;
#   3. every bot's raid plan (pvp_plan_from, as find_match builds it) still builds, with as many
#      pieces as before;
#   4. 025 run a second time refuses and changes nothing;
#   5. rollback/025 restores the seed layouts exactly and drops the backup.
# Usage: bash village/supabase/tests/025_bot_layouts_check.sh supabase_db_<project>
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
SEED=802b34ae9316fba16c9890356c3d4859
layouts() { qp -c "select md5(string_agg(plan::text || walls::text || traps::text, '|' order by id)) from public.bots"; }
ids() { qp -c "select count(*) || ' ' || md5(string_agg(id::text, ',' order by id)) from public.bots"; }
others() { qp -c "select md5(string_agg(concat_ws('/', id, name, keep, persona, style, trophies, gold, grain, refill_gold, refill_grain, upgrades::text, active), '|' order by id)) from public.bots"; }
state() { qp -c "select coalesce(md5(string_agg(concat_ws('/', bot, debt_gold, debt_grain, as_of, shield_until, born), '|' order by bot)), 'none') from public.bot_state"; }
pieces() { qp -c "select string_agg(jsonb_array_length(public.pvp_plan_from(keep, plan, walls, traps, gold, grain, 0, 0, keep))::text, ',' order by id) from public.bots"; }
has_backup() { qp -c "select count(*) from pg_class where relname = 'bots_layout_backup_20261210'"; }

[ "$(has_backup)" = 0 ] || fail "025 seems applied already (backup table exists)"
[ "$(layouts)" = "$SEED" ] || fail "bots aren't 013's seed layouts"
ids0=$(ids); others0=$(others); state0=$(state); pieces0=$(pieces)
[ "${ids0%% *}" = 120 ] || fail "not 120 bots: $ids0"
ok "before: 120 bots, seed layouts ($SEED)"

restore() { [ "$(has_backup)" = 1 ] && qp -1 < "$HERE/rollback/025_bot_layouts_down.sql" >/dev/null 2>&1 || true; }
trap 'echo "FAIL: stopped at line $LINENO"; restore' ERR

qp -1 < "$HERE/migrations/025_bot_layouts.sql" >/dev/null
ok "025 applies in one transaction"
[ "$(ids)" = "$ids0" ] || fail "ids changed: $(ids) vs $ids0"
ok "after: still $ids0 (count and md5 of ids)"
[ "$(others)" = "$others0" ] || fail "a column other than plan/walls/traps changed"
ok "names, Keeps, trophies, loot, refill, upgrades, persona, style, active unchanged"
[ "$(state)" = "$state0" ] || fail "bot_state changed"
ok "bot_state unchanged"
[ "$(layouts)" != "$SEED" ] || fail "layouts unchanged"
[ "$(qp -c "select count(*) from public.bots b join public.bots_layout_backup_20261210 k using (id) where b.plan <> k.plan and (b.walls <> k.walls or jsonb_array_length(k.walls) = 0)")" = 120 ] || fail "not every layout changed"
ok "all 120 layouts changed (plan, and walls where a bot has any)"
[ "$(qp -c "select md5(string_agg(plan::text || walls::text || traps::text, '|' order by id)) from public.bots_layout_backup_20261210")" = "$SEED" ] || fail "backup isn't the seed"
ok "backup table holds the 120 seed layouts exactly"
[ "$(qp -c "select has_table_privilege('anon', 'public.bots_layout_backup_20261210', 'select') or has_table_privilege('authenticated', 'public.bots_layout_backup_20261210', 'select')")" = f ] || fail "backup readable by clients"
ok "backup closed to anon and authenticated (RLS on, no grants)"
[ "$(pieces)" = "$pieces0" ] || fail "raid plans changed size"
ok "every bot's raid plan builds, same number of pieces"
after=$(layouts)
if qp -1 < "$HERE/migrations/025_bot_layouts.sql" >/dev/null 2>&1; then fail "025 ran twice"; fi
[ "$(layouts)" = "$after" ] && [ "$(ids)" = "$ids0" ] || fail "a refused second run changed something"
ok "a second run refuses and changes nothing"
qp -1 < "$HERE/rollback/025_bot_layouts_down.sql" >/dev/null
[ "$(layouts)" = "$SEED" ] && [ "$(has_backup)" = 0 ] && [ "$(ids)" = "$ids0" ] && [ "$(others)" = "$others0" ] || fail "rollback"
ok "rollback restores the seed layouts and drops the backup"
echo "025 check: $pass passed"
