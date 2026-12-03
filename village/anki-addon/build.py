#!/usr/bin/env python3
"""Build dist/stonehaven.ankiaddon: a zip with __init__.py and manifest.json at its root.

    python3 village/anki-addon/build.py

Only the add-on's source goes in (no tests, caches, meta.json or user_files).
Install it by double-clicking the file, or Anki > Tools > Add-ons > Install from file.
"""
import hashlib
import json
import os
import sys
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "stonehaven")
OUT = os.path.join(HERE, "dist", "stonehaven.ankiaddon")
VERSION_OUT = os.path.join(HERE, "dist", "stonehaven-addon.json")
ADDON_URL = "https://stonehaven-spike.vercel.app/stonehaven.ankiaddon"
KEEP = (".py", ".json", ".md")
SKIP = {"meta.json"}


WEB_KEEP = (".png", ".ttf", ".txt")  # web/: the panel's pictures and font, served via setWebExports


def files():
    for name in sorted(os.listdir(SRC)):
        p = os.path.join(SRC, name)
        if os.path.isfile(p) and name.endswith(KEEP) and name not in SKIP:
            yield name, p
    web = os.path.join(SRC, "web")
    total = 0
    for name in sorted(os.listdir(web)):
        p = os.path.join(web, name)
        if os.path.isfile(p) and name.endswith(WEB_KEEP):
            total += os.path.getsize(p)
            yield "web/" + name, p
    assert total < 300_000, f"web/ is {total} bytes; keep the panel's files small"


def main():
    names = [n for n, _ in files()]
    for need in ("__init__.py", "manifest.json", "config.json"):
        if need not in names:
            sys.exit(f"missing {need}")
    manifest = json.load(open(os.path.join(SRC, "manifest.json")))
    assert manifest["package"] == "stonehaven" and manifest["name"], manifest
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED) as z:
        for name, p in files():
            info = zipfile.ZipInfo(name, date_time=(2026, 1, 1, 0, 0, 0))  # same bytes every build
            info.external_attr = 0o644 << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, open(p, "rb").read())
    with zipfile.ZipFile(OUT) as z:
        listed = z.namelist()
        assert z.testzip() is None
    digest = hashlib.sha256(open(OUT, "rb").read()).hexdigest()[:16]
    print(f"built {OUT} ({os.path.getsize(OUT)} bytes, sha256 {digest}): {', '.join(listed)}")
    # The version file the installed add-on checks ("A new Stonehaven version is ready"); publish it beside the add-on.
    version = manifest.get("version")
    assert isinstance(version, int) and version > 0, "manifest.json needs an integer version"
    with open(VERSION_OUT, "w") as f:
        json.dump({"version": version, "url": ADDON_URL}, f)
        f.write("\n")
    print(f"wrote {VERSION_OUT} (version {version})")


if __name__ == "__main__":
    main()
