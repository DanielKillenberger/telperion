# Conifer Distance LOD Optical-Area & Slender-Envelope Coverage — Result

Spec: [conifer-distance-lod-coverage.md](../../specs/conifer-distance-lod-coverage.md)

## Outcome

Fixed the Norway spruce (and general composite conifer shoot) distance fade-to-brown defect in both standalone (`Renderer` / Tree Studio) and forest (`ForestRenderer` / Grove & Landscape) with zero species branches, zero new catalogue parameters, and zero wire-rank changes.

1. **Conifer mid-LOD (`Level 1`) optical-area conservation (`spray.rs`, `spray_lod.rs`):** Changed `mid_needles` stride from `i % 4 == 0` (36 needles, 288 tris) to `i % 3 == 0` (48 needles, 384 tris) and derived the lateral width boost directly from `count_ratio * (fine_area / coarse_area)` (conserving both needle count and 2-ring vs 1-ring coarse topology, clamped cleanly to the fine shoot AABB). `Level 1` optical-area ratio rose from **0.285 (−71.5%)** to **1.115** of `Level 3`, and projected silhouette ratios rose from **0.320–0.379** to **0.890–1.041** across side, 45° oblique, and top views.
2. **Conifer far-LOD (`Level 0`) silhouette & analytic switch deviation (`spray_lod.rs`):** Kept `Level 0` at **8 triangles** (two crossed tapered planes, strictly inside fine AABB), centered each plane on the woody twig axis `(0, y, 0)`, sized half-widths from `1.30 * fine_opt_area` weighted by `(span_x / span_z)^0.25` (reducing side bloat from `2.441×` to `2.039×`, `45°` to `1.460×`, with `97.1–98.6%` central twig occlusion), and replaced `far_dev = 0.5 * max(span_x, span_z)` (`0.016614 m`) with the exact elliptical crossed-plane Hausdorff deviation `rx * rz / sqrt(rx^2 + rz^2)` (`0.008205 m`) with `mid_dev = max(0.35 * far_dev, 2.5 * coarse_dev)` (`0.002872 m`). `Level 0` now takes over at **21.4 m** (standalone `0.50 px`) and morphs over **15.3–30.6 m** (forest `0.70–0.35 px`), before individual mid needles drop below pixel centers.
3. **Continuous slender-element thinning (`select/frame.rs`, `select.rs`, `scene.rs`, `select.wgsl`, `foliage.wgsl`):** Added `frame::thin_radius(element)` (`R * s * (0.60 + 0.40 * s)` where `s = (e1 / R).clamp(0, 1)`, floored above `2.2 * d0` capped at `R` so thinning never bounces a coarsest-level leaf back to a finer LOD). Compact broadleaves (`e1 >= R`: Ordinary, Oregon white oak, European beech, Telperion, Laurelin) keep `thin_radius == sphere.w` bit-for-bit; `sphere.w` remains the true frustum-culling radius in `select.wgsl`; and slender conifer shoots maintain **1.32 px** minor-axis span (`0.91 px` `Level 0` plane width) at 50–300 m+ with exact `kept * enlarge^2 = 1.000` crown optical-area conservation (up from **0.39 px / 0.27 px** subpixel dropout).

## Before / After Measurements (Norway Spruce, age 20, seed 1)

### 1. LOD Optical Area, Projected Silhouette & Woody Twig Axis Coverage

Measured by `pipeline::grow::spray_lod_tests::conifer_lod_conserves_optical_area_and_projected_silhouette` on a `96 × 256` orthographic grid spanning the fine shoot AABB (`e = [0.0189, 0.0332, 0.1684] m`, `2R = 0.1695 m`, `L3 opt = 21.56 cm²`, `L3 sil = 15.83 / 15.68 / 12.55 cm²` for side / 45° / top):

