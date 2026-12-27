---
id: a-distant-crown-keeps-its-cover-while-its-leaves-change-shape
title: A distant crown keeps its cover while its leaves change shape
after: [a-lobed-leaf-s-steps-cover-what-the-tree-covers]
---

## Goal

A tree in the forest is as dense at every distance, also at those where its leaves or groups turn into finer or coarser ones. Today a Japanese maple of 40 years lets up to 17 % more sky through around 100 m than at 60 or 200 m.

## What is known

All from runs of 27 Dec 2026 on an Apple M3 Max, on the branch of `a-lobed-leaf-s-steps-cover-what-the-tree-covers`, percent of the full tree, sun behind. There are two faults.

**1. A leaf mesh loses its outline on the way to a coarser one.**

- With every leaf held at one mesh, the maple covers 99 to 106 % at 120 m. The third coarsest mesh held at the end of its change into the second coarsest covers 84 %, where that one itself covers 101 %.
- In the code, a corner that slides onto a kept corner takes along its place on the outline only across the leaf, and only where both lie equally far along it (`arena/morph.rs`, `nrm[3]`). A corner that slides along the leaf keeps its old place, so the outline is cut out in the wrong spot.
- A trial that takes both along repairs it:

| Maple | 80 m | 90 m | 100 m | 110 m | 120 m |
|---|---|---|---|---|---|
| Shipped seed, today | 97 | 91 | 88 | 91 | 89 |
| Shipped seed, trial | 100 | 98 | 98 | 104 | 102 |
| Another seed, today | 97 | 91 | 87 | 84 | 83 |
| Another seed, trial | 101 | 97 | 97 | 95 | 94 |

- The fault is older than the lobed leaf's repair: at 120 m the maple covered 69 % before it and 89 % after.

**2. A splitting group hides too little.** Its parts start on top of each other at the group's place and slide apart. Their summed area is kept, but while they overlap they hide less. A trial that swaps the group at once, half way, shows how much, with the detail a forest begins with:

| European beech, two seeds | 25 m | 29 m | 76 m |
|---|---|---|---|
| Today | 99.0, 99.0 | 98.5, 98.8 | 99.1, 98.0 |
| Swapped at once | 99.5, 99.7 | 99.5, 99.9 | 101.0, 101.2 |
| Swapped at once, and both places taken along | 99.8, 100.0 | 99.5, 99.9 | 101.0, 101.2 |

- The oak gains up to 1.3 points from it at 58 m and nothing at 50 m. Swapping at once is a test, not a cure: it would show as a jump.

**Not the cause**, each tried: the leaf's pose, how two unrelated meshes hand over, reading the outline 64 times a pixel, the side the tree is seen from (ten sides, 79 to 89 %).

No open spec covers this: `a-leaf-s-area-comes-from-its-outline-not-from-its-mesh` is about how many leaves a tree carries, `a-distant-tree-keeps-its-twigs-as-bark-not-as-leaf` about twigs.

## Built on 27 Dec 2026

The first fault is repaired on the branch of `a-lobed-leaf-s-steps-cover-what-the-tree-covers` and lands with it. A corner takes its place on the outline along in both directions; the number for it was free in the corner's target, so nothing grows. It is not in the leaf's record of #417: that holds one pose for a whole leaf, and this differs from corner to corner. A leaf that shrinks to a point keeps its outline whole. Maple, sun behind, mean of the oldest seeds:

| Detail | Distance | Before | After |
|---|---|---|---|
| as a forest begins, four seeds | 50 m | 91 | 100 |
| | 60 m | 88 | 100 |
| | 72 m | 103 | 104 |
| finest, eight seeds | 85 m | 95 | 100 |
| | 100 m | 87 | 97 |
| | 120 m | 84 | 96 |

Single trees stray by about 5 points from one side. The beech covers 99.3 at 25 m, where it had 99.0.

**The second fault stays open.** The one-line cure tried lets the parent's leaf shrink later while its parts slide out, by the third or fourth power of the way and not the square. One seed, detail as a forest begins:

| | Today | Third power | Fourth |
|---|---|---|---|
| Beech, 29 m | 98.5 | 99.1 | 99.4 |
| Beech, 76 m | 99.1 | 100.3 | 101.3 |
| Oak, 34 m | 96.6 | 98.2 | 99.1 |
| Oak, 60 m | 97.8 | 99.8 | 100.6 |
| Birch, 60 m | 104.8 | **107.6** | **108.8** |

It fills the birch, which is too full there already, past its bar of 105.5. Why the birch is too full comes first.

## Acceptance Criteria

- **R1 (built):** A test holds a lobed leaf's mesh at the end of its change and finds the outline of the coarser one. It failed before the repair.
- **R2:** Maple, oak, beech and birch at 40 years stay within 5 % of the full tree at 25 to 200 m in steps no wider than 10 m, as the mean of a few fixed seeds, at both detail factors.
- **R3 (built):** The beech's bar in `far_cover.rs` goes back from 0.985 to 0.99.
- **R4:** No jump in a flight towards the tree: cover changes evenly from step to step. The live page is looked at in motion.
- **R5:** No more memory for each leaf or group, and at most 1 % more card time in the forest flight, measured on the RTX 3080.

## Boundaries

- One rule for every leaf, no species branch.
- Where groups split and meshes change stays as it is.
- The light is not part of it; it belongs to `a-distant-tree-in-the-forest-has-the-light-of-the-tree`.

## Decision Context

- 27 Dec 2026, host: the first fault is mended in the lobed leaf's pull request, the second too if it is as small a change. It is not.
- 27 Dec 2026, host: its own spec, not part of the lobed leaf's.
- 27 Dec 2026, builder: the trial packed both places into the one number there is, to a thousandth of the leaf's length. That was the quickest way to ask the question, not a proposal.

## Open Questions

- Single maples still cover 92 to 94 % at 100 and 120 m in the finest detail. Cause unknown.
