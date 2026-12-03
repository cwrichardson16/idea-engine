#!/bin/bash
# Run a Stonehaven test command on the Mac mini instead of this Mac.
# Usage: tools/mini-test.sh <checkout-or-worktree-path> <exact.mjs args...>
#   e.g. tools/mini-test.sh . test-rust
#        tools/mini-test.sh .claude/worktrees/agent-x test web app.test.contract --only "Camps"
# Copies the checkout (no build folders, no .env*, no .mcp.json) and the engine to the mini,
# runs `bun exact.mjs <args>` in its village/ folder, and prints the output here.
# One job at a time on the mini (a lock folder); a second caller waits its turn.
set -euo pipefail
MINI="${MINI:-richardson@richardsons-mac-mini}"
# Drop dead connections within ~1 minute instead of hanging forever while holding the lock.
SSH=(ssh -o BatchMode=yes -o ServerAliveInterval=15 -o ServerAliveCountMax=4)
export RSYNC_RSH="ssh -o BatchMode=yes -o ServerAliveInterval=15 -o ServerAliveCountMax=4"
SRC="$(cd "${1:?checkout path}" && git rev-parse --show-toplevel)"; shift
NAME="$(basename "$SRC")"
ENGINE="$(readlink "$SRC/village/.exact/checkout" 2>/dev/null || echo "$HOME/Projects/exact")"
EXCL=(--exclude target --exclude .claude/worktrees --exclude node_modules --exclude web-dist
      --exclude '.env*' --exclude .mcp.json --exclude HANDOFF-done.md --exclude village/.exact/checkout)
# Wait for the lock. The waiter gives up if its caller is gone (orphaned: parent is launchd), so a
# killed waiter can't take the lock later; a lock with no test running for 20+ minutes is stale and broken.
"${SSH[@]}" "$MINI" 'until mkdir ~/.mini-test.lock 2>/dev/null; do
  [ "$(ps -o ppid= -p $$ | tr -d " ")" = 1 ] && exit 3
  if [ -n "$(find ~/.mini-test.lock -maxdepth 0 -mmin +20 2>/dev/null)" ] && ! pgrep -f "[b]un exact.mjs|[c]argo |[r]ustc " >/dev/null; then
    rmdir ~/.mini-test.lock 2>/dev/null; continue
  fi
  sleep 15
done'
trap '"${SSH[@]}" "$MINI" "rmdir ~/.mini-test.lock" >/dev/null 2>&1 || true' EXIT INT TERM HUP
rsync -a --delete --exclude target --exclude node_modules --exclude '.env*' --exclude .mcp.json "$ENGINE/" "$MINI:Projects/exact/"
rsync -a --delete "${EXCL[@]}" "$SRC/" "$MINI:Projects/runs/$NAME/"
ARGS="$(printf '%q ' "$@")"
"${SSH[@]}" "$MINI" "set -e; export CARGO_BUILD_JOBS=6; export PATH=\"\$HOME/.cargo/bin:\$HOME/.bun/bin:/opt/homebrew/bin:\$PATH\";
  cd ~/Projects/runs/$NAME/village; mkdir -p .exact; ln -sfn ~/Projects/exact .exact/checkout;
  bun exact.mjs $ARGS"
