---
id: a-coarse-leaf-hides-as-much-sky-from-every-side
title: A coarse leaf hides as much sky from every side
---

## Goal

A leaf or shoot drawn coarser from afar hides as much sky as the fine one, from whichever side it is seen, so that a crown does not thin out where its level changes.

## What is known, and how

Found on 30 Dec 2026 while measuring how much of its leaf a shoot covers (`a-shoot-s-leaf-counts-for-what-it-covers`), on 32 trees: the presets, the Studio's starts and some species starts not shipped yet.

- One coarse level of the umbrella thorn acacia's leaf, 15,908 triangles, hides 17 % less sky than the finest level from most sides.
- The next worst is the London plane with 7 %. No other tree is off by more than 8 % at any level above 100 triangles.
- The levels are matched from six fixed views only (`VIEWS` in `pipeline/foliage/steps/sky.rs`). From those six the acacia's two levels agree to the last digit, so the matching cannot see the fault.

Unknown: whether it can be seen in a crown, at which distance that level is drawn, and whether levels under 100 triangles are worse. The figures were taken before the start's latest changes were compared with them, so they are measured again first.

## Acceptance Criteria

- **R1** First the figures again on today's trees, and the acacia and the plane drawn on both sides of the distance where the level changes. If no thinning can be seen, the spec is closed with that finding.
- **R2** Every level above 100 triangles hides within 5 % of what the finest hides, as the mean over sides the matching did not use, on every preset and start. `[inferred: the 5 %]`
- **R3** No level gains triangles, and building a tree's levels takes no longer than before by more than a tenth. `[inferred: the tenth]`
- **R4** Trees whose levels already agree look the same; a sheet shows those that change.

## Boundaries

- The leaf a tree counts and the number of shoots it bears do not change: the cover is measured on the leaf the grower counts, never on these levels.
- No new parameter and no species branch.
- Parked by the host on 30 Dec 2026; not part of the change that found it.
