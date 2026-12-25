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

- No new features and no change of the detail steps themselves, but for the widths named in the Decision Context.

## Decision Context

- Host, 25 Dec 2026: the widths a step gives its twigs and leaves are solved so that both the cover and the share of wood in front are the tree's. The boundary above is lifted for exactly that: no more triangles, no new parameter, no species branch.
- Host, 25 Dec 2026: the oak may stand at up to 112 % with the sun at its 0.57 m and 1.13 m steps, as a known limit in the README; the exception goes where it is no longer needed.
- Host, 25 Dec 2026: a step that ends between 10 and 12 % off is reported, not chased. That solve ships only within a quarter more step-making time; else the two cures of the normals ship, with no step of the accepted spruce more than 15 % off.
- Host, 25 Dec 2026, on what else darkened a step: "If it is another cause, cure that too". Hence the lean of a blade's normal, the self-shade of a group, and the flat sides of the few twigs a step draws round: their smooth normals made that wood 21 % too dark with the sun and three times too bright against it. Flat sides need a vertex for each corner of each side, twelve a twig instead of six, with the same six triangles, and only below 512 twigs a step or on the leader. On the head with all of these: "Accepted: way 1 ships as it stands at 324830b64, and no further cure is built for 0.6.0." The pine, the young spruce at 0.28 m and the oak at 1.13 m are named limits.
- Host, 25 Dec 2026: the bare tree of the browser test is one built in midwinter. The old test struck the leaves out of a summer tree's steps, "a tree no game can ask for".
- Host, 25 Dec 2026: this branch lands through the 0.6.0 pull request (#381), where the full gate runs once; here the narrow checks, the guards and the review.

## Open Questions

None.
