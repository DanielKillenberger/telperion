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

- 23 Dec 2026, builder: there was a second cause. The arch and droop, up to about 14 mm at the tip, moved each vertex along its own normal. The cup leans the margins' normals outward, so a tip 1 mm wide still spread by 2 to 3 mm a side. With the cup set to nought and the first fix in place the same leaf was sharp. A blade now bends the way its whole sheet faces: three more floats for each vertex of the leaf's template, not for each leaf.
- The half width limits the cup through a smooth minimum, so a blade wider than half its length keeps its cup.

## Result

- **R1** met: `leaf_surface_curl` takes the half width and its change along the blade; `leaf_half_width` reads it from the leaf's own frame.
- **R2** met: `crates/telperion-render/tests/leaf_tip.rs`. On the old code the margin stood 9.8 mm off a half width of 3.6 mm.
- **R3** Unreal: the shared include and the graph's source carry the half width (graph 5.8). `M_TelperionDefaultFoliage.uasset` has to be recooked in Unreal 5.9, which this machine lacks. Unreal still bends along each vertex's normal, because its leaf mesh has no channel for the sheet's direction. The exports and the Studio's portrait painter do not draw this lift, so there is nothing to change.
- **R4** met: `.flow/evidence/narrow-leaves-end-in-their-own-tip/before-after.jpg` and `close.jpg`. The first leaf is species 193 at its former thickness of 0.65.

## Open Questions

- None.
