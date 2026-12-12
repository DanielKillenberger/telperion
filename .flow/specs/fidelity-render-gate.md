---
id: fidelity-render-gate
title: Restore four renderer contracts before shipping the landscape
after: [landscape-early-twigs]
---

## Goal

The clean full gate on `b82c63cc5` rejected four renderer contracts. The operator authorized targeted fixture, shading and LOD corrections with all thresholds intact. Preserve the existing 1,024-tree evidence as pre-fix. Do not recapture it.

## Acceptance criteria

| Check | First gate | Required |
|---|---|---|
| bark_detail | Changing ridge scale changed the mesh | Isolate surface relief and retain exact mesh equality and visible shading |
| smooth_bark | Birch mean 4.7861 and p95 17.25 | At most 4.05 and 17 with identical redraw |
| lobe_shade | Upper face 0.64 and underside 0.49 rounded | Both lobes' faces exceed the underside by more than 0.15 |
| prefix_lod | Oak 6% coverage ratio 1.506 | Hold all three crowns within the original 25% and 6% prefix bounds |

Keep species out of renderer decisions. Verify the small stands, browser streaming and continuity, review the entire delta and run the full gate on the final clean commit.

## Decision Context

The R2 sweep takes a geometric furrow contribution from ridge scale and young and mature furrow strength. Set those strengths to zero for the shading-only pair. The existing core sweep checks still exercise the independent geometry effect.

## Results

All four checks passed at their original limits. A single shared bark sampler filters unresolved slopes while preserving depth and weathering. Local cover controls the sky contribution, and the blade atlas uses the physical leaf footprint when a sparse crown scales up the visible leaves. See the [measured results](../evidence/continuous-tree-space-fidelity/SUMMARY.md#earlier-hero-arrival-and-renderer-gate).

Main Codex gpt-6.3-astra high returned SHIP in round 2 on `48e887a76` for the two follow-ups together. Only evidence and spec prose follow that review. The PR carries the clean full gate result.

## Friction

The queued verification ran together with the [landscape work](landscape-early-twigs.md#friction). No separate operational issue.
