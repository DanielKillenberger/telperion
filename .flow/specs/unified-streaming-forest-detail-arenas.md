---
id: unified-streaming-forest-detail-arenas
title: Unified streaming forest detail arenas and single-pipeline wood, foliage, and wind
after: [continuous-view-evaluated-forest-foliage]
goal: unified-continuous-forest-lod-goal
---

## Goal

Eliminate the `Mid ↔ Hero` dual-renderer cliff and the `~2,088 MiB` 4-slot monolithic `HeroPool` in `ForestRenderer` by streaming close-up fine wood (`< 14 mm` twigs + fluted trunk lobes), full `100%` foliage placements, and compact hierarchical wind tables directly into the shared view-evaluated GPU forest arenas (`ForestCurveArena`, `FoliageArena`, `ForestFoliageSelector`, and `ForestWindPool`), while smoothing `forest_curve.wgsl` sub-pixel branch fade-in and ribbon-to-tube transitions — so every tree renders through one continuous GPU pipeline from horizon to close-up with zero Bayer tree swaps, `>= 16` concurrent full-detail trees, and `< 1,200 MiB` total 1,024-tree valley VRAM.

## Acceptance Criteria

- **R1 (Unified streaming fine wood & fluted trunk lobes in `ForestCurveArena`):**
  - Replace `HeroSlot::wood_hero` (`CurveGpu`, `~450–520 MiB/slot`) with compact recyclable detail-slot curve buffers (`points`: 32 B/pt + `segments`: 16 B/seg carrying `local_limb_id` and fine-twig flag) evaluated by the shared `forest_curve.wgsl` compute pass into `ForestCurveArena`'s single transient vertex/index buffer pair.
  - Port `curve_emit.wgsl`'s fluted trunk cross-section formula (`lobe_depth`, `twist_rate`, `lobes`, `inv_height` in `ForestTreeGpu`) into `forest_curve.wgsl`, scaling fluting amplitude smoothly from `0 → lobe_depth` as projected segment radius `r_px` grows (so close-up trunks preserve full fluted bark with zero snap) and raising close-up `sides` smoothly up to `24` (still bounded by storage buffer limits and `atomicMin` capacity clamping with `RenderError::Oversize` refusal).
  - Eliminate hard wood pop-in in `forest_curve.wgsl`: smoothly taper ribbon width from `0` across `r_px ∈ [0.18, 0.55]` instead of binary culling at `0.28 px`, match ribbon width/shading cleanly at the `1.15 px` ribbon→tube boundary, and ramp streamed `< 14 mm` fine twig radius smoothly across a per-tree `detail_blend: 0 → 1` glide when a detail slot activates (zero Bayer screen-door wood crossfade).
- **R2 (Unified streaming `100%` foliage & shared `ForestWindPool`):**
  - Replace `HeroSlot::foliage` (`Foliage` + per-slot `Select` scratch buffers) with compact recyclable detail-slot placement buffers (`100%` packed `Leaf` array + per-leaf `local_limb_id` `u32` array, `~1–4 MiB/slot`) evaluated directly by the shared `ForestFoliageSelector` compute pass and drawn by `forest_foliage.wgsl` — deleting the separate Hero camera foliage draw path and `Mid ↔ Hero` Bayer tree swaps.
  - Add a shared `ForestWindPool` holding compact per-slot hierarchical `LimbPose` arrays (`80 B/limb`) in one storage buffer bound to `forest_wood.wgsl` and `forest_foliage.wgsl`, reusing `wind.wgsl`'s `eval_limb` + `blend_far_wind` with per-tree `(limb_base, limb_count, wind_blend)` in `ForestTreeGpu` so nearby trees ease smoothly (`0 → 1`) from `FarWindState` into full hierarchical sway and back before eviction.
  - Retain optional lightweight per-slot `organ` (flowers/catkins, `None` on non-flowering trees) and compact `wood_mid_shadow` / foliage shadow casting so flowering species (Telperion, Laurelin, SilverBirch) and shadows remain visually complete without regressing standalone `Renderer`.
- **R3 (Continuous distance thinning & high-residency detail streaming) [inferred]:**
  - Raise default close-detail residency in `landscape.tsx` and `forest_flythrough.rs` from `4` to `>= 16` concurrent full-detail trees (`<= 1,200 MiB` total 1,024-tree valley GPU VRAM, down from `2,634.71 MiB`), and promote streamed detail slots as soon as they finish prewarm (`prewarm` line) rather than holding them behind a `380 px` cliff.
  - Drive continuous screen-space foliage keeping (`dist_keep`) seamlessly up to each tree's resident share (`0.30` for coarse trees, smoothly gliding to `1.00` once its detail slot is resident) without a sudden `0.30 → 1.00` screen-door swap at `380 px`.
  - Keep all public `ForestRenderer`, `WebForestRenderer`, `TierPolicy`, `ForestStats`, and `ForestMemory` APIs intact and accurate (`hero_evictions`, `gpu_bytes().hero_pool`, `wanted_heroes`, `submit_hero_mesh`).
