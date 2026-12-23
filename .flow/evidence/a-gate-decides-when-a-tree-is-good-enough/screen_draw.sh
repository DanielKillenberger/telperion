#!/bin/sh
# Draws and measures every waiting species on a Mac, from a clean checkout of this branch:
#   sh .flow/evidence/a-gate-decides-when-a-tree-is-good-enough/screen_draw.sh
# It builds two examples, draws eight stills a tree and packs them for the desk. It may be started
# again: finished trees are kept. Needs cargo, python3 and tar; no ImageMagick, no node.
set -eu
cd "$(git rev-parse --show-toplevel)"
here=.flow/evidence/a-gate-decides-when-a-tree-is-good-enough
cargo build --profile ci -p telperion-core --example species_measure
cargo build --profile ci -p telperion-render --example headless
mkdir -p "$here/raw/screen"
python3 -I "$here/draw.py" "$PWD" "$here/screen_plan.json.gz" "$here/raw/screen" | tee "$here/raw/screen.log"
if grep -q FAILED "$here/raw/screen.log"; then echo "Some trees failed, see above."; fi
skip=nothing
if command -v magick >/dev/null; then skip=raw; fi  # with the sheets made, the single stills may stay behind
tar -czf "$here/raw/screen.tar.gz" -C "$here/raw" --exclude "screen/*/$skip" screen
ls -l "$here/raw/screen.tar.gz"
echo "On the desk: unpack into $here/raw and run draw.py there with the same three arguments; it puts the sheets together."
