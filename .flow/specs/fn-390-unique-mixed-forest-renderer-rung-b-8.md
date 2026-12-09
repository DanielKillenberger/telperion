---
id: fn-390-unique-mixed-forest-renderer-rung-b-8
title: "Unique mixed forest renderer (Rung B: 8-tree proof)"
---

# Unique mixed forest renderer (Rung B: 8-tree proof)

## Goal

Build **Rung B** of the unique-forest ladder on top of `v0.2.1` (`fn-389`): render a genuine **8-tree unique mixed-species grove** (every tree individually grown from its own seed, never cloned) in one frame, one shared depth buffer, and one shared world shadow map, with distance-driven LOD tiering (`Hero`, `Mid`, `Far`, `Culled`), static coarse wood (`Curve::coarse_prefix`), stratified foliage prefixes (`1.0 / 0.25 / 0.06`), spatial wind waves, and measured 1080p RTX 3080 GPU timings.

## Design

### R1 — Static coarse wood draw path in `telperion-render` (`CurveDraw` + `StaticWood`)

- Add a lightweight `StaticWood` GPU buffer holder (`crates/telperion-render/src/wood/static_wood.rs`, or sibling module under `wood`) packing `telperion_core::surface::CoarseWood` into the exact 40-byte (`10 × f32/u32`) interleaved vertex layout `[position(3), normal(3), coord(2), radius(1), limb(1)]` that `wood.wgsl` and `shadow.wgsl` already read, with `run_to_limb` mapping each `vertex_runs[i]` to its compacted structural wind limb index.
- Add `CurveDraw::draw_static` (depth prepass + lit bark pass, plain or smooth) and `CurveDraw::draw_static_shadow` in `crates/telperion-render/src/curve/draw.rs`, reusing the existing `wood.wgsl` and `shadow.wgsl` pipelines with zero new shaders.
- Tier 1 (`Mid`, `Curve::coarse_prefix(0.03, 0.02)`) and Tier 2 (`Far`, `Curve::coarse_prefix(0.06, 0.04)`) trees draw static closed-tube wood in 1 indexed draw per pass with **zero per-frame curve compute surfacing**.

### R2 — World rigid placements & distance-driven tier policy (`crates/telperion-render/src/forest/`)

- Keep `telperion-render`'s existing single-tree `Renderer` and `Scene::layout` 100% untouched.
- Add `crates/telperion-render/src/forest.rs` + clean submodules (`placement.rs`, `tier.rs`, `tree.rs`, `render.rs`, each under ~400 lines), publicly re-exported from `telperion_render`:
  - `TreePlacement { position: Vec3, yaw_rad: f64 }` (validates finite coordinates and yaw; transforms world `Bounds`, `Camera`, `SunLight`, and `SceneRow` wind azimuth into tree-local space via exact rigid Y-rotation + translation `M_i^-1`, so every existing shader draws directly into the shared world clip depth buffer and shared world shadow map with cross-tree shadows!).
  - `ForestTier { Hero, Mid, Far, Culled }` & `TierPolicy`:
    - Purely geometry/screen-size driven (zero species branches!): frustum-cull tree world bounding sphere against camera frustum planes; otherwise project tree world height at camera depth (`projected_height_px = height * pixels_per_metre / depth`):
      - `>= hero_px` (default `240.0 px`): `Hero` (GPU `CurveGpu` + `1.0` / automatic lossless foliage prefix + flowers/organs if present).
      - `>= mid_px` (default `70.0 px`): `Mid` (`StaticWood` `3 cm` cutoff + `0.25` foliage prefix + flowers/organs if present).
      - `< mid_px`: `Far` (`StaticWood` `6 cm` cutoff + `0.06` foliage prefix).
    - Also allow explicit tier override (`Option<ForestTier>`) for deterministic testing and measurement.

### R3 — `ForestRenderer` shared-pass multi-tree rendering & spatial wind

