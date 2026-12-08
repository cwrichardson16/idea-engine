#!/usr/bin/env bash
# Checks migration 021_match_keep_band.sql on a LOCAL Supabase stack with 013+ applied (never
# production), and leaves the stack as it found it (021 rolled back at the end):
#   1. 021 applies; find_match keeps its grants (players yes, anon no);
#   2. a Keep 7 player with real players at Keeps 1, 2, 6, 7 and 8 is shown only 6, 7 and 8
#      (QA F-01: it was served Keep 1 villages), then nothing more (3 real players: no bots);
#   3. with only one real player in the +-1 band, that one comes first, then bots (+-1 Keep),
#      never the Keep 1 or 2 villages;
#   4. nobody within +-1: the band widens to +-2 (a Keep 4 meets a Keep 2), never to 3 below
#      (the Keep 1 village is never shown); a Keep 1 meets a Keep 2 (one above);
#   5. rollback/021_match_keep_band_down.sql: find_match is exactly 013's again (same source),
#      and the Keep 7 player is served Keep 1 villages again (the old behaviour, so the test
#      proves the fix and not a fluke).
# Usage: bash village/supabase/tests/021_match_keep_check.sh supabase_db_<project>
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
[ "$(qp -c "select count(*) from pg_proc where proname = 'find_match'")" = 1 ] || fail "needs 013 applied"
[ "$(qp -c "select count(*) from pg_class where relname = 'bots'")" = 1 ] || fail "needs 013 applied"
[ "$(qp -c "select count(*) from pg_proc where proname = 'find_match' and prosrc like '%n_near%'")" = 0 ] || fail "021 is already applied; start from 020"
[ "$(qp -c "select count(*) from public.players")" = 0 ] || fail "the database has players; local test database only"
before=$(qp -c "select md5(prosrc) from pg_proc where proname = 'find_match'")
launch_added=0
if [ "$(qp -c "select count(*) from public.pvp_launch")" = 0 ]; then
  qp -c "insert into public.pvp_launch (launched_at, shield_until, players) values (now() - interval '5 days', now() - interval '2 days', 0)" >/dev/null
  launch_added=1
fi

ids=()
cleanup() {
  for u in "${ids[@]:-}"; do
    [ -n "$u" ] && qp -c "delete from public.raids where attacker = '$u' or defender = '$u'; delete from public.events where player_id = '$u';
                         delete from public.bases where player_id = '$u'; delete from public.players where id = '$u';
                         delete from auth.users where id = '$u';" >/dev/null 2>&1 || true
  done
  [ "$launch_added" = 1 ] && qp -c "delete from public.pvp_launch" >/dev/null 2>&1 || true
  if [ "$(qp -c "select count(*) from pg_proc where proname = 'find_match' and prosrc like '%n_near%'")" != 0 ]; then
    qp < "$HERE/rollback/021_match_keep_band_down.sql" >/dev/null
  fi
}
trap cleanup EXIT

