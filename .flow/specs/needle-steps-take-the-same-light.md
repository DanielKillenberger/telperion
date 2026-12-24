---
id: needle-steps-take-the-same-light
title: A shoot's cheaper steps take the light its needles take
---

## Goal

`element_steps` fails on master: the Scots pine's step just below its finest level is 0.090 too bright with the sun ahead, where 0.08 is allowed. It passed before #342. A shoot, leaf or flower must keep its colour when a cheaper step is drawn for it, on every tree and under every sun.

## Acceptance Criteria

- **R1:** `element_steps` passes with none of its limits raised.
- **R2:** #342's fix stays: `lobe_shade`, `petal_white` and `canopy_terms` pass unchanged.
- **R3:** The cause is named from runs, and the fix is made there: no species is named and no tree is treated apart.
- **R4:** The result says whether the same fix brings the pine's step of 128 triangles, left out of #350 at 0.119, under 0.08.
- **R5:** The result names what three.js and Unreal must regenerate or cook again.
- **R6:** Stills of a pine, a spruce and one broad-leaved tree, before and after, were looked at.

## Boundaries

- #350 is not changed.
- Unreal's material keeps its own rounding until its worker takes it out and cooks again.
- `thinning` and `prefix_lod` fail on master for another reason.

## Decision Context

- **Whose ask:** the owner's chat, 24 Dec 2026.
- **The fault is older than #342.** That change took the same light from both levels. The error in light stayed as it was, and its share of the darker leaf passed the limit.
- **One roundness for all.** Every blade was shaded as four fifths of a round needle turned to the eye. That lies between a spruce's needle, which is round, and a pine's, which is an open trough. It was right for neither.
- **Each plant's own roundness instead.** A blade now faces as its needle does, and its edges turn out as far as that plant's needles are round. This was already worked out for every mesh; the shader had overridden it.
- **A broad blade turns farther,** because the needles beside each other do not all face one way. How much farther is one number, fitted to ten steps of four plants.

## Open Questions

None.
