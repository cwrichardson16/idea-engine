#!/usr/bin/env bash
# Checks migration 018_layouts_save_rules.sql on a LOCAL Supabase stack with 017 applied
# (never production), and leaves the stack as it found it (018 rolled back at the end):
#   1. 018 applies: save_contract_max() is the game's SAVE_CONTRACT (23), save_layout_spots_max()
#      is layout.rs's spots_max();
#   2. every fixture case (supabase/fixtures/save_sanity_cases.tsv, written and checked against
#      the game by logic/tests/save_rules.rs) gets its verdict through put_save at contract 23:
#      pass = stored, no flag; flag:<r> = stored AND flagged r; refuse:<r> = not stored;
#   3. a contract 22 save (no layouts) still passes; contract 24 is refused contract_newer;
#   4. rollback/018_layouts_save_rules_down.sql: contract max 22 again, 017's save_parse
#      (a 15-section save is refused as shape), save_layout_spots_max() gone; 018 re-applies
#      cleanly; then rolled back again.
# Usage: bash village/supabase/tests/018_layouts_check.sh supabase_db_<project>
set -euo pipefail
C=${1:?container name}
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
[ "$(qp -c "select count(*) from pg_class where relname = 'save_flags'")" = 1 ] || fail "needs 017 applied"
[ "$(qp -c "select count(*) from pg_proc where proname = 'save_layout_spots_max'")" = 0 ] || fail "018 is already applied; start from 017"
[ "$(qp -c "select count(*) from public.players where id::text not like '%-4000-8000-0000000000__'")" -le 1 ] || fail "the database has real players; local test database only"

