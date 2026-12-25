#!/bin/bash
# The valley's eight native keyframes at each commit given, in one worktree of its own.
cd /var/tmp/ntt-bisect-tree || exit 1
for c in "$@"; do
  git checkout -q --detach "$c" || exit 1
  telperion-heavy 6 --threads 6 -- cargo build --profile ci -q -p telperion-render --example forest_flythrough 2>&1 | grep -E "^error"
  echo "== $c $(git log -1 --format=%s)"
  telperion-heavy 7 --card --gpu 5 --minutes 10 -- ./target/ci/examples/forest_flythrough --keyframes "/var/tmp/ntt-bisect-tree/target/keys-$c" 2>&1 | grep -E "^[0-7],|gpu_bytes|^valley" | cut -c1-140
done