n=0
newp() { # name keep -> sets the variable named <name> to the player's id
  n=$((n + 1)); local U; U=$(printf 'aaaa21%02d-0000-4000-8000-0000000000%02d' "$n" "$n")
  ids+=("$U")
  qp -c "insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
         values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', '$U@match.test', '', '{}', '{}', now(), now());
         insert into public.players (id, display_name, trophies, keep, last_seen, new_until, pvp_on)
           values ('$U', '$1', 0, $2, now() - interval '1 hour', now() - interval '1 day', true);
         -- 013's trigger gives a new village its shield: these are old, open villages.
         update public.players set shield_until = null where id = '$U';
         insert into public.bases (player_id, save_version, keep, plan, gold, grain)
           values ('$U', 1, $2, '[[\"townhall\", $2, 20, 20, 0, 0], [\"goldstorage\", 1, 10, 10, 0, 0]]'::jsonb, 5000, 5000);" >/dev/null
  printf -v "$1" '%s' "$U"
}
# Every match the player is shown, Next after Next (each one skipped), until none: "keep:real|bot" lines.
matches() { # player id
  qp -c "delete from public.raids where attacker = '$1'" >/dev/null
  local skip="" out="" got
  for _ in $(seq 1 12); do
    got=$(qp -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$1\",\"role\":\"authenticated\"}'; set local role authenticated;
                 select public.find_match('{$skip}'::uuid[])::text; commit;" | grep '^{' || true)
    [ -n "$got" ] || fail "find_match gave no answer"
    if [ "$(echo "$got" | jq -r .ok)" != true ]; then break; fi
    local raid; raid=$(echo "$got" | jq -r .raid)
    local row; row=$(qp -c "select coalesce(defender::text, ''), coalesce(bot::text, '') from public.raids where id = '$raid'")
    local def=${row%%|*}
    if [ -n "$def" ]; then
      out+="$(echo "$got" | jq -r .keep):real"$'\n'
      skip="${skip:+$skip,}$def"
    else
      out+="$(echo "$got" | jq -r .keep):bot"$'\n'
    fi
  done
  qp -c "update public.raids set status = 'void', ended_at = now() where attacker = '$1' and status = 'scouting'" >/dev/null
  printf '%s' "$out"
}
real_keeps() { grep ':real' | cut -d: -f1 | sort -n | tr '\n' ' ' | sed 's/ $//'; }
bot_keeps() { grep ':bot' | cut -d: -f1 | sort -nu | tr '\n' ' ' | sed 's/ $//'; }

echo "== 1. apply 021"
qp < "$HERE/migrations/021_match_keep_band.sql" >/dev/null
[ "$(qp -c "select has_function_privilege('authenticated', 'public.find_match(uuid[])', 'execute')::text")" = true ] || fail "players lost find_match"
ok "players can still call find_match"
[ "$(qp -c "select has_function_privilege('anon', 'public.find_match(uuid[])', 'execute')::text")" = false ] || fail "anon can call find_match"
ok "anon still can't"

echo "== 2. a Keep 7 never meets the Keep 1 and 2 villages"
newp A 7; newp D1 1; newp D1b 1; newp D2 2; newp D7 6; newp D8 7; newp D9 8
got=$(matches "$A")
[ "$(echo "$got" | real_keeps)" = "6 7 8" ] || fail "Keep 7 real matches: [$(echo "$got" | tr '\n' ' ')]"
ok "Keep 7 is shown the Keep 6, 7 and 8 villages only"
[ -z "$(echo "$got" | bot_keeps)" ] || fail "bots with 3 real players in the band: [$got]"
ok "3 real players in the band: no bots (as in 013)"

echo "== 3. one real player in the band: it, then bots near my Keep"
qp -c "update public.players set pvp_on = false where id in ('$D7', '$D9')" >/dev/null
got=$(matches "$A")
[ "$(echo "$got" | real_keeps)" = "7" ] || fail "real: [$(echo "$got" | tr '\n' ' ')]"
ok "the Keep 7 player, and no Keep 1 or 2 village"
[ "$(echo "$got" | head -1)" = "7:real" ] || fail "the real player first: [$got]"
ok "the real player comes before the bots"
bk=$(echo "$got" | bot_keeps)
[ -n "$bk" ] || fail "no bots filled in: [$got]"
for k in $bk; do [ "$k" -ge 6 ] && [ "$k" -le 8 ] || fail "a bot at Keep $k for a Keep 7"; done
ok "bots fill in at Keeps [$bk] (my Keep +-1)"

echo "== 4. nobody within 1: +-2, never 3 below"
newp B 4
qp -c "update public.players set pvp_on = false where id = '$D8'" >/dev/null
got=$(matches "$B")
[ "$(echo "$got" | real_keeps)" = "2" ] || fail "Keep 4 real: [$(echo "$got" | tr '\n' ' ')]"
ok "Keep 4 with nobody at 3-5 meets the Keep 2 village, never the Keep 1s"
newp C 1
got=$(matches "$C")
case " $(echo "$got" | real_keeps) " in *" 2 "*) ok "Keep 1 meets the Keep 2 village (one above)" ;; *) fail "Keep 1 real: [$got]" ;; esac
case " $(echo "$got" | real_keeps) " in *" 4 "*|*" 6 "*|*" 7 "*|*" 8 "*) fail "Keep 1 met a village 3+ above: [$got]" ;; esac
ok "and nothing 3 or more above it"

echo "== 5. rollback: 013's find_match again"
qp < "$HERE/rollback/021_match_keep_band_down.sql" >/dev/null
[ "$(qp -c "select md5(prosrc) from pg_proc where proname = 'find_match'")" = "$before" ] || fail "find_match differs from before 021"
ok "find_match is exactly the one before 021"
qp -c "update public.players set pvp_on = true where id in ('$D7', '$D8', '$D9')" >/dev/null
got=$(matches "$A")
case " $(echo "$got" | real_keeps) " in *" 1 "*) ok "without 021 the Keep 7 is served a Keep 1 again (the bug the test catches)" ;; *) fail "old behaviour not seen: [$got]" ;; esac

echo "PASS: $pass checks"
