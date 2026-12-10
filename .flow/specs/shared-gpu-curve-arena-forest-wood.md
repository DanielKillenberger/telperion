---
id: shared-gpu-curve-arena-forest-wood
title: Shared GPU ForestCurveArena for continuous view-evaluated forest wood
after: forest-scene-composition-and-lighting-polish
goal: view-evaluated-continuous-forest-goal
---

## Goal

Replace static CPU-baked `wood_mid` triangles in `ForestRenderer` with a shared resident `ForestCurveArena` and a view-evaluated GPU compute tessellator (`forest_curve.wgsl`) that evaluates all active `Mid`/`Far` trees continuously from camera distance, frustum planes, and screen resolution down to `14 mm` limbs while cutting wood VRAM and sustaining `<= 16.0 ms` mean GPU frame times across the 1,024-tree valley.

## Acceptance Criteria

- **R1 (Resident `ForestCurveArena` & removal of static `wood_mid`):**
  - `crates/telperion-render/src/forest/curve_arena.rs` (plus submodules as needed) packs each tree's `Curve` once during `ForestTree::pack()` into paged GPU storage buffers (`points`: 32-byte `CurvePoint::pack()` records; `segments`: 16-byte `(tree_id, p0, p1, flags)` records with trunk/root flags), keeping structural wood down to `14 mm` (`WOOD_CURVE_MIN_RADIUS = 0.014`, falling back to full curve for saplings) with bounded `<= 4 mm` geometric/radial span simplification and dynamic `sync(&Gpu)`.
  - Paging respects `maxStorageBufferBindingSize` / `maxBufferSize` and refuses single-tree overflows by name (`RenderError::Oversize`) with zero artificial tree or segment caps.
  - Static `wood_mid` baking is removed from `WoodArena` and `ForestTree`; `WoodArena` retains only compact `wood_far` (`WOOD_FAR_MIN_RADIUS = 0.085`, `WOOD_FAR_ERROR_M = 0.11`) for cached shadow maps and planar water reflections.
- **R2 (View-evaluated GPU compute tessellation `forest_curve.wgsl`):**
  - `crates/telperion-render/src/shaders/forest_curve.wgsl` evaluates active `Mid`/`Far` segments in `record_selection_and_pack` (`count_segments`, `scan_local`, `scan_blocks_pass`, `scan_add`, `emit_segments`) using camera eye, 6 frustum planes, and `pixels_per_metre`.
  - Continuous screen-space LOD from projected pixel radius `r_px = max(r0, r1) * ppm / max(d, near)`: frustum-culled or `!is_root && r_px < 0.28` -> culled (`0` verts/indices); `r_px < 1.15` (or root `< 0.28`) -> 2-sided camera-facing tapered ribbon (`4` verts, `6` indices); `r_px >= 1.15` -> tapered tube ring pair with `sides = clamp(u32(round(2.6 * sqrt(r_px))), 4u, 12u)` (`2 * sides` verts wrapping via `(k + 1) % sides`, `6 * sides` indices) and continuous endpoint frames along runs.
  - Outputs exact `VERTEX_FLOATS = 10` local-space vertices and `u32` indices into shared transient buffers plus `DrawIndexedIndirectArgs`, guarding buffer capacity with `atomicMin` clamping and async `Feedback` capacity growth (zero out-of-bounds writes).
  - Steady `Mid`/`Far` trees draw with zero-`discard` Early-Z (`wood_plain`) via `draw_indexed_indirect`, and the 1–2 fading trees draw separately through `wood_plain_fade` only when `!fading.is_empty()`.
- **R3 (Telemetry & shader/code compliance):**
  - `ForestRenderer::gpu_bytes()` (`ForestMemory`) includes all `ForestCurveArena` resident and transient buffer bytes, and `ForestStats` reports accurate draw calls and triangles.
  - Zero forbidden anatomy words in `.wgsl`, zero species/family names in `crates/telperion-render/src/` production code, zero artificial caps, and all shader/compile-size/tint/limit guards pass.
- **R4 (Unit & integration tests):**
  - `curve_arena` unit tests verify empty forest handling, real oak tree packing & GPU compute tessellation, continuous view-dependent detail (closer camera produces strictly more vertices/indices than distant camera), behind-camera culling (`0` indices), and named `RenderError::Oversize` refusal.
  - Existing `telperion-render --lib`, `forest`, `conformance`, `wind_motion`, and `telperion-core --test generation_limit_guard` pass.
- **R5 (VRAM, performance, & visual verification):**
  - `forest_flythrough --keyframes` demonstrates reduced wood VRAM vs static `WoodArena`, `<= 16.0 ms` mean GPU frame time across the 8 keyframes, and inspected stills (`keyframe-0`, `keyframe-2`, `keyframe-5`, `keyframe-7`) show continuous trunks and limbs down to 14 mm with zero missing wood, zero exploded vertices, and zero dark seams.

## Boundaries

- Does not alter `telperion-core`, single-tree `Renderer`, or `set_terrain(None)` correctness.
- Does not introduce impostors, archetype cloning, or species/anatomy branches in `telperion-render`.
- Keeps `WoodArena` `wood_far` for cached shadow maps and planar water reflections, and `HeroPool` `CurveGpu` for Hero trees.
