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

## Boundaries

Leave the s-11 hierarchy, selection, shadow packing, hero pool and tree implementation untouched. The coordinator owns review, publication and the workspace gate.

## Decision Context

The operator requested stacking on unmerged hierarchical-foliage-cluster-lod at 06a6c0c41 and selected Main Codex for integration. This branch combines 371fe3e2b, cdee354ba and 2817825a0. [Verification and observations](../evidence/landscape-visual-overhaul/RESULT.md) distinguish the supplied comparison from the pinned revision's result. The single capture budget permits a comparison, not a repeated performance study.

## Friction

- A cold base reproduction cost about a minute. The original integration used blocking readback. The clean rebase onto PR #178 at 67b1d7329 restored the original draw assertion after upstream fixed the reported count in 16303e797. Both comparison baselines are identified in the report to resolve the difference between the brief and the checkout.
- The built-in browser lacked an adapter. The local Vulkan runner covered the page and all three moods after that extra check. No project change required for local browser setup.
