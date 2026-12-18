---
id: volumetric-sunbeam-leaf-edge-artifacts
title: Keep volumetric fog on leaf edges and twig tips
after: [shadowed-volumetric-sunbeams-and-multi-mip-kawase-bloom]
---

## Goal

Keep thin silhouettes in the same air as the rest of Daniel's tree, even when the quarter-resolution march misses them.

## Acceptance Criteria

- **R1** Restore fog at low bilateral confidence with the closest depth and Beer–Lambert scaling to the current sample's path. Use the existing march reach, taps and passes.
- **R2** Prove on the RTX 3080 at 4× MSAA that thin edges receive fog, a close surface stays clear of distant haze and zero density preserves every byte. Inspect matched mature tree captures, a 4× detail, Backlight, Low sun and Landscape Golden Hour.
- **R3** Pass Naga, focused HDR tests, both guards, the package build and artifact budgets. Preserve dist/telperion.wasm size.

## Boundaries

Shared renderer only. Growth, species, scene controls and lighting rigs stay unchanged.

## Decision Context

On e33c4a721 the isolated 12 m twig read green 0 against 30 on a broad surface at that depth. All nine depth weights vanish because the march sees only background. The host approved estimating optical depth from the nearest tap in the existing filter. Studio and SceneRow cap density at 1.0. Native 4.0 adds a stress case. The host approved focused local checks under contention and left the full matrix to CI.

## Digest

No inferred requirements or open questions. R1 fixes the shared filter, R2 checks edges and close views, and R3 protects the shader and package contracts.

## Proof

[RTX results, reproduction and checks](../evidence/volumetric-sunbeam-leaf-edge-artifacts/RESULT.md) · [Full views](../evidence/volumetric-sunbeam-leaf-edge-artifacts/before-after.jpg) · [4× detail](../evidence/volumetric-sunbeam-leaf-edge-artifacts/crown-4x.jpg)

## Friction

Concurrent checkouts delayed the cold guards by over 30 seconds and capture builds by about a minute. Use smaller two-thread reservations for narrow builds. The baseline GPU lock took five minutes behind other captures. Stagger local GPU sessions. These are scheduling issues on the host.
