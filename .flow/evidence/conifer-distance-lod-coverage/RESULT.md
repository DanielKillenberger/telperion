# Conifer Distance LOD Optical-Area & Slender-Envelope Coverage — Result

Spec: [conifer-distance-lod-coverage.md](../../specs/conifer-distance-lod-coverage.md)

## Outcome

Fixed the Norway spruce (and general composite conifer shoot) distance fade-to-brown defect in both standalone (`Renderer` / Tree Studio) and forest (`ForestRenderer` / Grove & Landscape) with zero species branches, zero new catalogue parameters, and zero wire-rank changes.

1. **Conifer mid-LOD (`Level 1`) optical-area conservation (`spray.rs`, `spray_lod.rs`):** Changed `mid_needles` stride from `i % 4 == 0` (36 needles, 288 tris) to `i % 3 == 0` (48 needles, 384 tris) and derived the lateral width boost directly from `count_ratio * (fine_area / coarse_area)` (conserving both needle count and 2-ring vs 1-ring coarse topology, clamped cleanly to the fine shoot AABB). `Level 1` optical-area ratio rose from **0.285 (−71.5%)** to **1.115** of `Level 3`, and projected silhouette ratios rose from **0.320–0.379** to **0.890–1.041** across side, 45° oblique, and top views.
2. **Conifer far-LOD (`Level 0`) 3-plane envelope & analytic switch deviation (`spray_lod.rs`):** Built `Level 0` from **three tapered quads at 0°, 60°, and 120° (6 triangles total, strictly inside fine AABB)** centered over the woody twig axis `(0, y, 0)` and sized analytically from the fine shoot's orthographic X-Y and Z-Y projected silhouettes. This brought `Level 0` projected silhouette parity from bloated **2.441 / 1.742 / 1.750×** down to tight **1.013 / 0.877 / 0.984×** (`L1 → L0` step **1.14× / 0.94× / 0.95×**) with **100.0%** woody twig axis coverage across all three views. Replaced `far_dev = 0.5 * max(span_x, span_z)` (`0.016614 m`) with the analytic 3-plane elliptical Hausdorff deviation `(1/sqrt(2)) * rx * rz / sqrt(rx^2 + rz^2)` (`0.005802 m`) and `mid_dev = max(0.35 * far_dev, 2.5 * coarse_dev)` (`0.002031 m`), transitioning into `Level 0` at **15.1 m** (standalone `0.50 px`) and morphing over **10.8–21.6 m** (forest `0.70–0.35 px`).
3. **Continuous slender-shoot thinning (`select/frame.rs`, `select.rs`, `scene.rs`, `select.wgsl`, `foliage.wgsl`):** Added `frame::thin_radius(element)`. Every element whose coarsest LOD is a nested simplification of its fine mesh (all 7 broadleaf & palm presets: Ordinary, Oregon white oak, European beech, Silver birch, Date palm, Telperion, Laurelin) keeps `thin_radius == sphere.w` bit-for-bit across all distances (`5–300 m`). Composite shoots with a disjoint far volumetric envelope (`levels[0]` disjoint from `indices`, matching `forest/arena/morph.rs`) blend continuously by `section_roundness` toward their coarsest silhouette minor span `e1` (`R * s * (0.75 + 0.25 * s)`, floored above `2.15 * d0` capped at `R` so thinning never bounces `L0` back to `L1`). `sphere.w` remains the true frustum-culling radius in `select.wgsl`. Surviving conifer shoots maintain **0.83 px** `Level 0` width and **90–93%** of ideal projected green pixel area from **30 m through 300 m** (up from **0.12–0.14 px** / subpixel dropout).

## Before / After Measurements (Norway Spruce, age 20, seed 1)

### 1. LOD Optical Area, Projected Silhouette & Woody Twig Axis Coverage

Measured by `pipeline::grow::spray_lod_tests::conifer_lod_conserves_optical_area_and_projected_silhouette` on a `96 × 256` orthographic grid spanning the fine shoot AABB (`e = [0.0189, 0.0332, 0.1684] m`, `2R = 0.1695 m`, `L3 opt = 21.56 cm²`, `L3 sil = 15.83 / 15.68 / 12.55 cm²` for side / 45° / top):

