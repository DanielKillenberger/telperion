# Result: `unified-streaming-forest-detail-arenas`

- **Spec:** [unified-streaming-forest-detail-arenas.md](../../specs/unified-streaming-forest-detail-arenas.md)
- **Goal:** [unified-continuous-forest-lod-goal.md](../../specs/open/unified-continuous-forest-lod-goal.md) (Child 1 of 3)
- **Base commit:** `1877f9725793babb608be6cbc1d4674a38fafb36` (`master` after PR #176)
- **Verified code commit:** `d92813b617c6bd09f211714333b34075ef25e366`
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

Measured with `forest_flythrough --keyframes` on `d92813b61` (1,024 unique trees, 18,041,181 coarse leaves, 16 concurrent full-detail slots) vs PR #176 baseline (`1877f9725`, 4 Hero slots):

| Component | Baseline (`1877f9725`, 4 Heroes) | Unified (`d92813b61`, 16 Heroes) | Delta |
|---|---:|---:|---:|
| `wood_arena` (`WoodArena` + `ForestCurveArena` + shadow packs) | 245.73 MiB | 368.48 MiB | +122.75 MiB |
| `foliage_arena` (`FoliageArena` + `ForestFoliageSelector` + shadow packs) | 245.73 MiB | 270.53 MiB (`resident=206.27`, `selector=52.05`) | +24.80 MiB |
| `gpu_table` (`ForestGpuTable` + `ForestWindPool`) | 0.54 MiB | 0.69 MiB | +0.15 MiB |
| `hero_pool` (detail pages + `wood_mid_shadow` + `WindGpu` + `organ`) | 2,088.30 MiB (4 slots, ~522 MiB/slot) | **211.31 MiB** (16 slots, ~13.2 MiB/slot) | **-1,876.99 MiB (-89.9%)** |
| `terrain` (valley + creek mirror) | 40.44 MiB | 53.26 MiB | +12.82 MiB |
| `undergrowth` | 4.08 MiB | 4.08 MiB | 0.00 MiB |
| `post` (cinema grade) | 9.89 MiB | 9.89 MiB | 0.00 MiB |
| **Total GPU VRAM** | **2,634.71 MiB** | **918.23 MiB** | **-1,716.48 MiB (-65.1% / -1.68 GiB)** |

Target R5 (`<= 1,200 MiB`, saving `>= 1.4 GiB`): **PASS** (`918.23 MiB`, saving `1.68 GiB` at `4×` the concurrent full-detail tree count).

## 1,024-Tree Valley GPU Performance (`1920×1080@60`)

### 1,560-Frame 1080p60 Real-Time Fly-Through (`--video`)
- **Command:** `telperion-heavy 8 --threads 4 -- cargo run --profile ci -p telperion-render --example forest_flythrough -- --video .flow/evidence/unified-streaming-forest-detail-arenas/raw/flythrough.mp4`
- **Result:** **`14.85 ms` mean GPU (`67 FPS`)**, `p50 15.41 ms`, `p95 19.75 ms`, `max 21.43 ms` (`189` Hero meshes streamed live, `capture wall 52.2 s`).
- Target R5 (`<= 15.5 ms` mean GPU / `>= 64 FPS`): **PASS**.

### 8 Valley Keyframes (`--keyframes`)
Mean across 8 keyframes: **`14.46 ms` (`69.2 FPS`)**, `31–64` draw calls, `15–16` active full-detail trees at every keyframe:

| Keyframe | `t` (s) | H / M / F / C | Draws | GPU ms (`veg + sel + shd + srf`) |
|---:|---:|---:|---:|---:|
| 0 | 0.5 | 16 / 49 / 562 / 397 | 31 | 10.871 (`7.56 + 0.43 + 1.47 + 1.40`) |
| 1 | 4.0 | 16 / 79 / 422 / 507 | 40 | 9.317 (`7.78 + 0.07 + 1.46 + 0.00`) |
| 2 | 8.0 | 15 / 94 / 279 / 636 | 46 | 19.177 (`15.81 + 0.65 + 1.77 + 0.94`) |
| 3 | 11.5 | 16 / 103 / 192 / 713 | 53 | 19.045 (`17.04 + 0.08 + 1.93 + 0.00`) |
| 4 | 14.5 | 16 / 103 / 160 / 745 | 52 | 16.098 (`12.59 + 0.65 + 1.93 + 0.93`) |
| 5 | 17.5 | 16 / 85 / 204 / 719 | 51 | 14.412 (`12.40 + 0.08 + 1.93 + 0.00`) |
| 6 | 20.5 | 16 / 81 / 121 / 806 | 64 | 16.013 (`12.71 + 0.68 + 1.82 + 0.81`) |
| 7 | 24.5 | 16 / 82 / 217 / 709 | 38 | 10.761 (`7.57 + 0.47 + 2.02 + 0.70`) |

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
