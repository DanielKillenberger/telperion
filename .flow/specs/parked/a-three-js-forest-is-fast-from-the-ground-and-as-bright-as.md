---
id: a-three-js-forest-is-fast-from-the-ground-and-as-bright-as
title: A three.js forest is fast from the ground and as bright as its trees
---

## Goal

Whoever walks through a `ThreeForest` gets the speed the high camera already has, and no tree changes its brightness as it changes its step. This is what `a-three-js-forest-of-whole-trees-runs-at-game-speed` (#354, #371) left open.

Parked on 25 Dec 2026: speed from the ground goes into our own renderer (`our-renderer-draws-unique-trees-inside-a-three-js-game`), and 1.0 does not wait for this.

## Background

Measured 25 Dec 2026 for the 0.6.0 release, timed until the card is done: 4,450 spruces of 3 to 60 years from 11 models, WebGL, 2560x1440, antialiasing, one 4096 shadow map, RTX 3080, `{ finest: 0.07 }`. From 90 m up 17 ms, from 60 m up 19 to 20 ms, from the ground 53 to 55 ms with 205 million triangles: 102 the near trees' own wood, 51 their own leaves, 37 steps, 15 shadows. The figures of 24 Dec (20.4 to 23.5 ms from the ground) are from a lighter scene and do not stand for this one.

- `a-three-js-forest-holds-less-and-draws-less-close-by` takes the wood and the memory, in 0.6.0.
- `a-distant-spruce-in-three-js-is-as-bright-as-the-tree-itself` takes the light, in 0.6.0.
- Trees hidden behind others are drawn.
- Trees beyond the sun's shadow map look paler, and the edge shows as an arc from the high camera (`forest.jpg` in the evidence of #371).

## Acceptance Criteria

- **R1** First a table from the ground view: how the time splits into choosing, shadows, near trees and far trees, and how much of what is drawn is hidden. The host answers before anything is built.
- **R2** From the ground and from the high camera the test scene of the Background runs at 60 pictures a second, 99 % of pictures under 16.7 ms, in WebGL and WebGPU, the card used by nothing else. If R1 shows this cannot be reached without a visible loss, the host gets the number and takes it to the owner.
- **R3** The edge of the shadow map does not show from the high camera.
- **R4** A slow walk-in clip on a spruce and an oak shows no change a person notices. The host looks at it.
- **R5** The landing page shows a forest in a few lines of code.

## Boundaries

- No stand-ins, no pictures of trees, no limit loosened for all trees.
- Wind and seasons in a forest, a game's own material in `ThreeForest` and scaling a tree unevenly are not part of this.

## Decision Context

- 24 Dec 2026, host: #371 was merged with these points open, because the first game that uses the package looks from a high camera.
- 25 Dec 2026, owner: "shouldn't we just go to the technique we planned to do for 1.0 instead of trying to optimize threejs way of rendering", then "ok" to finishing the wood and the memory for 0.6.0 and stopping there.
