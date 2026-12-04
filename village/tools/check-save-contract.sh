#!/usr/bin/env bash
# Release gate (017_save_sanity.sql): production's put_save refuses a save whose
# contract is above public.save_contract_max(). A release whose SAVE_CONTRACT is
# higher than production's would have every save refused (players keep playing
# locally, but nothing reaches the cloud) until the new save rules are applied.
# So: production's save_contract_max() must be >= this build's SAVE_CONTRACT.
# Read-only (one select). Before 017 is on production there is no check to fail.
# SKIP_SAVE_CONTRACT_CHECK=1 skips it (say why in the release notes).
set -euo pipefail
cd "$(dirname "$0")/.."
REF=lqcecndhhmbifrxbexne
GAME=$(grep -o 'pub const SAVE_CONTRACT: u32 = [0-9]*' logic/src/economy.rs | grep -o '[0-9]*$')
if [ "${SKIP_SAVE_CONTRACT_CHECK:-}" = 1 ]; then
  echo "save contract gate: SKIPPED (SKIP_SAVE_CONTRACT_CHECK=1); this build writes contract $GAME"
  exit 0
fi
ask() { supabase db query --linked --project-ref "$REF" -o csv "$1" 2>&1; }
OUT=$(ask "select count(*) from pg_proc p join pg_namespace n on n.oid = p.pronamespace where n.nspname = 'public' and p.proname = 'save_contract_max'") &&
  if [ "$(echo "$OUT" | grep -E '^[0-9]+$' | tail -1)" = 0 ]; then OUT=-1; else OUT=$(ask "select public.save_contract_max() as max"); fi || {
  echo "FAIL: save contract gate could not ask production (offline or not linked):"; echo "$OUT" | tail -3
  echo "  run it again online, or SKIP_SAVE_CONTRACT_CHECK=1 if you are sure"; exit 1; }
SERVER=$(echo "$OUT" | grep -E '^-?[0-9]+$' | tail -1)
case "$SERVER" in
  -1) echo "save contract gate: production has no save checks yet (017 not applied); ok" ;;
  '') echo "FAIL: save contract gate: unexpected answer: $(echo "$OUT" | tail -3)"; exit 1 ;;
  *) if [ "$SERVER" -lt "$GAME" ]; then
       echo "FAIL: this build writes save contract $GAME but production accepts up to $SERVER."
       echo "  Apply the migration with the regenerated save rules (logic/tests/save_rules.rs) to production first."
       exit 1
     fi
     echo "save contract gate: build $GAME <= production $SERVER; ok" ;;
esac
