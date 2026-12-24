---
id: a-three-js-forest-is-fast-from-the-ground-and-as-bright-as
title: A three.js forest is fast from the ground and as bright as its trees
---

## Goal

Whoever walks through a `ThreeForest` gets the speed the high camera already has, and no tree changes its brightness as it changes its step. This is what `a-three-js-forest-of-whole-trees-runs-at-game-speed` (#354, #371) left open.

## Background, measured 24 Dec 2026 by the builder of #371

About 4,000 spruces at 2560 x 1440 with shadows, RTX 3080, other work running on the desk:

- High camera: 13.2 to 14.7 ms in the median, 14.8 to 21.4 ms for 99 % of pictures. From the ground: 20.4 to 23.5 ms and 22.6 to 55.3 ms.
- Choosing the detail takes 1.4 to 2.4 ms; the bar was 2.
- Against the sun the spruce's steps are up to 14 % and the pine's up to 16 % too dark; the oak is 12 % too bright from 280 m on. The bar is 10 %. The builder's likely cause, not proven: in the sharp tree they are compared with, a needle's normal is read outside the needle.
- Trees hidden behind others are drawn.
- Trees beyond the sun's shadow map look paler, and the edge shows as an arc from the high camera (`forest.jpg` in the evidence).

## Acceptance Criteria

- **R1** First a table from the ground view: how the time splits into choosing, shadows, near trees and far trees. The host answers before anything is built.
- **R2** From the ground the test scene runs at 60 pictures a second in the median and 99 % of pictures under 20 ms, in WebGL and WebGPU, the card used by nothing else. If R1 shows this cannot be reached without a visible loss, the host gets the number and decides.
- **R3** After the needle light is on master, the light of spruce, pine, oak and birch is read again at every step. All are within 10 %, with the sun and against it.
- **R4** The edge of the shadow map does not show from the high camera.
- **R5** A slow walk-in clip on a spruce and an oak shows no change a person notices. The host looks at it.
- **R6** The same scene is measured once on the M3 Max.
- **R7** The landing page shows a forest in a few lines of code.

## Boundaries

- No stand-ins, no pictures of trees, no limit loosened for all trees.
- Wind and seasons in a forest, a game's own material in `ThreeForest` and scaling a tree unevenly are not part of this.

## Decision Context

- 24 Dec 2026, host: #371 was merged with these points open, because the first game that uses the package looks from a high camera, where it holds, and because the light can only be read properly after the needle light.
- The bar of 99 % under 16.7 ms becomes 20 ms here (host): the 60 pictures a second are held by the median, and the old figure was never reached even from the high camera.
- Whether 1.0 waits for this has not been decided by the owner.
