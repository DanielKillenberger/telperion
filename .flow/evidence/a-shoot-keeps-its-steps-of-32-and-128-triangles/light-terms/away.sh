#!/bin/bash
# The light of single steps at several distances: away.sh <steps> <distances...>
export ONLY=$1
shift
for a in "$@"; do
  echo "AWAY $a"
  AWAY=$a cargo test --profile ci -p telperion-render --test element_steps -- --nocapture 2>&1 |
    grep "level [0-9]*: cover\|under (\|over all" | grep -v '^ *"'
done
