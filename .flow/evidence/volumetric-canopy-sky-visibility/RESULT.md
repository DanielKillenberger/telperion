# Volumetric Canopy Sky Visibility — Result

Spec: [volumetric-canopy-sky-visibility.md](../../specs/volumetric-canopy-sky-visibility.md)
Base baseline commit: `33a5e3617` (`feat/path-b-photoreal-lookdev`, Neutral AgX + Sky IBL + GTAO)
Path B constraint: 100% mathematical / procedural only — zero static/scanned bitmap textures, zero species branches.

## Summary of Changes

- **R1 (`telperion-core`):** Reuses and extends `LightField` at mature conversion time (`tree_from_parts_with_env`) with realized sagged foliage, neighboring `ExternalCanopy`s, and `Occluder`s reaching ground `y = 0`, sampled over a 13-ray CIE overcast sky hemisphere (`1` zenith + `6` at `58°` + `6` staggered at `24°`; annual 9-ray growth sweep remains bit-identical). Exports quantized `u8` `sky_visibility` on `foliage::Instances` (leaving 12-byte `packed::Leaf` untouched; coherent across rosettes, blooms, clumping, and prefix thinning), `f32` `sky_visibility` on `CurvePoint` (packed as 5-bit `sky_visibility` in existing 32-byte `PackedPoint` without reducing 23-bit octahedral frame precision), and `Vec<u8>` on `SurfaceChunk`.
- **R2 (`telperion-core`):** Adds prefix-invariant, crown-wide RMS-normalized sun-vs-shade leaf allometry in `foliage_pack.rs` (`~0.88x` exposed sun-leaves to `~1.12x` sheltered shade-leaves, conserving total modeled optical leaf area within `< 2%` of baseline).
- **R3 (`telperion-render`):** Uploads and samples per-instance foliage `sky_visibility` (plus area-weighted L1/L2/L3 `ClusterNodeGpu::sky_vis` in Forest) and per-vertex/curve wood `sky_visibility` across Studio (`foliage.wgsl`, `wood.wgsl`, `bark.wgsl`, `curve_walk.wgsl`, `curve_emit.wgsl`, `shadow.wgsl`) and Forest (`forest_foliage.wgsl`, `forest_foliage_select.wgsl`, `forest_wood.wgsl`, `forest_curve.wgsl`, `forest_shadow.wgsl`, plus worker wire codecs `TMW1 v5` and `TPK1 v3`), calibrated against Neutral AgX + Sky IBL + GTAO with uniform control flow and zero fragment `pow()`.
- **R4 (`apps/studio`):** Adds the 4-preset physical lighting rig switcher (`Daylight` default, `Overcast`, `Backlight`, `Low sun`) on the Studio stage and in `Scene -> Lighting` without mutating any tree parameters.

## 9-Ray vs 13-Ray Conversion Benchmark (`telperion-core`)

| Preset | Voxels | 9-ray | 13-ray | Delta | RMS diff | Max diff |
|---|---:|---:|---:|---:|---:|---:|
| Oregon White Oak | 8,820 | 0.55 ms | 0.76 ms | +0.21 ms | 0.0175 | 0.0793 |
| Japanese Maple | 2,805 | 0.26 ms | 0.35 ms | +0.09 ms | 0.0120 | 0.0720 |
| Norway Spruce | 10,400 | 0.68 ms | 0.94 ms | +0.26 ms | 0.0123 | 0.0706 |

Decision: 13-ray hemisphere selected for mature conversion (`< 1 ms` on all tested mature trees; annual growth 9-ray sweep unchanged).

## RTX 3080 Native Vulkan Timings (`p50`, Budget `<= +0.15 ms`)

Hardware: NVIDIA GeForce RTX 3080, NVIDIA driver `620.85.02`, Vulkan backend, serialized via `flock /tmp/telperion-gpu.lock`.

| View | Base veg p50 | After veg p50 | Delta | Base total p50 | After total p50 | Verdict |
|---|---:|---:|---:|---:|---:|:---:|
| Studio English Oak (`1920×1080`, 4× MSAA) | 1.534 ms | 1.463 ms | **-0.071 ms** | 2.674 ms | 2.616 ms | PASS |
| Studio Japanese Maple (`1920×1080`, 4× MSAA) | 2.139 ms | 2.123 ms | **-0.016 ms** | 3.214 ms | 3.206 ms | PASS |
| Studio Norway Spruce (`1920×1080`, 4× MSAA) | 3.385 ms | 3.530 ms | **+0.145 ms** | 4.430 ms | 4.607 ms | PASS |
| Forest `establishing-all-hero` (`1280×720`) | 3.224 ms | 3.240 ms | **+0.016 ms** | 3.227 ms | 3.243 ms | PASS |
| Forest `establishing-tiered` (`1280×720`) | 2.397 ms | 2.434 ms | **+0.037 ms** | 2.399 ms | 2.437 ms | PASS |
| Forest `establishing-tiered-wind` (`1280×720`) | 2.439 ms | 2.481 ms | **+0.042 ms** | 2.625 ms | 2.634 ms | PASS |
| Forest `wide-all-hero` (`1280×720`) | 1.677 ms | 1.706 ms | **+0.029 ms** | 1.680 ms | 1.709 ms | PASS |
| Forest `wide-tiered` (`1280×720`) | 0.866 ms | 0.864 ms | **-0.002 ms** | 0.869 ms | 0.867 ms | PASS |
| Forest `wide-all-mid` (`1280×720`) | 1.127 ms | 1.133 ms | **+0.006 ms** | 1.130 ms | 1.136 ms | PASS |
| Forest `wide-all-far` (`1280×720`) | 0.817 ms | 0.814 ms | **-0.003 ms** | 0.820 ms | 0.817 ms | PASS |
| Forest `close-hero-oak` (`1280×720`) | 2.288 ms | 2.296 ms | **+0.008 ms** | 2.291 ms | 2.298 ms | PASS |
| Forest `close-hero-birch` (`1280×720`) | 3.614 ms | 3.623 ms | **+0.009 ms** | 3.616 ms | 3.626 ms | PASS |
| Forest `close-hero-spruce` (`1280×720`) | 6.711 ms | 6.594 ms | **-0.117 ms** | 6.714 ms | 6.597 ms | PASS |

