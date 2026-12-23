#!/usr/bin/env bash
# One hold of the card, under 9 minutes: go.sh <webgl|webgpu> <calls-json>
cd "$(dirname "$0")" || exit 1
exec telperion-heavy "${GB:-6}" --threads 4 -- flock -o /tmp/telperion-gpu.lock timeout 540 node run.mjs "$1" ../raw/rows.jsonl "$2"
