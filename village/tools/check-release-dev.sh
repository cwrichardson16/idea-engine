#!/usr/bin/env bash
# The release build never shows or honours the dev shortcuts (logic RELEASE gate).
# Usage: tools/check-release-dev.sh [release dist]   (default: target/release-dist)
#        tools/check-release-dev.sh --dev [dist]      (default: target/web-dist)
# Serves the build on 127.0.0.1 and runs tools/release-dev.test.contract against
# it with every production fetch failing, so no production account is ever made.
# --dev proves the check can fail: on a development build (dev mode works) the
# same test must FAIL, and this script then exits 0.
set -euo pipefail
cd "$(dirname "$0")/.."
MODE=release
if [ "${1:-}" = "--dev" ]; then MODE=dev; shift; fi
DEFAULT=target/release-dist
[ $MODE = dev ] && DEFAULT=target/web-dist
DIST=$(cd "${1:-$DEFAULT}" && pwd)
[ -f "$DIST/index.html" ] || { echo "FAIL: no build at $DIST"; exit 1; }
PORT=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$DIST" >/dev/null 2>&1 &
SERVER=$!
trap 'kill $SERVER 2>/dev/null || true' EXIT
for _ in $(seq 50); do curl -s -o /dev/null "http://127.0.0.1:$PORT/" && break; sleep 0.2; done
set +e
bun exact.mjs test web tools/release-dev.test.contract --url "http://127.0.0.1:$PORT/" --fail-fetch "https://lqcecndhhmbifrxbexne.supabase.co"
code=$?
set -e
if [ $MODE = dev ]; then
  if [ $code -ne 0 ]; then echo "ok: the check fails on a development build, as it must"; exit 0; fi
  echo "FAIL: the check passed on a development build, so it proves nothing"; exit 1
fi
if [ $code -eq 0 ]; then echo "ok: the release build at $DIST ignores devHarness"; else echo "FAIL: the release build shows or honours dev mode"; fi
exit $code
