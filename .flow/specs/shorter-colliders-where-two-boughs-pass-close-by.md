---
id: shorter-colliders-where-two-boughs-pass-close-by
title: Shorter colliders where two boughs pass close by
after: [a-sawn-bough-is-parted-where-it-was-cut]
---

## Goal

When a cut makes two pieces of two boughs that pass close by each other, the pieces do not push apart.

A collider is a straight capsule with a radius that covers the bend of its limb. Where two boughs pass close by, their capsules can reach into each other although the wood does not. Within one body this does nothing. Once a cut makes two bodies of them, a game's solver pushes them apart.

## What was measured on 30 Dec 2026

19 trees, each sawn level at 23 heights: Oregon white oak of 60 years, seeds 1 to 7; European beech and silver birch of 40 years, seeds 1 to 6. A pair counts where colliders of two bodies reach into each other by more than 5 mm.

| Limbs of the pair | Before | Now |
|---|---|---|
| Clear of each other in the wood | 9 pairs in 14 cuts, worst 24 mm | none |
| Grown through each other | 43 pairs in 99 cuts, worst 76 mm | 36 pairs in 82 cuts, worst 72 mm |
| One bears the other | 2 pairs in 2 cuts, worst 53 mm | the same |

One pair got worse, from 8 to 11 mm, on oak seed 1: limb 1311 crosses limb 12, 25 mm deep in its wood.

Colliders of stump and thick piece together, the mean of all cuts:

| Tree | Before | Now |
|---|---|---|
| Oregon white oak, 60 years | 644 | 713 |
| European beech, 40 years | 234 | 263 |
| Silver birch, 40 years | 174 | 211 |

Finding the finer set takes 6 to 7 ms on the oak, up to 11 on a busy machine; fitting it took 2 before. An oak of 150 years, with six times the colliders, takes 48 to 74 ms, 17 to 22 before.

**A correction.** The pair that led here, limbs 46 and 1243 of the oak of seed 7, does not pass 3 mm apart. The thin limb runs right through the thick one: their wood overlaps by 35 mm, and 48 of 1,056 corners of its bark lie inside. The 3 mm were measured from ring to ring, and the rings stand 10 cm apart. No collider cures wood that is in wood. That pair is now evidence in `a-shoot-does-not-grow-through-its-tree-s-older-wood`.

## How it works

Where the colliders of two limbs meet and shorter ones would not, each is halved, and halved again, until they are clear. Where even the shortest still meet, both stay as they were. The stump and the piece take their colliders from this one set, their thick ones as well: two sets, each parted by itself, still met each other.

## Acceptance Criteria

- **R1** Over the trees above, no cut pushes two limbs apart by more than 5 mm whose wood is clear of each other (host).
- **R2** No pair that forks or crosses gets worse than before, but for the one named above, and the distance of the wood is written down with it (host).
- **R3** Every collider still covers all the wood it stands for, and a tree nobody cut keeps the colliders it had.
- **R4** Only limbs that need it get more. Counts for an oak, a beech and a birch, before and after.
- **R5** Finding them takes the 60-year oak under 10 ms (host).

## Boundaries

- No change to a tree's wood, leaves or cut faces.
- Limbs that grow through each other are the growth's to cure, not the colliders'.

## Decision Context

- Host, 30 Dec 2026: left out of `a-sawn-bough-is-parted-where-it-was-cut` as a known limit, and parked here. Built the same day: the numbers above show it helps limbs that are clear of each other.
- Host, 30 Dec 2026: stump and piece may both take the parted set, while their number of colliders stays one a game can carry.
