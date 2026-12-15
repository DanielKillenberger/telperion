#!/usr/bin/env bash
# render.sh <repo> <preset> <seed> <overlay-name> <view> <out-suffix> [camera-json]
set -euo pipefail
G=/tmp/telperion-gallery/palmate-compound-and-fan-fronds
repo="$1"; preset="$2"; seed="$3"; name="$4"; view="$5"; suffix="$6"; camera="${7:-}"
args=(--preset "$preset" --seed "$seed" --family "$G/$name.json" --size 1024x1024 --view "$view" --out "$G/$name-$suffix.png")
[ -n "$camera" ] && args+=(--camera "$camera" --no-figure)
cd "$repo"
telperion-heavy 8 --gpu 3 --threads 4 -- flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ ./target/ci/examples/headless "${args[@]}" 2>&1 | tail -1 | cut -c1-200
