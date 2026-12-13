#!/usr/bin/env bash
# Runs fn-16's paired scenarios and lays each preset's eight panels out as one
# sheet beside this file. From the repository root:
#
#   telperion-heavy 8 --gpu 2 --threads 4 -- \
#     .flow/evidence/fn-16-environment-and-damage-response/sheets.sh
#
# The tables go to raw/scenarios.md and the panels to raw/ (both ignored).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$here/raw"
cargo run --profile ci -p telperion-render --example environment_scenarios -- \
  "$here/raw" | tee "$here/raw/scenarios.md"
font=$(fc-match sans -f '%{file}')
for id in ordinary oregon-white-oak norway-spruce european-beech silver-birch date-palm; do
  panel() { printf '%s\n' -label "$1" "$here/raw/$id-$2.png"; }
  mapfile -t panels < <(
    panel "left alone, year 40" cut-open
    panel "top cut in year 25" cut-0
    panel "2 years after the cut" cut-2
    panel "15 years after the cut" cut-15
    panel "open, year 25, from the side" wall-side-open
    panel "wall since year 10, from the side" wall-side-walled
    panel "open, year 25, from above" wall-above-open
    panel "wall since year 10, from above" wall-above-walled
  )
  montage -font "$font" -pointsize 20 -background '#111' -fill '#eee' "${panels[@]}" \
    -tile 4x2 -geometry 512x512+2+2 -quality 82 "$here/$id.jpg"
done