| Level | Tris (Before → After) | Deviation m (Before → After) | Optical Ratio vs L3 (Before → After) | Side Silhouette Ratio (Before → After) | 45° Silhouette Ratio (Before → After) | Top Silhouette Ratio (Before → After) | Twig Axis Cover Side / 45° / Top (Before → After) |
|---|---:|---:|---:|---:|---:|---:|---:|
| L0 (far) | 8 → 8 | 0.016614 → 0.008205 | 0.895 → 0.836 | 2.441 → 2.039 | 1.742 → 1.460 | 1.750 → 1.939 | 98.3 / 95.5 / 92.5% → 98.6 / 98.6 / 97.1% |
| L1 (mid) | 288 → 384 | 0.004984 → 0.002872 | **0.285 → 1.115** | **0.320 → 0.890** | **0.347 → 0.931** | **0.379 → 1.041** | **24.8 / 22.1 / 39.4% → 63.8 / 69.8 / 80.2%** |
| L2 (coarse) | 1,192 → 1,192 | 0.000678 → 0.000678 | 0.699 → 0.699 | 0.726 → 0.726 | 0.737 → 0.737 | 0.742 → 0.742 | 51.5 / 46.6 / 68.1% → 51.5 / 46.6 / 68.1% |
| L3 (fine) | 2,336 → 2,336 | 0.000000 → 0.000000 | 1.000 → 1.000 | 1.000 → 1.000 | 1.000 → 1.000 | 1.000 → 1.000 | 59.8 / 50.4 / 76.4% → 59.8 / 50.4 / 76.4% |

### 2. Multi-Distance Screen-Space Green-vs-Wood Coverage (45° Oblique, 1080p, 45° FOV, `ppm = 1303.7 px/m`)

Measured by `spray_lod_tests::conifer_distance_sweep_avoids_mid_lod_brown_cliff` (phase-averaged raster hit expectation against exact `ribbon.wgsl` 1.2 mm woody twig ribbon, unthinned `scale = 1.0`):

| Distance | Standalone LOD (Before → After) | Standalone Green px (Before → After) | Standalone Green Share (Before → After) | Forest LOD (Before → After) | Forest Green px (Before → After) | Forest Green Share (Before → After) |
|---:|---|---:|---:|---|---:|---:|
| 5 m | L2 → L2 | 78.38 → 78.75 | 78.1% → 78.2% | L2 → L2 | 78.38 → 78.75 | 78.1% → 78.2% |
| 15 m | L1 → L1 | **4.25 → 10.94** | **27.6% → 66.4%** (L3: 66.6%) | L2 → L1 | **8.25 → 10.94** | **50.6% → 66.4%** (L3: 66.6%) |
| 30 m | L1 → L0 | **1.25 → 4.50** | **32.3% → 94.1%** | L1 → L1 | **1.25 → 2.67** | **32.3% → 64.5%** (L3: 63.5%) |
| 50 m | L0 → L0 | 1.88 → 1.72 | 100.0% → 100.0% | **L1 → L0** | **0.12 → 1.72** | 100.0% → 100.0% |
| 100 m | L0 → L0 | 0.44 → 0.50 | (see thinned table below) | L0 → L0 | 0.44 → 0.50 | (see forest cluster table below) |

### 3. Standalone Thinning & Slender Far-Distance Width (`select::frame::tests`, 1080p, 45° FOV)

Measured by `select::frame::tests::thin_radius_keeps_broadleaves_exact_and_prevents_conifer_subpixel_dropout` (`sphere.w = 0.0848 m` vs `thin_radius = 0.0251 m`, `kept * enlarge^2 = 1.000` at every distance):

| Distance | Old LOD / Kept | Old Shoot `e1` / `L0w` | New LOD / Kept / Enlarge | New Shoot `e1` / `L0w` | Crown Optical Area |
|---:|---|---:|---|---:|---:|
| 5 m | L2 / 1.000 | 8.66 px / 5.98 px | L2 / 1.000 / 1.00× | 8.66 px / 5.98 px | 1.000 |
| 15 m | L1 / 1.000 | 2.89 px / 1.99 px | L1 / 1.000 / 1.00× | 2.89 px / 1.99 px | 1.000 |
| 30 m | L0 / 1.000 | 1.44 px / 1.00 px | L0 / 1.000 / 1.00× | 1.44 px / 1.00 px | 1.000 |
| 50 m | L0 / 1.000 | 0.87 px / 0.60 px | L0 / 0.430 / 1.53× | **1.32 px / 0.91 px** | 1.000 |
| 100 m | L0 / 1.000 | **0.43 px / 0.30 px** | L0 / 0.107 / 3.05× | **1.32 px / 0.91 px** | 1.000 |
| 200 m | L0 / 0.305 | **0.39 px / 0.27 px** | L0 / 0.027 / 6.10× | **1.32 px / 0.91 px** | 1.000 |
| 300 m | L0 / 0.136 | **0.39 px / 0.27 px** | L0 / 0.012 / 9.15× | **1.32 px / 0.91 px** | 1.000 |

