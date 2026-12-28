#!/usr/bin/env bash
# The tree-maker server (docs/tree-maker.md) for one agent, held to a memory
# limit so a heavy species can stop itself and never the computer. `--learn` or
# `--refit all` after it is passed on.
set -euo pipefail
cd "$(dirname "$0")/.."
species=${TELPERION_SPECIES:-$HOME/.cache/telperion-species}
tune=${TELPERION_TUNE:-target/ci/tune}
# What reads or fits everything anew does so with the engine as it stands.
{ [ -x "$tune" ] && { [ $# = 0 ] || [ -n "${TELPERION_TUNE:-}" ]; }; } || cargo build --quiet --profile ci -p telperion-tune >&2
limit=()
if command -v systemd-run >/dev/null; then
  limit=(systemd-run --user --scope --quiet -p "MemoryMax=${TREE_MAKER_MEMORY:-6G}" -p MemorySwapMax=0 -p OOMPolicy=continue --)
fi
# The Mac's bash takes an empty list for an unset one.
exec ${limit[@]+"${limit[@]}"} nice -n 10 "$tune" serve --species "$species" --threads "${TREE_MAKER_THREADS:-8}" "$@"
