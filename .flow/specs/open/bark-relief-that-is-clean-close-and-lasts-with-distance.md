---
id: bark-relief-that-is-clean-close-and-lasts-with-distance
title: Bark relief that is clean close and lasts with distance
---

# Bark relief that is clean close and lasts with distance

## Goal

Deep bark looks right with the nose at the trunk and keeps its depth when stepping back. Owner, 22 Dec 2026, with Studio pictures: "on the bark there's artifacts when close and depth completely disappears when slightly further out", "something is really off with the texturing", "look at this noise".

## Findings (host, 22 Dec 2026, on master 5b27c9cec)

What the pictures show, on an oak:
1. Close: dotted black lines along the furrows, and black slits.
2. A few metres back: a smooth cylinder with a flat pattern of plates on its lit side. The furrows look painted.
3. From below, at a flare or fork: jagged spikes, smeared stripes along the furrow walls, and black patches.

Read in the code, not run:
- The relief in the geometry (#311) ends at a distance of ten times the trunk's radius, held between 2.35 and 9 m (`near_hi` in `material_math.wgsl`, `bark.wgsl`, `curve_walk.wgsl`, `curve_emit.wgsl`, `forest_curve.wgsl`, `forest_shadow.wgsl`, `forest_wood.wgsl`, `shadow.wgsl`). It starts to fade at 0.7 of that. A trunk of 30 cm radius loses it between 2.1 and 3 m, when it still fills the screen.
- The traced depth in the shader fades from 3.5 to 8 m, and is weakened where the surface is seen at a slant.
- Both limits are distances in metres. They do not ask how many pixels a furrow still covers.
- The cause of the dotted lines, the spikes and the stripes is unknown. Candidates: displaced triangles too coarse for the height they carry, geometry and traced depth both applied to the same furrow, shadows from a different shape than the one drawn, and coordinates stretched on steep walls.

## Acceptance Criteria

- **R1** Each of the three pictures is reproduced, with species, seed, age and camera stated, and each fault's cause is named from a run.
- **R2** Close, from 0.3 to 2 m: no dotted lines, no spikes, no smeared stripes, no holes, on the trunk, at the flare, at forks and from below.
- **R3** Stepping back from 0.5 to 20 m, the depth of the bark fades with its size on the screen, not at a fixed distance. In a strip of stills at 0.5, 1, 2, 3, 5, 8, 12 and 20 m no step loses the relief, and in a moving shot no change is visible.
- **R4** Shadow, silhouette and shading agree on one shape.
- **R5** Tests hold R2 and R3 on the oak and the Scots pine, and fail on the base. Smooth barks (beech, birch, cherry) stay as they are.
- **R6** Frame time is stated before and after, in the Studio and in the forest. A cost that would break the existing budgets goes to the host with the options.
- **R7** The Unreal plugin shares the maths and is checked for the same faults; what is found is reported.

## Boundaries

- No species branch. Deleting the faulty layer is allowed if one layer does the job better than two.
- Lowering the relief until the faults no longer show is not a fix.

## Decision Context

- Owner, 22 Dec 2026: "pls address all these issues in parallel".
- #311 was reported as visually checked. Its sheets did not cover these views.

## Open Questions

- None.
