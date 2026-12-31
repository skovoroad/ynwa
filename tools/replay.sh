#!/usr/bin/env bash
# Opens a recorded match or scenario (.jsonl) in the browser replay viewer.
# Usage: ./tools/replay.sh <path/to/recording.jsonl>
# Example: ./tools/replay.sh ~/.ynwa/scenarios/stdlib_kick_to_goal.jsonl

set -euo pipefail

if [ -z "${1:-}" ]; then
    echo "Usage: $0 <path/to/recording.jsonl>" >&2
    exit 1
fi

RECORDING="$1"
if [ ! -f "$RECORDING" ]; then
    echo "Recording not found: $RECORDING" >&2
    exit 1
fi

RECORDING_DIR="$(cd "$(dirname "$RECORDING")" && pwd)"
RECORDING="$RECORDING_DIR/$(basename "$RECORDING")"

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

BUNDLE="$REPO_ROOT/ynwa-app/dist-replay/replay-viewer.iife.js"
needs_build=0
if [ ! -f "$BUNDLE" ]; then
    needs_build=1
elif [ -n "$(find "$REPO_ROOT/ynwa-app/src/match" "$REPO_ROOT/ynwa-app/dev-replay" \
    -type f ! -name '*.test.ts' ! -name '*.bench.ts' -newer "$BUNDLE" -print -quit)" ]; then
    needs_build=1
fi

if [ "$needs_build" -eq 1 ]; then
    npm --prefix "$REPO_ROOT/ynwa-app" run build:replay-viewer
fi

TMP_JSON="$(mktemp)"
trap 'rm -f "$TMP_JSON"' EXIT

cargo run --release --quiet --bin ynwa-replay -- --out "$TMP_JSON" "$RECORDING"

BASENAME="$(basename "$RECORDING" .jsonl)"
OUTPUT_DIR="/tmp"
DESKTOP_ID="$(xdg-mime query default text/html 2>/dev/null || true)"
if [ -n "$DESKTOP_ID" ] && [ -f "/var/lib/snapd/desktop/applications/$DESKTOP_ID" ]; then
    # Snap-confined browsers cannot read the host /tmp directory.
    if [ -d "$HOME/Downloads" ] && [ -w "$HOME/Downloads" ]; then
        OUTPUT_DIR="$HOME/Downloads"
    else
        OUTPUT_DIR="$HOME"
    fi
fi
OUT_HTML="$OUTPUT_DIR/ynwa-replay-${BASENAME}.html"

python3 - "$TMP_JSON" "$BUNDLE" "$OUT_HTML" "$BASENAME" <<'PY'
import html
import sys

json_path, bundle_path, out_path, title = sys.argv[1:]
with open(json_path, encoding="utf-8") as source:
    replay_json = source.read().replace("</", "<\\/")
with open(bundle_path, encoding="utf-8") as source:
    bundle = source.read()

document = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>YNWA Replay - {html.escape(title)}</title>
</head>
<body>
<script id="replay-data" type="application/json">{replay_json}</script>
<script>{bundle}</script>
</body>
</html>
"""
with open(out_path, "w", encoding="utf-8") as target:
    target.write(document)
PY

echo "$OUT_HTML"

if command -v xdg-open >/dev/null 2>&1; then
    xdg-open "$OUT_HTML" >/dev/null 2>&1 || true
fi
