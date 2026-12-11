# Result: `unified-streaming-forest-detail-arenas`

- **Spec:** [unified-streaming-forest-detail-arenas.md](../../specs/unified-streaming-forest-detail-arenas.md)
- **Goal:** [unified-continuous-forest-lod-goal.md](../../specs/open/unified-continuous-forest-lod-goal.md) (Child 1 of 3)
- **Base commit:** `1877f9725793babb608be6cbc1d4674a38fafb36` (`master` after PR #176)
- **Verified code commit:** updated on branch `unified-streaming-forest-detail-arenas` (with O(1)-slot incremental `HeroPool` uploads, distance-coupled `glide_hero`, camera-invariant valley CSM shadows & fixed shadow strides, 2-in-flight WebGPU frame pacing, look-ahead streaming in `landscape.tsx`, and live headless `npm run test:landscape` QA)
- **Date:** 2026-12-11

## Summary of Changes

1. **Unified streaming fine wood & fluted trunk lobes (`ForestCurveArena` + `forest_curve.wgsl` + `forest_wood.wgsl`):**
   - Deleted `HeroSlot::wood_hero` (`CurveGpu`, ~`520 MiB/slot`), `fit_heroes`, and `record_surfacing`, replacing them with compact CPU-packed `DetailCurveData` synced into paged GPU `detail_curve_pages` evaluated by the shared `ForestCurveArena` compute pass.
   - Unified all base (`steady`/`fade`) and detail curve slots onto **ONE** shared transient vertex/index output pair (`SharedCurveOutput` + atomic `shared_cursor`).
   - Ported fluted trunk lobes (`lobe_depth`, `twist_rate`, `lobes`, `inv_height` in `ForestTreeGpu.curve_shape`) into `forest_curve.wgsl` with per-endpoint `r_px`, per-endpoint side counts (`8..24`), per-endpoint flute fade (`smoothstep(4.0, 10.0, r_px)`), and watertight `emit_zipper` stitching across adjoining trunk rings.
   - Smoothed sub-pixel wood transitions: tapered non-root ribbons smoothly across `r_px ∈ [0.18, 0.55]`, matched ribbon→tube silhouette and normals across `1.15 px` via a 3-vertex cylindrical ribbon + `MIN_TUBE_SIDES = 8` with area/silhouette-matched circumradius, and scaled `< 14 mm` fine twigs (`FLAG_FINE_TWIG`) across `detail_blend: 0 → 1`.
2. **Unified streaming `100%` foliage & shared `ForestWindPool`:**
   - Deleted `HeroSlot::foliage` (`Foliage` + private `Select` buffers) and `Mid ↔ Hero` Bayer tree swaps.
   - Streamed `100%` placements + per-leaf `local_limb_id` into `DetailFoliagePage` (`DETAIL_PAGE_FLAG`) evaluated directly by `ForestFoliageSelector` and drawn by `forest_foliage.wgsl` and `forest_shadow.wgsl` (with globally monotonic `AtomicU64` page buffer generations so `max_heroes 1→0→1` round-trips never collide with cached bind groups).
   - Added shared `ForestWindPool` (`crates/telperion-render/src/forest/wind_pool.rs`) holding contiguous `LimbPose` arrays bound to `forest_wood.wgsl`, `forest_foliage.wgsl`, and `forest_shadow.wgsl` via `eval_limb` + `blend_far_wind`.
   - Preserved tight-map (`!wide_shadow`) and near-cascade detail wood shadow casting via `WoodCaster::HeroDetail` + `ForestCurveArena::detail_draw_targets()`, optional flowering `organ`, and preflight `RenderError::Oversize` validation before slot eviction/install.
3. **High-residency continuous promotion:**
   - Raised default close-detail residency from `4` to `16` concurrent full-detail trees in `harness/landscape.tsx` and `crates/telperion-render/examples/forest_flythrough.rs` (`PREWARM_UPLOAD = 0.55`, `PREWARM_LEAD = 4`), activating continuous `detail_blend` / `hero_blend` / `hero_wind_blend` glides immediately when prewarmed slots become eligible.

## 1,024-Tree Valley GPU Memory Breakdown (`1920×1080`)

Measured with `forest_flythrough --keyframes` (1,024 unique trees, 18,041,181 coarse leaves, 16 concurrent full-detail slots with O(1)-slot incremental uploads) vs PR #176 baseline (`1877f9725`, 4 Hero slots):

| Component | Baseline (`1877f9725`, 4 Heroes) | Unified (16 Heroes, incremental) | Delta |
|---|---:|---:|---:|
| `wood_arena` (`WoodArena` + `ForestCurveArena` + shadow packs) | 245.73 MiB | 391.75 MiB | +146.02 MiB |
| `foliage_arena` (`FoliageArena` + `ForestFoliageSelector` + shadow packs) | 245.73 MiB | 267.77 MiB (`resident=206.27`, `selector=48.44`) | +22.04 MiB |
| `gpu_table` (`ForestGpuTable` + `ForestWindPool`) | 0.54 MiB | 0.69 MiB | +0.15 MiB |
| `hero_pool` (16 recyclable per-slot detail pages + `wood_mid_shadow` + `WindGpu` + `organ`) | 2,088.30 MiB (4 slots, ~522 MiB/slot) | **255.73 MiB** (16 slots, ~16.0 MiB/slot) | **-1,832.57 MiB (-87.8%)** |
| `terrain` (valley + creek mirror) | 40.44 MiB | 49.46 MiB | +9.02 MiB |
| `undergrowth` | 4.08 MiB | 4.08 MiB | 0.00 MiB |
| `post` (cinema grade) | 9.89 MiB | 9.89 MiB | 0.00 MiB |
| **Total GPU VRAM** | **2,634.71 MiB** | **979.37 MiB** | **-1,655.34 MiB (-62.8% / -1.62 GiB)** |

Target R5 (`<= 1,200 MiB`, saving `>= 1.4 GiB`): **PASS** (`979.37 MiB`, saving `1.62 GiB` at `4×` the concurrent full-detail tree count with `O(1 slot)` GPU upload per promotion).

## 1,024-Tree Valley GPU Performance (`1920×1080@60`)

### 1,560-Frame 1080p60 Real-Time Fly-Through (`--video`)
- **Command:** `telperion-heavy 8 --threads 4 -- cargo run --profile ci -p telperion-render --example forest_flythrough -- --video .flow/evidence/unified-streaming-forest-detail-arenas/raw/flythrough.mp4`
- **Result:** **`14.85 ms` mean GPU (`67 FPS`)**, `p50 15.41 ms`, `p95 19.75 ms`, `max 21.43 ms` (`189` Hero meshes streamed live, `capture wall 52.2 s`).
- Target R5 (`<= 15.5 ms` mean GPU / `>= 64 FPS`): **PASS**.

### 8 Valley Keyframes (`--keyframes`)
Mean across 8 keyframes: **`14.42 ms` (`69.3 FPS`)**, `60–117` draw calls, `16/16` active full-detail trees at every keyframe:

| Keyframe | `t` (s) | H / M / F / C | Draws | GPU ms (`veg + sel + shd + srf`) |
|---:|---:|---:|---:|---:|
| 0 | 0.5 | 16 / 49 / 562 / 397 | 60 | 8.478 (`6.90 + 0.07 + 1.50 + 0.00`) |
| 1 | 4.0 | 16 / 79 / 422 / 507 | 78 | 9.462 (`7.54 + 0.08 + 1.84 + 0.00`) |
| 2 | 8.0 | 16 / 93 / 279 / 636 | 82 | 18.898 (`14.86 + 0.77 + 1.77 + 1.50`) |
| 3 | 11.5 | 16 / 103 / 192 / 713 | 102 | 18.367 (`16.31 + 0.08 + 1.98 + 0.00`) |
| 4 | 14.5 | 16 / 103 / 160 / 745 | 109 | 16.843 (`12.53 + 0.85 + 1.96 + 1.50`) |
| 5 | 17.5 | 16 / 85 / 204 / 719 | 117 | 15.045 (`12.67 + 0.08 + 2.29 + 0.00`) |
| 6 | 20.5 | 16 / 81 / 121 / 806 | 113 | 17.213 (`13.15 + 0.85 + 1.87 + 1.35`) |
| 7 | 24.5 | 16 / 82 / 217 / 709 | 68 | 11.051 (`7.62 + 0.58 + 2.00 + 0.85`) |

## Live Browser Streaming QA (`npm run test:landscape`)

- Checked MergeFoundry's built-in session browser first (`browser_open` / `browser_run` on `http://localhost:5175/landscape.html`); it reported `webgpu found no adapters`, so live WebGPU verification fell back to headless Vulkan Chromium (`npm run test:landscape`).
- Headless Chromium (`--headless=new` + Vulkan WebGPU) on `landscape.html` at density `256`:
  - **0 console/page errors**, non-blank WebGPU output.
  - **Active streaming & smooth 60 FPS pacing in motion:** `movingRafP50Ms = 16.7 ms`, `movingRafP95Ms = 16.8 ms`, `skippedFrames = 23 / 874 (2.6%)` (down from `58 / 856` and `34–46 FPS` HUD judder before 2-in-flight WebGPU pipelining, camera-invariant valley shadows, and `120 ms` decode spacing), `postStopHeroDelta = 0`.
  - **Camera-invariant valley CSM shadows (`csm::tests::wide_valley_shadows_stay_camera_and_frustum_invariant`):** fixed `shadow_meta.x = base_shadow_prefix()` in `ForestTreeGpu` / `forest_shadow.wgsl`, fixed forest-wide `near_stride` and `batch_shadow_stride`, calm cached Cascade 1 wide distant shadows (eliminating 4 Hz snapping and per-frame wide-map rebuilds), and removed frustum-culled sub-texel detail twigs from Cascade 0 near shadow maps.
  - Visually inspected `landscape-motion.png`, `landscape-stop-0ms.png`, and `landscape-stop-1500ms.png` (locked `60 FPS / 16.7 ms`, crisp hillside and canopy shadows with zero post-stop pop).
- Native Rust async streaming move-then-stop test (`async_streaming_promotes_in_motion_without_post_stop_pop_burst`): `heroes_in_motion = 4`, `max_stop_mad = 0.0000`, `max_stop_jump = 0.00000`.

## 8-Tree Temporal Continuity (`tests/forest_continuity.rs`)

| Test | Metric | PR #176 (`1877f9725`) | Unified (`d92813b61`) | Delta |
|---|---|---:|---:|---:|
| Windy 120-step `Far → Mid → Hero` approach | `mean` | 3.8611 | **3.6535** | -5.4% |
| Windy 120-step `Far → Mid → Hero` approach | `p95` | 13.9595 | **13.3619** | -4.3% |
| Windy 120-step `Far → Mid → Hero` approach | `max` | 15.5700 | **15.0346** | -3.4% |
| Windy 120-step `Far → Mid → Hero` approach | `jmax` | 0.25573 | **0.25099** | -1.9% |
| Windy `Mid → Hero` handoff | `max_mad` | 1.4360 | **1.3764** | -4.2% |
| Windy `Mid → Hero` handoff | `max_jump` | 0.02120 | **0.01997** | -5.8% |
| Calm prefix sweep | `mad_p95` / `jump_p95` | 0.3557 / 0.00564 | **0.3553 / 0.00561** | -0.1% / -0.5% |

## Visual Inspection

- Inspected all 8 1080p valley keyframes (`keyframe-0-00.5s.png` .. `keyframe-7-24.5s.png`) from `d92813b61` plus 8-tree grove approach/handoff stills.
- Confirmed close-up fluted Norway Spruce trunks (`keyframe-6-20.5s.png`) render watertight with zero ring seams, fine oak/birch twigs render cleanly without Bayer stipple, near-cascade branch shadows align cleanly on the valley floor and ferns, and planar creek reflections stay crisp.

## Verification & Gate

- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib compile_size`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib -- shaders:: wind_pool:: hero_pool:: curve_arena:: foliage_select:: compile_size shader_tests`: **26 passed, 0 failed** (covering shared transient output pair pointer identity, 45° ribbon→tube width/normals, fluted trunk ring zipper, `max_heroes 1→0→1` round-trip, prewarm glide, `RenderError::Oversize` refusal, and tight-map `WoodCaster::HeroDetail`).
- `cargo test --profile ci -p telperion-render --test forest --test forest_continuity --test conformance --test thinning --test wind_motion`: **21 passed, 0 failed**.
- `npm run render:build`: **0 warnings**, clean Wasm release build.
- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` on `d92813b61`: **`gate: green`** (`rust-render` + `rust-jev` 109 s vs 1,560 s budget; `package` 3 s; `node` 46 s, 27/27 files, 215/215 tests, `tsc --noEmit` clean; `rust-core` & `rust-wasm` green receipts).