n=0
users=()
newu() {
  n=$((n + 1)); U=$(printf 'cdcd18%02d-0000-4000-8000-0000000000%02d' "$n" "$n")
  users+=("$U")
  qp -c "insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
         values ('$U', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', '$U@layouts.test', '', '{}', '{}', now(), now())" >/dev/null
}
cleanup() {
  for u in "${users[@]:-}"; do
    [ -n "$u" ] && qp -c "delete from public.players where id = '$u'; delete from auth.users where id = '$u';" >/dev/null 2>&1 || true
  done
  qp -c "drop table if exists public.tmp_save" >/dev/null 2>&1 || true
  # Leave the stack as found: 017's rules.
  if [ "$(qp -c "select count(*) from pg_proc where proname = 'save_layout_spots_max'")" != 0 ]; then
    qp < "$HERE/rollback/018_layouts_save_rules_down.sql" >/dev/null
  fi
}
trap cleanup EXIT
as() {
  qp -c "begin; set local \"request.jwt.claims\" = '{\"sub\":\"$1\",\"role\":\"authenticated\",\"iat\":$(date +%s)}'; set local role authenticated; $2; commit;"
}
put() { # player, text file, contract
  printf "set client_min_messages = warning; create table if not exists public.tmp_save (t text); truncate public.tmp_save;
          insert into public.tmp_save values (:'t'); grant select on public.tmp_save to authenticated;" | qp -v t="$(cat "$2")" >/dev/null
  as "$1" "select public.put_save((select t from public.tmp_save), $3, 0)" 2>&1
}
verdict() { # player -> "<stored>|<flags>"
  echo "$(qp -c "select count(*) from public.saves where player_id = '$1'")|$(qp -c "select coalesce(string_agg(reason || ':' || refused, ',' order by reason), '') from public.save_flags where player_id = '$1'")"
}
GAME=$(grep -o 'pub const SAVE_CONTRACT: u32 = [0-9]*' "$HERE/../logic/src/economy.rs" | grep -o '[0-9]*$')
SPOTS=$(grep -A6 'function public.save_layout_spots_max' "$HERE/migrations/018_layouts_save_rules.sql" | grep -o 'select [0-9]*' | grep -o '[0-9]*')

echo "== 1. apply 018"
qp < "$HERE/migrations/018_layouts_save_rules.sql" >/dev/null
eq "save_contract_max is the game's SAVE_CONTRACT ($GAME)" "select public.save_contract_max()" "$GAME"
eq "save_layout_spots_max is layout.rs's spots_max ($SPOTS)" "select public.save_layout_spots_max()" "$SPOTS"
eq "the kinds are the game's 21" "select count(*) from public.save_kinds" "21"

echo "== 2. every fixture case"
while IFS=$'\t' read -r -u 3 name want text; do
  newu
  printf '%s' "$text" > "$TMP/c.txt"
  got=$(put "$U" "$TMP/c.txt" "$GAME")
  v=$(verdict "$U")
  case "$want" in
    pass) [ "$got" = '{"ok": true, "base": null, "version": 1}' ] && [ "$v" = "1|" ] || fail "$name: [$got] [$v]" ;;
    flag:*) [ "$got" = '{"ok": true, "base": null, "version": 1}' ] && [ "$v" = "1|${want#flag:}:false" ] || fail "$name: [$got] [$v]" ;;
    refuse:*) r=${want#refuse:}
      [ "$got" = "{\"ok\": false, \"message\": \"save refused: $r\", \"refused\": \"$r\"}" ] && [ "$v" = "0|$r:true" ] || fail "$name: [$got] [$v]" ;;
  esac
  ok "$want: $name"
done 3< "$HERE/fixtures/save_sanity_cases.tsv"

echo "== 3. contract 22 still passes; 24 is newer"
LEGIT=$(awk -F'\t' '$1 == "legit v23 village" { printf "%s", $3 }' "$HERE/fixtures/save_sanity_cases.tsv")
[ -n "$LEGIT" ] || fail "no legit v23 fixture"
# The same village written by a contract 22 build: no layout section, contract 22.
printf '%s' "$LEGIT" | python3 -c 'import sys; t=sys.stdin.read(); body,wall=t.rsplit("@",1); body=body.rsplit("#",1)[0].replace("#23,20001#","#22,20001#",1); sys.stdout.write(body+"@"+wall)' > "$TMP/v22.txt"
grep -q '#22,20001#' "$TMP/v22.txt" || fail "v22 text"
newu; got=$(put "$U" "$TMP/v22.txt" 22)
[ "$got" = '{"ok": true, "base": null, "version": 1}' ] && [ "$(verdict "$U")" = "1|" ] || fail "a contract 22 save: [$got] [$(verdict "$U")]"
ok "a contract 22 save (no layouts) is stored, no flag"
newu; printf '%s' "$LEGIT" > "$TMP/v23.txt"; got=$(put "$U" "$TMP/v23.txt" 24)
[ "$(verdict "$U")" = "0|contract_newer:true" ] || fail "contract 24: [$got] [$(verdict "$U")]"
ok "p_contract 24 is refused contract_newer"

echo "== 4. rollback, re-apply"
qp < "$HERE/rollback/018_layouts_save_rules_down.sql" >/dev/null
eq "rolled back: contract max 22" "select public.save_contract_max()" "22"
eq "rolled back: no save_layout_spots_max" "select count(*) from pg_proc where proname = 'save_layout_spots_max'" "0"
got=$(printf "select coalesce(public.save_parse(:'t') ->> 'refuse', 'read');" | qp -v t="$(cat "$TMP/v23.txt")" 2>&1 || true)
[ "$got" = "shape" ] || [ "$got" = "contract_newer" ] || fail "rolled back parse of a v23 save: [$got]"
ok "rolled back: 017's parse refuses a contract 23 save ($got)"
newu; got=$(put "$U" "$TMP/v22.txt" 22)
[ "$(verdict "$U")" = "1|" ] || fail "rolled back, a v22 save: [$got] [$(verdict "$U")]"
ok "rolled back: a contract 22 save is still stored"
qp < "$HERE/migrations/018_layouts_save_rules.sql" >/dev/null
eq "re-applied: contract max $GAME" "select public.save_contract_max()" "$GAME"
echo "== $pass checks passed (018 is rolled back again on exit)"