- **R4 (Unit, GPU, & 8-tree continuity tests) [inferred]:**
  - Add unit/GPU tests covering: unified `ForestCurveArena` detail-slot packing & fluted trunk tube emission, smooth sub-pixel ribbon taper (`r_px` monotonicity, zero NaNs), shared `ForestWindPool` packing & `blend_far_wind` continuity across wood and foliage, `ForestFoliageSelector` reading detail-slot `100%` placements + `leaf_limbs`, `RenderError::Oversize` refusal, and `HeroPool` slot memory staying orders of magnitude below the old `CurveGpu` footprint.
  - Verify `tests/forest_continuity.rs` (`Far → Mid → Hero` windy approach, windy handoff, calm sweep) and existing `forest`, `conformance`, `thinning`, and `wind_motion` suites pass with equal or lower frame-to-frame jump deltas than PR #176 (`1877f9725`).
- **R5 (1,024-tree valley VRAM, 60+ FPS, browser Wasm, visual proof, & gate) [inferred]:**
  - On the 1,024-tree valley (`forest_flythrough --keyframes` and `--video` at `1920×1080@60`): sustain `<= 15.5 ms` mean GPU (`>= 64 FPS`), demonstrate total GPU VRAM `<= 1,200 MiB` (saving `>= 1.4 GiB` vs `2,634.71 MiB` baseline, with full breakdown recorded in `.flow/evidence/unified-streaming-forest-detail-arenas/RESULT.md`), and verify `npm run render:build` compiles with `0` warnings.
  - Visually inspect close-up fluted trunk + fine-twig + foliage stills and all 8 valley keyframes, pass Codex review (`telperion-heavy 8 --threads 2`), and pass `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`.

## Boundaries

- Does not change `telperion-core` botanical growth laws, `Detail::COARSE` / `Detail::FULL` contracts, or single-tree `Renderer` (`crates/telperion-render/src/lib.rs`, `curve.rs`, `foliage.rs`).
- Hierarchical Morton leaf clustering and `ElementBucket` vertex geomorphing belong to Child 2 (`hierarchical-foliage-cluster-lod`), not here.
- Continuous shadow-stride / shadow-caster redesign belongs to Child 3 (`continuous-shadow-and-valley-proof`); this spec preserves existing shadow quality and alignment.
- Zero impostors, zero archetype cloning, zero species/anatomy branches, zero artificial tree/leaf/segment limits (`generation_limit_guard` stays green).

## Decision Context

Audited `master` (`1877f9725`, immediately after PR #176) on 2026-12-11:
- **Verified `hero_pool` VRAM root cause (`crates/telperion-render/src/curve/target.rs:14-54`, `hero_pool.rs:72-216`):** Each `HeroSlot` allocates a private `CurveGpu` with private `Shared` surfacing scratch buffers (`PER_PIXEL = [4, 12, 10, 32]` at 1080p) plus private `Foliage` scratch buffers — totaling `2,088.30 MiB` (`79%` of the `2,634.71 MiB` valley total) for just `4` Hero slots (`~522 MiB/slot`), while all `1,024` batched trees combined take `491.46 MiB` (`245.73 MiB` wood + `245.73 MiB` foliage).
- **Verified trunk fluting portability (`crates/telperion-render/src/shaders/curve_emit.wgsl:72-82`):** Fluted bark cross-sections are 6 lines of pure trig (`phase = TAU * twist_rate * (along / height)`, `profile = 1 + lobe_depth * cos(lobes * (angle + phase))`, `turn = -lobe_depth * lobes * sin(...)`) needing only 4 floats per tree in `ForestTreeGpu`.
- **Verified coarse/full wood alignment (`crates/telperion-core/src/mesh_detail_tests.rs:69-90`):** `Detail::COARSE` (`>= 14 mm`) and `Detail::FULL` share identical trunk and `>= 14 mm` limb geometry, so upgrading a tree inside `ForestCurveArena` adds `< 14 mm` twigs smoothly without shifting existing limbs or needing Bayer crossfade.
- **Owner decision (2026-12-11):** Port trunk fluting into `ForestCurveArena` and delete `HeroPool` wood (`CurveGpu`) completely for a true one-pipeline design.

## Open Questions

None — all design calls settled with owner on 2026-12-11.
