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
- **When a far tree's shadow stands still (R1).** The far shadow map is drawn again when the sun, the area it covers, a tree standing in it or a tree's year changed, while a tree falls, and while a gust passes. In steady wind it stands: past the near map (a square of 108 m centred 24 m ahead of the eye) shadows do not sway. A body pushing twigs aside moves their shadow in the near map alone. Both were already so on master; what master also did was draw the map again whenever a near tree's crown grew finer. Now every tree casts into it with the crown it has at the map's own texel, whatever the camera shows of it. Over the outer 12 % of the near map's width its swaying shadows blend into the standing ones. (Host, 25 Dec 2026: no slower motion for the far map.)
- **When wood is tessellated again (R2).** In a forest of 128 trees or more, trees 8 m or further from the eye stand: their wood lies in eight groups, mixed so that each holds trees from every side. Each group is made for a view 0.12 rad wider than the picture and stands while the eye's turn, plus its move divided by the distance of the group's nearest tree (at least 8 m), stays under that. One group a picture, the one furthest behind, is made again before it must. A group past its margin is made again in that same picture, so no wood is missing at the edge at any speed. Nearer trees, carved trees and trees in a crossfade are made every picture as before, and so is everything in a smaller forest, in a still, under a forced tier and with the detail frozen. Kept because from above at 60 degrees a second it takes 3 ms off the pictures full of trees (tessellation's 95th percentile 5.2 to 2.2 ms) and the dearest whole picture costs less than master's (host's bar, 25 Dec 2026). It costs about 0.1 GB in either view and 0.35 GB when one session sees both.
- **Wind (R3): nothing built.** The wind's compute pass costs 0.3 ms, in Chrome too. The 3.1 ms measured in the prototype were the leaves bending in the vertex shader. A tree's own sway stays visible down to about 11 pixels of height, so whole trees cannot be left out, and fading only the leaves' flutter where it is under a pixel gained less than 0.5 ms. (Host's floor: no machinery under about 0.5 ms.)
- **Near shadow leaves (R4): trees whose shadow cannot fall in view are left out, and nothing coarser.** A tree's box, swept down the sun to the lowest ground, is tested against what the eye and the creek's mirror see. Counts already follow the map's texel. A step 1.5 times coarser saves 0.7 to 0.9 ms more, but it visibly reshapes the light patches on the ground near the viewer.

## Result

Built R1, R2 and R4's cull; nothing for R3. Figures, pictures and what is open: `.flow/evidence/the-forest-does-no-work-twice-while-nothing-changed/RESULT.md`.
