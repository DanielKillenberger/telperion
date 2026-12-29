---
id: sunlight-shines-through-thin-fruit-and-wings
title: Sunlight shines through thin fruit and wings
---

## Goal

A maple key or an elm disc held against the sun glows, as a leaf does. Today the fruit is drawn opaque, so a wing seen against the light goes dark. It did not show on round fruit; it shows on wings (seen by the builder of `fruit-grows-wings-and-flat-pods-and-flowers-fill-with-petals`, 29 Dec 2026).

## Acceptance Criteria

- **R1:** Against the sun, a winged fruit's wing is lit through while its seed stays dark. Shown on the maple's keys and the elm's disc beside a photograph taken against the light.
- **R2:** How much light passes follows from the thickness of the part at that point, not from a switch per kind of fruit. A thick round fruit looks as before.
- **R3:** The browser's own renderer, three.js and Unreal draw it by the same rule.
- **R4:** The frame time of a fruiting tree does not grow beyond the measurement's own noise at 2560x1440.

## Boundaries

- No new geometry and no change of what fruit a tree bears.
- Veins in a wing are not part of this.

## Decision Context

- Its own spec because it touches the shader of every fruit and needs the Unreal material cooked again, on the recommendation of the fruit builder (host, 29 Dec 2026).
- Parked: the wings themselves come first, and most keys are seen with the light on them.

## Open Questions

- Whether the leaf's own rule for light passing through can be called as it is, or needs the fruit's thickness handed over. Unknown until the shaders are read.
