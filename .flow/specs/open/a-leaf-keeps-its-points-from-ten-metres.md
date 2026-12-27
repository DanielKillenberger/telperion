---
id: a-leaf-keeps-its-points-from-ten-metres
title: A leaf keeps its points from ten metres
---

## Goal

A maple or oak leaf looks like a maple or oak leaf from ten metres off, not like an oval. Today the Studio draws leaves of 10 to 25 pixels with their lobes smeared together.

## What is known

Shown by runs on 27 Dec 2026, from master (087aa58b9), Apple M3 Max:

- The mesh is right at ten metres: the crown draws its finest leaf there. The outline is lost in the shader. It asked the leaf's outline once per pixel, from a blurred reading, and got one number: how much of the pixel the leaf covers. It then handed that share to the pixel's four samples by chance, so where on the pixel the edge ran was gone.
- A wall of single leaves, compared with the same leaves drawn eight times as sharp (the error against the picture's own contrast, `leaf_points.rs`):

| Leaf | 10 px | 16 px | 25 px |
|---|---|---|---|
| Japanese maple, before | 0.325 | 0.296 | 0.268 |
| Japanese maple, after | 0.293 | 0.246 | 0.197 |
| Oregon white oak, before | 0.250 | 0.239 | 0.296 |
| Oregon white oak, after | 0.229 | 0.225 | 0.210 |

- Whole trees at 10 m against a picture three times as sharp: error of the maple 7.62 before and 7.52 after, of the oak 8.70 and 8.34, of 255. The mean brightness is unchanged.
- Asking at each sample alone cost 10 to 14 % of a frame. The leaves are drawn twice, once for depth and once for colour, and both passes worked the outline out. The colour pass now draws only where the leaf's own depth already stands, which pays for it. How much it pays now that each leaf also keeps its own cut there is measured again before the merge (Decision Context).
- Whole frame at 1920 by 1080, wall clock, the least of three rounds on a quiet machine, ms:

| | 1.5 m | 3 m | 10 m | 25 m |
|---|---|---|---|---|
| Oak, before | 13.55 | 12.77 | 9.97 | 4.82 |
| Oak, after | 13.37 | 12.66 | 9.83 | 4.89 |
| Maple, before | 16.16 | 17.38 | 10.87 | 8.99 |
| Maple, after | 15.89 | 17.03 | 10.33 | 8.86 |

- No buffer or texture is added.
- Chrome runs the shader on the Studio's page (maple and oak, Apple Metal, no page error).
- On a wide lens a maple leaf at 10 m is some 8 pixels wide and gains little; through the Studio's own lens it is some 15 and the points show.

## Acceptance Criteria

- **R1:** A test draws single maple and oak leaves 10 to 25 pixels wide, compares them with the same leaves drawn eight times as sharp, fails on master and passes here.
- **R2:** The outline is asked at the four samples only where the pixel lies on the leaf's edge.
- **R3:** A frame of the oak and the maple, close and at 10 m, takes no more than 5 % longer than before, by wall clock, on the Mac and on the RTX 3080.
- **R4:** The shader stays under the size ceiling (`compile_size`), and Chrome accepts it on the Studio's page.
- **R5:** The owner sees the oak and the maple at 3, 10 and 25 m, before and after, before the merge.

## Boundaries

- One rule for every leaf that is cut from its mesh. No species branch, no new parameter.
- The Studio's leaves. The forest's near trees have a shader of their own with the same single reading; it is not changed here.
- Leaves three pixels wide or fewer keep the single reading: they have no points left to show.

## Decision Context

- 27 Dec 2026, host: its own branch, so that it can land without the steps of lobed leaves; the four readings only on the leaf's edge; timed by wall clock.
- 27 Dec 2026, builder: the colour pass draws only where the leaf's own depth stands, and only at the samples the leaf took itself. Equal depth alone does not say whose a sample is: two leaves in one place are as near, and each has its own cut. The forest holds the same rule (`Depth::Seen`). The first version left the second question out; it gave a picture 0.05 of 255 apart, and the figures above are from it.
- 27 Dec 2026, host: the forest's near trees are a spec of their own, after #417: `the-forest-s-near-leaves-keep-their-points-from-ten-metres`.

## Open Questions

None.
