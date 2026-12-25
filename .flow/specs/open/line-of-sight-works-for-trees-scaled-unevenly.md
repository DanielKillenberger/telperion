---
id: line-of-sight-works-for-trees-scaled-unevenly
title: Line of sight works for trees scaled unevenly
---

## Goal

A game that scales a tree's height and width apart gets right answers from `telperion/sight`, without an adapter of its own.

## What is known

- `PlacedSight.set` refuses a scale whose three parts differ, by name, as `a-game-can-ask-how-much-of-a-target-a-tree-hides` asked (R6, R7).
- A game that scales unevenly tried 0.6.0. Using one scale for both changed 1,178 of 3,788 answers at a threshold of one half, a sign of how much it matters and no error rate. It turned a point ray into each tree's own space instead: 0.97 microseconds a query, and 4.19 for the middle and four offsets. It passed its own objects to `SightForest`, which works in JavaScript and which the types refuse, because they ask for `PlacedSight`. Its figures, not repeated here.
- For a point ray the tree's own space is exact as far as the wood and the leaves go: an uneven scale takes straight lines to straight lines, so a line meets a leaf in the world exactly when it meets it there. What is not exact is a target ball, which becomes an ellipsoid, and the grid's reading that leaves face every way alike, which an uneven scale changes. How much either matters is not known.

## Acceptance Criteria

- **R1** `PlacedSight` takes a scale with three parts, each above zero and finite. Zero, negative and not finite are refused by name, as today. Rotation and uneven scale together are read as `Object3D` reads them: scaled first, then turned.
- **R2** For a target ball, the answer is measured against the drawn tree as `docs/sight.md` did it for even scale: spruce, birch and oak, height against width at 0.5, 0.7, 1.4 and 2, balls of 0, 0.3, 0.6 and 1 m, at least 500 lines each. Errors are within what `docs/sight.md` states for even scale; where they are not, the page says by how much. The form tried first: the ball's outline as the line sees it in the tree's space, an ellipse, read as the circle of the same area.
- **R3** `bounds()` still holds everything that hides, for uneven scale and a leaning tree too, tested by sampling the placed tree's own points.
- **R4** With an even scale every answer is bit-identical to 0.6.0. A query costs at most 5 % more than today with an even scale and at most 25 % more with an uneven one, measured on one tree and in a forest of 3,788. Neither allocates.
- **R5** `SightForest` takes anything that has `visible` and `bounds()`, by a named public type, and `each` hands back what was put in, with its own type. A game can so add a rock or a wall of its own. A bound that is not finite is refused by name when the forest is made.
- **R6** README and `docs/sight.md` say all this. The size ceiling of `dist/sight.js` holds.

## Boundaries

- No shear.
- Wind, felled trees and the grid stay as they are.

## Decision Context

- Owner, 26 Dec 2026: before the other 1.0 work.
- Merging follows the owner's standing consent of 23 Dec 2026. Publishing needs the owner's word.

## Open Questions

- None.
