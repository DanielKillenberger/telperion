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
- **R4:** The steps of species without a cut outline are byte-identical. Triangles and frame time of the maple's steps rise by at most 5 %; where a fuller crown takes longer than that, the time must follow the pixels it covers (host, 27 Dec 2026: the old one was faster only by leaving 7 to 16 % out). Measured that day on the RTX 3080, WebGL, least of eight rounds: 0.8 m 4.15 to 4.28 ms (+3.0 %, covered pixels +2.2 %), 0.4 m 2.50 to 2.50 (pixels +1.1 %), 0.2 m 2.23 to 2.23 (pixels +0.9 %). The 5 % holds.
- **R5:** The core test measures what is drawn, the cut outline, not the plain leaf.

## Boundaries

- One rule for every leaf outline, no species branch.
- The full-detail tree does not change by this spec.

## Decision Context

- 26 Dec 2026, host: found while checking the far steps on a species they were not fitted on. It concerns the steps that ship today as well, so it is its own piece of work.
- 27 Dec 2026, builder: the outline's formula moved from `telperion-materials` to the core, so that the core's measure and every drawn leaf share it.
- 27 Dec 2026, builder: steps finer than the far ones are not fitted to the view from above, in any species; to do so would change the uncut ones, against R4. Figures in `RESULT.md`.
- 27 Dec 2026, host: 93.8 % from above in the maple's coarsest step, where R3 asks for 95, is enough to close.
- 27 Dec 2026, host: the maple's thin stretch from 85 to 120 m in our forest is a spec of its own: `a-distant-crown-keeps-its-cover-while-its-leaves-change-shape`.
- 27 Dec 2026, host: the library tree `study-b452` covers 89 to 91 % from the sides, a named exception to R3. Its leaves are exact; its step's wood is thinner than the tree's. That is a piece of work of its own, "limbs keep their width in the distance", with the forest's limbs that thin out and drop.
- 27 Dec 2026, host: from above, the birch at 90 to 91 % (93 to 95 since its steps are no longer cut) and the willow at 87 to 92 % in the finer steps are named exceptions to R3 as well.
- 27 Dec 2026, host: our forest from above, its table at 70 and 200 m after the last repair, and the frame time of the maple's 0.8 m step are measured on the RTX 3080 before the merge.
- 27 Dec 2026, host: no exception for the birch of 8 years, whose 0.20 m step fell from 98.2 to 95.0 %. Its cause is to be repaired.
- 27 Dec 2026, builder: the cause is how three.js cuts a leaf. It reads the outline once a pixel, while the mesh's edge covers a pixel by four samples, so a leaf a few pixels wide loses its rim twice. A birch's coarser leaf mesh already follows its outline, and there is nothing to cut.
- 27 Dec 2026, host: the steps carry the outline only where their leaf mesh spills past it by more than 5 % of its area, one rule for every leaf. That is where cutting and not cutting err alike over the five shipped species with a cut outline and four leaves between them; table in `RESULT.md`.
- 27 Dec 2026, builder: a step whose leaves are drawn whole is still solved by the outline, as when the 5 % was fitted. Solving it by the whole mesh was tried: it moves the shipped birch and willow, whose leaves spill nothing, and pushes the young birch's coarsest step under its bar. Just under the limit the step is 1.0 to 1.5 % too full, which the core test now measures as drawn (R5).
- 27 Dec 2026, host: tried and dropped, smaller copies of the outline picture that keep its share of texels. With one sample a pixel they are nearly right, with four a full birch's leaves fall to 33 to 81 %: one picture cannot serve both.
- 27 Dec 2026, host: a follow-up of its own, not this spec: the full maple's leaves cover 109 to 141 % in three.js at 60 to 8 pixels a metre, on master too. To be tried first: reading the outline at the sample points, as our own renderer is about to (`a-leaf-keeps-its-points-from-ten-metres`), or alpha to coverage.
- 27 Dec 2026, host: under `WebGPURenderer` a graphics card cuts too much off a maple's distant leaves. Master does so too, and more, so it is a spec of its own and does not hold this one: `a-cut-leaf-keeps-its-size-under-webgpu`. Until then the maple has bars of its own there.
- 27 Dec 2026, owner: has seen the maple and the oak and agrees to the merge once the checks pass.

## Open Questions

None.
