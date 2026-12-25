---
id: a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is
title: A distant spruce in the forest is as full as the tree it is
---

## Goal

A spruce 50 to 100 m away in our forest reads as the soft, closed tree it is up close, not as bare tips and streaks with sky through the crown. The same holds for every other species.

## What was measured, 25 Dec 2026

The accepted Norway spruce, 30 years, forest renderer, 1920 x 1080, normal lens. Estimates of the covered area from pictures, against every shoot at its finest step:

| | Master 974b2bd9f | Leaf stack 75197cb0e | Leaf stack, every shoot kept at the same coarsest step |
|---|--:|--:|--:|
| 50 m, sun behind / ahead | 1.00 / 1.03 | 0.95 / 0.98 | 0.99 / 1.01 |
| 100 m, sun behind / ahead | 0.81 / 0.82 | 0.77 / 0.77 | 0.97 / 0.99 |

- At 100 m the forest draws 3,648 pieces for 37,071 shoots. The gap comes from the shoots it leaves out and how it widens the ones it keeps, not from the shoots' steps.
- At 50 m the area is right but the look is not: shoots read as single strokes. 11,122 pieces are drawn, all at step 1.
- At 25 m only four trees at a time get full treatment; those behind are visibly coarser and brighter green.
- Pictures: `/var/tmp/finish-prs/look-distance/` with `index.json`; the still program is in `/var/tmp/finish-prs/shot-new` (throwaway).
- three.js already uses another rule for far crowns: groups of shoots by the size of their box, with a width solved so that the crown covers what the full one covers (#354). It measured 100 to 103 % from 85 to 416 m.

## Acceptance Criteria

- **R1** The cause is shown first, at 50 and at 100 m: what is left out, where, and why the kept pieces read as strokes. Whether the core's rule from #354 can serve this renderer too is answered from a trial, before a second rule is written.
- **R2** Spruce, Scots pine, silver birch, European beech and Oregon white oak at 25, 50, 100 and 200 m cover 0.95 to 1.05 of full detail, sun behind and ahead, measured by a kept test that fails on the base.
- **R3** Large pictures of the same views beside full detail, looked at by the builder and by the host: no bare tips, no streaks, no sky where the full tree has none.
- **R4** The 1,024-tree flight is no slower than its base by more than 5 %, and its card memory grows by no more than 10 %. If looks and cost cannot both be met, the host gets the measured choices.
- **R5** Walking from 200 m to 15 m shows no jump.
- **R6** Brightness against full detail is reported at every distance. Curing it is not part of this unless it falls out.

## Boundaries

- No stand-ins or pictures of trees, no species branch, no artificial limit.
- Built on the leaf stack and merged after it.

## Decision Context

- Host, 25 Dec 2026: the fault is on master too, so the leaf stack need not wait for it. It matters for our own renderer inside three.js, the landscape page and the film.
- Host, 25 Dec 2026: the widths a step gives its twigs and leaves are solved so that both the cover and the share of wood in front are the tree's. The boundary below is lifted for exactly that: no more triangles, no new parameter, no species branch.
- Host, 25 Dec 2026: the oak may stand at up to 112 % with the sun at its 0.57 m and 1.13 m steps, as a known limit in the README; the exception goes where it is no longer needed.
- Host, 25 Dec 2026: a step that ends between 10 and 12 % off is reported, not chased. That solve ships only within a quarter more step-making time; else the two cures of the normals ship, with no step of the accepted spruce more than 15 % off.
- Host, 25 Dec 2026: this branch lands through the 0.6.0 pull request (#381), where the full gate runs once; here the narrow checks, the guards and the review.

## Open Questions

None.
