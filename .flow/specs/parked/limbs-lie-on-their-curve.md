---
id: limbs-lie-on-their-curve
title: Limbs lie on their curve
after: [plants-near-the-eye-are-drawn-from-curves]
---

A draft (host, 30 Dec 2026): not to be built before the host says so.

## Goal

A limb near the eye is drawn as straight pieces between the points the tree was grown with, and near a camera they show as corners. The points of blades and fronds already lie on a curve through their knots, as many as the picture needs. A limb's rings should lie on such a curve too.

## Acceptance Criteria

- **R1:** In a picture at 2560x1440 the drawn middle of a limb lies within half a pixel of the curve through its grown points, at 3 m, 8 m and 25 m.
- **R2:** As the eye comes nearer no ring jumps, tested as the trunks' corners are.
- **R3:** What stands on a limb stays on it: leaves, twigs, scars, cuts and the limbs it bears, at every distance, looked at from 1 m.
- **R4:** Frame time, triangles and the card's memory in the creek walk are no worse than before on the same MacBook, or the price is put to the host.

## Boundaries

- The grown tree does not change: its points stay where they are. No tree's shape changes but between two of its points.
- One rule and one code with the blades', no second one for wood.

## Decision Context

How far the straight piece lies off a curve through its neighbours, in pixels at 1440 lines and 38 degrees, for limbs of 1 to 15 cm radius (at 25 m, 2 to 15 cm, in the points that far trees use), counted on 30 Dec 2026:

| | Half the pieces under | A tenth over | A hundredth over | Worst | Length over half a pixel |
|---|---|---|---|---|---|
| Oak, 60 years, 3 m | 0.51 | 3.5 | 8.2 | 18 | 85 % |
| Oak, 8 m | 0.19 | 1.3 | 3.1 | 6.7 | 46 % |
| Oak, 25 m | 0.03 | 0.3 | 0.9 | 1.9 | 7 % |
| Birch, 40 years, 3 m | 0.10 | 4.9 | 10.9 | 22 | 90 % |
| Birch, 8 m | 0.04 | 1.8 | 4.1 | 8.4 | 73 % |
| Birch, 25 m | 0.00 | 0.5 | 1.2 | 2.7 | 34 % |
| Beech, 60 years, 3 m | 0.34 | 5.7 | 11.9 | 20 | 95 % |
| Beech, 8 m | 0.13 | 2.1 | 4.5 | 7.4 | 82 % |
| Beech, 25 m | 0.01 | 0.6 | 1.2 | 2.4 | 36 % |

Worth it within about 8 m, where a tenth of the pieces lie over a pixel off (host).

A real kink, at a fork or an old cut, counts here as if it were meant to be round, so the worst are too high by an unknown amount.

The forest's shader already places rings between two points for the trunks' corners, but on the straight line between them, so more of them make a limb no rounder.

## Open Questions

- Which kinks are real and must stay? A curve through every point rounds a zigzag twig that a species is known by.
- Do leaves and side limbs ride on the curve, or does the curve leave the places where something is attached alone? Not looked into.
- Do the still picture, the near mesh and the engines' own meshes follow, or the forest alone? Not looked into.
