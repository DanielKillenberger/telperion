---
id: a-crown-at-rest-is-as-calm-as-one-drawn-at-sixteen-times
title: A crown at rest is as calm as one drawn at sixteen times the pixels
after: [fine-needles-are-drawn-calm-not-as-single-bright-and-black]
---

## Goal

A crown of fine needles still looks grainy at a pixel ratio of 1, although its black pixels are gone. When the camera rests, the picture settles to what the same view shows at 4 x 4 the pixels, averaged.

Measured on 27 December 2026 at 1000 x 1100, the step in brightness between neighbouring pixels in the crown's middle:

| Tree, view | Now | Reference | Bar, 1.25 times |
|---|---|---|---|
| Dawn redwood, whole | 16.3 | 8.9 | 11.2 |
| Dawn redwood, half the distance | 18.8 | 11.7 | 14.6 |
| Norway spruce, whole | 17.4 | 12.5 | 15.7 |
| Scots pine, whole | 11.1 | 7.3 | 9.1 |

Shading cannot close this: with every needle one flat colour the dawn redwood reads 13.7. A pixel needs more than the four samples WebGPU gives.

## Acceptance Criteria

- **R1:** With the camera at rest, the step is at most 1.25 times the reference's for each tree and view above, and the mean colour is the same as without gathering, within 1 %.
- **R2:** The picture settles within half a second at 60 frames a second, without a visible jump, and then the page draws nothing more until something asks it to.
- **R3:** The first frame after the camera, the wind, the light or the tree changes shows no trace of the picture before it.
- **R4:** A frame while gathering costs at most 10 % more than one without, measured on the card, and the memory it adds is stated.
- **R5:** A test in the drawing suite is red before and green after, in under 20 s.

## Boundaries

- The camera at rest only. Bringing earlier frames along while it turns is not part of this: it risks smear and ghosts.
- No blur over the finished picture.
- The needles, their number and their colours stay.

## Decision Context

- Proposed way, not tried: shift the projection by a part of a pixel each frame and average the frames after the tone curve, about 16 of them. What is drawn is chosen with the camera unshifted, so nothing is selected or surfaced again.
- With wind on, every frame differs, so nothing gathers.

## Open Questions

None.
