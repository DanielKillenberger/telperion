---
id: hierarchical-foliage-cluster-lod
title: Hierarchical Morton foliage cluster LOD and ElementBucket vertex geomorphing
after: [unified-streaming-forest-detail-arenas]
goal: unified-continuous-forest-lod-goal
---

## Goal

Eliminate the remaining granular foliage pop-in across Telperion's forest — both random-position `1/sqrt(k)` canopy "bubbling" and discrete per-leaf `ElementBucket` mesh level snaps — by replacing flat golden-stride leaf inflation with a spatially coherent Morton-ordered leaf cluster hierarchy that splits smoothly into its local child leaves, paired with continuous nested-section vertex geomorphing across `Element::levels`.

## Acceptance Criteria

- **R1 (Morton-spatial leaf cluster hierarchy) [inferred]:**
  - Build a compact bottom-up spatial hierarchy (2–3 levels) over each tree's Morton-sorted leaf placements (`crates/telperion-core/src/pipeline/foliage/prefix.rs` already computes 3D Morton codes), where each parent cluster node records exact local centroid, bounding radius, aggregate orientation, aggregate projected area, and child range — zero impostor billboards and zero species branches.
  - Render coarse cluster nodes using the bucket's own element geometry, and evaluate split decisions continuously in `forest_foliage_select.wgsl` by projected cluster screen error so each parent smoothly splits into its spatially local child leaves (`child_pos = mix(parent_pos, true_pos, split_t)`, area-conserving scale transition) rather than spawning random leaves out of empty space.
- **R2 (Continuous `ElementBucket` nested-section vertex geomorphing) [inferred]:**
  - Exploit `Element::levels` (`crates/telperion-core/src/pipeline/foliage/levels.rs:12-18`), where every coarser level's vertices are already collapsed onto the nearest kept transverse section of the finer mesh, by encoding per-vertex collapse targets (position/normal morph delta) per LOD transition.
  - In `forest_foliage_select.wgsl` and `forest_foliage.wgsl`, pass a continuous per-instance `lod_morph ∈ [0, 1]` over a finite screen-error band (`0.35 px .. 0.70 px`) so individual leaves and shoot clusters morph smoothly between adjacent `ElementBucket` levels with zero single-frame silhouette snaps.
- **R3 (Quantitative continuity, performance, VRAM, & visual proof) [inferred]:**
  - Add unit/GPU tests verifying spatial cluster area conservation, zero-NaN parent→child morphing, nested-section geomorph endpoints matching discrete levels identically at `t = 0` and `t = 1`, and measurable reduction in `tests/forest_continuity.rs` calm & windy `p95`/`max` frame-to-frame deltas vs Child 1 (`unified-streaming-forest-detail-arenas`).
  - Keep 1,024-tree valley `<= 15.5 ms` mean GPU (`>= 64 FPS`), stay within Child 1's VRAM ceiling, pass visual inspection of close-up/mid-range approach stills, pass Codex review, and pass `scripts/gate.py`.

## Boundaries

- Zero impostor billboards, zero species/anatomy branches in `telperion-render` or `.wgsl`.
- Standalone single-tree `Renderer` visual fidelity and `conformance`/`thinning` tests remain intact.
- Forest shadow LOD redesign belongs to Child 3 (`continuous-shadow-and-valley-proof`).

## Decision Context

- **Owner decision (2026-12-11):** Selected pure Morton-spatial leaf cluster hierarchy + `ElementBucket` vertex geomorphing (zero species logic, fits existing geometry data contract) over deeper core shoot-proxy aggregation.
- **Verified geomorph readiness (`crates/telperion-core/src/pipeline/foliage/levels.rs:12-18`):** Every level in `Element::levels` collapses dropped transverse sections onto the nearest kept section, so vertex morph targets exist directly from the existing simplification ladder.

## Open Questions

None blocking — concrete cluster fanout (4 vs 8 leaves/cluster) and memory layout will be benchmarked on the 8-tree grove and 1,024-tree valley during Child 2 build.
