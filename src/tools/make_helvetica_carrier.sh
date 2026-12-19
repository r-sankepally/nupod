#!/usr/bin/env bash
# Convert the device's TrueType Helvetica.ttf into a CFF OpenType carrier for the
# exploit font, so the system UI keeps rendering real Helvetica. Uses FontForge if
# runnable, otherwise falls back to fontTools (PYTHON env var).
#
#   make_helvetica_carrier.sh <Helvetica.ttf> <out Helvetica_cff.otf>
#
# The carrier is derived from Apple's font; keep it local (do not commit/redistribute).
set -euo pipefail
IN=${1:?usage: make_helvetica_carrier.sh <Helvetica.ttf> <out.otf>}
OUT=${2:?usage: make_helvetica_carrier.sh <Helvetica.ttf> <out.otf>}
DIR="$(cd "$(dirname "$0")" && pwd)"

if command -v fontforge >/dev/null && fontforge -version >/dev/null 2>&1; then
  fontforge -lang=py -c 'import sys, fontforge; f=fontforge.open(sys.argv[1]); f.generate(sys.argv[2], flags=("opentype",))' "$IN" "$OUT"
  echo "wrote $OUT"
else
  PY="${PYTHON:-python3}"
  "$PY" "$DIR/ttf_to_cff.py" "$IN" "$OUT"
fi
