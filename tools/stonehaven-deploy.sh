#!/bin/bash
# Deploy a Stonehaven release-dist to production and PROVE it is live.
# Usage: tools/stonehaven-deploy.sh <release-dist-dir>
# Why: twice (2026-12-03) `vercel deploy --prod` returned without the alias moving;
# the old build stayed live. This backs up, syncs, deploys, then compares md5s and
# redeploys once if they differ. Exit 1 if live never matches.
set -euo pipefail
DIST="${1:?release-dist dir}"
S=/private/tmp/claude-501/-Users-connerrichardson-Projects-idea-engine/2450836a-499e-482d-919d-4a3f50256f74/scratchpad
D="${STONEHAVEN_SITE_DIR:-/Users/connerrichardson/Projects/stonehaven-site}"
URL=https://stonehaven-spike.vercel.app
FILES="app.wasm gpu_bg.wasm stonehaven.ankiaddon stonehaven-addon.json"
B="$D-backup-$(date +%Y%m%d-%H%M%S)"; cp -a "$D" "$B"; echo "backup: $B"
rsync -a --delete --exclude .vercel --exclude robots.txt --exclude vercel.json --exclude .gitignore --exclude debug.html "$DIST"/ "$D"/
check() { local bad=0; for f in $FILES; do a=$(curl -s "$URL/$f?nc=$RANDOM" | md5); b=$(md5 -q "$DIST/$f"); if [ "$a" = "$b" ]; then echo "$f MATCH"; else echo "$f DIFF"; bad=1; fi; done; return $bad; }
for try in 1 2 3; do
  (cd "$D" && vercel deploy --prod --yes 2>&1 | grep -E '"url"|"message"' | head -2)
  sleep 5
  if check; then echo "LIVE OK (try $try)"; exit 0; fi
  echo "live does not match yet; redeploying"
done
echo "FAILED: live site never matched $DIST"; exit 1
