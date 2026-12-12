#!/bin/sh
# Release wasm for the 2D shell. Prints byte size. Does not touch village/.
set -eu
cd "$(dirname "$0")/sim"
cargo build --release --target wasm32-unknown-unknown -p village-2d-wasm
wasm="target/wasm32-unknown-unknown/release/village_sim.wasm"
mkdir -p ../web/public
cp "$wasm" ../web/public/sim.wasm
wc -c "$wasm" ../web/public/sim.wasm
