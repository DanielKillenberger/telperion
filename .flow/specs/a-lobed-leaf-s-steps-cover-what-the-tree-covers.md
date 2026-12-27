---
id: a-lobed-leaf-s-steps-cover-what-the-tree-covers
title: "A lobed leaf's steps cover what the tree covers"
after: [a-tree-far-away-costs-a-few-hundred-triangles]
---

## Goal

A tree with lobed leaves, a Japanese maple for one, stays as dense in three.js when it is drawn from its coarser steps as it is up close.

## What is known

Measured in the browser on 26 Dec 2026 by the builder of `a-tree-far-away-costs-a-few-hundred-triangles`, Japanese maple of 40 years, percent of the full tree:

| Step | Cover from the sides (least) | From above | Light, sun behind / ahead |
|---|---|---|---|
| 0.28 m, shipped | 95 | | |
| 0.40 m, shipped | 93 | | |
| 0.57 m, shipped, today's coarsest | 91 (89) | 87 | 100 / 92 |
| 0.80 m, added | 91 (88) | 83 | 100 / 93 |
| 1.13 m, added | 89 (86) | 81 | 93 / 85 |
| 1.60 m, added | 87 (79) | 79 | 90 / 75 |

- The core's own measure says 100 % for the same steps. It counts the plain leaf mesh; three.js cuts the lobed outline out of it.
- Likely cause, not tested: many small cut leaves fill each other's gaps, a few large ones do not.
- Unknown: which other species have a cut outline and how much they lose; whether our own renderer and Unreal, which draw the same groups, lose as much.

## Acceptance Criteria

- **R1:** Every shipped species with a cut outline, and three from the library, is measured at each step in three.js and in our own renderer: cover from eight sides and from above. The table names every miss over 5 %.
- **R2:** The cause is shown by a run before anything is changed.
- **R3:** Those trees cover within 5 % of the full tree at every step, and the README's named exceptions for the maple go.
- **R4:** The steps of species without a cut outline are byte-identical. Triangles and frame time of the maple's steps rise by at most 5 %.
- **R5:** The core test measures what is drawn, the cut outline, not the plain leaf.

## Boundaries

- One rule for every leaf outline, no species branch.
- The full-detail tree does not change.

## Decision Context

- 26 Dec 2026, host: found while checking the far steps on a species they were not fitted on. It concerns the steps that ship today as well, so it is its own piece of work.
- 27 Dec 2026, builder: the outline's formula moved from `telperion-materials` to the core, so that the core's measure and every drawn leaf share it.
- 27 Dec 2026, builder: steps finer than the far ones are not fitted to the view from above, in any species; to do so would change the uncut ones, against R4. Figures in `RESULT.md`.
- 27 Dec 2026, host: 93.8 % from above in the maple's coarsest step, where R3 asks for 95, is enough to close.
- 27 Dec 2026, host: the maple's thin stretch from 85 to 120 m in our forest is a spec of its own: `a-distant-crown-keeps-its-cover-while-its-leaves-change-shape`.

## Open Questions

None.
