#!/usr/bin/env bash
# all.sh <out-dir>: every still of the palmate-frond proof from this
# checkout's built headless example into <out-dir>, then the strips there and
# the evidence sheets beside this folder. The helpers and templates are the
# ones checked in beside this script; <out-dir> holds output only.
set -euo pipefail
D=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
W=$(cd "$D/../../../.." && pwd)
E=$(cd "$D/.." && pwd)
G=$(mkdir -p "$1" && cd "$1" && pwd)
C='{"fill":3.4,"targetHeight":0.86,"elevation":10,"azimuth":115}'
K='{"fill":7,"targetHeight":0.55,"elevation":14,"azimuth":115}'
F='{"azimuth":0,"elevation":0,"fill":0.8}'
U='{"fill":9,"targetHeight":0.8,"elevation":-20,"azimuth":115}'
O='{"fill":8,"targetHeight":0.9,"elevation":38,"azimuth":70}'
STEPS="000 025 050 075 100"
render() { "$D/render.sh" "$W" "$G" "$@"; }
python3 -I "$D/gen.py" "$D/fan-palm.template.json" "$G" fan-palm 0 0.25 0.5 0.75 0.95 1
python3 -I "$D/gen.py" "$D/chestnut.template.json" "$G" chestnut 0 0.25 0.5 0.75 1
for s in $STEPS 095; do render date-palm 1 fan-palm-$s whole closeup_frond "$C"; done
for s in 000 095; do render date-palm 1 fan-palm-$s whole whole; done
for s in 000 050 095; do render date-palm 1 fan-palm-$s bare bare "$C"; done
render date-palm 1 fan-palm-095 whole hastula_underside "$U"
render date-palm 1 fan-palm-095 whole hastula_oblique "$O"
render yoshino-cherry 3 chestnut-100 whole whole
render yoshino-cherry 3 chestnut-100 bare bare
for s in $STEPS; do
  render yoshino-cherry 3 chestnut-$s whole closeup_frond "$K"
  render yoshino-cherry 3 chestnut-$s leaf leaf "$F"
done
cd "$G"
T=$(mktemp -d)
label() { magick "$1" -gravity south -background '#111' -fill white -pointsize 34 -splice 0x56 -annotate +0+10 "$2" "$3"; }
for s in $STEPS; do
  v="0.${s:1}"; [ "$s" = 100 ] && v=1.00
  label fan-palm-$s-closeup_frond.png "leafletFanSpread $v" "$T/p$s.png"
  label chestnut-$s-closeup_frond.png "leafletFanSpread $v" "$T/c$s.png"
  label chestnut-$s-leaf.png "compound leaf element, leafletFanSpread $v" "$T/l$s.png"
done
strip() { magick "$T/${1}000.png" "$T/${1}025.png" "$T/${1}050.png" "$T/${1}075.png" "$T/${1}100.png" +append "$2"; }
strip p fan-palm-morph_strip.png
strip c chestnut-morph_strip.png
strip l chestnut-leaf-morph_strip.png
magick fan-palm-000-bare.png fan-palm-050-bare.png fan-palm-095-bare.png +append fan-palm-bare-morph_strip.png
sheet() { out="$1"; width="$2"; shift 2; magick "$@" +append -resize "${width}x" -quality 82 "$E/$out"; }
sheet fan-palm-whole-000-vs-095.jpg 1400 fan-palm-000-whole.png fan-palm-095-whole.png
sheet fan-palm-morph-strip.jpg 2000 fan-palm-morph_strip.png
sheet fan-palm-095-closeup-and-bare.jpg 1400 fan-palm-095-closeup_frond.png fan-palm-095-bare.png
sheet fan-palm-095-hastula.jpg 1400 fan-palm-095-hastula_underside.png fan-palm-095-hastula_oblique.png
sheet palmate-broadleaf-whole-and-closeup.jpg 1400 chestnut-100-whole.png chestnut-100-closeup_frond.png
sheet palmate-broadleaf-morph-strip.jpg 2000 chestnut-morph_strip.png
sheet compound-leaf-element-morph-strip.jpg 2000 chestnut-leaf-morph_strip.png
rm -r "$T"
# No leaflet floats off its leaf: one 8-connected foreground component a still.
python3 -I "$D/components.py" chestnut-000-leaf.png chestnut-025-leaf.png chestnut-050-leaf.png chestnut-075-leaf.png chestnut-100-leaf.png
echo SHEETS_DONE