- `ForestRenderer`:
  - Owns ONE `Gpu`, ONE shared `Scene` (sky + ground + uniform layout), ONE shared `Shadow` (`2048×2048` depth map fitted to the combined world `Bounds` of all placed trees!), ONE shared `CurveDraw` (wood pipelines), ONE shared `Foliage` pipelines (or shared compute/render pipelines compiled ONCE for the whole forest!), ONE shared `WindGpu` layout, and `trees: Vec<ForestTree>`.
  - `ForestRenderer::new(gpu, colour_format)` / `with_samples(...)`
  - `ForestRenderer::add_tree(&mut self, mesh: &TreeMesh, family: &Family, placement: TreePlacement) -> Result<usize>` (pre-computes `wood_mid` + `wood_far` via `Curve::coarse_prefix`, uploads `CurveGpu` for Hero, foliage & organ buffers, and initializes per-tree `WindSolver` + per-tree uniform/light bind groups; invalidates shadow cache and updates combined world bounds).
  - `ForestRenderer::clear(&mut self)`, `len(&self)`, `bounds(&self)`, `set_scene(&mut self, row: SceneRow)`, `set_tier_policy(&mut self, policy: TierPolicy)`, `set_wind_time(&mut self, seconds: f32)` (advances each visible tree's `WindSolver` with upwind-to-downwind gust phase offset from `(position.x, position.z)`!).
  - `ForestRenderer::draw(&mut self, camera, viewport, target) -> ForestStats` and `draw_timed(...)` (records GPU timestamps for surfacing, selection, shadow, and vegetation passes across the whole forest in one frame!).
  - `ForestRenderer::render(&mut self, camera, width, height) -> Result<Still>` (headless PNG capture).
  - **One shared frame sequence:**
    1. Classify every tree (`Hero` / `Mid` / `Far` / `Culled`) and compute combined forest `SunLight`.
    2. For visible `Hero` trees only: fit & run GPU `CurveGpu` surfacing (`Side::Camera` and, when shadow map dirty, `Side::Sun`).
    3. For visible trees (`Hero`, `Mid`, `Far`): run foliage `Select::dispatch` at tier prefix (`None` auto for `Hero`, `Some(0.25)` for `Mid`, `Some(0.06)` for `Far`), plus organ selection for `Hero`/`Mid`.
    4. When shadow map dirty (scene/sun/wind/forest changed): open ONE shared shadow depth pass (cleared once), draw every tree's wood + foliage shadow casters into the shared 2048×2048 shadow map using per-tree `light_group` (`LVP_world * M_i`).
    5. Open ONE shared vegetation render pass (multisampled): draw shared sky + ground once (slot 0 world uniforms), then for every visible tree draw its wood (Hero `CurveGpu` or Mid/Far `StaticWood`), foliage, and organ (if Hero/Mid) using its per-tree `scene_group` (`VP_world * M_i`, `LVP_world * M_i`, local material/reflection/prefix!).
- Zero anatomy words in any `.wgsl` file (`conformance.rs` passes 100%).

### R4 — 8-Tree Unique Mixed Forest Proof, Visual Inspection, GPU Timing, & Gate

- Add GPU integration tests `crates/telperion-render/tests/forest.rs`:
  1. Multi-tree placement & cross-tree depth/shadow sanity (2 trees side by side: distinct non-empty pixel regions, combined bounds, ground shadows from both).
  2. Frustum culling & tier transitions: camera near → mid → far → turned away transitions trees cleanly across `Hero → Mid → Far → Culled` and updates `ForestStats`.
  3. 8-tree unique mixed grove (2 oaks, 2 beeches, 2 spruces, 2 birches, 8 distinct seeds) renders cleanly both calm and under wind (`wind_strength = 0.6`).
- Add example `crates/telperion-render/examples/forest_grove.rs` that builds an **8-tree unique mixed grove** (2 Oregon white oaks, 2 European beeches, 2 Norway spruces, 2 Silver birches, unique seeds + world placements + yaw), renders:
  - Close/mid establishing view (`1280×720`, showing Hero + Mid + Far tiers together with cross-tree shadows!),
  - Wide grove view (`1280×720`, all 8 trees visible in one frame),
  - Wind-gust comparison pair (`t = 0.0 s` vs `t = 1.8 s`),
  - And measures 1080p RTX 3080 GPU timings (`draw_timed`) comparing **all-Hero** vs **tiered LOD (`Hero + Mid + Far`)** on the exact same 8 unique trees!
- Host inspects EVERY rendered forest still PNG directly with `read_file`.
- Codex review (`SHIP`) + full local CI gate (`scripts/gate.py` `gate: green`).
