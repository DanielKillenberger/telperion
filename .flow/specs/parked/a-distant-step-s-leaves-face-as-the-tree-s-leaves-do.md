---
id: a-distant-step-s-leaves-face-as-the-tree-s-leaves-do
title: A distant step's leaves face as the tree's leaves do
after: [a-step-s-needles-are-as-bright-as-the-tree-s-from-both]
---

## Goal

The pieces a three.js step is made of face the eye and the sun as squarely as the leaves they stand for. Today those of a broadleaf face both a little too squarely, so its steps are a few points brighter than the tree.

## What is known

Measured by the builder of `a-step-s-needles-are-as-bright-as-the-tree-s-from-both` on 28 Dec 2026, WebGL, RTX 3080, mean of three seeds.

- An oak of 40 years: the leaves seen in a step face eye and sun 6 to 8 % more squarely than those seen of the tree. Master's steps do so too.
- It showed once the share of the sun let through a group was right. Before, that share was too low on the oak and hid it. Its steps of 0.28 to 0.57 m went from 1.00 to 1.05 and 1.06 against the sun, and all its steps are 1.06 to 1.10 with the sun behind. The birch went up 1 to 4 points against the sun.
- The coarse mesh of a leaf is flatter than the leaf. That explains 1 to 2 % of it, no more: the oak's faces look on average 0.996 along the leaf's own look on the coarsest mesh and 0.988 on the finest, the birch's 0.991 and 0.969, the maple's 0.993 and 0.976.
- The rest lies in which of 32 leaves lends each piece its face (`steps/crown/balance.rs`), and perhaps in how a piece is stretched to its box. The choice makes the pieces show as much to eight sides and the sky as the leaves do. Brightness goes by how squarely a face meets the eye and the sun at once, which that does not hold.
- **The same choice sets cover and outline**, so a change here moves those too.
- Unknown: how much each of the two adds, and whether the pine's 3.20 m step has it too, 1.15 with the sun behind on a tree some 20 pixels tall.

## Acceptance Criteria

- **R1:** A run shows which of the two makes the pieces face too squarely, on an oak, a birch and a pine, before anything is changed.
- **R2:** What a step's leaves show to an eye and a sun together is within 3 % of the tree's, sun behind, ahead and from above, on those three and on a spruce, a maple and a cherry of 40 years, as the mean of three seeds.
- **R3:** Cover, outline, triangles and frame time stay as they are.

## Boundaries

- One rule for every tree, and no factor chosen by eye.
- The tree in full detail does not change.

## Decision Context

- 28 Dec 2026, host: a spec of its own, since the choice of faces also sets cover and outline. Parked: every step is within the 10 % bar without it but for a few coarse ones.

## Open Questions

None.
