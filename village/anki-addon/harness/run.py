#!/usr/bin/env python3
"""Per-version headless harness for the home-screen panel (village/ANKI-PANEL-PLAN.md, pressure test item 7).

Run with the Python of a venv that has `aqt[qt6]==<version>` from PyPI (Anki's own open-source package):

    python3 -m venv venv-24.11 && venv-24.11/bin/pip install "aqt[qt6]==24.11"
    venv-24.11/bin/python village/anki-addon/harness/run.py --out /tmp/panel-24.11

It makes a temp Anki base folder (never your real profile), installs the Stonehaven add-on from source
plus three harness add-ons (harness/stubs: one replaces content.stats and answers its own pycmd, one raises,
one drives the checks), starts real Anki offscreen and writes <out>/report.json (+ screenshots).
No network: proxies point at a dead port and the driver replaces the add-on's HTTP post.
Exit code 0 only when every check passed.
"""
import argparse
import json
import os
import shutil
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ADDON = os.path.join(os.path.dirname(HERE), "stonehaven")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--game", help="a LOCAL development web build of the game (never production) for the "
                                   "'Open my village' window and the iframe experiment")
    ap.add_argument("--window", action="store_true", help="real on-screen windows instead of offscreen")
    args = ap.parse_args()
    out = os.path.abspath(args.out)
    os.makedirs(out, exist_ok=True)
    for f in ("report.json", "panel-light.png", "panel-night.png", "panel-collapsed.png", "village-window.png",
              "panel-iframe.png", "village-title.png", "pro-explainer.png", "trace.txt"):
        if os.path.exists(os.path.join(out, f)):
            os.remove(os.path.join(out, f))

    # Never import the add-on's package here: Anki would then reuse that module (imported while aqt.mw
    # was None, so never set up) instead of loading the add-on. Same maths as revfilter.anki_day.
    def anki_day(ms, off, roll):
        return (ms // 1000 + off * 60 - roll * 3600) // 86400

    base = tempfile.mkdtemp(prefix="anki-panel-harness-")
    addons = os.path.join(base, "addons21")
    os.makedirs(addons)
    shutil.copytree(ADDON, os.path.join(addons, "stonehaven"),
                    ignore=shutil.ignore_patterns("__pycache__", "meta.json", "user_files"))
    for stub in sorted(os.listdir(os.path.join(HERE, "stubs"))):
        shutil.copytree(os.path.join(HERE, "stubs", stub), os.path.join(addons, stub),
                        ignore=shutil.ignore_patterns("__pycache__"))
    now = time.time()
    off = int(time.localtime(now).tm_gmtoff // 60)
    day = anki_day(int(now * 1000), off, 4)
    link = {"device_key": "harness-not-a-real-key", "salt": "s" * 64, "paired_ms": int(now * 1000) - 86_400_000,
            "pair_day": day - 1, "count_from_ms": int(now * 1000) - 86_400_000, "linked_s": now - 86_400,
            # the temp collection has no reviews, so no send is even prepared
            "panel": {"day": day, "off": off, "roll": 4, "at_s": now, "credited_min": 41, "ramp_min": 90,
                      "knowledge": 41, "credited_reviews": 230, "cards": 230, "chests": [10, 30],
                      "card_chests": [100], "xp": 75, "name": "Harness Hamlet",
                      "gold": 12345, "grain": 800, "crowns": 25, "knowledge_total": 410, "lore": 60,
                      "builder_free": True, "rank": {"rank": 3, "of": 12, "group": "friends"}}}
    with open(os.path.join(addons, "stonehaven", "meta.json"), "w") as f:
        # Start on the board (the default is the bar); the driver collapses and expands it.
        json.dump({"config": {"profiles": {"User 1": link}, "show_panel": True, "panel_collapsed": False}}, f)

    game = "about:blank"
    if args.game:
        import subprocess

        port_file = os.path.join(base, "game-port")
        srv = subprocess.Popen([sys.executable, os.path.join(HERE, "serve.py"), os.path.abspath(args.game), port_file])
        os.environ["STONEHAVEN_HARNESS_SERVER_PID"] = str(srv.pid)  # the driver stops it when it exits
        for _ in range(100):
            if os.path.exists(port_file) and open(port_file).read().strip():
                break
            time.sleep(0.1)
        game = f"http://127.0.0.1:{open(port_file).read().strip()}/"
    if not args.window:
        os.environ["QT_QPA_PLATFORM"] = "offscreen"
    if os.environ.get("HARNESS_CHROMIUM_FLAGS"):  # an experiment only (e.g. --enable-unsafe-webgpu)
        os.environ["QTWEBENGINE_CHROMIUM_FLAGS"] = os.environ["HARNESS_CHROMIUM_FLAGS"]
    os.environ.update({"STONEHAVEN_HARNESS_OUT": out, "STONEHAVEN_HARNESS_GAME": game,
                       "HTTP_PROXY": "http://127.0.0.1:9", "HTTPS_PROXY": "http://127.0.0.1:9",
                       "http_proxy": "http://127.0.0.1:9", "https_proxy": "http://127.0.0.1:9",
                       "NO_PROXY": "127.0.0.1,localhost", "no_proxy": "127.0.0.1,localhost"})
    print(f"harness base {base}, out {out}, game {game}, window {args.window}", flush=True)
    import faulthandler

    faulthandler.dump_traceback_later(int(os.environ.get("HARNESS_STACK_S", "280")), exit=False)  # where a hang is
    import aqt
    import aqt.profiles

    # A fresh base folder shows Anki's modal first-run language picker; answer it with English.
    aqt.profiles.ProfileManager.setDefaultLang = lambda self, idx: self.setLang("en_US")
    aqt._run(argv=["anki", "-b", base], exec=True)
    # The driver exits the process itself; reaching here means Anki quit early.
    print("Anki exited before the driver finished", flush=True)
    sys.exit(2)


if __name__ == "__main__":
    main()
