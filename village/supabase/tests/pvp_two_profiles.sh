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
# Exits non-zero unless B sees "You were raided" once with exactly the
# server's loss, keeps it across a new tab until OK, and never sees it again.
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
# A test build: PvP switched on (pvp.rs `test_live`; the launch build ships `PVP_LIVE` on too).
export STONEHAVEN_PVP_TEST=1
mkdir -p "$OUT"
q() { docker exec -i "$C" psql -U postgres -d postgres -X -q -At -v ON_ERROR_STOP=1 -c "$1"; }
fail() { echo "FAIL: $*"; exit 1; }
ag() { bun exact.mjs agent web --size "$SIZE" "$@"; }
tag=${SIZE/x/-}

# A local test database only: every player here was made by this script.
q "delete from public.raids; delete from public.events where raid_id is not null"
q "delete from auth.users where id in (select id from public.players)"
# Migration 013: PvP opens at the launch step; the stack serves raid-check
# (supabase/functions copied into the stack's project) for the raid's end.
q "select public.pvp_launch_shield()" >/dev/null

echo "B: a new village, saved with its base"
ag --storage "pvpB$tag" --reset-storage "tap play" "clock data" "clock +8000 real" "clock data" "clock +8000 real" "clock data" >/dev/null
B=$(q "select player_id from public.bases limit 1")
[ -n "$B" ] || fail "B's base never reached the server"
# B is a new village after the launch (3-day shield): lift it so A can find B.
q "update public.players set shield_until = null where id = '$B'"
echo "B = $B ($(q "select gold || ' gold, ' || grain || ' grain, keep ' || keep from public.bases where player_id = '$B'"))"

echo "A: a new village, saved with its base"
ag --storage "pvpA$tag" --reset-storage "tap play" "clock data" "clock +8000 real" "clock data" "clock +8000 real" "clock data" >/dev/null
A=$(q "select player_id from public.bases where player_id <> '$B' limit 1")
[ -n "$A" ] || fail "A's base never reached the server"

# B comes back and stays open, idle (not raiding), polling every 60 s. It
# never taps OK here: the next run (a new tab) must still show the popup.
echo "B: open and idle"
POLL=()
for i in $(seq 1 10); do POLL+=("clock +60000 real" "clock data" "state hud.raided" "state hud.gold"); done
ag --storage "pvpB$tag" --keep-storage --json "tap play" "clock data" "clock +4000 real" "clock data" \
  "state hud.raided" "state hud.gold" "${POLL[@]}" "state hud.raided_gold" "state hud.raided_grain" \
  "screenshot $OUT/raided-$tag.png" "clock +8000 real" "clock data" \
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

echo "A: Find a Match, scout, raid"
ag --storage "pvpA$tag" --keep-storage --json "tap play" "clock data" "clock +3000 real" "clock data" \
  'post world "devmode on"' "clock +300" "tap dev-army" "clock +300" "tap raid-open" "clock +500" \
  "screenshot $OUT/map-$tag.png" "tap attack-multiplayer" "clock +300" "clock data" "clock +1000" \
  "screenshot $OUT/scout-$tag.png" "state hud.raid_camp" "state hud.pvp_win" "state hud.raid_left_gold" \
  "tap dev-drop-edge" "clock +200" "tap dev-drop-edge" "clock +200" "tap dev-drop-edge" "clock +200" "clock data" \
  "clock +40000 real" "screenshot $OUT/raid-$tag.png" "tap surrender" "clock +500" "clock data" "clock +3000 real" "clock data" "clock +2500" \
  "screenshot $OUT/result-$tag.png" "state hud.result_stars" "state hud.result_gold" "state hud.result_elixir" "state hud.result_trophies" \
  "tap home" "clock +500" "clock data" "clock +8000 real" "clock data" "state hud.gold" \
  > "$OUT/a-$tag.jsonl" 2>&1 || { cat "$OUT/a-$tag.jsonl"; fail "A's run"; }
kill $LOCKPID 2>/dev/null || true
echo "A's raid row: $(q "select status, stars, percent, gold, grain, trophies_att, trophies_def, shield_h, flags from public.raids where attacker = '$A'")"
wait $BPID || { cat "$OUT/b-$tag.jsonl"; fail "B's open run"; }

