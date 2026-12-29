---
id: unreal-s-collider-check-allows-a-squeezed-point-one-input-step
title: Unreal's collider check allows a squeezed point one input step
---

## Goal

The Unreal picture run compares where the card and the processor put a point that colliders push aside, to 0.001 mm. It is red on a healthy plugin: a point squeezed between two colliders amplifies the last bit of its input, on the processor as on the card. A check that is always red catches nothing.

The owner decided on 29 Dec 2026: "Yes, for squeezed points only".

## Acceptance Criteria

- **R1** Only a point that touches two colliders at once gets an allowance. All 22,140 samples of the sweep, and every other comparison, keep the limit of 0.001 mm.
- **R2** The allowance is computed for each point: what one float step of an uploaded value moves the processor's own answer there. It is never a fixed number.
- **R3** A squeezed point still stays out of both colliders, on the card too.
- **R4** With the card's formula broken on purpose, the check is red on a squeezed point.

## Boundaries

- The clearance formula and what a player sees do not change.

## Decision Context

- The values stepped are the three coordinates of each centre and each radius, one at a time, both ways; the largest move counts. The direction of push is one axis and exact here. The game takes metres and uploads centimetres: where no float in metres gives the very next one in centimetres, that input is left out, which can only make the allowance smaller.
- What counts as squeezed is measured, not assumed: the processor's point lies within 1 cm of both colliders, the width of the band in which a collider begins to push. Else the check fails.
- Two colliders that overlap over the point without squeezing it, and the calls with a refused contact, keep the limit of 0.001 mm.
- Measured on an RTX 3080 (29 Dec 2026), two squeezed points of a Japanese maple:

| Gap between the colliders | Card off the processor | Allowed | Off with the formula broken |
|---|---|---|---|
| 2 mm | 0.0016 mm | 0.0033 mm | 11.6 mm |
| 5 mm overlap | 0.037 mm | 0.35 mm | 3.5 mm |

- Broken on purpose: the card's exit from a collider half a millimetre too far. The strict two-collider point also goes red then, and first; for this proof it was passed over, so that the squeezed ones were asked. Nothing of the break is kept.
