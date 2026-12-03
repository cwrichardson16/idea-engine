#!/usr/bin/env bash
# Which Supabase a built game talks to (village/data/src/lib.rs picks it at compile time).
# Usage:
#   tools/check-build-url.sh <dist dir>         deploy gate: the release build talks to
#                                               production, never a local stack
#   tools/check-build-url.sh --dev <dist dir>   test/agent gate: a development build
#                                               (test web, agent web, web) never names production
# Deploy gate: fails unless some .wasm in the dist names the production project's URL, and
# fails if any .wasm or .js names a local address as a URL (a dev build made with
# STONEHAVEN_SUPA_URL=http://127.0.0.1:... must never ship). The engine's own bare words
# "localhost" are not URLs and don't count.
# Dev gate: fails if any file in the dist names the production project at all.
set -euo pipefail
MODE=release
if [ "${1:-}" = "--dev" ]; then MODE=dev; shift; fi
DIST=${1:?usage: tools/check-build-url.sh [--dev] <dist dir>}
HOST="lqcecndhhmbifrxbexne"
PROD="https://$HOST.supabase.co"
[ -d "$DIST" ] || { echo "FAIL: no dist folder at $DIST"; exit 1; }
shopt -s nullglob
wasm=("$DIST"/*.wasm)
[ ${#wasm[@]} -gt 0 ] || { echo "FAIL: no .wasm in $DIST"; exit 1; }
if [ "$MODE" = dev ]; then
  if hits=$(LC_ALL=C grep -r -a -l -F "$HOST" "$DIST"); then
    echo "FAIL: a development build names production ($HOST):"
    echo "$hits"
    exit 1
  fi
  echo "ok: no file in $DIST names production ($HOST)"
  exit 0
fi
found=""
for f in "${wasm[@]}"; do
  if LC_ALL=C grep -a -q -F "$PROD" "$f"; then found="$f"; fi
done
[ -n "$found" ] || { echo "FAIL: no .wasm in $DIST names $PROD"; exit 1; }
bad=0
for f in "${wasm[@]}" "$DIST"/*.js; do
  if LC_ALL=C grep -a -q -E '://(127\.0\.0\.1|localhost|0\.0\.0\.0)([:/"]|$)' "$f"; then
    echo "FAIL: $f names a local address:"
    LC_ALL=C grep -a -o -E '://(127\.0\.0\.1|localhost|0\.0\.0\.0)[^" ]{0,40}' "$f" | sort -u | head -5
    bad=1
  fi
done
[ $bad -eq 0 ] || exit 1
echo "ok: $(basename "$found") talks to $PROD; no local address in $DIST"
