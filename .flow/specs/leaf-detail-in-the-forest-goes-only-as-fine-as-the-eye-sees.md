---
id: leaf-detail-in-the-forest-goes-only-as-fine-as-the-eye-sees
title: Leaf detail in the forest goes only as fine as the eye sees
after: [a-leaf-corner-is-cheap-to-draw-and-the-forest-s-cost-is, a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is]
---

## Goal

For the same trees, places and views our forest draws 4 to 7 times the triangles `telperion/forest` draws: 58 against 14.4 million from the high camera and 202 against 28.2 million from the ground (1,000 trees, 2560x1440). From above that is 18 million leaf triangles for 3.7 million pixels. In the prototype's trial, doubling the two leaf limits (groups 2.8 to 5.6 px, leaf shape 0.35 to 0.7 px) took the card from 39.8 to 20.9 ms from above and 113 to 39.5 on the ground, and was hard to tell apart in stills. At four times, spruces lost fill and showed strokes. The new grouping, which holds a crown's cover, is what should allow going further.

## Acceptance Criteria

- **R1:** With the new grouping merged, the limits are swept over the ten accepted species at 10, 25, 50, 100 and 200 m, sun behind and ahead: cover, brightness, triangles and card time for each setting, against full detail.
- **R2:** The coarsest setting is taken at which no species loses more than 3 % of cover or 5 % of brightness against today's setting, and where the enlarged pictures and a slow camera walk show no strokes, holes or popping. The host looks at every picture; the owner sees the chosen setting beside today's before it is merged.
- **R3:** The reason for the remaining factor to `telperion/forest` in triangles is stated from counts, high and ground, and what else would lower it.
- **R4:** Card time of the prototype's wood, high and ground, at 1080p and 1440p, before and after. The ceilings of the checked number go down to the new counts.
- **R5:** Review and gate are green, and the landscape page passes its live check.

## Boundaries

- One rule for all species: no species branch and no stand-ins.
- Near trees at the hero level keep their detail.

## Decision Context

- Written by the host on 25 Dec 2026 from the prototype's measurements and pictures (`detail-limits.jpg` on branch `prototype/native-trees-in-three`).
- 26 Dec 2026, host, on R2: one detail factor of the renderer, changeable while it runs; 1 is the picture of before, 2 the default. Crowns of few leaves are drawn less coarse by degree: from 20,000 leaves down to 2,000 the factor goes back to 1. This cured palm, witch hazel and frangipani, whose leaves are seen one by one. A near tree glides to factor 1 between the height at which it becomes near and twice that; so between the two it is coarser than before, which the host accepted against the boundary on near trees, because a glide tied to the detail's arrival alone popped (3.4 times the usual change between two pictures). From twice the height on it is as before.
- 26 Dec 2026, host, on R2: exceptions past its 3 % and 5 % are named with their figures in `RESULT.md`, the near spruce at 25 m against the sun first. The tests hold every far tree to the old bars at factor 1 and to its own measured ones at 2. A cherry with its last petals has a wider colour bar at 2.
- 26 Dec 2026, owner, on R2, having seen factor 2 beside the picture of before and the exceptions: "Yes, take the new default". Factor 2 is the default.
- Flowers and fruit follow the factor too, each kind counted by itself.

## Friction

- Waiting for the card alone, 20 to 40 minutes a time, while three to five builders measured. Nothing in this repository would have removed it.
