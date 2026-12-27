---
id: fine-needles-are-drawn-calm-not-as-single-bright-and-black
title: Fine needles are drawn calm, not as single bright and black pixels
---

## Goal

A conifer seen whole shows a calm crown. Today every pixel of a dawn redwood's crown shows one needle, bright green beside black, so the tree looks like noise.

The owner, 27 Dec 2026, on two pictures of the dawn redwood: "why are the needles so noisy? this looks like a terrible regression to like pre .v1".

What was run on 27 Dec 2026, one tree (dawn redwood, 40 years, seed 3), Studio, 1000 x 1100:
- The live site at a pixel ratio of 1 is noisy. The same site at a pixel ratio of 3, averaged down to 1, is calm and keeps its form. The needles and their light are right; what a pixel takes of them is not.
- The site as built on 25 Dec 2026 shows the same noise, slightly weaker. The new bark did not bring it in.
- A Norway spruce on the same page is much calmer. The fault grows as needles get thinner than a pixel.

What the runs then showed: the black pixels are shoots thinner than a pixel, not needles. The fault is as old as the project: the first release, 0.1.0 of 22 September, has it, and it did not grow since 25 December.

## Acceptance Criteria

- **R1:** The cause of the black pixels and the first release or commit that shows them are named from runs, not from reading.
- **R2:** At a pixel ratio of 1 the dawn redwood's crown, seen whole and at half that distance, is close to the same view drawn at 4 x 4 the pixels and averaged: brightness step between neighbouring pixels at most 1.25 times the reference's, share of very dark pixels within one point of it, mean colour within 2 %. Changed by the host, 27 Dec 2026: the shoots' light alone comes in this change, and the step is brought to its bar by [frames gathered at rest](open/a-crown-at-rest-is-as-calm-as-one-drawn-at-sixteen-times.md).
- **R3:** The same holds for a Norway spruce, a Scots pine and one broadleaf, and none of them loses cover, form or colour.
- **R4:** It holds while the camera turns: no shimmer that the reference does not have, no smear, no ghost.
- **R5:** It holds in the Studio, in our forest and in three.js, or the spec names which of them does not have the fault.
- **R6:** The cost of a frame is measured on the card before and after. A frame gets at most 10 % dearer.
- **R7:** A test in the drawing suite is red on today's master and green after the fix, in under 20 s.

## Outcome

| Criterion | |
|---|---|
| R1 | Met. The black pixels are shoots under a pixel, and the first release, 0.1.0, shows them. Both are from runs. |
| R2 | In part. The very dark share is met: 1.73 % to 0.04 % seen whole, 2.66 % to 0.41 % at half the distance, where the reference has 0.00 % and 0.05 %. The mean colour seen whole is within 2 % in red and green and 2.3 % off in blue; at half the distance green is 12 % to 13 % too dark, and red and blue more. The step is not met. |
| R3 | In part. No species loses cover, form or colour. The very dark share is within one point but for the Norway spruce at half the distance (1.5 points) and the oak whole (1.04). The step holds for the oak alone. |
| R4 | In part. Nothing smears or ghosts, and the dawn redwood shimmers little over half as much as before, but still twice as much as the reference. |
| R5 | Met. All three had the fault. The Studio loses nearly all of its very dark pixels. The forest gets back half of them and about two fifths of the step. three.js gets back little, because it never widens a shoot. |
| R6 | Met. 6 % cheaper to 2 % dearer. |
| R7 | Met. `a_shoot_under_a_pixel_shows_no_black_pixels`, 1 s, red before in the Studio and in the forest. |

The step between neighbouring pixels, and why it is not met:

| Tree, view | Before | Now | Reference | Bar |
|---|---|---|---|---|
| Dawn redwood, whole | 26.1 | 16.3 | 8.9 | 11.2 |
| Dawn redwood, half the distance | 31.7 | 18.8 | 11.7 | 14.6 |
| Norway spruce, whole | 18.6 | 17.4 | 12.5 | 15.7 |
| Scots pine, whole | 11.7 | 11.1 | 7.3 | 9.1 |
| Oregon white oak, whole | 14.3 | 13.7 | 11.3 | 14.1 |

What is left is real: a lit needle, a shaded shoot and the background share a pixel, and four samples, the most WebGPU gives, do not average them. Painting every needle one flat colour only reaches 13.7. The measurements are in [RESULT.md](../evidence/fine-needles-are-drawn-calm-not-as-single-bright-and-black/RESULT.md).

## Boundaries

- No stand-ins, no cards, no blur over the finished picture.
- Needles, their number and their colours stay as they grow.
- No change to how trees grow.

## Decision Context

- The owner sees the pictures before and after on the page `needle-noise`.
- A shoot under a pixel is lit by the mean over the breadth the eye sees of it, in closed form. The Studio, the forest and three.js ask one function, `round_mean`. The forest's own older rule took one point of the round and is replaced.
- Averaging the needles' own light was tried and left out: 16.3 to 15.7 at best, and worse with the light that passes through them.
- The widening of a shoot to about a pixel (#225) stays (host, 27 Dec 2026). It is what keeps the crown too dark at half the distance.
- It comes before the exported pictures of the 200 species, because every conifer among them would carry the noise.

## Open Questions

None.
