#!/usr/bin/env bash
# The hash of the sources the raid referee's wasm is built from (every
# logic/src and referee/src Rust file, by path then content). Printed as hex.
# The same rule as sourceHash() in supabase/functions/raid-check/engine_test.ts.
set -euo pipefail
cd "$(dirname "$0")/.."
find logic/src referee/src -name '*.rs' | LC_ALL=C sort | while read -r f; do
  printf '%s\n' "$f"
  shasum -a 256 < "$f" | cut -d' ' -f1
done | shasum -a 256 | cut -d' ' -f1