| Level | Tris (Before → After) | Deviation m (Before → After) | Optical Ratio vs L3 (Before → After) | Side Silhouette Ratio (Before → After) | 45° Silhouette Ratio (Before → After) | Top Silhouette Ratio (Before → After) | Twig Axis Cover Side / 45° / Top (Before → After) |
|---|---:|---:|---:|---:|---:|---:|---:|
| L0 (far) | 8 → **6** | 0.016614 → **0.005802** | 0.895 → 0.658 | **2.441 → 1.013** | **1.742 → 0.877** | **1.750 → 0.984** | 98.3 / 95.5 / 92.5% → **100.0 / 100.0 / 100.0%** |
| L1 (mid) | 288 → **384** | 0.004984 → **0.002031** | **0.285 → 1.115** | **0.320 → 0.890** | **0.347 → 0.931** | **0.379 → 1.041** | **24.8 / 22.1 / 39.4% → 63.8 / 69.8 / 80.2%** |
| L2 (coarse) | 1,192 → 1,192 | 0.000678 → 0.000678 | 0.699 → 0.699 | 0.726 → 0.726 | 0.737 → 0.737 | 0.742 → 0.742 | 51.5 / 46.6 / 68.1% → 51.5 / 46.6 / 68.1% |
| L3 (fine) | 2,336 → 2,336 | 0.000000 → 0.000000 | 1.000 → 1.000 | 1.000 → 1.000 | 1.000 → 1.000 | 1.000 → 1.000 | 59.8 / 50.4 / 76.4% → 59.8 / 50.4 / 76.4% |

### 2. Standalone Thinning & Rasterized Green-vs-Wood Coverage (`select::frame::tests`, 45° Oblique, 1080p, 45° FOV)

Measured by `select::frame::tests::thin_radius_keeps_broadleaves_exact_and_prevents_conifer_subpixel_dropout` (and identically by `spray_lod_tests::conifer_distance_sweep_avoids_mid_lod_brown_cliff`, `sphere.w = 0.0848 m` vs `thin_radius = 0.0125 m`): phase-averaged 8×8 pixel-center rasterization for retained `kept` shoots enlarged by `1/sqrt(kept)`, plus exact continuous stratified integration over the full unscaled `ribbon.wgsl` 1.2 mm woody twig ribbon (`fine = true`) for both retained and discarded (`1 - kept`) shoots:

| Distance | Baseline LOD / Green px (Before) | New LOD / Kept / Enlarge | New `L0w` (Old `L0w`) | Expected Green px (Ideal L3 px) | Exposed Wood px | Green Share | Crown Optical Area |
|---:|---|---:|---:|---:|---:|---:|---:|
| 5 m | L2 / 78.38 px (78.1%) | L2 / 1.000 / 1.00× | 2.70 px (2.70 px) | 78.750 px (106.597 px) | 20.035 px | **79.7%** | 1.000 |
| 15 m | **L1 / 4.25 px (27.6%)** | L1 / 1.000 / 1.00× | 0.90 px (0.90 px) | **10.938 px** (11.844 px, 92.3%) | 4.812 px | **69.4%** | 1.000 |
| 30 m | **L1 / 1.25 px (32.3%)** | L0 / 0.294 / 1.84× | **0.83 px** (0.45 px) | **2.746 px** (2.961 px, 92.7%) | 2.402 px | **53.3%** | 1.000 |
| 50 m | L0 / 1.88 px | L0 / 0.106 / 3.07× | **0.83 px** (0.27 px) | **0.988 px** (1.066 px, 92.7%) | 0.249 px | **79.9%** | 1.000 |
| 100 m | L0 / 0.44 px | L0 / 0.026 / 6.15× | **0.83 px** (0.14 px) | **0.247 px** (0.266 px, 92.9%) | 0.067 px | **78.7%** | 1.000 |
| 200 m | **L0 / 0.00 px (dropout)** | L0 / 0.007 / 12.30× | **0.83 px** (0.12 px) | **0.062 px** (0.067 px, 92.5%) | 0.017 px | **78.3%** | 1.000 |
| 300 m | **L0 / 0.00 px (dropout)** | L0 / 0.003 / 18.45× | **0.83 px** (0.12 px) | **0.028 px** (0.030 px, 92.9%) | 0.008 px | **78.3%** | 1.000 |

### 3. Forest Selector, Morphed Geometry & Morton Cluster Raster Coverage (`forest::foliage_select::tests`, 45° Oblique, 1080p, 45° FOV)