### 4. Forest Selector & Morton Cluster Coverage (`forest::foliage_select::tests`, 1080p, 45° FOV)

Measured by `forest::foliage_select::tests::forest_conifer_distance_coverage_stays_continuous_across_5_to_200_metres` (`TierPolicy::default()`, `DEFAULT_RESIDENT_PREFIX = 0.30`, `comp_scale = 1.83×`):

| Distance | Bucket LOD (Morph) | Active Cluster Tier | `prefix_mod` | Effective Scale | Projected `L0w` |
|---:|---|---|---:|---:|---:|
| 5 m | L2 (0.00) | L0 (1) | 1.00 | 2.12× | 12.67 px |
| 15 m | L1 (0.00) | L0 (1) | 0.66 | 2.12× | 4.22 px |
| 30 m | L1 (0.91 → L0) | L0 (1) | 0.41 | 2.12× | 2.11 px |
| 50 m | L0 (0.00) | L0 (1) | 0.33 | 2.12× | 1.27 px |
| 100 m | L0 (0.00) | L2 (16) | 0.19 | 7.08× | 2.12 px |
| 200 m | L0 (0.00) | L3 (64) | 0.14 | 12.93× | 1.93 px |

### 5. Broadleaf Invariance

- `Ordinary`, `OregonWhiteOak`, `EuropeanBeech`, `SilverBirch`, `DatePalm`, `Telperion`, `Laurelin` all stay out of the conifer frond path (`ratio <= 7.5` or `cauline_frac == 0.0`), leaving their element geometry and LODs unchanged.
- `Ordinary` (`aspect = 1.78`), `OregonWhiteOak` (`1.51`), `EuropeanBeech` (`1.44`), `Telperion` (`1.79`), and `Laurelin` (`1.86`) keep `thin_radius == sphere.w` exactly (`< 1e-6`). `SilverBirch` (`2.57`) and `DatePalm` (`8.20`) stay unthinned (`kept = 1.0`, `enlarge = 1.0`) at whole-tree distances (`<= 70 m`) and benefit from continuous minor-axis protection past 75–106 m.

## Verification & Local GPU Exclusion

- **Local host GPU exclusion (honest gap):** Local NVIDIA Vulkan ICD on this host is unavailable until desktop reboot (`Gpu::request` returns `Parent device is lost`). Per host instructions, `gno-serve.service` was NOT paused and local Vulkan GPU tests were NOT run. Visual/GPU verification is backed by deterministic CPU optical-area + multi-distance raster/projection proofs, `naga` WGSL validation + storage-limit checks, `compile_size` expression ceiling, `forest::arena::morph` disjoint geomorph endpoint verification, and GitHub Actions CI.
- **Checks run locally:**
  - `cargo test --profile ci -p telperion-core --test generation_limit_guard`: 2 passed, 0 failed
  - `cargo test --profile ci -p telperion-render --lib compile_size`: 2 passed, 0 failed
  - `cargo test --profile ci -p telperion-core --lib -- spray_lod_tests uncapped_tests attachment_tests pipeline::foliage::`: 74 passed, 0 failed (`attachment_tests` max gap `0.00000 mm`, 0 outside across all presets)
  - `cargo test --profile ci -p telperion-render --lib -- shader_tests select::frame select::tests::the_levels_share select::tests::the_grid_is_flat select::tests::automatic_prefix forest::arena::morph forest::arena::cluster forest::foliage_select::tests::smooth_leaf_emergence forest::foliage_select::tests::forest_conifer_distance_coverage scene::frame::tests`: 26 passed, 0 failed
  - `cargo build --profile ci -p telperion-core --no-default-features && cargo test --profile ci -p telperion-core --no-default-features --lib`: 162 passed, 0 failed
  - `cargo test --profile ci -p telperion-wasm`: 15 lib tests + 1 boundary test passed, 0 failed
  - `cargo fmt --all --check`: passed
  - `npm run build`: passed (`Built the Wasm; the family metadata was current.`)
  - `node scripts/artifact-budgets.mjs`: passed (`dist/telperion.wasm` = `1,053,958` bytes vs ceiling `1,338,000`; growth path `312,232` Brotli bytes; all JS bundles well under ceilings)
  - `npm run typecheck`: passed (`render:build` + `tsc --noEmit`, 0 errors)
  - `npm test`: 50 test files passed (50), 461 tests passed (461), 0 failed (including native/Wasm byte-identity for `norway-spruce` and all presets)
