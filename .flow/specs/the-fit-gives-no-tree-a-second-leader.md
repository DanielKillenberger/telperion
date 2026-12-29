---
id: the-fit-gives-no-tree-a-second-leader
title: The tree maker's fit gives no tree a second leader
after: [the-lowest-limbs-stand-as-the-sheet-says]
---

## Goal

A tree whose start has one leader keeps one, at every seed, unless the maker opens a second by hand.

## What is known

In the first trees of the series, hinoki, western red cedar and coast redwood had one good and one lopsided individual: a single limb with 40 to 50 % of the trunk's girth where its neighbours have 15 %, or a second stem from the ground (29 Dec 2026).

Their starts hold `sympodialAbort`, the chance that a leader ends in two, and `basitony`, the propensity to send up stems from the foot, at zero. The fit moved them off it: the first to 0.13 (hinoki) and 0.06 (red cedar), the second to 0.26 (redwood), for a little gain in another measure. With that one parameter back at zero and nothing else changed, the strong limb is gone at all six seeds of hinoki and red cedar, and the second stem at all four seeds of the redwood.

A part a start lacks is opened by hand only (`free::absent`). These two escaped the rule: it reads the trunk and the leaves of one tree after one step, and a second leader is rare enough not to show there. The measure that shows it, `fork_at`, is a mean over seeds.

## Acceptance Criteria

- **R1** The fit leaves the forking chance and the stems from the foot at zero where the tree it is given has them there, and moves them as before where it does not. A start above zero that a first pass brings to zero stays there in the next: it is a tree with one leader then. `a_row_at_zero_moves_unless_its_first_step_makes_another_kind_of_tree` is red without it.

## Boundaries

- Broad-leaved trees whose start forks are not touched. The farthest limb of today's red maple, hornbeam and river birch reaches 1.3 to 1.6 times as far as the middle one of the sixteen farthest (median of eight seeds); the accepted beech, oak and silver birch stand at 1.7, 2.3 and 1.8. That is their variety, not a fault of the fit.
- Other rows the fit moves off zero (`basalBudRelease`, `oppositeBranching`, `apicalRelax`) stay free: set back one at a time on the redwood, `basalBudRelease` and `apicalRelax` left the second stem standing. `oppositeBranching` took it from one of two seeds, by another draw of chances.

## Decision Context

- A fault that five of the first twenty trees share is the tool's and is mended before the twenty-first (host, 28 Dec 2026, the series' plan).
