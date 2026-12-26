---
id: continuous-shadow-and-valley-proof
title: Continuous forest shadow LOD and 1,024-tree showcase continuity proof
after: [hierarchical-foliage-cluster-lod]
goal: unified-continuous-forest-lod-goal
---

## Goal

Eliminate remaining discrete tier jumps in forest shadow casting (cascade-wide `ShadowState::compute_stride` / `batch_shadow_stride` and `WoodCaster` switches) by moving shadow maps onto continuous distance-weighted foliage/wood casting aligned with the unified pipeline, and complete the end-to-end Path B verification across 8-tree continuity, 1,024-tree 1080p60 showcase fly-through, and browser `landscape.html`.

## Acceptance Criteria

- **R1 (Continuous distance-weighted forest shadow LOD) [inferred]:**
  - Replace cascade-wide `ShadowState::compute_stride` / `batch_shadow_stride` and discrete `WoodCaster` tier switches (`HeroDetail` / `HeroMid` / `Far`) with continuous shadow-texel-scaled foliage selection and smooth wood shadow representation aligned with the unified forest arenas and `ForestWindPool`, preserving cached wide-cascade stability and texel-snapped near-cascade crispness with zero shadow-density pops.
- **R2 (Goal-level continuity, performance, VRAM, & visual proof) [inferred]:**
  - Measure and record full before/after deltas against PR #176 (`1877f9725`) on `tests/forest_continuity.rs` (8-tree windy & calm flights) and 1,024-tree 1080p60 `forest_flythrough --keyframes` and `--video` (`<= 15.5 ms` mean GPU, total VRAM `< 1,200 MiB`, `npm run render:build` 0 warnings).
  - Visually inspect close-up approach stills, ground/self-shadow transitions, and all 8 valley keyframes; pass Codex review, `python3 scripts/gate.py --device` and GitHub's Tests run.

## Boundaries

- Does not change `telperion-core` botanical growth or single-tree `Renderer`.
- Keeps `set_terrain(None)` flat-ground mode and planar creek reflections intact.

## Decision Context

- Child 3 of `unified-continuous-forest-lod-goal`, closing the final visible discontinuity (cascade-wide shadow stride / `WoodCaster` switches in `crates/telperion-render/src/forest/shadow_pack.rs` and `tree.rs`) and validating the full Path B goal end to end.

## Open Questions

None blocking.