# The values a run printed, in order (each `state` op prints one bare line).
vals() { grep -E '^(true|false|-?[0-9]+|"[^"]*")$' "$1"; }
LOST_G=$(q "select coalesce(sum(n), 0) from public.events where player_id = '$B' and kind = 'lost_gold'")
LOST_R=$(q "select coalesce(sum(n), 0) from public.events where player_id = '$B' and kind = 'lost_grain'")
[ "$LOST_G" -gt 0 ] || fail "the server took no gold from B (lost_gold $LOST_G)"
BV=($(vals "$OUT/b-$tag.jsonl"))
[ "${#BV[@]}" -eq 24 ] || fail "B's open run printed ${#BV[@]} values, not 24: ${BV[*]}"
# Pairs (raided, gold) for the first look and each of the 10 polls.
flip=-1
for k in $(seq 0 10); do
  r=${BV[$((2 * k))]}
  if [ "$r" = true ] && [ $flip -lt 0 ]; then flip=$k; fi
  if [ $flip -ge 0 ] && [ "$r" != true ]; then fail "the popup went away on its own at poll $k"; fi
done
[ $flip -gt 0 ] || fail "B never showed You were raided (or showed it before the raid): ${BV[*]}"
[ "${BV[22]}" = "$LOST_G" ] && [ "${BV[23]}" = "$LOST_R" ] ||
  fail "B's popup says ${BV[22]} gold, ${BV[23]} grain; the server took $LOST_G, $LOST_R"
# B's Gold drop at the poll that applied the raid is lost_gold, less the
# Keep's trickle over that minute (the minute before's, give or take 1).
g_prev=${BV[$((2 * flip - 1))]}; g_now=${BV[$((2 * flip + 1))]}
trickle=0
if [ $flip -ge 2 ]; then trickle=$(( g_prev - ${BV[$((2 * flip - 3))]} )); fi
drop=$(( g_prev + trickle - g_now ))
[ $(( drop - LOST_G )) -le 1 ] && [ $(( LOST_G - drop )) -le 1 ] ||
  fail "B's gold went $g_prev -> $g_now (trickle $trickle): a drop of $drop, not $LOST_G"
echo "B saw You were raided at poll $flip: -$LOST_G gold, -$LOST_R grain (gold $g_prev -> $g_now)"
UNAPPLIED=$(q "select count(*) from public.events where raid_id is not null and not applied")
[ "$UNAPPLIED" = 0 ] || fail "$UNAPPLIED raid events still unapplied"

# A new tab, before OK: the save kept the popup; OK closes it.
echo "B: a new tab before OK"
ag --storage "pvpB$tag" --keep-storage --json "tap play" "clock data" "clock +4000 real" "clock data" \
  "state hud.raided" "state hud.raided_gold" "state hud.gold" "tap raided-ok" "clock +500" "clock data" \
  "state hud.raided" "clock +8000 real" "clock data" > "$OUT/b2-$tag.jsonl" 2>&1 || { cat "$OUT/b2-$tag.jsonl"; fail "B's second run"; }
B2=($(vals "$OUT/b2-$tag.jsonl"))
[ "${B2[0]}" = true ] && [ "${B2[1]}" = "$LOST_G" ] || fail "the reopened tab lost the popup: ${B2[*]}"
[ "${B2[3]}" = false ] || fail "OK didn't close it: ${B2[*]}"
# Gold didn't drop a second time on reload (a trickle may add a little).
[ $(( B2[2] - g_now )) -ge 0 ] || fail "B lost gold again on reload: $g_now -> ${B2[2]}"

# A third tab, after a poll: never again.
echo "B: a third tab after OK"
ag --storage "pvpB$tag" --keep-storage --json "tap play" "clock data" "clock +4000 real" "clock data" \
  "clock +65000 real" "clock data" "state hud.raided" "state hud.gold" > "$OUT/b3-$tag.jsonl" 2>&1 || { cat "$OUT/b3-$tag.jsonl"; fail "B's third run"; }
B3=($(vals "$OUT/b3-$tag.jsonl"))
[ "${B3[0]}" = false ] || fail "You were raided showed again: ${B3[*]}"
[ $(( B3[1] - g_now )) -ge 0 ] || fail "B lost gold again: $g_now -> ${B3[1]}"
UNAPPLIED=$(q "select count(*) from public.events where raid_id is not null and not applied")
[ "$UNAPPLIED" = 0 ] || fail "$UNAPPLIED raid events still unapplied"

echo "--- server"
q "select kind, n, applied from public.events where raid_id is not null order by id"
echo "B's guard section in its save: $(q "select (regexp_split_to_array(text, '#'))[12] from public.saves where player_id = '$B'")"
echo "PASS: A raided B; B saw the loss once, kept across a new tab, gone after OK"
