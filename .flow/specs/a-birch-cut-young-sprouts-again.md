---
id: a-birch-cut-young-sprouts-again
title: A birch cut young sprouts again
after: [a-clear-trunk-comes-from-the-tree-s-neighbours]
---

## Goal

The stump of a young tree sprouts, however short the pieces its trunk is grown in.

Host, 28 Dec 2026, after a measurement in #487: of 24 silver birches cut at 1 m when six years old, 8 never sprouted; of 24 Oregon oaks cut at 0.5 m, 18. On the law before #487 none failed.

**Cause.** A wound wakes the dormant buds beside it at a rate per metre, but only on a piece of wood that holds a whole bud. Trees now grow their young trunks in shorter pieces, so more of them hold less than one, and those never woke.

## Acceptance Criteria

- **R1 (sprouts):** All of 24 silver birches cut at 1 m and all of 24 Oregon oaks cut at 0.5 m, six years old, stand above the cut eight years later.
- **R2 (any pieces):** The number of buds a wound is expected to wake on a length of wood is the same in one piece and in many, and never more than the wood has.
- **R3 (chance):** Which bud wakes is drawn from its wood's own key and the year, never from an order in a list.
- **R4 (uncut trees):** A tree nobody cut is byte for byte the tree it was.

## Boundaries

- Only what a wound wakes. The buds an unhurt tree wakes still need a whole bud on their piece, because changing that changes every tree.
- No rule by height and none by species.

## Outcome

The rule is `released` in `grow/damage.rs`: the rate times the length, and at most the buds there are. The draw is the one that was there, keyed by the wood and the year.

Eight years after the cut, 24 seeds each, before and after:

| tree, cut at | not 0.3 m above the cut | mean height, m |
|---|---|---|
| silver birch, 6 years, 1 m | 8, 0 | 3.72, 4.96 |
| Oregon oak, 6 years, 0.5 m | 18, 0 | 1.10, 4.19 |
| Scots pine, 6 years, 0.5 m | 0, 0 | 3.41, 3.30 |
| beech, maple, spruce, 6 years, 0.5 m | 0, 0 | unchanged |
| silver birch, 20 years, 1.5 m | 14, 11 | 1.93, 3.42 |
| Oregon oak, 20 years, 1.5 m | 12, 11 | 3.38, 3.38 |
| beech, 20 years, 1.5 m | 14, 14 | 2.58, 2.58 |
| Scots pine, 20 years, 1.5 m | 24, 24 | 1.52, 1.52 |

Two uncut trees of each of the twelve presets, up to 30 years old, came out identical.

**Left open.** Many stumps of 20-year-old trees do not stand 0.3 m above the cut eight years later, for a cause this does not touch and nobody has looked for. The measure is height alone, so a stump that sprouts low counts as one that does not.

A piece of wood still wakes at most one bud a year, so a long piece with a high rate wakes fewer than R2 expects of it. That is older than this change.
