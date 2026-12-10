#!/usr/bin/env bash
# The base generator's measure, natively and as wasm (see Cargo.toml).
set -euo pipefail
cd "$(dirname "$0")/../.."
bun exact.mjs shells >/dev/null
cd tools/basegen-bench
cargo run -q --release --example native
cargo build -q --release --target wasm32-unknown-unknown --lib
bun run_wasm.mjs target/wasm32-unknown-unknown/release/basegen_bench.wasm
