---
id: leaves-take-fill-through-their-crown
title: Leaves take fill through their crown
after: [shaded-leaves-and-white-petals-keep-their-light]
---

## Goal

The owner on 30 Dec 2026 wrote “i still think the leaves across the river
don't have enough depth and are to uniform in color.” Make a shaded bough
read against its neighbours while keeping the sunlight warm. Apply the
same response in the one-tree and forest renderers.

## Acceptance Criteria

- R1. The recorded depth of a leaf in its crown and the sunlight reaching
  it govern the indirect fill. Keep some light in the deepest shade.
  Preserve the existing direct light, open leaves and local cluster shade.
- R2. Keep tree-to-tree variation small in shade, using the material's hue
  range independently of how much its brightness can vary.
- R3. The darkest tenth of broadleaf pixels on the far bank should average
  about 40–45 out of 255 with haze. Only a few percent may fall below 8
  with haze removed. Compare the near leaves and ferns at both poses.
- R4. Use the data already available to the shader. [inferred] Keep petals,
  flower supports and materials with crown shading off out of the new attenuation.
- R5. In a thin crown reduce excess sky fill on the sheltered side.
  Preserve the exposure of a dense crown that already admits no more
  than the recorded sky. Compare both birch patches on the walk.

## Boundaries

No per-species path in the renderer, new vertex data, change to geometry,
atmosphere, level selection or shadow maps. Species colours and the two
finer meshes in the comparison are a separate scene study. The host schedules
the quiet performance check.

## Decision Context

The original indirect return stayed strong inside a crown. Cutting it
aggressively obscured the inner leaves in haze. The accepted second study
kept more of the light that has passed through other leaves. See the
[comparison and checks](../evidence/leaves-take-fill-through-their-crown/RESULT.md).
