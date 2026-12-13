#!/usr/bin/env bash
# The stills of species-yoshino-cherry, drawn from the shipped preset on the GPU.
#   cargo build --profile ci -p telperion-render --example headless
#   .flow/evidence/species-yoshino-cherry/stills.sh
# PNGs go to the ignored raw/stills/, a JPEG of each into stills/ beside this script.
# Every draw holds the machine's GPU lock. VK_LOADER_LAYERS_DISABLE works round
# the NVIDIA implicit layer that refused every device on 13 Dec 2026 (FRICTION.md).
# Two overlays stand in for what a drawn tree cannot yet be asked for by season:
# overlay-age7.json grows the sapling, and overlay-leafless.json draws no leaf, for
# the blossom before the leaves and for a clear look at the petals (RESULT.md).
set -euo pipefail
E=.flow/evidence/species-yoshino-cherry
mkdir -p "$E/raw/stills" "$E/stills"
still() { # still <name> <seed> [headless flags...]
  local name="$1" seed="$2"
  shift 2
  flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE='~implicit~' WGPU_BACKEND=vulkan \
    ./target/ci/examples/headless --preset yoshino-cherry --seed "$seed" \
    --out "$E/raw/stills/$name.png" --size 1024x1024 "$@" 2>&1 | tail -1
  magick "$E/raw/stills/$name.png" -quality 88 "$E/stills/$name.jpg"
}
EYE='{"azimuth":115,"elevation":6,"fill":0.8}'
AGE7="$E/overlay-age7.json"
LEAFLESS="$E/overlay-leafless.json"
still 01-sapling-age7 42 --family "$AGE7" --camera '{"azimuth":115,"elevation":6,"fill":0.55}'
still 02-mature-summer-blossom 42 --camera "$EYE"
still 02b-mature-summer-seed2 2 --camera "$EYE"
still 02c-mature-hero 42
still 03-spring-blossom-leafless 42 --family "$LEAFLESS" --camera "$EYE"
still 04-closeup-blossom 42 --family "$LEAFLESS" --no-figure \
  --camera '{"azimuth":115,"elevation":10,"fill":20,"targetHeight":0.905,"fov":10}'
still 05-closeup-blossom-leaves 42 --no-figure \
  --camera '{"azimuth":115,"elevation":10,"fill":14,"targetHeight":0.93,"fov":20}'
still 06-closeup-bark-lenticels 42 --no-figure \
  --camera '{"azimuth":115,"elevation":2,"fill":9,"targetHeight":0.14,"fov":25}'
still 07-closeup-root-flare 42 --no-figure \
  --camera '{"azimuth":115,"elevation":4,"fill":5,"targetHeight":0.06,"fov":30}'
still 08-winter-bare 42 --view bare --camera "$EYE"
still 08b-winter-bare-seed2 2 --view bare --camera "$EYE"
still 09-leaf 42 --view leaf
