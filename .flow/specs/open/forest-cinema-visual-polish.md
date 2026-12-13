---
id: forest-cinema-visual-polish
title: Valley light, seasons and shoreline
after: [conifer-distance-lod-coverage]
---

## Goal

G3 Track A of living-forest-cinema-goal gives the same streamed valley five switchable lighting and weather presets, from the tree collar to distant mountain ridges.

## Acceptance Criteria

- R1. Spring Morning, Summer Golden, Autumn Amber, Winter Frost and Storm Overcast are selectable on native and web forests. Seasonal loss is continuous, follows leaf lifespan and leaves evergreen crowns green at 200 m and beyond.
- R2. Inspect matched 1920×1080 creek, bark and root views for forward transmission, relief, soft contact, dapple, wet banks, reflections, atmospheric separation and highlight detail.
- R3. The eight existing 1,024-tree flythrough poses average at most 15.5 ms GPU and peak at 1,100 MiB settled renderer allocation. Run the two guards, shader and forest checks, Wasm build and typecheck.

## Boundaries

No species checks, new generator parameters, catalogue edits or app controls. The goal host owns integration and review.

## Decision Context

The eight-tree baseline shows angular yellow-green fronds obscuring the collar. Native Vulkan proof uses the RTX 3080 with the shared lock. See [measurements](../../evidence/forest-cinema-visual-polish/RESULT.md).

## Digest

[inferred] Reuse the existing scene rows for lighting and the core leaf lifespan for retention. Verify five moods, matched close and distant shots, streaming and the existing flythrough budgets.
