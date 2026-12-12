---
id: continuous-tree-space-r2
title: Integrate and verify the R2 foliage, bark and wood changes
after: [continuous-tree-space-r1]
---

## Goal

The operator requested one local integration on the unmerged R1 tip `0ea84543f`. Recover detail in shaded foliage and wood, test the live surface and keep the valley within budget.

## Acceptance Criteria

- **R1** Apply the five commits from the three independent tracks. Preserve one botanical pipeline, continuous inputs, identical material interpretation in standalone and forest draws, and unchanged test thresholds.
- **R2** Show blade grain albedo with mottle off in Hero and Mid. Verify real atlas relief and lichen filtering, flat thin twigs and seated child sockets through the parameter walk.
- **R3** Run both guards, conformance, the two core configurations, renderer, forest, continuity, canopy and material tests, Vitest, a warning-free Wasm build, typecheck and the 256-tree live Vulkan check. Require zero prewarm shadow changes and stopped MAD of 0.0000.
- **R4** After the small checks, measure at most one 1,024-tree RTX 3080 run at R1's eight 1080p poses. Target at most 12.0 ms mean GPU and below 1,100 MiB settled. Report exact atlas allocation. Inspect all keyframes and matched Hero views.
- **R5** Obtain independent review through SHIP and run the full workspace gate on the clean reviewed commit.

## Boundaries

Local integration only. No port switch, push, merge or further landscape tuning. The GPU figures describe settled keyframes. A single run cannot measure timing spread.

## Decision Context

The operator specified Main Codex gpt-6.3-astra high for integration and review. The three tracks changed disjoint files. R2 keeps the atlas dimensions and bindings and revises the [shared surface contract](continuous-tree-space-fidelity.md#frozen-interface). The red channel in the second leaf texture stores filtered grain and gloss becomes a draw input. Wood sweeps carry the grown stem's furrow contribution through their shared section. Child sockets follow displaced parent rings.

See the [measurements and friction dispositions](../evidence/continuous-tree-space-fidelity/SUMMARY.md#r2-integration).

## Review corrections

The first integration review identified cases the individual track checks missed. Keep invalid authored lobe depth for the existing validator. Fade the derived bark contribution with the shared ridge enable ramp, including both young and mature wood. Report these material dependencies in the catalogue for planning and expansion. Account for the changing crest height on tapered rings in the cluster error and in both CPU and GPU subdivision. Only the sunlight term depends on direct visibility under an overcast sky.

The migrated bark probes validate their WGSL without requiring an adapter, fail if a device refuses the request and exercise both disabled ridge bakes through the production height decode.

The second review extended the taper check to the narrow axis of horizontal limbs. Bound the ellipse in both subdivision plans and track its contraction in cluster reduction. For zero lobes, omit the cubic tightening in both plans even with positive authored depth. Compare the emitted geometry on the device against the reference.

The third review showed that reducing a cluster across a transition can cost more rings than drawing its individual stretches. Size for the most demanding reachable level in each cluster and use the projected ellipse load for the angular error in both executors. The generation inventory classifies this traversal and the 75 mm end of the load transition as drawing calculations.

The fourth review confined the ellipse multiplier to round wood. Shaped sections emit their own profile, so they retain their previous side calculation. The fifth review returned SHIP.

## Friction

Use one queue admission for related checks and a separate service for long-running live proof. Local waits, setup time and terminal interruptions require no repository scheduling changes. Individual track timings and dispositions are in the [summary](../evidence/continuous-tree-space-fidelity/SUMMARY.md#r2-integration).

## Digest

The matched R2 run passed the timing target at 11.518375 ms. R4 remains open on memory at 1,198.61 MiB versus a strict 1,100 MiB target. The single authorized capture is preserved. The host owns publication.