8-tree Forest GPU memory: `235.82 MB -> 236.42 MB` (`+0.60 MB` / `+0.25%`).
Wasm artifact budget: `dist/telperion.wasm` = `1,089,663 B` (ceiling `1,338,000 B`).

## Visual Inspection Findings (Every PNG Inspected)

Comparison sheets committed beside this report:
- [broadleaf-alcove-sheet.jpg](broadleaf-alcove-sheet.jpg)
- [conifer-willow-grove-sheet.jpg](conifer-willow-grove-sheet.jpg)
- [studio-rigs-sheet.jpg](studio-rigs-sheet.jpg)

Full-resolution before/after PNGs on disk: `/tmp/telperion-gallery/volumetric-canopy-sky-visibility/` (`oak-{daylight,overcast,backlight,lowsun}-{base,after}.png`, `maple-{daylight,overcast,backlight}-{base,after}.png`, `spruce-{daylight,overcast,backlight}-{base,after}.png`, `willow-{daylight,overcast}-{base,after}.png`, `alcove-{daylight,overcast}-{base,after}.png`, `grove-establishing-{base,after}.png`, `studio-desktop-{daylight,overcast,backlight,lowsun}.png`, `studio-mobile-overcast.png`).

Honest visual observations:
- **English Oak (`Daylight`, `Overcast`, `Backlight`, `Low sun`):** Replaces the smooth uniform ellipsoid falloff with true 3D multi-lobed depth. The sheltered interior core around the central boughs and inner bark crotch darkens naturally while the exposed upper crown tips and protruding lower-right branch stay bright and open. `Backlight` produces crisp warm-green SSS translucency along outer shoots without neon clipping; `Low sun` rakes warm light across vertical bark ridges with long dappled ground shadows.
- **Alcove / Obstacle Oak (`Daylight`, `Overcast`):** The canopy lobe tucked beneath the alcove overhang darkens noticeably relative to the ellipsoid baseline (which had no awareness of the external roof/wall), while the exposed upper crown and open lower branch stay naturally lit.
- **Japanese Maple (`Daylight`, `Overcast`, `Backlight`):** Inner grey-brown limbs beneath layered red foliage read with clear cool canopy shade; outer lace tips stay vivid without crushing shadows to black.
- **Norway Spruce (`Daylight`, `Overcast`, `Backlight`):** Dense inner whorls around the trunk drop into deep sculptural forest shade while outer tips remain legible; dark interiors keep subtle tonal separation rather than clipping to pure black.
- **Weeping Willow (`Daylight`, `Overcast`):** Carves a natural deep shaded interior cathedral beneath the weeping outer curtain while the sunlit outer veil stays airy and soft.
- **8-Tree Forest Grove (`establishing-tiered`):** Volumetric shading carries consistently across `FoliageArena` L1/L2/L3 clusters, `DetailFoliagePage`, and `ForestCurveArena` wood with zero LOD popping or artifacts.
- **Tree Studio UI Live WebGPU QA (`1280×900` & `390×844`):** MergeFoundry's built-in session browser lacked a WebGPU adapter (verified via `browser_open`/`browser_snapshot`), so live WebGPU QA ran via headless Vulkan Chromium (`--headless=new --enable-unsafe-webgpu --use-angle=vulkan`, serialized via `flock`, zero desktop window). First QA pass caught two real UI defects — (1) hovered active rig pill losing contrast due to `:hover` specificity over `[aria-pressed=true]` and (2) mobile `<header>` (`154 px` tall) overlapping `.lighting-rigs` at `top: 126px`. Both were fixed in `apps/studio/grower-dev.css` and re-verified with 0 console errors, 0 horizontal overflow, 0 custom-trait mutations across all 4 rigs, and crisp active contrast (`rgb(210, 242, 154)` bg / `rgb(23, 39, 16)` text) on both desktop and mobile.
