---
id: an-old-tree-s-wood-keeps-one-level-for-ray-tracing-in-unreal
title: An old tree's wood keeps one level for ray tracing in Unreal
---

## Goal

In Unreal, an old tree's wood takes card memory for ray tracing once, not once for every level of detail. The leaves already work this way.

## Defect

`FTelperionTreeDraft::FillWood` (`TelperionWoodDraft.cpp`) hands its levels over without a triangle limit for ray tracing. `FTelperionMeshDraft::AddRayTracing` then registers every level, the finest included, and the engine builds an acceleration structure for each. `DraftElement` sets such a limit for leaves and flowers; the wood was left out.

## Acceptance Criteria

- **R1:** Unless rays cast the shadows (R5), wood with more than 300,000 triangles in its finest level is registered for ray tracing as one level: the first at or under that count, else the coarsest.
- **R2:** Smaller wood, and what the camera draws, stay as they are.
- **R3:** The one level can still bend with the wind where a project asks for wind in ray tracing.
- **R4:** A tree check fails before the change and passes after it.
- **R5:** Where `r.RayTracing.Shadows` is on when a tree is built, its wood keeps every level, as before this change, and its bark shows no false shadows.

## Boundaries

- No setting for the limit: nobody asked for one, and the leaves have none.
- Shadows from shadow maps, the default, are untouched.

## Decision Context

- The limit of 300,000 is a choice, not a measured optimum. [inferred]
- Under `r.RayTracing.Shadows=1` one coarser level is not enough: it stands out before the drawn bark in places, and the shadow rays that leave the bark hit it. An Oregon white oak of 60 years (seed 42, RTX 3080, 27 Dec 2026) had dark blotches all over its sunlit trunk with one level, still and in wind. With every level (R5) the still pictures match those from before this change, and the trunk in wind is clean.
- MegaLights also casts shadows with rays, but the same trunk, standing still, shows no blotches there with one level, so it keeps one.
- A light set to cast ray-traced shadows by itself, with the project switch off, is not seen by the tree and gets the one level. Switching `r.RayTracing.Shadows` on later takes effect when the tree is next built; years already grown ahead keep what they were grown with. [review round 3]
- Measured (27 Dec 2026, `--tree-checks --only=Levels` with the null renderer): an Oregon white oak of 40 years kept all 5 levels, 2,047,831 triangles; now 1 level, 234,927. The card memory this saves is not measured.
- The engine bends a kept level only when it counts its buffers as always present (`bBuffersInlined`), which the shared entry now states. The tree check fails without that line (23 passed, 1 failed) and passes with it (24 passed). [review round 1]
