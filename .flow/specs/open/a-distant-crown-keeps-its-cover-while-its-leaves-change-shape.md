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

## Acceptance Criteria

- **R1:** A test holds a lobed leaf's mesh at the end of its change and finds the outline of the coarser one. It fails today.
- **R2:** Maple, oak, beech and birch at 40 years stay within 5 % of the full tree at 25 to 200 m in steps no wider than 10 m, as the mean of a few fixed seeds, at both detail factors.
- **R3:** The beech's bar in `far_cover.rs` goes back from 0.985 to 0.99.
- **R4:** No jump in a flight towards the tree: cover changes evenly from step to step. The live page is looked at in motion.
- **R5:** No more memory for each leaf or group, and at most 1 % more card time in the forest flight, measured on the RTX 3080.

## Boundaries

- One rule for every leaf, no species branch.
- Where groups split and meshes change stays as it is.
- The light is not part of it; it belongs to `a-distant-tree-in-the-forest-has-the-light-of-the-tree`.

## Decision Context

- 27 Dec 2026, host: its own spec, not part of the lobed leaf's.
- 27 Dec 2026, builder: the trial packed both places into the one number there is, to a thousandth of the leaf's length. That was the quickest way to ask the question, not a proposal.

## Open Questions

- The other maple seed still covers 94 to 95 % at 110 and 120 m with both trials in. Cause unknown.
- Whether the forest shader of #417 changes either figure: not measured.
