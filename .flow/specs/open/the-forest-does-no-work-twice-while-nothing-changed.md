---
id: the-forest-does-no-work-twice-while-nothing-changed
title: The forest does no work twice while nothing changed
after: [a-leaf-corner-is-cheap-to-draw-and-the-forest-s-cost-is]
---

## Goal

While the camera turns, our forest repeats work whose result has not changed. Measured in the prototype (1,000 trees, high view, 2560x1440, RTX 3080): the shadow maps cost 8.3 ms with near trees swaying and 2.9 without; wood is tessellated again at every camera move, 5.3 ms turning and 0 standing; wind is worked out for all trees, 3.1 ms and 0 when calm. These are upper bounds from leaving the work out, not cures.

## Acceptance Criteria

- **R1:** The far shadow map is drawn again only when something in it moved visibly or the sun or its area changed. A far tree's shadow never freezes noticeably: the rule is written down and shown in a clip.
- **R2:** Wood is tessellated again only where its detail changes, not at every camera move.
- **R3:** Wind is worked out only for trees whose sway can be seen at their size on screen, with no visible start or stop as the camera comes nearer.
- **R4:** The near shadow map's leaves, 10 to 11 ms in the ground view, get the detail their shadow can show. Shadows at rest are compared enlarged, before and after.
- **R5:** Card time for high and ground view, camera turning, before and after each step, and the sum. The builder reports it; there is no fixed bar here, because the savings may overlap.
- **R6:** Pictures and a slow camera walk show no popping, review and gate are green, and the landscape page passes its live check.

## Boundaries

- No change to leaf shading or to the picture's detail limits.
- No stand-ins.

## Decision Context

- Written by the host on 25 Dec 2026 from the prototype's measurements (`RESULT.md` on branch `prototype/native-trees-in-three`).
