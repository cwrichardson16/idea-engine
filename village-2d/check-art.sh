#!/bin/sh
# Public-repo guard: refuse picture/model files under village-2d/ that are not on
# ART-ALLOWLIST.txt (our own screenshots). Paid or kit-derived art is never committed;
# the atlas is built by web/tools/pack-atlas.py at build time (gitignored).
# Checks tracked files plus anything staged.
set -eu
cd "$(dirname "$0")/.."
git rev-parse --git-dir >/dev/null 2>&1 || { echo "art guard: not a git checkout, cannot check" >&2; exit 2; }
allow=village-2d/ART-ALLOWLIST.txt
bad=$( { git ls-files village-2d; git diff --cached --name-only --diff-filter=ACR -- village-2d; } \
  | sort -u \
  | grep -iE '\.(png|webp|jpe?g|gif|avif|bmp|tga|psd|ktx2|basis|glb|gltf|fbx|obj|blend)$' \
  | grep -vxF -f "$allow" || true)
if [ -n "$bad" ]; then
  echo "art guard: these picture/model files are not allowed under village-2d (public repo):" >&2
  echo "$bad" >&2
  echo "Generated art belongs in gitignored build output; our own screenshots go on $allow." >&2
  exit 1
fi
echo "art guard ok"
