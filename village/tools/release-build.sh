#!/usr/bin/env bash
# The ONLY build that talks to production Supabase: the release (deploy) build.
# Usage: tools/release-build.sh [out dir]    (default: village/target/release-dist)
# It builds with production trust into its own folder, never target/web-dist, so a
# later `test web` / `agent web` can't reuse a production build (the engine's
# up-to-date check compares sources, not trust). Then it runs the deploy gate.
set -euo pipefail
cd "$(dirname "$0")/.."
OUT=$(mkdir -p "${1:-target/release-dist}" && cd "${1:-target/release-dist}" && pwd)
unset STONEHAVEN_SUPA_URL STONEHAVEN_SUPA_KEY
# The build version feedback reports carry (lib.rs BUILD): this commit, "-dirty" with uncommitted changes.
# A copy without .git (tools/mini-test.sh's rsync to the mini) is handed the stamp in STONEHAVEN_BUILD.
STONEHAVEN_BUILD="${STONEHAVEN_BUILD:-$(git rev-parse --short=10 HEAD 2>/dev/null || echo unknown)$(git diff --quiet HEAD -- . 2>/dev/null || echo -dirty)}"
export STONEHAVEN_BUILD
EXACT_UPDATE_TRUST=production EXACT_WEB_DIST="$OUT" bun exact.mjs web-build
# The Anki add-on ships beside the game: /stonehaven.ankiaddon (the Link Anki panel's download)
# and /stonehaven-addon.json (the installed add-on's once-a-day "update available" check).
python3 anki-addon/build.py
cp anki-addon/dist/stonehaven.ankiaddon anki-addon/dist/stonehaven-addon.json "$OUT/"
# The add-on install guide (plain steps), served at /install/ beside the game.
mkdir -p "$OUT/install"
cp web/install/index.html "$OUT/install/index.html"
for f in stonehaven.ankiaddon stonehaven-addon.json install/index.html; do
  [ -s "$OUT/$f" ] || { echo "FAIL: $OUT/$f missing"; exit 1; }
done
tools/check-build-url.sh "$OUT"
# Dev shortcuts: production-trust logic ignores a stored devHarness / `devmode on` (a Rust test, no page, no network).
tools/check-release-dev.sh
# Production accepts this build's save contract (017 save checks refuse a newer one; read-only).
tools/check-save-contract.sh
# No overlapping UI on the home screen (wave 4): ten states at 667, 844 and 1440, every button and
# label measured; a collision, anything off screen or text under 11 px fails the build. All server
# calls are answered in the browser by stubs (production is never contacted).
bun tools/overlap-check.mjs "$OUT" --out target/overlap
