---
id: an-old-tree-s-wood-keeps-one-level-for-ray-tracing-in-unreal
title: An old tree's wood keeps one level for ray tracing in Unreal
---

## Goal

In Unreal, an old tree's wood takes card memory for ray tracing once, not once for every level of detail. The leaves already work this way.

## Defect

`FTelperionTreeDraft::FillWood` (`TelperionWoodDraft.cpp`) hands its levels over without a triangle limit for ray tracing. `FTelperionMeshDraft::AddRayTracing` then registers every level, the finest included, and the engine builds an acceleration structure for each. `DraftElement` sets such a limit for leaves and flowers; the wood was left out.

## Acceptance Criteria

- **R1:** Wood with more than 300,000 triangles in its finest level is registered for ray tracing as one level: the first at or under that count, else the coarsest.
- **R2:** Smaller wood, and what the camera draws, stay as they are.
- **R3:** The one level can still bend with the wind where a project asks for wind in ray tracing.
- **R4:** A tree check fails before the change and passes after it.

## Boundaries

- No setting for the limit: nobody asked for one, and the leaves have none.
- Shadows from shadow maps, the default, are untouched.

## Decision Context

- The limit of 300,000 is a choice, not a measured optimum. [inferred]
- With ray-traced shadows switched on (`r.RayTracing.Shadows=1`), an old trunk seen from close by is shadowed by its coarser level.
- Measured (27 Dec 2026, `--tree-checks --only=Levels` with the null renderer): an Oregon white oak of 40 years kept all 5 levels, 2,047,831 triangles; now 1 level, 234,927. The card memory this saves and the look of a trunk under ray-traced shadows are not measured.
- The engine bends a kept level only when it counts its buffers as always present (`bBuffersInlined`), which the shared entry now states. The tree check fails without that line (23 passed, 1 failed) and passes with it (24 passed). The moving shadow itself has not been looked at. [review round 1]
