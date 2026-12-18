#!/bin/sh
# Fail if the rule sources or the built wasm drifted from sim/SIM_GUARD.txt.
set -eu
cd "$(dirname "$0")"
pin=$(sed -n '1p' sim/SIM_GUARD.txt)
wasm_pin=$(sed -n '2p' sim/SIM_GUARD.txt)
got=$(python3 - << 'PY'
import hashlib, os
root = "sim"
dirs = ["logic/src", "exact_game/src", "exact_game_derive/src", "wasm/src"]
files = []
for d in dirs:
    for dp, _, fns in os.walk(os.path.join(root, d)):
        for f in fns:
            if f.endswith(".rs"):
                files.append(os.path.join(dp, f))
files = [(os.path.relpath(f, root), f) for f in files]
# The shared rule modules compiled from village/logic/src (#[path] in lib.rs).
lines = open(os.path.join(root, "logic/src/lib.rs")).read().splitlines()
pre = "../../../../village/logic/src/"
for line in lines:
    t = line.strip()
    if t.startswith('#[path = "'):
        p = t[len('#[path = "'):-len('"]')]
        rel = "village/logic/src/" + (p[len(pre):] if p.startswith(pre) else p)
        files.append((rel, os.path.join(root, "logic/src", p)))
files.sort()
h = hashlib.sha256()
for rel, f in files:
    h.update(rel.encode())
    h.update(b"\0")
    h.update(open(f, "rb").read())
print(h.hexdigest())
PY
)
if [ "$got" != "$pin" ]; then
  echo "rule sources drifted" >&2
  echo "pin $pin" >&2
  echo "got $got" >&2
  exit 1
fi
wasm=web/public/sim.wasm
if [ ! -f "$wasm" ]; then
  echo "missing $wasm (run ./build-wasm.sh)" >&2
  exit 1
fi
sum=$(sha256sum "$wasm" | awk '{print $1}')
bytes=$(wc -c < "$wasm" | tr -d ' ')
want_sum=${wasm_pin%% *}
want_bytes=${wasm_pin##* }
if [ "$sum" != "$want_sum" ] || [ "$bytes" != "$want_bytes" ]; then
  echo "wasm drifted: $sum $bytes" >&2
  echo "pin $wasm_pin" >&2
  exit 1
fi
echo "sim guard ok $bytes bytes"
