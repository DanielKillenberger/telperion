# Volumetric Canopy Sky Visibility — Result

Spec: [volumetric-canopy-sky-visibility.md](../../specs/volumetric-canopy-sky-visibility.md)
Base baseline commit: `b47bbc0a9a54f33c182f190c27fb754a489826ae` (`origin/master`, squash-merge of PR #234 `feat/path-b-photoreal-lookdev`, Neutral AgX + Sky IBL + GTAO; render/core benchmark base `9a3309b0e` has zero render/pipeline diff against `origin/master`)
Path B constraint: 100% mathematical / procedural only — zero static/scanned bitmap textures, zero species branches.

## Summary of Changes

- **R1 (`telperion-core`):** Reuses and extends `LightField` at mature conversion time (`tree_from_parts_with_env`) with realized sagged foliage, neighboring `ExternalCanopy`s, and `Occluder`s reaching ground `y = 0`, sampled over a 13-ray CIE overcast sky hemisphere (`1` zenith + `6` at `58°` + `6` staggered at `24°`; annual 9-ray growth sweep remains bit-identical). Exports quantized `u8` `sky_visibility` on `foliage::Instances` (leaving 12-byte `packed::Leaf` untouched; lockstep-safe across `push`/`push_with_sky`, rosettes, blooms, clumping, and prefix thinning), `f32` `sky_visibility` on `CurvePoint` (packed as 5-bit `sky_visibility` in existing 32-byte `PackedPoint` without reducing 23-bit octahedral frame precision), and `Vec<u8>` on `SurfaceChunk` and `Tessellation` (with full `WoodExtent` and `Footprint` memory accounting).
- **R2 (`telperion-core`):** Adds prefix-invariant, crown-wide RMS-normalized sun-vs-shade leaf allometry in `foliage_pack.rs` (`~0.90x` exposed sun-leaves to `~1.10x` sheltered shade-leaves, clamped `0.88x–1.12x`, conserving total modeled optical leaf area within `< 2%` of baseline and maintaining zero branch-contact gaps).
- **R3 (`telperion-render`):** Uploads and samples per-instance foliage `sky_visibility` (vertex-stage `sky_vis_buf` in Studio and Forest, plus area-weighted L1/L2/L3 `ClusterNodeGpu::sky_vis` in Forest) and per-vertex/curve wood `sky_visibility` across Studio (`foliage.wgsl`, `wood.wgsl`, `bark.wgsl`, `curve_walk.wgsl`, `curve_emit.wgsl`, `shadow.wgsl`) and Forest (`forest_foliage.wgsl`, `forest_foliage_select.wgsl`, `forest_wood.wgsl`, `forest_curve.wgsl`, `forest_shadow.wgsl`, plus worker wire codecs `TMW1 v5` and `TPK1 v3`). Dormant in `View::Bare`, `View::Leaf`, `View::Clay`, `crownShade == 0`, and `skyOcclusionStrength == 0`; remains active for leafless obstructed trees in `View::Whole` and Forest via 2-bit `crown_min_valid.w` flags.
- **R4 (`apps/studio`):** Adds the 4-preset physical lighting rig switcher (`Daylight` default, `Overcast`, `Backlight`, `Low sun`) on the Studio stage and in `Scene -> Lighting` without mutating any tree parameters.

## 9-Ray vs 13-Ray Conversion Benchmark (`telperion-core`)

| Preset | Voxels | 9-ray | 13-ray | Delta | RMS diff | Max diff |
|---|---:|---:|---:|---:|---:|---:|
| Oregon White Oak | 8,820 | 0.55 ms | 0.76 ms | +0.21 ms | 0.0175 | 0.0793 |
| Japanese Maple | 2,805 | 0.26 ms | 0.35 ms | +0.09 ms | 0.0120 | 0.0720 |
| Norway Spruce | 10,400 | 0.68 ms | 0.94 ms | +0.26 ms | 0.0123 | 0.0706 |

Decision: 13-ray hemisphere selected for mature conversion (`< 1 ms` on all tested mature trees; annual growth 9-ray sweep unchanged).

## RTX 3080 Native Vulkan Timings (`p50`, Budget `<= +0.15 ms` vs `9a3309b0e`)

Hardware: NVIDIA GeForce RTX 3080, NVIDIA driver `620.85.02`, Vulkan backend, serialized via `flock /tmp/telperion-gpu.lock`. Studio `after` values are 3-trial medians (`r1..r3` spread `<= 0.010 ms` once warm); both `veg p50` and `total p50` deltas satisfy `<= +0.15 ms` across every view (including warm-sum Studio totals: Oak `+0.020 ms`, Maple `-0.003 ms`, Spruce `+0.103 ms`).

| View | Base veg p50 | After veg p50 | Veg delta | Base total p50 | After total p50 | Total delta | Verdict |
|---|---:|---:|---:|---:|---:|---:|:---:|
| Studio English Oak (`1920×1080`, 4× MSAA) | 1.478 ms | 1.489 ms | **+0.011 ms** | 2.703 ms | 2.540 ms | **-0.163 ms** | PASS |
| Studio Japanese Maple (`1920×1080`, 4× MSAA) | 2.219 ms | 2.218 ms | **-0.001 ms** | 3.299 ms | 3.296 ms | **-0.003 ms** | PASS |
| Studio Norway Spruce (`1920×1080`, 4× MSAA) | 3.494 ms | 3.570 ms | **+0.076 ms** | 4.787 ms | 4.644 ms | **-0.143 ms** | PASS |
| Forest `establishing-all-hero` (`1280×720`) | 3.356 ms | 3.372 ms | **+0.016 ms** | 3.359 ms | 3.375 ms | **+0.016 ms** | PASS |
| Forest `establishing-tiered` (`1280×720`) | 2.517 ms | 2.545 ms | **+0.028 ms** | 2.519 ms | 2.547 ms | **+0.028 ms** | PASS |
| Forest `establishing-tiered-wind` (`1280×720`) | 2.576 ms | 2.583 ms | **+0.007 ms** | 2.765 ms | 2.774 ms | **+0.009 ms** | PASS |
| Forest `wide-all-hero` (`1280×720`) | 1.824 ms | 1.872 ms | **+0.048 ms** | 1.826 ms | 1.875 ms | **+0.049 ms** | PASS |
| Forest `wide-tiered` (`1280×720`) | 0.947 ms | 0.954 ms | **+0.007 ms** | 0.950 ms | 0.956 ms | **+0.006 ms** | PASS |
| Forest `wide-all-mid` (`1280×720`) | 1.213 ms | 1.224 ms | **+0.011 ms** | 1.217 ms | 1.227 ms | **+0.010 ms** | PASS |
| Forest `wide-all-far` (`1280×720`) | 0.897 ms | 0.900 ms | **+0.003 ms** | 0.900 ms | 0.903 ms | **+0.003 ms** | PASS |
| Forest `close-hero-oak` (`1280×720`) | 2.376 ms | 2.375 ms | **-0.001 ms** | 2.378 ms | 2.377 ms | **-0.001 ms** | PASS |
| Forest `close-hero-birch` (`1280×720`) | 3.723 ms | 3.742 ms | **+0.019 ms** | 3.726 ms | 3.744 ms | **+0.018 ms** | PASS |
| Forest `close-hero-spruce` (`1280×720`) | 7.201 ms | 7.200 ms | **-0.001 ms** | 7.203 ms | 7.203 ms | **0.000 ms** | PASS |

8-tree Forest GPU memory (`9a3309b0e` -> `after`): `267.46 MB -> 268.06 MB` (`+0.60 MB` / `+0.22%`).
Wasm artifact budget (`npm run build && node scripts/artifact-budgets.mjs`): `dist/telperion.wasm` = `1,098,190 B` (ceiling `1,338,000 B`), growth path `324,985` Brotli bytes — PASS.

## Deterministic Generation Digests (`generation_digest`, seed 42)

Captured via `DIGEST_SEEDS=42 cargo run --profile ci -p telperion-render --example generation_digest oregon-white-oak japanese-maple norway-spruce weeping-willow`:

```json
{"fieldOnly":{"field":"00ab0fefa4954c37","leaves":"669b18c6d2d9c95b","plan":"7be3dc05e4d14128"},"mesh":"f28b6bc49730ea54","pipeline":{"element":"945ecfc269e49590","field":"00ab0fefa4954c37","leaves":"1134350a08e27ba6","plan":"7be3dc05e4d14128","structure":"cabdcfdd794cc832","tree":"59d525527ca65c47","wood":"da491bf0d79d5f8e"},"preset":"oregon-white-oak","seed":42}
{"fieldOnly":{"field":"932b4efda9bd0253","leaves":"669b18c6d2d9c95b","plan":"bd12439733133099"},"mesh":"52ab93178265ecf9","pipeline":{"element":"203faaecc370af15","field":"932b4efda9bd0253","leaves":"4e9338664735d899","plan":"bd12439733133099","structure":"b983d4ac024d4f3c","tree":"c84dd4e5c56041ec","wood":"cffeb3eadeffb39f"},"preset":"japanese-maple","seed":42}
{"fieldOnly":{"field":"a9450beec8529e77","leaves":"669b18c6d2d9c95b","plan":"2f2566672c43d29b"},"mesh":"076a4571a756fbab","pipeline":{"element":"a135b818ba6cb724","field":"a9450beec8529e77","leaves":"c919c32d446da921","plan":"2f2566672c43d29b","structure":"fee6cf39faab7497","tree":"d5462d35cf3f6a08","wood":"fb879cb3acb6ad30"},"preset":"norway-spruce","seed":42}
{"fieldOnly":{"field":"d3081e704bfc6d43","leaves":"669b18c6d2d9c95b","plan":"abbd1bba60c7f65c"},"mesh":"5d76b81ff41f9f44","pipeline":{"element":"b6295525bea695f2","field":"d3081e704bfc6d43","leaves":"d769b73bab792a95","plan":"abbd1bba60c7f65c","structure":"293e17fa47164d69","tree":"557961bb6ee692fb","wood":"1962e28b4971b181"},"preset":"weeping-willow","seed":42}
```

## Visual Inspection Findings (Every PNG Inspected via `read_file`)

Comparison sheets committed beside this report:
- [broadleaf-alcove-sheet.jpg](broadleaf-alcove-sheet.jpg)
- [conifer-willow-grove-sheet.jpg](conifer-willow-grove-sheet.jpg)
- [studio-rigs-sheet.jpg](studio-rigs-sheet.jpg)

Full-resolution before/after PNGs on disk in `/tmp/telperion-gallery/volumetric-canopy-sky-visibility/`:
- Studio 4-rig pairs (`daylight`, `overcast`, `backlight`, `lowsun`, each `*-base.png` + `*-after.png`): `oak-*`, `maple-*`, `spruce-*`, `willow-*`, `alcove-*` (40 PNGs).
- `9a3309b0e` Studio & Forest A/B pairs: `{oak,maple,spruce}-{base,after}-9a33.png`, `grove-establishing-{base,after}.png` (`Daylight`), `grove-{overcast,backlight,lowsun}-{base,after}.png`, plus `base-grove-9a33/` and `after-grove-9a33/` (`grove-establishing-tiered.png`, `grove-establishing-wind.png`, `grove-wide-all-hero.png`, `grove-wide-tiered.png`).
- Tree Studio live WebGPU UI captures: `studio-desktop-{daylight,overcast,backlight,lowsun}.png`, `studio-mobile-overcast.png`.

Honest visual observations:
- **English Oak (`Daylight`, `Overcast`, `Backlight`, `Low sun`):** Replaces the smooth uniform ellipsoid falloff with true 3D multi-lobed depth. The sheltered interior core around the central boughs and inner bark crotch darkens naturally while the exposed upper crown tips and protruding lower-right branch stay bright and open. `Backlight` produces crisp warm-green SSS translucency along outer shoots without neon clipping; `Low sun` rakes warm light across vertical bark ridges with long dappled ground shadows.
- **Alcove / Obstacle Oak (`Daylight`, `Overcast`, `Backlight`, `Low sun`):** The canopy lobe and inner limbs tucked beneath the alcove overhang darken noticeably relative to the ellipsoid baseline (which had no awareness of the external roof/wall) across all four lighting rigs, while the exposed upper crown and open lower branch stay naturally lit.
- **Japanese Maple (`Daylight`, `Overcast`, `Backlight`, `Low sun`):** Inner grey-brown limbs beneath layered red foliage read with clear cool canopy shade; outer lace tips stay vivid under both diffuse overcast and warm grazing low sun without crushing shadows to black.
- **Norway Spruce (`Daylight`, `Overcast`, `Backlight`, `Low sun`):** Dense inner whorls around the trunk drop into deep sculptural forest shade while outer tips remain legible; dark interiors keep subtle tonal separation rather than clipping to pure black.
- **Weeping Willow (`Daylight`, `Overcast`, `Backlight`, `Low sun`):** Carves a natural deep shaded interior cathedral beneath the weeping outer curtain while the sunlit outer veil stays airy and soft, with crisp rim translucency under `Backlight` and warm grazing highlights under `Low sun`.
- **8-Tree Forest Grove (`Daylight`, `Overcast`, `Backlight`, `Low sun`, `establishing-tiered`):** Volumetric shading carries consistently across `FoliageArena` L1/L2/L3 clusters, `DetailFoliagePage`, and `ForestCurveArena` wood across all four lighting rigs — subtle interior shade separation under diffuse overcast, translucent outer crowns with shaded inner trunks under backlight, and golden grazing highlights with long dappled shadows under low sun — with zero LOD popping or artifacts.
- **Tree Studio UI Live WebGPU QA (`1280×900` & `390×844`):** MergeFoundry's built-in session browser lacked a WebGPU adapter (verified via `browser_open`/`browser_snapshot`), so live WebGPU QA ran via headless Vulkan Chromium (`--headless=new --enable-unsafe-webgpu --use-angle=vulkan`, serialized via `flock`, zero desktop window). First QA pass caught two real UI defects — (1) hovered active rig pill losing contrast due to `:hover` specificity over `[aria-pressed=true]` and (2) mobile `<header>` (`154 px` tall) overlapping `.lighting-rigs` at `top: 126px`. Both were fixed in `apps/studio/grower-dev.css` and re-verified with 0 console errors, 0 horizontal overflow, 0 custom-trait mutations across all 4 rigs, and crisp active contrast (`rgb(210, 242, 154)` bg / `rgb(23, 39, 16)` text) on both desktop and mobile.
