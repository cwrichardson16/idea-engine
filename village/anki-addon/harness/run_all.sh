#!/bin/bash
# Run the panel harness against every Anki version that has a venv here (one at a time).
#   cd <runs folder> && [GAME=<local dev web build>] [WINDOW=1] \
#     bash <repo>/village/anki-addon/harness/run_all.sh <repo>/village/anki-addon [versions...]
# Make a venv per version first:  python3 -m venv venv-24.11 && venv-24.11/bin/pip install "aqt[qt6]==24.11"
# GAME must be a development build (tools/check-build-url.sh --dev passes), never production.
set -u
ADDON_DIR="$1"; shift
VERSIONS=("$@")
[ ${#VERSIONS[@]} -eq 0 ] && VERSIONS=(2.1.50 2.1.66 23.12.1 24.11 25.9.5)
EXTRA=()
[ -n "${GAME:-}" ] && EXTRA+=(--game "$GAME")
[ -n "${WINDOW:-}" ] && EXTRA+=(--window)
SUFFIX="${WINDOW:+-window}"
fail=0
for v in "${VERSIONS[@]}"; do
  out="out-$v$SUFFIX"
  if [ ! -x "venv-$v/bin/python" ]; then echo "$v: NO VENV"; fail=1; continue; fi
  perl -e 'alarm 320; exec @ARGV' "venv-$v/bin/python" "$ADDON_DIR/harness/run.py" --out "$out" ${EXTRA[@]+"${EXTRA[@]}"} > "$out.log" 2>&1
  if [ -f "$out/report.json" ]; then
    "venv-$v/bin/python" "$ADDON_DIR/harness/check_report.py" "$out" "$v" || fail=1
  else
    echo "$v: NO REPORT (see $out.log)"; fail=1
  fi
done
exit $fail
