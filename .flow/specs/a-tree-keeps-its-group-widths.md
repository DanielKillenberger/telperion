---
id: a-tree-keeps-its-group-widths
title: A tree keeps the widths of its groups
---

## Goal

A tree the visitor comes near shows its full detail sooner. Its groups of leaves and twigs are worked out when it is planted, and again each time it comes near; most of that time goes into finding how wide each size of group is drawn. The page keeps what was found.

Who asked: the host, 30 Dec 2026, from the measurement of late near leaves.

## Acceptance Criteria

- **R1** The full detail of a tree is byte for byte the same with the kept widths as without, on every 24th of the valley's 1,024 trees (43).
- **R2** The time saved is measured in the browser on those trees.
- **R3** Widths serve only the year they were found for. Those of another year go unused and the search runs; broken ones are refused.
- **R4** What is kept is at most 0.5 MB for 1,024 trees.

## Boundaries

- Which leaves and twigs are drawn, and how wide, does not change.
- The order of the leaves is worked out again: kept, it would be 256 MB.
- The near tree's groups are already on the card in its far pack, and are still sent again.

## Decision Context

- The page keeps the widths, not the worker: a tree that stands is grown again by whichever worker is free.
- A passing year is solved on fewer samples, so it leaves no widths.
