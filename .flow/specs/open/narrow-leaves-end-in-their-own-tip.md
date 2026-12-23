---
id: narrow-leaves-end-in-their-own-tip
title: Narrow leaves end in their own tip
---

## Goal

A narrow leaf runs out to the point its species gives it. Today it is drawn with a cut-off, strap-like tip.

## Background, checked by the species builder on 23 Dec 2026

- The leaf mesh is right: its widths, read row by row, run to zero.
- `leaf_surface_curl` (`crates/telperion-materials/src/shaders/material_math.wgsl`, about lines 1137 to 1156) lifts the blade's margin by an amount that depends only on the position across the blade, from -1 to 1, not on how wide the blade is there. At the tip the margin is still lifted in full and stands up as a ribbon.
- Proof: species 193 with `/material/thickness` 2.3, which switches the lift off, draws a pointed sickle leaf with nothing else changed.

## Acceptance Criteria

- **R1** The cup, twist and wave terms and their slopes follow the blade's real half-width at that point.
- **R2** A test at the tip fails on today's code.
- **R3** The other renderers that carry a copy of this rule (Unreal, exports) get the same change, or the result says why not.
- **R4** Before and after stills of species 193, two narrow-leaved presets and two broad-leaved ones; broad leaves keep their cupping in the middle of the blade.

## Boundaries

- No new parameter, no species branch.

## Decision Context

- 23 Dec 2026, host: before 1.0. Leaf tips called strap-like or squared in the quality check may partly be this.

## Open Questions

- None.
