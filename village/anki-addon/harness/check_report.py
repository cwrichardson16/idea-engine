#!/usr/bin/env python3
"""One PASS/FAIL line for a harness run's report.json (used by run_all.sh and the Windows CI).

    python3 check_report.py <out folder> [label]

Exit 0 only when report.json exists and says ok; 1 otherwise (missing, unreadable or a failed check).
"""
import json
import os
import sys


def main(argv):
    if len(argv) < 2:
        print("usage: check_report.py <out folder> [label]")
        return 2
    out = argv[1]
    label = argv[2] if len(argv) > 2 else os.path.basename(os.path.normpath(out))
    path = os.path.join(out, "report.json")
    if not os.path.isfile(path):
        print(f"{label}: NO REPORT ({path})")
        return 1
    try:
        with open(path, encoding="utf-8") as f:
            r = json.load(f)
        checks = r["checks"]
    except Exception as e:
        print(f"{label}: FAIL unreadable report ({e})")
        return 1
    bad = [k for k, c in checks.items() if not c["ok"]]
    n = len(checks)
    errors = r.get("errors") or []
    ok = bool(r.get("ok")) and n > 0 and not bad and not errors
    print(f"{label}: {'PASS' if ok else 'FAIL'} {n - len(bad)}/{n} checks" + (f" failed={bad}" if bad else "")
          + (f" errors={len(errors)}" if errors else ""))
    for e in errors:
        print("  error: " + str(e).strip().replace("\n", "\n    "))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
