#!/bin/sh
# Serve village-2d/web/dist over http so Anki's GAME_URL can point at it.
# Qt WebEngine will not treat a file:// folder as a safe origin for wasm.
set -eu
cd "$(dirname "$0")/web"
if [ ! -d dist ]; then
  echo "dist/ is missing. Run: cd village-2d/web && npm run build" >&2
  exit 1
fi
exec python3 -m http.server 4173 --bind 127.0.0.1 --directory dist
