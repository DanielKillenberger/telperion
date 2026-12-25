---
id: a-tree-s-shadow-is-cast-by-a-coarser-tree
title: "A tree's shadow is cast by a coarser tree"
after: [a-tree-far-away-costs-a-few-hundred-triangles]
---

## Goal

A game that instances our trees itself casts their shadows for about what its own trees cost, from the same grown tree, so shadow and branches agree.

## What is known

- A game tried 0.6.0 with `buildThreeSteps`, sun map 8192x4608, RTX 4090. Sun shadow with our spruces everywhere against its own trees: 1.793 and 0.739 ms at 60 m, 0.888 and 0.695 ms at 150 m, 0.901 and 0.751 ms in a dense stand, 0.799 and 0.359 ms for the whole map. With its old trees as casters the cost came back down, but the shadows no longer matched the branches. Its figures, not repeated here. It says shadow times moved between runs.
- `ThreeForest` already casts from groups four times as wide when `shadowLayer` is set (`shade` in `packages/three/forest.ts`). The README's text for own instancing says nothing of it, so a game most likely casts from the mesh it draws. Whether this game did is not known.

## Acceptance Criteria

- **R1** First a measurement, before any new interface: 3,788 spruces of six models on this desk, sun maps of 4096x4096 and 8192x4608, views from 60, 150 and 1,070 m. Cost of the sun's pass casting from the drawn step, from the steps two, four and eight times as coarse, and from the new coarsest ones. With each, the picture beside the one cast from the drawn step.
- **R2** The caster is chosen by what the sun's map can show: a group may span so many of its texels, and never fewer metres than the drawn step's. The number comes from R1 and the pictures, and the host sees them before it is fixed.
- **R3** At that number the sun's pass costs at most 45 % of what casting from the drawn step costs at 60 m, and the shadow on the ground keeps its outline within 5 % and its area within 5 %. Crowns do not get darker or lighter by more than 5 % from shadowing themselves, and no light spots or stripes appear on them.
- **R4** `buildThreeSteps` makes this easy to use: the README's example draws the shadow from the coarser step in a few lines, with wind and snow as before. The builder proposes the smallest interface that does it, a function that names the step if one is needed at all, and asks the host before adding one.
- **R5** `ThreeForest` uses the same rule where that is no worse in cost or picture; otherwise it stays as it is and the reason is recorded.

## Boundaries

- No generic crown shape: the caster is a step of the same tree.
- No shadow technique of our own. The game keeps its lights and shadow maps.
- Our own renderer's shadows are not part of this.

## Decision Context

- Owner, 26 Dec 2026: before the other 1.0 work. It waits for the coarser steps because they are the best casters from far away.

## Open Questions

- None.