Measured by `forest::foliage_select::tests::forest_conifer_distance_coverage_stays_continuous_across_5_to_200_metres` using real `build_morph_bundle` morphed vertices + `build_morton_clusters` + `TierPolicy::default()` (`DEFAULT_RESIDENT_PREFIX = 0.30`, `comp_scale = 1.83×`) and exact continuous stratified integration over the unscaled forest `ribbon.wgsl` 1.2 mm woody twig ribbon (`fine = false`):

| Distance | Baseline Forest LOD / Green px | New Bucket LOD (Morph) | Active Cluster Tier | Effective Scale | Expected Green px (Ideal px) | Exposed Wood px | Green Share |
|---:|---|---|---|---:|---:|---:|---:|
| 5 m | L2 / 78.38 px | L2 (0.15) | L0 (1) | 2.12× | 106.149 px (143.748 px) | 35.508 px | **74.9%** |
| 15 m | L2 / 8.25 px (50.6%) | L1 (0.25) | L0 (1) | 2.12× | **14.049 px** (15.972 px, 88.0%) | 8.648 px | **61.9%** |
| 30 m | **L1 / 1.25 px (32.3%)** | **L0 (0.00)** | L0 (1) | 2.12× | **3.102 px** (3.993 px, 77.7%) | 0.541 px | **85.1%** |
| 50 m | **L1 / 0.12 px (dropout)** | **L0 (0.00)** | L0 (1) | 2.12× | **0.934 px** (1.437 px, 65.0%) | 0.195 px | **82.7%** |
| 100 m | L0 / 0.44 px | L0 (0.00) | L2 (16) | 7.08× | **0.194 px** (0.359 px, 54.0%) | 0.068 px | **74.2%** |
| 200 m | **L0 / 0.00 px (dropout)** | L0 (0.00) | L3 (64) | 12.93× | **0.044 px** (0.090 px, 49.3%) | 0.017 px | **72.1%** |

### 4. Broadleaf & Palm Invariance

- `Ordinary`, `OregonWhiteOak`, `EuropeanBeech`, `SilverBirch`, `DatePalm`, `Telperion`, and `Laurelin` all stay outside the conifer frond path (`ratio <= 7.5` or `cauline_frac == 0.0`), leaving their element geometry and LODs untouched.
- All 7 protected presets keep `thin_radius == sphere.w` (`< 1e-6`) and identical `(level, kept, enlarge)` across `5, 15, 30, 50, 100, 200, 300 m`.

## Verification & Local GPU Exclusion

- **Local host GPU exclusion (honest gap):** Local NVIDIA Vulkan ICD on this host is unavailable until desktop reboot (`Gpu::request` returns `Parent device is lost`). Per host instructions, `gno-serve.service` was NOT paused and local Vulkan GPU tests were NOT run. Visual/GPU verification is backed by deterministic CPU optical-area + multi-distance raster/projection proofs (standalone + morphed forest), `naga` WGSL validation + storage-limit checks, `compile_size` expression ceiling, `forest::arena::morph` disjoint geomorph endpoint verification, and GitHub Actions CI.
- **Checks run locally (post Round-1 review fixes):**
  - `cargo fmt --all --check`: passed
  - `cargo test --profile ci -p telperion-core --test generation_limit_guard`: 2 passed, 0 failed (1 ignored)
  - `cargo test --profile ci -p telperion-render --lib compile_size`: 2 passed, 0 failed (1 ignored)
  - `cargo test --profile ci -p telperion-core --lib -- spray_lod_tests uncapped_tests attachment_tests pipeline::foliage::`: 74 passed, 0 failed
  - `cargo test --profile ci -p telperion-render --lib -- shader_tests select::frame select::tests::the_levels_share select::tests::the_grid_is_flat select::tests::automatic_prefix forest::arena::morph forest::arena::cluster forest::foliage_select::tests::smooth_leaf_emergence forest::foliage_select::tests::forest_conifer_distance_coverage scene::frame::tests`: 26 passed, 0 failed (2 ignored)
  - `cargo build --profile ci -p telperion-core --no-default-features && cargo test --profile ci -p telperion-core --no-default-features --lib`: 165 passed, 0 failed (6 ignored)
  - `cargo test --profile ci -p telperion-wasm`: passed (including trybuild boundary tests)
  - `npm run build && node scripts/artifact-budgets.mjs`: passed (`dist/telperion.wasm` = `1,056,126` bytes vs `1,338,000` ceiling; growth path `312,899` Brotli bytes)
  - `npm run typecheck`: passed
  - `npm test`: 51/51 test files, 469/469 tests passed (including `tests/parity.test.ts` native/wasm byte-identity across all presets)
