#!/bin/sh
# Every 2D check in one run (heavy: run on the mini via `tools/mini-test.sh <worktree> 2d sh test-2d.sh`).
# Prints one RESULT line per step and exits non-zero if any failed. Never touches production.
cd "$(dirname "$0")"
fail=0
step() { name=$1; shift; echo "== $name"; if "$@"; then echo "RESULT $name PASS"; else echo "RESULT $name FAIL"; fail=1; fi; }
# check-art.sh needs git (absent in the mini copy): it runs locally and in CI (village-2d-art-guard.yml).
step rust-tests sh -c 'cd sim && cargo test --workspace --no-fail-fast > ../rust-tests.log 2>&1; s=$?; grep -E "^test result|FAILED|panicked|^error" ../rust-tests.log | head -60; exit $s'
step wasm sh build-wasm.sh
step sim-guard sh check-sim.sh
step web-install sh -c 'cd web && npm ci --no-audit --no-fund --silent'
step web-build sh -c 'cd web && npm run --silent build'
step web-cloud-test sh -c 'cd web && npm run --silent test:cloud'
[ $fail = 0 ] && echo "ALL PASS" || echo "SOME FAILED"
exit $fail
