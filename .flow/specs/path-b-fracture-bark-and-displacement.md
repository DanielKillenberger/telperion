---
id: path-b-fracture-bark-and-displacement
title: Multi-pass fracture bark synthesis, close-up micro-grain, weathering, and hero silhouette displacement
after: [shared-pbr-bark-and-pom]
---

## Goal

Upgrade Telperion's procedural bark from smooth single-pass Voronoi pillows and straight silhouette cylinders to Substance-grade, 100% mathematical fracture-mechanics bark with multi-scale curvature/cavity AO, biological multi-layer albedo/roughness, world-space close-up micro-grain, geometry-driven weathering, and displaced close-up trunk/root silhouettes across both Studio (`Renderer`) and Forest (`ForestRenderer`), with zero static textures and zero species branches.

## Acceptance Criteria

- **R1 — Multi-Pass Fracture-Mechanics Bark Compute Graph (`1024×1024`, zero static textures):**
  Replace single-pass bark baking with a multi-pass compute graph (`height` -> directional slope-blur + multi-scale Laplacian curvature + multi-radius horizon cavity AO -> biological surface bake -> hierarchical filtered mip chain with normal-variance roughness preservation):
  1. Stepped, flat-topped sheared fracture plates, crisp vertical/oblique hoop-tension fissures, torn fibrous wood strands bridging crevices, and thin peeling/curling lip profiles for loose/peeling bark while smooth/papery bark (`peel_curl` / `lenticel` regimes) stays smooth with zero oak furrows.
  2. Explicit multi-scale curvature (convex flake lips & ridge edges) and multi-radius horizon cavity AO derived directly from the height texture.
  3. Multi-material biological albedo and roughness driven continuously by `(height, curvature, cavity)` and existing continuous bark parameters: weathered dusty outer cork on convex ridges (`roughness ~0.88–0.94`), warm ochre/reddish inner bark inside deep fresh fissures, dense millimetre-scale pigment flecking, and mathematically seeded radial/Voronoi chalky lichen rosettes on mature convex ridge crests (`roughness ~0.95`, dormant on smooth/young bark).
- **R2 — World-Space Close-Up Micro-Grain, Tighter Seam, and Geometry-Driven Weathering:**
  In `bark.wgsl`, `wood.wgsl`, and `forest_wood.wgsl`:
  1. Band-limited procedural close-range micro-fibre normal and micro-albedo grain (fading cleanly to `0.0` by ~2.35 m and Nyquist pixel footprint so mid/distant filtering stays alias-free) running across all bark regimes, including presets without explicit grain dials.
  2. Tighten cylindrical dual-projection blend (`w`) to a narrow crossfade around 45° to eliminate double-exposed crack blur across trunk faces, and clamp analytic peel-lip derivative spikes.
  3. Shared geometry-driven biological weathering (zero species branches): damp olive/moss tint on upward-facing mature root flares and shaded lower trunks, subtle rain-runoff darkening below concave forks/crevices, and irregular damp soil-splash darkening near `y = 0` (`world.y < 0.35 m`).
- **R3 — Close-Up Hero Trunk & Root Silhouette Displacement:**
  Displace close-up mature trunk and root vertices outward along their geometric normal in the shared wood vertex stage (`wood.wgsl` and `forest_wood.wgsl`) by sampling the baked macro fracture height field (`bark_atlas_a`, bound `VERTEX_FRAGMENT` for bark only in `material_atlas.rs`):
  1. Scaled continuously by `bark_relief(radius, ridge)` and mature furrow depth, suppressed on smooth/peeling bark and clay views, and fading smoothly to `0.0` with camera distance so thin limbs/twigs have exact `0.0000 mm` displacement, leaf contacts are untouched, whole-tree bounds stay safe, depth prepass and lit pass share `@invariant clip`, and all `curve` CPU/GPU parity tests remain green.
  2. Close-up and macro silhouettes on Willow, Oak, and Scots Pine show organic bark-plate bumps and fissure notches rather than straight cylindrical edges.
