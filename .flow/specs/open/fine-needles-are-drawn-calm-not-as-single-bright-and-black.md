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

Unknown: when it came in, and why it grew since 25 Dec.

## Acceptance Criteria

- **R1:** The cause of the black pixels and the first release or commit that shows them are named from runs, not from reading.
- **R2:** At a pixel ratio of 1 the dawn redwood's crown, seen whole and at half that distance, is close to the same view drawn at 4 x 4 the pixels and averaged: brightness step between neighbouring pixels at most 1.25 times the reference's, share of very dark pixels within one point of it, mean colour within 2 %.
- **R3:** The same holds for a Norway spruce, a Scots pine and one broadleaf, and none of them loses cover, form or colour.
- **R4:** It holds while the camera turns: no shimmer that the reference does not have, no smear, no ghost.
- **R5:** It holds in the Studio, in our forest and in three.js, or the spec names which of them does not have the fault.
- **R6:** The cost of a frame is measured on the card before and after. A frame gets at most 10 % dearer.
- **R7:** A test in the drawing suite is red on today's master and green after the fix, in under 20 s.

## Boundaries

- No stand-ins, no cards, no blur over the finished picture.
- Needles, their number and their colours stay as they grow.
- No change to how trees grow.

## Decision Context

- The owner sees the pictures before and after on the page `needle-noise`.
- It comes before the exported pictures of the 200 species, because every conifer among them would carry the noise.

## Open Questions

None.
