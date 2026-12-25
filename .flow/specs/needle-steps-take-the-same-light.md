---
id: needle-steps-take-the-same-light
title: A shoot's cheaper steps take the light its needles take
---

## Goal

`element_steps` fails on master: the Scots pine's step just below its finest level is 0.090 too bright with the sun ahead, where 0.08 is allowed. It passed before #342. (With #357 below this change the same step reads 0.076 and passes; the cause is the same.) A shoot, leaf or flower must keep its colour when a cheaper step is drawn for it, on every tree and under every sun.

## Acceptance Criteria

- **R1:** `element_steps` passes with none of its limits raised.
- **R2:** #342's fix stays: `lobe_shade`, `petal_white` and `canopy_terms` pass unchanged.
- **R3:** The cause is named from runs, and the fix is made there: no species is named, no tree is treated apart, and no number is fitted.
- **R4:** The result says whether the same fix brings the pine's step of 128 triangles, left out of #350 at 0.119, under 0.08.
- **R5:** The result names what three.js and Unreal must regenerate or cook again.
- **R6:** Stills of a pine, a spruce and one broad-leaved tree, before and after, were looked at.
- **R7:** The result gives the light of a whole spruce at 25, 50 and 94 m against full needles, before and after.

## Boundaries

- Unreal's material keeps its own rounding until its worker takes it out and cooks again.
- The six-triangle shape of a distant shoot is lit as before. Its light gets a spec of its own.

## Decision Context

- **Whose ask:** the owner's chat, 24 Dec 2026.
- **The fault is older than #342.** That change took the same light from both levels. The error in light stayed as it was, and its share of the darker leaf passed the limit.
- **Two causes.** A needle thinner than a pixel had its normal read at the pixel's centre, outside the needle. And every broad blade was shaded as four fifths of a round needle turned to the eye, whatever the plant.
- **No fitted number** (host, 24 Dec 2026). A first version turned a blade farther the more needles it stands for, by a number fitted to ten steps of four plants. That made up for the first cause without naming it, and is gone.
- **The pine's step goes, rather than its limit** (host, 24 Dec 2026). With both causes mended, one step still missed the limit by 0.001. A limit written round one step is a loosened test. The next step its own rule makes was tried and misses it too, by 0.004, so the pine has one step fewer.
- **On top of #350,** which decides which steps there are.

## Open Questions

None.
