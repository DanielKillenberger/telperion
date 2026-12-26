---
id: a-tree-s-shadow-is-cast-by-a-coarser-tree
title: "A tree's shadow is cast by a coarser tree"
after: [a-tree-far-away-costs-a-few-hundred-triangles]
---

## Goal

A game that instances our trees itself casts their shadows for about what its own trees cost, from the same grown tree, so shadow and branches agree. The first means is to leave out of the sun's pass every tree whose shadow cannot fall in view; a coarser caster comes second, where nobody can see the difference.

## What is known

- A game tried 0.6.0 with `buildThreeSteps`, RTX 4090, and reported three times on 26 Dec 2026. Its figures, not repeated here.
- First report: sun shadow with our spruces everywhere against its own trees 1.793 and 0.739 ms at 60 m, 0.888 and 0.695 ms at 150 m.
- Second report, which changed this spec: the game had been drawing whole tiles of trees into the sun's map. It then kept the full trees and skipped each one whose bounds, swept along the sunlight down to the bottom of the map, miss the camera's view. At 60 m that took the sun's pass from 21.88 to 3.75 million triangles. At 150 m 0.740 became 0.422 ms, in a wood 0.793 became 0.613 ms. The slowest twentieth of its colour frames got worse, and panning, mirrors and shadow maps kept from an earlier frame were not checked.
- The sun's pass at 60 m, second and third report together: every tree with its full mesh 1.59 ms, every tree with its coarsest step 0.64 ms, full meshes with the swept test 0.49 ms, its old trees 0.455 ms. The swept test matched all 19 picture checks, twice.
- The coarse casters were our own coarsest step of each spruce, 1,640 to 2,388 triangles, at the same places and proportions. They changed more than 113,000 pixels by over 10 levels in the close view. Part of that is not ours: the game's snow was on the full meshes and not on the coarse ones. The steps between were not tried, nor both means together.
- `ThreeForest` leaves out trees its light's shadow map cannot hold and, without `shadowLayer`, those more than `shadowReach` (15 m) outside the view. With `shadowLayer` it casts from groups four times as wide (`shade` in `packages/three/forest.ts`) for every tree the light's map holds, in view or not. The README's text for own instancing says nothing of either.

## Acceptance Criteria

- **R1** First a measurement, before any new interface: 3,788 spruces of six models on this desk, sun maps of 4096x4096 and 8192x4608, views from 60, 150 and 1,070 m, low and high sun. Cost of the sun's pass and its triangles with every tree, with the swept test alone, with coarser casters alone (two, four and eight times as wide, and the new coarsest steps), and with both.
- **R2 The swept test.** A tree casts when its bounds, swept along the light to the lowest ground a shadow may fall on, meet the view. Pictures with and without the test are identical, pixel for pixel, from at least 20 cameras, two sun heights and on sloping ground, and while the camera turns fast. The low ground is a number the game gives.
- **R3 A coarser caster** is used only where it cannot be seen: against the shadow of the drawn step, no more than 0.1 % of the picture's pixels differ by more than 10 levels of 255. By how many texels of the sun's map a group may span follows from that. If near the camera nothing coarser passes, the drawn step casts there. If both together save less than a tenth over the swept test alone in every view, the coarser caster is left out and the reason recorded.
- **R4** The sun's pass then costs at most 45 % of what it costs with every tree at 60 m, on this desk.
- **R5** `buildThreeSteps` users get this in a few lines: the README's own-instancing example keeps one list for the view and one for the sun. The builder proposes the smallest interface that does it, a function if one is needed at all, and asks the host before adding one. The text says that a second view, such as a mirror, and a shadow map kept from an earlier frame each need their own list, and that what a game adds to the drawn mesh, such as snow, belongs on the caster too.
- **R6** `ThreeForest` uses the swept test too where that lowers its cost in the four views of its README table; no picture changes. Otherwise it stays as it is and the reason is recorded.

## Boundaries

- No generic crown shape: a caster is always a step of the same tree.
- No shadow technique of our own. The game keeps its lights and shadow maps.
- Our own renderer's shadows are not part of this.

## Decision Context

- Owner, 26 Dec 2026: before the other 1.0 work. It waits for the coarser steps because they are the best casters from far away.
- 26 Dec 2026, host: rewritten after the game's second report. Before, the spec asked for coarser casters alone. The game showed that most of the cost was trees whose shadow nobody sees.
- 26 Dec 2026, host: the third report settled which coarse casters were tried, and the limit in R3 for leaving them out was added.

## Open Questions

- None.
