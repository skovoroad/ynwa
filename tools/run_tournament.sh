#!/usr/bin/env bash
# Runs a double round-robin tournament over the teams listed in a config file.
# Usage: ./tools/run_tournament.sh <config_file>
# The config file lists one team (a folder under teams/) per line.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"

CONFIG_FILE="${1:?Usage: $0 <config_file>}"
if [ ! -f "$CONFIG_FILE" ]; then
    echo "Config file not found: $CONFIG_FILE" >&2
    exit 1
fi
CONFIG_FILE="$(cd "$(dirname "$CONFIG_FILE")" && pwd)/$(basename "$CONFIG_FILE")"
CONFIG_NAME="$(basename "$CONFIG_FILE")"

TEAMS=()
while read -r team; do
    if [ -n "$team" ]; then
        TEAMS+=("$team")
    fi
done < "$CONFIG_FILE"

cd "$REPO_ROOT"

ROUNDS=4
DURATION=180.0
TIMESTEP=0.0166666667
TEMPERATURE=0.7
OUTPUT="$HOME/.ynwa/tournaments"
RUN_NAME="${CONFIG_NAME}_$(date +%Y%m%d-%H%M%S)"
KEEP_RECORDINGS=0

cargo build --release --bin ynwa-simulator

ARGS=(
    --teams teams
    --templates templates
    --preambles ynwa-scripts/preambles
    --simulator target/release/ynwa-simulator
    --rounds "$ROUNDS"
    --duration "$DURATION"
    --timestep "$TIMESTEP"
    --temperature "$TEMPERATURE"
    --output "$OUTPUT"
    --name "$RUN_NAME"
    --keep-recordings
)
if [ "$KEEP_RECORDINGS" -eq 1 ]; then
    ARGS+=(--keep-recordings)
fi

python3 tools/tournament.py "${ARGS[@]}" "${TEAMS[@]}"
