---
id: shorter-colliders-where-two-boughs-pass-close-by
title: Shorter colliders where two boughs pass close by
after: [a-sawn-bough-is-parted-where-it-was-cut]
---

## Goal

When a cut makes two pieces of two boughs that pass close by each other, the pieces do not push apart.

A collider is a straight capsule with a radius that covers the bend of its limb. Where two boughs pass close by, their capsules can reach into each other although the wood does not. Within one body this does nothing. Once a cut makes two bodies of them, a game's solver pushes them apart.

## What is known

Run on 30 Dec 2026 on the 60-year Oregon white oak, sawn level every 0.2 m from 4.5 to 8.9 m. One pair of limbs does it, at 4 of 23 heights: limbs 46 and 1243, with radii of 33 and 10 mm. Their capsules have 49 and 23 mm and reach 65 mm into each other.

**These two do not pass close by: the thin one grew straight through the other.** Their middle lines pass within about 1 cm, their wood overlaps by 35 mm, and 48 of the thin limb's 1,056 bark corners lie inside the other. This spec first said 3 mm apart, measured ring to ring with rings about 10 cm apart, and that was wrong. Shorter capsules can take away what the bend adds, not the overlap of the wood, so they alone cannot meet R1 for this pair. That such wood is not grown is `a-shoot-does-not-grow-through-its-tree-s-older-wood`. No pair whose wood is apart is known to push.

Thinner capsules do not cure it: they would lie up to 29 mm inside the wood, and what is thrown at the tree would sink in. More and shorter ones follow the bend more closely. How many a tree would then have, and what they cost a game, is not known.

## Acceptance Criteria

- **R1** The test `no_cut_pushes_two_limbs_into_each_other` names no pair of limbs, and all 23 heights keep the plain 5 mm.
- **R2** No capsule covers its wood less than today's do.
- **R3** The number of capsules, before and after, is measured on a birch, an oak and a spruce. Only limbs that need it get more.

## Boundaries

- No change to a tree's wood, leaves or cut faces.

## Decision Context

- Host, 30 Dec 2026: left out of `a-sawn-bough-is-parted-where-it-was-cut` as a known limit, and parked here.
