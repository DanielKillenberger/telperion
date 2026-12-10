---
id: continuous-view-evaluated-forest-foliage
title: Continuous view-evaluated forest foliage and seamless Mid-to-Hero continuity
after: [fast-valley-startup-and-lazy-bearer-streaming]
---

## Goal

Eliminate visible LOD pop-in across Telperion's live forest (`landscape.html` and native `ForestRenderer`) by moving `Mid`/`Far` foliage onto a continuous GPU view-evaluated selection & smooth-emergence pipeline (mirroring `ForestCurveArena`) and closing the `Mid ↔ Hero` visual cliff — with zero impostors, zero archetype cloning, and zero species branches — while maintaining real-time 60+ FPS (`<= 15.5 ms` mean GPU at 1080p60) and staying within the current GPU memory footprint (`<= 2,635 MiB` on the 1,024-tree valley).

## Acceptance Criteria

- **R1 (Shared GPU view-evaluated foliage selection & multi-level `ElementBucket` LOD) [inferred]:**
  - Replace the blind index-copy `pack_foliage` pass (`crates/telperion-render/src/shaders/forest_pack.wgsl:33-47`) for `Mid`/`Far` vegetation draws with a shared GPU view-evaluated foliage compute pass:
    - Per leaf: perform 6-plane camera frustum culling (padded for wind sway and enlarged leaf sphere), compute continuous screen-space `dist_keep = leaf_kept(2.0 * reach * ppm / depth)` and `kept = clamp(min(prefix_keep, dist_keep), 1e-4, 1.0)`, and cull off-screen or zero-weight leaves in compute before rasterization.
    - Expose all `element.levels` index ranges and geometric deviations from `ElementBucket` (reusing the `element.level_indices` already uploaded to `BucketGpu::indices` in `crates/telperion-render/src/forest/arena/foliage.rs:57-68`) and select the coarsest level with `deviation * drawn_scale * pixels < 0.5` per leaf, emitting indirect draw arguments per `(bucket, level)` for steady (`foliage_plain`) and fading (`foliage_plain_fade`) passes so nearby `Mid` leaves match `Hero` silhouette fidelity automatically.
    - Respect `maxStorageBufferBindingSize` / `maxBufferSize` with named `RenderError::Oversize` refusal, `atomicMin` capacity clamping, and async capacity feedback growth (matching `ForestCurveArena`), with zero artificial tree or leaf caps.
- **R2 (Pop-free continuous leaf emergence across `Far → Mid → Hero`):**
  - Eliminate binary single-frame leaf snapping in both `forest_foliage.wgsl` (`Mid`/`Far`) and `foliage.wgsl` (`Hero`) by ramping each leaf smoothly over a finite transition band in rank space (`r` from normalized stratified rank / `leaf_draw_rank`) as `kept` crosses `r`: emerging leaves scale continuously from `0 → scale_inv` (with area-preserving scale normalization across active leaves so total projected canopy area stays invariant).
  - Approaching or receding continuously across `Far → Mid → Hero` produces no single-frame leaf snap at `1.8×–12.9×` enlarged scale.
