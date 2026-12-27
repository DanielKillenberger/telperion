---
id: a-forest-seen-from-the-ground-draws-in-16-7-ms
title: A forest seen from the ground draws in 16.7 ms
---

## Goal

The forest of 1,000 unique trees draws in 16.7 ms at 2560x1440 on an RTX 3080 when the visitor stands in it, at the High setting. From above it does since #417 (16.6 to 16.7 ms); from the ground it takes 27.0 to 28.7 ms (`.flow/evidence/lighting-the-forest-s-leaves-takes-half-the-card-s-time/RESULT.md`).

The owner set the bars for 1,000 unique trees at 1440p: 16.7 ms, at most 1.5 GB in the browser and 1.5 GB on the card.

## What is known

- Of 26.0 ms before review, the lit pass took 20.1, the shadow 2.3, the ground's surface and wood 2.0, choosing and recording leaves 1.5.
- Leaf geometry comes first in the lit pass. The spruce shoots of 552 triangles are 18.0 of 37.6 million leaf triangles; shapes of 64 and 70 triangles are another 11.6 million.
- A finer conifer step gained nothing on the ground.

## Acceptance Criteria

- **R1:** Three measurements come first, each in alternating pairs on a quiet card: how large the triangles of the 552-triangle shoots are on the screen by distance; the lit pass with those shoots at 144 triangles, as an upper bound; and the lit pass with near shoots in one flat colour, which says how much is still spent on shading what is hidden. The result says which of them can carry the picture to 16.7 ms, or that none can alone.
- **R2:** The ground view of the timed walk draws in 16.7 ms at the median and at most 20 ms for 95 of 100 pictures, on a calm card.
- **R3:** The view from above gets no slower than 0.3 ms.
- **R4:** At the supported views and in motion nobody sees a difference: pictures before and after at 5, 15, 40 and 100 m, still and walking, looked at one by one. A change of shape that is seen goes to the owner first.
- **R5:** Memory on the card grows by at most 20 MB.

## Boundaries

- No stand-ins, cards or pictures for distant trees (owner): every distant tree comes from the growth law.
- No fixed cap on how many leaves are drawn.
- The WebGL path of three.js is not part of this.
- A coarser shadow has its own spec, `a-tree-s-shadow-is-cast-by-a-coarser-tree`; its saving may be counted here once it is merged.
- Distant twigs have their own spec, `a-distant-tree-keeps-its-twigs-as-bark-not-as-leaf`; it adds 4 to 6 % triangles and merges first or is measured with this one.

## Decision Context

- Host, 27 Dec 2026: written after #417 merged, from what its RESULT.md names as the next measurements. The bars are the owner's.

## Open Questions

- Whether the detail factor's rule for shoots, which was set by eye, is finer than a pixel needs near the viewer. R1 answers it.
