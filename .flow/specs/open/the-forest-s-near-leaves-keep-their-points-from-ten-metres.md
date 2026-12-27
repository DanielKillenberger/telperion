---
id: the-forest-s-near-leaves-keep-their-points-from-ten-metres
title: The forest's near leaves keep their points from ten metres
after: [a-leaf-keeps-its-points-from-ten-metres]
---

## Goal

A maple or oak near the camera in the forest shows the leaf shape the Studio shows since `a-leaf-keeps-its-points-from-ten-metres`: points and lobes, not ovals, on leaves 10 to 25 pixels wide.

## What is known

- Read in the code on 27 Dec 2026 (087aa58b9), not measured: the forest has a leaf shader of its own, `forest_foliage.wgsl`. It asks the outline once a pixel and deals the share to the pixel's four samples by chance (`leaf_samples(alpha, blade.key)`). That is the rule that smeared the Studio's lobes.
- In the Studio the repair asks at each of the four samples, on the leaf's edge alone. By itself that cost 10 to 14 % of a frame. The colour pass paid for it: it draws only where the leaf's own depth stands, at the samples the leaf took itself. How much that pays is measured again before the Studio's change merges.
- One trial in the forest, for another question: with the outline asked 64 times a pixel, a maple at 120 m covers about 10 points more of what its full tree does, at nearly every detail factor. So the reading changes how dense a far crown is, not only its points. The Studio's rule leaves leaves of three pixels or fewer alone; the groups that stand for leaves out there are 2 to 6 pixels wide.
- Unknown: whether the forest draws its leaves twice, once for depth, so that the same saving is there; the cost on any card; how it looks. #417 rewrites this shader for speed, so all of it is to be read again after that.

## Acceptance Criteria

- **R1:** A test draws single maple and oak leaves 10 to 25 pixels wide through the forest's shader and compares them with the same leaves drawn eight times as sharp. It fails before and passes after.
- **R2:** The outline is asked by the same rule as in the Studio, from one piece of code.
- **R3:** At most 3 % more card time on the RTX 3080, in the forest flight and in a view with maples and oaks at 3 to 15 m.
- **R4:** The cover tests of `far_cover.rs` pass with their bars as they are.
- **R5:** The shader stays under its size ceiling, and Chrome accepts it on the landscape page, checked live.
- **R6:** The owner sees a maple and an oak in the forest at 3, 10 and 25 m, before and after, before the merge.

## Boundaries

- One rule for every leaf cut from its mesh. No species branch, no new parameter.
- Not started before #417 is on master.

## Decision Context

- 27 Dec 2026, host: not on the Studio's branch, because the forest's shader was just rewritten for speed.

## Open Questions

None.
