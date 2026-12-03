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
EXACT_UPDATE_TRUST=production EXACT_WEB_DIST="$OUT" bun exact.mjs web-build
tools/check-build-url.sh "$OUT"
