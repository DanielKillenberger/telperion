---
id: landscape-growth-presentation
title: Preserve annual growth across skipped frames
after: [landscape-live-growth]
---

## Goal

Every packed year must reach a successful draw before the next year replaces that tree. A change in arena storage must preserve the live forest's shadow fit.

## Acceptance Criteria

- **R1:** A skipped draw leaves each affected tree's last update pending. Other trees may advance. Finish only after the last update reaches a successful draw.
- **R2:** Replacing an extreme tree with a smaller tree updates the live bounds immediately. Compaction preserves those bounds and the eight-tree image.
- **R3:** The browser runner reports worker and device errors as failures and reserves an inconclusive verdict for unavailable WebGPU or a missing hardware adapter.

## Boundaries

Keep the direct benchmark path, annual grower, seed order and neighbour exchange intact. A successful draw records what the renderer submitted. Trees outside the camera remain subject to normal culling.

## Decision Context

Independent review of the landscape branch found that counting an upload as a draw lets a later year overwrite it under GPU backpressure. Record the last packed step per tree and the highest step included in a successful draw. Only rescan world bounds when a replacement withdraws an extremum. The browser check reads the error detail because every error heading mentions WebGPU.

See the [verification summary](../evidence/landscape-visual-overhaul/RESULT.md#presentation-checks).

## Friction

The shared queue waited 30 seconds for the shrinking-tree reproduction and 215 seconds for verification. Combining the regression checks and live proof into one queued job avoided extra admissions. Keep the existing desktop resource limits.
