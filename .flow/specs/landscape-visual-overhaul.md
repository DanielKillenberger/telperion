---
id: landscape-visual-overhaul
title: Landscape visual overhaul
after: [fn-393-high-fidelity-forest-landscape-overhaul]
---

## Goal

Show the three Stage 2 changes together in the running valley and measure their combined cost on the requested foliage hierarchy revision.

## Acceptance Criteria

- **R1:** Use the same stand traits for placement, root clearance and ground shade. Place against the sculpted terrain and its actual mesh. All stand, floor and shader checks pass without relaxing thresholds.
- **R2:** Validate golden, mist and noon, build the browser renderer without warnings and pass both guards and the eight-tree continuity checks with zero post-stop pixel change.
- **R3:** After green checks, inspect all eight 1080p views from one 1,024-tree flight capture and compare mean GPU time and peak renderer memory against 15.5 ms or less and below 1,200 MiB.
- **R4:** For the second polish pass, retain the first eight stills and capture one new set after the combined checks. Compare the same views and budgets, then rebuild the live renderer on port 5179.
- **R5:** Combine the third visual pass with continuous shadow detail and the core canopy competition API. Keep preset-dependent GPU tests in the integration suite. Check the two guards, conformance, forest and continuity before a single new capture, preserve both previous sets and verify the rebuilt Wasm on port 5179.
- **R6:** Grow the live landscape in parallel waves. Use open sky through year 8, then the preceding complete wave’s summer crowns from up to eight nearest neighbours within 25 m. Show the current year and wave, reset growth on Regrow and retain the direct benchmark path. Prove a geometry change with the Wasm worker. Check the three moods, replay, moving frame times at 256 trees and the served 1,024-tree page through maturity. Soften distant grazing creek reflections while preserving the sharp near sample.

## Boundaries

The first two passes leave the s-11 hierarchy, selection, shadow packing, hero pool and tree implementation untouched. For the third pass the coordinator explicitly included Track A's shadow changes in a43f7af80. The coordinator then authorized integration of Track C and removal of the unused forest curve pipeline. The coordinator owns review, publication and the workspace gate.

## Decision Context

The operator requested stacking on unmerged hierarchical-foliage-cluster-lod at 06a6c0c41 and selected Main Codex for integration. This branch combines 371fe3e2b, cdee354ba and 2817825a0. [Verification and observations](../evidence/landscape-visual-overhaul/RESULT.md) distinguish the supplied comparison from the pinned revision's result. The single capture budget permits a comparison, not a repeated performance study.

## Second polish pass

The coordinator requested more light in shaded bark and foliage, filtered highlights on small leaves and a gentler onset of morning mist. Hillside boulders sit deeper and use darker slate tones. Root shade fades closer to the collar, distant ridges have sharper relief and creek ripples are broader. At 20.5 s, an open-grown knoll oak replaces the sparse ridge spruce at seed 9006, four metres farther along the bend. Regression tests cover hillside seating, collar shade and the oak's framing and trail clearance.

## Third pass

The coordinator requested mixed-age groves and clearings, stronger backlighting and bark relief, shaded alpine faces, flowing creek ripples, foam, caustics and richer ground cover. Track A scales shadow detail by texel footprint. Track B adds neighbouring crown extinction to the core grower's sky rays and updates the generation inventory. This capture precedes Track C's exchange of crown summaries between trees.

## Live competition

Track C stages a complete cohort before displaying it. Workers exchange the grower’s local crown summaries through the main thread, with world placements and yaw for the receiving tree and its neighbours. Trees that reach their target age early keep shading the rest. The same sessions supply later Hero detail. These are live browser changes. The R3 native capture above predates competition and remains the last full flight capture.

## Friction

- The V1 preview waited about a minute for space in the shared queue. Combining builds saves a queue turn when immediate previews are unnecessary. The coordinator requested the intermediate build here.

- A cold base reproduction cost about a minute. The original integration used blocking readback. The clean rebase onto PR #178 at 67b1d7329 restored the original draw assertion after upstream fixed the reported count in 16303e797. Both comparison baselines are identified in the report to resolve the difference between the brief and the checkout.
- The built-in browser lacked an adapter. The local Vulkan runner covered the page and all three moods after that extra check. No project change required for local browser setup.
