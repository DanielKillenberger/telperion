#!/usr/bin/env bash
# render.sh <repo> <out-dir> <preset> <seed> <overlay-name> <view> <out-suffix> [camera-json]
# One still from <repo>'s built headless example; the overlay is
# <out-dir>/<overlay-name>.json (`gen.py`) and the still is written beside it.
set -euo pipefail
repo="$1"; out="$2"; preset="$3"; seed="$4"; name="$5"; view="$6"; suffix="$7"; camera="${8:-}"
args=(--preset "$preset" --seed "$seed" --family "$out/$name.json" --size 1024x1024 --view "$view" --out "$out/$name-$suffix.png")
[ -n "$camera" ] && args+=(--camera "$camera" --no-figure)
cd "$repo"
telperion-heavy 8 --gpu 3 --threads 4 -- flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ ./target/ci/examples/headless "${args[@]}" 2>&1 | tail -1 | cut -c1-200
