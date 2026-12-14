#!/usr/bin/env bash
# capture.sh <bin-dir> <out-dir>: the four Studio species and the 8-tree grove at 1920x1080.
set -euo pipefail
bin="$1"; out="$2"; mkdir -p "$out"
gpu() { flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan "$@"; }
for preset in oregon-white-oak yoshino-cherry japanese-maple scots-pine; do
  gpu "$bin/headless" --preset "$preset" --seed 7 --size 1920x1080 \
    --out "$out/studio-$preset.png" --timing "$out/studio-$preset.timing.json"
done
gpu "$bin/headless" --preset oregon-white-oak --seed 7 --size 1920x1080 --view clay --out "$out/studio-oregon-white-oak-clay.png"
gpu "$bin/forest_grove" "$out" --size=1920x1080 | tee "$out/forest-grove.txt"
