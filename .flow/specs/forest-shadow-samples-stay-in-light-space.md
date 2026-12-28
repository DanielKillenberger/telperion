---
id: forest-shadow-samples-stay-in-light-space
title: Forest shadow samples stay in light space
after: [shadowed-volumetric-sunbeams-and-multi-mip-kawase-bloom]
---

## Goal

Remove the screen-sized dots that cross soft shadows on the ground and leaves as the eye moves.

## Acceptance Criteria

- **R1** Trees, terrain and ground plants share one near-shadow filter. Keep its six blocker taps and eight depth comparisons at the same angle in light space.
- **R2** Preserve each receiver’s offset, the wide cascade and the blend between cascades. Check the shared version against the three original functions with only their angle fixed.

## Boundaries

Leave growth, leaf selection, the atmosphere and Tree Studio’s single-tree shadow alone. This change does not fix aliasing at leaf edges.

## Decision Context

The landscape motion study on 28 Dec 2026 isolated the near filter. The host chose the existing eight comparisons at 0.37 radians. [Browser checks and limitations](../evidence/forest-shadow-samples-stay-in-light-space/RESULT.md).
