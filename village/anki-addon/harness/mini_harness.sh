#!/bin/bash
# Runs ON THE MINI: the real-Anki panel harness (run_all.sh) for every Anki version with a venv
# (2.1.50, 2.1.66, 23.12.1, 24.11, 25.9.5), offscreen, one at a time, under the mini's one-heavy-job lock.
# Usage: bash mini_harness.sh <run copy's village/anki-addon> <out folder> [venv folder]
#   The venv folder (default ~/Projects/runs/anki-panel) holds venv-<version> (aqt from PyPI); they are
#   linked into the out folder, never changed.
set -u
export PATH="/opt/homebrew/bin:$PATH"
ADDON=${1:?the run copy of village/anki-addon}
OUT=${2:?an out folder of this run}
VENVS=${3:-$HOME/Projects/runs/anki-panel}
until mkdir ~/.mini-test.lock 2>/dev/null; do sleep 15; done
trap 'rmdir ~/.mini-test.lock' EXIT
mkdir -p "$OUT" && cd "$OUT" || exit 1
for v in "$VENVS"/venv-*; do ln -sfn "$v" "$(basename "$v")"; done
bash "$ADDON/harness/run_all.sh" "$ADDON"
