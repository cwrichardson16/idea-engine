#!/usr/bin/env bash
# The release build never shows or honours the dev shortcuts (logic RELEASE gate).
# Usage: tools/check-release-dev.sh          (release-build.sh runs it; on the mini:
#        tools/mini-test.sh . release-dev-check)
# Builds the game logic with production trust, as tools/release-build.sh builds the
# game, and runs sim.rs `devmode_is_ignored_in_a_release_build` with
# STONEHAVEN_EXPECT_RELEASE=1: the logic must know it is a release, and `devmode on`
# (what a stored devHarness makes the page send), `dev th` and `review` must do
# nothing. A release page can't be driven in Chrome (production builds ignore the
# agent), so this is the release check; it never loads a page or reaches a network.
# Its own target folder, so the development test cache is never rebuilt for it.
set -euo pipefail
cd "$(dirname "$0")/.."
[ -f .shells/Cargo.toml ] || bun exact.mjs shells >/dev/null
# Production trust, but the data crate points at the never-resolving offline host.
EXACT_UPDATE_TRUST=production STONEHAVEN_SUPA_URL=https://stonehaven.invalid STONEHAVEN_SUPA_KEY=offline \
STONEHAVEN_EXPECT_RELEASE=1 CARGO_TARGET_DIR=target/release-trust-test \
  cargo test --manifest-path .shells/Cargo.toml -p village-logic --test sim devmode_is_ignored_in_a_release_build -- --exact
echo "ok: a production-trust build ignores devHarness / devmode on, dev th and review"
