---
id: a-distant-spruce-in-three-js-is-as-bright-as-the-tree-itself
title: A distant spruce in three.js is as bright as the tree itself
after: [a-grown-tree-s-leaves-sit-the-way-its-species-says]
---

## Goal

Seen from a strategy game's high camera, the detail steps of `telperion/three` and `telperion/forest` are as bright as the tree they stand for. Part of 0.6.0. It takes R3 and R4 out of `a-three-js-forest-is-fast-from-the-ground-and-as-bright-as`, which keeps the speed from the ground.

## Background

Measured by the builder of #371 on 24 Dec 2026: against the sun the spruce's steps are up to 14 % and the pine's up to 16 % too dark; the oak is 12 % too bright from 280 m on. The likely cause, not proven: a needle's normal is read outside the needle in the sharp tree they are compared with. #376 cured that in our own renderer and says that three.js "must read the normal inside the leaf too, and not round blades again". Trees beyond the sun's shadow map look paler, and the edge shows as an arc from the high camera.

## Acceptance Criteria

- **R1** The cause is shown by a run before a fix.
- **R2** Spruce, pine, oak and birch are within 10 % of the full tree at every step, with the sun and against it, in WebGL and WebGPU, held by a test.
- **R3** The arc at the edge of the shadow map does not show from the high camera, or, if that needs more than a small change, the README says how a game sets its shadow map so that it does not, and that is tried.
- **R4** No slower than before, and the size ceilings hold.
- **R5** Large pictures before, after and at full detail from the high camera, looked at by the host.

## Boundaries

- No new features and no change of the detail steps themselves.

## Open Questions

None.