- **R4 — RTX 3080 Verification, Visual Inspection, and Performance Budget:**
  1. Capture matched `ce16eb8c4` base vs. after 1920×1080 stills on RTX 3080 (`flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan`) into `/tmp/telperion-gallery/path-b-fracture-bark/` for `weeping-willow`, `oregon-white-oak`, `scots-pine`, and `silver-birch` across macro, close, and whole poses, inspect every comparison image directly, and iterate visually until fracture relief, surface detail, weathering, and silhouettes meet the bar.
  2. Matched RTX 3080 Studio p50 GPU frame time stays within `<= +0.50 ms` over `ce16eb8c4`.
  3. Focused Rust render/shader/guard tests (`generation_limit_guard`, `compile_size`, bark/curve/material/shader tests), `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run typecheck`, `npm test`, cross-family review to `SHIP`, and GitHub Actions CI green on an unmerged Draft PR.

## Boundaries

- Strictly zero edits outside owned paths: `.flow/specs/path-b-fracture-bark-and-displacement.md`, `.flow/evidence/path-b-fracture-bark-and-displacement/`, `crates/telperion-render/src/shaders/{bark_bake*.wgsl,bark.wgsl,wood.wgsl,forest_wood.wgsl,curve_emit.wgsl,forest_curve.wgsl}`, `crates/telperion-render/src/material_atlas/{bark.rs,pair.rs}` and `crates/telperion-render/src/material_atlas.rs` (bark only; leaf atlas untouched), and `crates/telperion-render/tests/`.
- Zero static bitmap textures, zero species branches, zero new material parameters or core preset edits, zero changes to `leaf_*`, `foliage*`, `common.wgsl`, `pass.rs`, `renderer.rs`, `forest/mod.rs`, `hdr.rs`, `ibl.rs`, or `crates/telperion-core/`.

## Decision Context

- **Multi-pass bark bake inside `bark_bake.wgsl` + `material_atlas/bark.rs`:** Adding multiple `@compute` entry points (`bake_height`, `bake_curvature`, `bake_surface`, `bake_mip`) to `bark_bake.wgsl` avoids modifying `shaders.rs` (zero conflict risk with sibling tracks), lets `shader_tests` validate every entry point automatically, keeps transient `1024×1024` `Rgba16Float` scratch textures out of resident atlas bytes, and ensures mip levels `1..10` are generated by a periodic 4×4 symmetric tent filter conserving exact areal means with Toksvig normal-variance roughness preservation.
- **Vertex-stage silhouette displacement in `wood.wgsl` + `forest_wood.wgsl` + `forest_curve.wgsl`:** Displacing vertices in the wood vertex shader (using `bark_atlas_a` exposed to `VERTEX_FRAGMENT` for bark bindings only in `material_atlas.rs`) aligns silhouette bumps 1:1 with the baked fracture height map in both Studio and Forest, keeps depth prepass and lit pass bit-identical via `@invariant clip`, enforces an independent physical thin-wood girth gate (`radius > max(ridge, 0.025)`) plus shared atlas plate amplitude so all twigs (`<= 25 mm`) stay exact `0.0000 mm` and papery barks (Birch/Cherry/upper Pine) stay smooth identically in Studio and Forest, computes bit-identical central-difference taper slopes at continuous Forest shared rings in `forest_curve.wgsl`, fades displacement to `0.0` at felled Forest cut planes (`tree.fell.w`), and preserves exact `tests/curve.rs` CPU/GPU tessellation parity (`renderer.curve_mesh()` vs `Curve::tessellate()`).
- **Mature convex-ridge chalky lichen rosettes without editing presets:** Shipped presets (`oregon-white-oak.values`, `weeping-willow.values`, `scots-pine.values`) are out-of-scope (`crates/telperion-core/src/presets/`) and set `lichenScale = 0` / `lichenStrength = 0`. To fulfill R1.3 without modifying presets, `bark_atlas_b.y` continues to strictly honor `lichenScale == 0 -> 0.0`, while `bark_light` layers subtle chalky crustose rosettes (`roughness ~0.95`) continuously on exposed mature convex ridge crests (`ridge_mature`), remaining strictly dormant on smooth/young bark.
- **Evidence:** Measurements, timings, and visual inspection notes will be recorded in [RESULT.md](../evidence/path-b-fracture-bark-and-displacement/RESULT.md).

## Digest

No `[inferred]` requirements. Replace single-pass Voronoi bark with a 4-pass 1024² fracture-mechanics compute graph, band-limited close-up micro-grain, tighter dual-projection seam, geometry-driven weathering, and vertex-stage macro silhouette displacement across Studio and Forest. Verified by matched 1080p RTX 3080 stills, `<= +0.50 ms` frame budget, focused Rust/JS checks, cross-family review to `SHIP`, and CI green on an unmerged Draft PR.