- **R3 (Seamless `Mid ↔ Hero` handoff: wind alignment & streaming Hero continuity):**
  - Align `Mid` and `Hero` wind poses across `hero_blend` crossfades (blending `Hero` hierarchical `WindSolver` displacement from the tree's `FarWindState` 1-cantilever pose at `hero_blend = 0` to full hierarchical displacement at `hero_blend = 1`) so crossfading trunks, limbs, and leaves overlap spatially under wind with zero double-vision ghosting.
  - Tune `HeroPool` residency (`max_heroes`) and `harness/landscape.tsx` / `crates/telperion-render/src/forest/streaming.rs` prewarm concurrency so dense-grove passes do not thrash/evict foreground trees mid-shot or arrive at `hero_px` before refinement completes, within the frame and VRAM budgets.
- **R4 (Quantitative pop-in regression test & unit tests) [inferred]:**
  - Reproduce first on an 8-tree forest (`AGENTS.md`, "Small before large"): add a deterministic temporal-continuity probe/test stepping the camera smoothly across `Far → Mid → Hero` (with wind active, covering Hero promotion and eviction) and asserting measurable reduction in single-frame silhouette/luminance jump (`p95` and `max` frame-to-frame delta) vs `master` (`a611a38d6`).
  - Add unit/GPU tests verifying per-leaf frustum culling, multi-level `ElementBucket` level selection, smooth emergence scaling (`0 → scale_inv`, area preservation, zero NaNs), named `RenderError::Oversize` refusal, and wind-aligned `Mid ↔ Hero` handoff.
- **R5 (Performance, VRAM, browser Wasm, & visual proof) [inferred]:**
  - On the 1,024-tree valley (`forest_flythrough --keyframes` and `--video` at `1920×1080@60`): sustain `<= 15.5 ms` mean GPU (`>= 64 FPS`; target faster than `11.88 ms` keyframe baseline via compute leaf culling), keep total GPU VRAM `<= 2,635 MiB` (recording foliage arena + transient selector memory breakdown in `RESULT.md`), and verify `npm run render:build` compiles with 0 warnings for `landscape.html`.
  - Visually inspect consecutive approach stills across `Far → Mid → Hero` plus valley keyframes (smooth canopy fill-in, zero missing foliage, zero wind ghosting, zero seams), pass Codex review (`telperion-heavy 8 --threads 2`), and pass `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`.

## Boundaries

- Zero impostors, zero archetype cloning, zero species/anatomy branches in `telperion-render` or `.wgsl` shaders.
- Does not change `telperion-core` botanical growth laws or single-tree `Renderer` visual fidelity (`conformance` and `wind_motion` tests stay green).
- Keeps `set_terrain(None)` flat-ground rendering, cached shadow maps, and planar creek reflections intact.
- Does not introduce any artificial tree, leaf, or shoot cap (`generation_limit_guard` stays green).

## Decision Context

Audited `master` (`a611a38d6`) after PR #175 merged and owner reported visible pop-in in `landscape.html` looked similar to before:

- **`ForestCurveArena` only eliminated the `Far ↔ Mid` wood mesh snap:** Wood VRAM dropped `551.57 → 245.73 MiB` (`-55.4%`) and 1,024-tree valley startup dropped `28.9 → 13.6 s` (`2.13×`), but foliage and the `Mid ↔ Hero` transition were untouched.
- **Verified binary leaf popping in `forest_pack.wgsl` + `forest_foliage.wgsl`:** `pack_foliage` (`crates/telperion-render/src/shaders/forest_pack.wgsl:33-47`) copies `0..job.count` indices unconditionally; `forest_foliage.wgsl:159-167` scales kept leaves by `1.0 / sqrt(kept)` (`1.83×` at `mid_prefix = 0.30`, `3.54×` at `far_prefix = 0.08`, `12.9×` at `horizon_prefix = 0.006`) and drops leaves with a hard boolean (`dropped = keep_ratio < 1.0 && leaf_draw_rank(words) >= keep_ratio`).
- **Verified unused multi-level element geometry in `ElementBucket`:** `crates/telperion-render/src/forest/arena/foliage.rs:52-68` already uploads full `element.level_indices` to `BucketGpu::indices`, yet batched `Mid`/`Far` draws only bind `coarsest_range`, causing a silhouette step when Hero `select.wgsl:153-158` takes over.
- **Verified `Mid ↔ Hero` cliff & wind mismatch:** `harness/landscape.tsx:268` sets `setTierPolicy(4, 380, 150, 0.3, 0.08)` with max `2` concurrent Hero worker refinements (`landscape.tsx:316`) from `prewarm = 0.68`; during `hero_blend` 4×4 Bayer screen-door crossfades (`common.wgsl:511`), `Mid` uses 1-cantilever `FarWindState` (`forest_foliage.wgsl:170-178`) while `Hero` uses hierarchical `WindSolver` (`foliage.wgsl`), causing spatially offset double-vision under wind.
- **Foliage dominates remaining VRAM:** On the 1,024-tree valley, `FoliageArena` (`DEFAULT_RESIDENT_PREFIX = 0.30`) accounts for `> 80%` (`~2.1+ GiB`) of the `2,634.52 MiB` total GPU footprint. Compressing or lowering resident foliage memory for distant-only trees can be explored inside R5 if it stays clean and zero-pop, or split into a follow-up spec if it touches core shoot/cluster encoding.

## Open Questions

None blocking — R1–R5 can start immediately against `master` (`a611a38d6`).
