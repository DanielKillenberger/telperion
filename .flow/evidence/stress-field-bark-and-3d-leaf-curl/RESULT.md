# Verification Result — `stress-field-bark-and-3d-leaf-curl`

**Branch:** `feat/stress-field-bark-and-3d-leaf-curl`
**Base:** `aa615be53e2e610afc5a5da9cde6f2fbbc9ce7e0` (`origin/master`, post-PR #237)
**Date:** 2026-12-15 (Round 2 Visual QA fixes applied & verified)

## Summary

Replaced Voronoi `F2 - F1` bark cellularity with a directional radial-growth circumferential hoop-tension stress-field fracture model featuring `C¹`-continuous zero-taper transverse cross-crack transitions (eliminating Round 1 horizontal shingle ledges), crisp dark torn Birch/Cherry lenticels, and sharper Spruce scales; strengthened canonical analytic per-blade 3D physical leaf V-cupping/arch/twist + exact blade-size-aware analytical normal perturbation (`leaf_surface_curl` + `leaf_surface_curl_slopes` + `leaf_surface_normal`) with grazing Smith horizon masking of pleated atlas veins in WebGPU (reducing Birch grazing blue-striped leaf pixels from `14.90%` to `0.00%`); upgraded WebGPU bark IBL to calibrated rough-dielectric GGX (`bark_ibl_ggx_weights`); deepened volumetric `sky_visibility` canopy interior shadow + warm chlorophyll bounce in both WebGPU and UE 5.9; and added strict red-dominant `leaf_anthocyanin_diffuse_lift` + balanced `leaf_transmittance_albedo` in single-source `crates/telperion-materials` -> `TelperionMaterialMath.ush` (`v3.6`), lifting front-lit UE 5.9 Maple close-up Rec. 709 luminance from `65.6 -> 80.2` (`oclip = 0.00%`, `purple = 0.00%`) while keeping Clay mode 100% byte-identical (`0` differing bytes) and all volumetric contrast continuously gated by `crownShade`.

## Criterion Verification

| Criterion | Verification | Result |
|---|---|---|
| **R1 — Stress-field bark (no Voronoi, no shingle ledges)** | `cargo test --profile ci -p telperion-materials --all-features` (`7/7`, including continuous `ridge_u`/`plate_v` + row-step shingle-ledge guard); `telperion-render` `material_atlas::bark::` (`19/19`); `bark_displacement`, `mature_bark`, `height_bark`, `smooth_bark`; Oak bark 2-row horizontal jump at Astra's flagged coordinates dropped from `~30` (`97.8 -> 127.3`) to `[4.25, 5.4, 0.01]` WebGPU and `[5.98, 3.68]` UE 5.9; visual audit of Oak, Birch (crisp dark lenticels), Cherry, Maple, Spruce | **PASS** |
| **R2 — Analytic 3D leaf curl & grazing stripe fix** | `ue5_material_math_ush_matches_canonical_wgsl_without_drift` (`naga` WGSL -> `TelperionMaterialMath.ush`, 31,601 B); `leaf_blade_curl_analytical_slopes_match_finite_differences_and_clamp_petiole` (verified across 6 blade sizes from `0.15 mm` `-21.0` through `100×75 mm` Oak `-0.06732`, `619.7 mm` Date Palm `-0.0108633`, and `1.50×0.80 m` fronds + `0.5×`/`1.0×`/`1.5×` scale parity); `conformance` (`5/5`), `telperion-render --lib` (`339/339`), `leaf_detail`, `lobe_shade`, `blade_colour`, `transmission`, `canopy_terms`; Birch ROI blue-striped pixels **`737 (14.90%) -> 0 (0.00%)`**; Clay parity **`0 differing bytes`** (`sha256 15c762c9...`) | **PASS** |
| **R3 — GGX bark IBL, volumetric depth & UE 5.9 Maple parity** | `red_anthocyanin_scatter_vanishes_strictly_on_green_foliage` (verifies `leaf_anthocyanin_diffuse_lift` exact identity on green foliage); `volumetric_sky` (`4/4`), `colour_cavity` (`3/3`), `canopy_light` (`4/4`); continuous `crownShade` gating in WebGPU Studio, Forest (explicit `has_volumetric` bit), and UE 5.9; re-cooked all 3 UE 5.9 `.uasset`s (`TelperionPathBGraphVersion = 3.6`); `RunUAT.sh BuildPlugin` **BUILD SUCCESSFUL** with clean `${ORIGIN}` `ldd`; **14/14** UE 5.9 Vulkan QA PASS; Maple Rec. 709 mean `05: 64.8 -> 73.3` (WebGPU `74.7`), `06: 65.6 -> 80.2` (WebGPU `85.4`), `06b: 61.0 -> 70.8`, `oclip = 0.00%`, `purple = 0.00%` | **PASS** |
| **R4 — Performance & visual evidence** | RTX 3080 Studio 1024×1024 deltas `+0.0246` to `+0.0891 ms` (`<= +0.45 ms`); Spruce interior needle deep-core indirect floor keeps median pine green `(6,16,3)` / `(8,18,4)` (`<=5: 15.8% / 15.6%`, `==0: 0.42% / 0.54%`); UE 5.9 Vulkan Oak **188.63 FPS** (`5.301 ms`) & Maple **236.75 FPS** (`4.224 ms`) (`>= 180 FPS`); all 23 AFTER PNGs (11 WebGPU + 12 UE 5.9) visually self-audited | **PASS** |
| **Guards & FFI** | `cargo fmt --all --check`, `generation_limit_guard` (`2/2`), `compile_size` (`2/2`), `telperion-ffi` (`7/7`), C++17 `ffi_smoke.cpp` (`7/7`, GPU pose pack `0.0734 ms/frame`) | **PASS** |

## Performance & Parity Measurements (BEFORE `aa615be53` vs AFTER Round 2)

### WebGPU Studio — RTX 3080 (`1024×1024`, hardware GPU timestamp medians)

| View | BEFORE (ms) | AFTER (ms) | Delta (ms) | Budget |
|---|---:|---:|---:|---|
| Oak Whole (`oak_whole_median_ms`) | `1.0189` | `1.1080` | `+0.0891` | `<= +0.45 ms` |
| Oak Bark Close-Up (`oak_bark_median_ms`) | `0.9953` | `1.0199` | `+0.0246` | `<= +0.45 ms` |
| Oak Leaf Close-Up (`oak_leaf_median_ms`) | `0.7240` | `0.7629` | `+0.0389` | `<= +0.45 ms` |
| Clay Parity (`webgpu_oak_clay.png`, 1024×1024) | `15c762c9...` | `15c762c9...` | **0 differing bytes** | `0 px` |

### Unreal Engine 5.9 — Offscreen Vulkan (`1280×720`, 120 GPU-synced frames, RTX 3080)

| Benchmark / Metric | BEFORE | AFTER (Round 2) | Target |
|---|---:|---:|---|
| Oregon White Oak Age-40 (252,472 wood verts, 30,728 leaves) | `211.87 FPS` (`4.720 ms`) | **`188.63 FPS`** (`5.301 ms`, `cpu_tick = 0.983 ms`) | `>= 180 FPS` |
| Japanese Maple (78,558 wood verts, 6,550 leaves) | `203.34 FPS` (`4.918 ms`) | **`236.75 FPS`** (`4.224 ms`) | `>= 180 FPS` |
| UE 5.9 Visual QA Gates (`scripts/check-ue-visual-qa.py`) | `14/14 PASS` | **`14/14 PASS`** | `14/14 PASS` |
| Maple Red-Dominant Rec. 709 Mean (`05` / `06` / `06b`) | `64.8` / `65.6` / `61.0` | **`73.3` / `80.2` / `70.8`** (`oclip = 0.00%`, `purple = 0.00%`) | WebGPU `74.7` / `85.4` |

## Staged Full-Resolution Galleries

- **WebGPU Studio BEFORE (1024×1024):** `/tmp/telperion-gallery/stress-field-bark-and-3d-leaf-curl/before/webgpu_{oak_bark,oak_leaf,oak_whole,oak_clay,birch_bark,birch_whole,maple_leaf,maple_whole,maple_bark,cherry_bark,spruce_bark_crown}.png` + `webgpu_metrics.json`
- **WebGPU Studio AFTER (1024×1024):** `/tmp/telperion-gallery/stress-field-bark-and-3d-leaf-curl/after/webgpu_{oak_bark,oak_leaf,oak_whole,oak_clay,birch_bark,birch_whole,maple_leaf,maple_whole,maple_bark,cherry_bark,spruce_bark_crown}.png` + `webgpu_metrics.json`
- **UE 5.9 Vulkan QA BEFORE (1280×720):** `/tmp/telperion-gallery/stress-field-bark-and-3d-leaf-curl/before/ue5/{01..08}*.png` + `metrics.json`
- **UE 5.9 Vulkan QA AFTER (1280×720):** `/tmp/telperion-gallery/stress-field-bark-and-3d-leaf-curl/after/ue5/{01..08}*.png` + `metrics.json`

## Deferred Follow-Up (Outside Owned Paths)

- **S7 (`docs/unreal-plugin.md:82`):** `docs/unreal-plugin.md` is outside this branch's strict owned paths; update line 82 in a follow-up docs edit to reflect `leaf_surface_curl` WPO/normal, `leaf_anthocyanin_diffuse_lift`, and `transmissionStrength`-gated `canopy_interior_bounce` on `M_TelperionDefaultFoliage`.
