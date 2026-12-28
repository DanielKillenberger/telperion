---
id: a-cut-tree-always-hands-its-lead-on
title: A cut tree always hands its lead on
after: [a-clear-trunk-comes-from-the-tree-s-neighbours, games-cut-trees-and-see-real-wood]
---

## Goal

A spruce that loses its top gets a side branch as its new leader. In 2 of 36 spruces none takes over, and the tree stays headless: cut at 5.04 m it stands at 5.28 m fifteen years later, where its neighbours reach 11 to 14 m.

## Acceptance Criteria

- **R1** Every one of the spruces of seeds 1 to 36, cut at 25 years at 0.6 of its height, is led by a side branch, and the count of headless trees leaves `a_topped_spruce_is_led_by_a_side_branch`.
- **R2** A cut that meets no new leader's wood in a later pass gives the same tree as before, bit for bit.

## Boundaries

- Only who leads after a cut. Not how much a cut takes, nor how its face looks.

## Decision Context

**Cause (measured 28 Dec 2026).** A cut runs in passes, because a tree springs up when it loses load. The first pass gives the trunk's order to the nearest side branch's tip (`hand_on` in `grow/damage.rs`). The tree rises, that tip stands in the cut region, and the next pass takes it. Then nobody inherits, in one of two ways:

- Seed 30: the tip is shortened. The walk from its end toward the root stops at once, because the wood below it still has the branch's own order.
- Seed 13: the tip goes whole. It is not counted as the end of an axis at all, because its order differs from the wood it stood on.

The fault is older than the law by which limbs are given up: 3 of the same 36 trees before it.

**A way to mend it, not built.** An heir that is cut counts as the end of the axis it was handed, with that axis's order, and the walk from it goes down through the branch it stood on to the trunk.
