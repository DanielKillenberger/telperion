---
id: a-leaf-keeps-its-points-from-ten-metres
title: A leaf keeps its points from ten metres
---

## Goal

A maple or oak leaf looks like a maple or oak leaf from ten metres off, not like an oval. Today the Studio draws leaves of 10 to 25 pixels with their lobes smeared together.

## What is known

Shown by runs on 27 Dec 2026, from master (087aa58b9), Apple M3 Max:

- The mesh is right at ten metres: the crown draws its finest leaf there. The outline is lost in the shader. It asked the leaf's outline once per pixel, from a blurred reading, and got one number: how much of the pixel the leaf covers. It then handed that share to the pixel's four samples by chance, so where on the pixel the edge ran was gone.
- A wall of single leaves, compared with the same leaves drawn eight times as sharp (the error against the picture's own contrast, `leaf_points.rs`), here on the RTX 3080 with the leaf's finest mesh:

| Leaf | 10 px | 16 px | 25 px |
|---|---|---|---|
| Japanese maple, before | 0.328 | 0.231 | 0.205 |
| Japanese maple, after | 0.259 | 0.209 | 0.165 |
| Oregon white oak, before | 0.228 | 0.236 | 0.195 |
| Oregon white oak, after | 0.217 | 0.205 | 0.178 |

- Whole trees at 10 m against a picture three times as sharp: error of the maple 7.62 before and 7.52 after, of the oak 8.70 and 8.34, of 255. The mean brightness is unchanged.
- Asking at each sample alone cost 10 to 14 % of a frame. The leaves are drawn twice, once for depth and once for colour, and both passes worked the outline out. The colour pass now draws only where the leaf's own depth already stands and does not ask again, which pays for it.
- Card time of the Studio's frame on the RTX 3080, 1920 by 1080, ms, the middle frame, mean of two runs each in the order before, after, after, before (27 Dec 2026):

| | 1.5 m | 3 m | 10 m | 25 m |
|---|---|---|---|---|
| Oak, before | 2.865 | 2.589 | 1.855 | 1.118 |
| Oak, after | 2.887 (+0.8 %) | 2.601 (+0.5 %) | 1.804 (-2.8 %) | 1.093 (-2.2 %) |
| Maple, before | 2.700 | 2.499 | 1.713 | 1.259 |
| Maple, after | 2.504 (-7.2 %) | 2.348 (-6.1 %) | 1.619 (-5.5 %) | 1.242 (-1.3 %) |

- On the M3 Max, wall clock, whole frame, the least of three rounds: from 5.0 % less to 1.5 % more over the same eight views.
- No buffer or texture is added.
- Chrome runs the shader on the Studio's page (maple and oak, Apple Metal, no page error).
- On a wide lens a maple leaf at 10 m is some 8 pixels wide and gains little; through the Studio's own lens it is some 15 and the points show.

## Acceptance Criteria

- **R1:** A test draws single maple and oak leaves 10 to 25 pixels wide, compares them with the same leaves drawn eight times as sharp, fails on master and passes here.
- **R2:** The outline is asked at the four samples only where the pixel lies on the leaf's edge.
- **R3:** A frame of the oak and the maple, close and at 10 m, takes no more than 5 % longer than before, by wall clock on the Mac and by the card's own clock on the RTX 3080.
- **R4:** The shader stays under the size ceiling (`compile_size`), and Chrome accepts it on the Studio's page.
- **R5:** The owner sees the oak and the maple at 3, 10 and 25 m, before and after, before the merge.

## Boundaries

- One rule for every leaf that is cut from its mesh. No species branch, no new parameter.
- The Studio's leaves. The forest's near trees have a shader of their own with the same single reading; it is not changed here.
- Leaves three pixels wide or fewer keep the single reading: they have no points left to show.

## Decision Context

- 27 Dec 2026, host: its own branch, so that it can land without the steps of lobed leaves; the four readings only on the leaf's edge; timed by wall clock.
- 27 Dec 2026, builder and host: the colour pass draws where the leaf's own depth stands and asks for no cut of its own. Where two leaves are exactly as near, the later one colours the samples of both. In a grown tree that happens where two leaves cross, both stand at that very place, and the picture differs by 0.05 of 255. Asking again was built and measured: the oak took 5.5 to 6 % longer at 1.5 and 3 m, over R3, and a cheaper reading of the outline saved none of it. It was taken out.
- 27 Dec 2026, owner: has seen the maple and the oak and agrees to the merge once the checks pass.
- 27 Dec 2026, host: the forest's near trees are a spec of their own, after #417: `the-forest-s-near-leaves-keep-their-points-from-ten-metres`.

## Open Questions

None.
