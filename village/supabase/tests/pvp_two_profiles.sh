#!/usr/bin/env bash
# MULTIPLAYER-SPEC section 6, slice S1b: two real players on a LOCAL Supabase
# stack (never production), driving the real web build. B saves a village;
# A finds B, scouts, raids, and gets the server's result; B, open and not
# raiding, sees "You were raided" and loses the loot once, without a reload.
#
# Usage (from village/, local stack running with migrations 001-010):
#   STONEHAVEN_SUPA_URL=http://127.0.0.1:54321 STONEHAVEN_SUPA_KEY=<local publishable key> \
#     bash supabase/tests/pvp_two_profiles.sh supabase_db_<project> <WxH> <out dir>
# The two env vars point this dev build at the local stack (compile time,
# data/src/lib.rs); a build without them talks to production.
set -euo pipefail
C=${1:?container name, e.g. supabase_db_mp-s1b-local}
SIZE=${2:-1440x812}
OUT=${3:-artifacts/mp-s1b}
case "${STONEHAVEN_SUPA_URL:-}" in
  http://127.0.0.1:*|http://localhost:*) ;;
  *) echo "refusing: STONEHAVEN_SUPA_URL must be a local stack"; exit 1 ;;
esac
: "${STONEHAVEN_SUPA_KEY:?the publishable key of the local stack}"
export STONEHAVEN_SUPA_URL STONEHAVEN_SUPA_KEY
mkdir -p "$OUT"
q() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 -c "$1"; }
fail() { echo "FAIL: $*"; exit 1; }
ag() { bun exact.mjs agent web --size "$SIZE" "$@"; }
tag=${SIZE/x/-}

# A local test database only: every player here was made by this script.
q "delete from public.raids; delete from public.events where raid_id is not null"
q "delete from auth.users where id in (select id from public.players)"

echo "B: a new village, saved with its base"
ag --storage "pvpB$tag" --reset-storage "tap play" "clock data" "clock +8000 real" "clock data" "clock +8000 real" "clock data" >/dev/null
B=$(q "select player_id from public.bases limit 1")
[ -n "$B" ] || fail "B's base never reached the server"
echo "B = $B ($(q "select gold || ' gold, ' || grain || ' grain, keep ' || keep from public.bases where player_id = '$B'"))"

echo "A: a new village, saved with its base"
ag --storage "pvpA$tag" --reset-storage "tap play" "clock data" "clock +8000 real" "clock data" "clock +8000 real" "clock data" >/dev/null
A=$(q "select player_id from public.bases where player_id <> '$B' limit 1")
[ -n "$A" ] || fail "A's base never reached the server"

# B comes back and stays open, idle (not raiding), polling every 60 s.
echo "B: open and idle"
ag --storage "pvpB$tag" --keep-storage --json "tap play" "clock data" "clock +4000 real" "clock data" \
  "state hud.raided" "clock +60000 real" "clock data" "state hud.raided" "clock +60000 real" "clock data" \
  "state hud.raided" "clock +60000 real" "clock data" "state hud.raided" "clock +60000 real" "clock data" \
  "state hud.raided" "clock +60000 real" "clock data" "state hud.raided" "clock +60000 real" "clock data" \
  "state hud.raided" "clock +60000 real" "clock data" "state hud.raided" "clock +60000 real" "clock data" \
  "state hud.raided" "clock +60000 real" "clock data" "state hud.raided" "clock +60000 real" "clock data" \
  "state hud.raided" "state hud.raided_gold" "state hud.raided_grain" "state hud.gold" "state hud.elixir" \
  "screenshot $OUT/raided-$tag.png" "tap raided-ok" "clock +70000 real" "clock data" "state hud.raided" "state hud.gold" \
  > "$OUT/b-$tag.jsonl" 2>&1 &
BPID=$!
sleep 15
# Classic Clash never matches someone online (3 min): B has been idle that long.
# B's open client keeps last_seen fresh, so keep it backdated (local DB only)
# until A's raid row exists.
qb() { docker exec "$C" psql -U postgres -d postgres -X -q -At -c "$1" </dev/null; }
( set +e
  for i in $(seq 1 600); do
    qb "update public.players set last_seen = now() - interval '10 minutes' where id = '$B'" >/dev/null
    n=$(qb "select count(*) from public.raids where defender = '$B'")
    if [ "$n" != "0" ]; then echo "lock: raid seen after $i s"; break; fi
    sleep 1
  done ) > "$OUT/lock-$tag.log" 2>&1 &
LOCKPID=$!
sleep 2
GOLD_B=$(q "select gold from public.bases where player_id = '$B'")

echo "A: Find a Match, scout, raid"
ag --storage "pvpA$tag" --keep-storage --json "tap play" "clock data" "clock +3000 real" "clock data" \
  'post world "devmode on"' "clock +300" "tap dev-army" "clock +300" "tap raid-open" "clock +500" \
  "screenshot $OUT/map-$tag.png" "tap find-match" "clock +300" "clock data" "clock +1000" \
  "screenshot $OUT/scout-$tag.png" "state hud.raid_camp" "state hud.pvp_win" "state hud.raid_left_gold" \
  "tap dev-drop-edge" "clock +200" "tap dev-drop-edge" "clock +200" "tap dev-drop-edge" "clock +200" "clock data" \
  "clock +40000 real" "screenshot $OUT/raid-$tag.png" "tap surrender" "clock +500" "clock data" "clock +3000 real" "clock data" "clock +2500" \
  "screenshot $OUT/result-$tag.png" "state hud.result_stars" "state hud.result_gold" "state hud.result_elixir" "state hud.result_trophies" \
  "tap home" "clock +500" "clock data" "clock +8000 real" "clock data" "state hud.gold" \
  > "$OUT/a-$tag.jsonl" 2>&1 || { cat "$OUT/a-$tag.jsonl"; fail "A's run"; }
FIN=$(date +%s)
kill $LOCKPID 2>/dev/null || true
echo "A's raid row: $(q "select status, stars, percent, gold, grain, trophies_att, trophies_def, shield_h, flags from public.raids where attacker = '$A'")"
wait $BPID || { cat "$OUT/b-$tag.jsonl"; fail "B's run"; }
echo "--- A"; cat "$OUT/a-$tag.jsonl"
echo "--- B"; cat "$OUT/b-$tag.jsonl"
echo "--- server"
q "select kind, n, applied from public.events where raid_id is not null order by id"
echo "events still unapplied for B: $(q "select count(*) from public.events where player_id = '$B' and raid_id is not null and not applied")"
echo "B's guard pairs in its save: $(q "select (regexp_split_to_array(text, '#'))[12] from public.saves where player_id = '$B'")"
echo "B's base gold before the raid: $GOLD_B; finished at $FIN"
