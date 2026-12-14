# Path B Photoreal Look-Dev — Result

- **Spec:** [path-b-photoreal-lookdev.md](../../specs/path-b-photoreal-lookdev.md)
- **Base:** `b4c04a43a071b7f1307993ffa4b874759fb61962` (`master` post-PR #233)
- **Hardware:** NVIDIA GeForce RTX 3080 (NVIDIA 620.85.02, Vulkan, 1920×1080, 4× MSAA)
- **Gallery:** `/tmp/telperion-gallery/path-b-photoreal-lookdev/` (individual `*-base.png` / `*-after.png` + side-by-side `*-after-sheet.jpg` sheets; compressed comparison sheets staged alongside this file).

## Visual Iteration Summary

1. **Iteration 1 (`r1`) diagnosis (all 15 sheets inspected):**
   - Neutral AgX (`AGX_CONTRAST = 1.06`, `AGX_SATURATION = 1.03`) eliminated PR #231's arcade oversaturation, and PCSS + horizon haze looked natural, **but** four defects appeared on visual inspection:
     1. Screen-derivative `socket_contact` UV warping caused 2×2 quad stair-stepping on smooth birch and willow trunks.
     2. `EXPOSURE = 1.08` + unattenuated `wood_ambient_ibl` + `(1 - 0.85 * rough)` Fresnel sky reflection lifted bark crevices to milky grey (`scots-pine-macro` min luminance jumped 7×) and tinted crevices blue.
     3. Large oval litter particles (`cell_sz = 0.082`, unweathered `leaf_dead`) read as bright yellow/orange confetti over stretched ground ripples.
     4. Tight 2–15 cm root-ground creases needed denser inner GTAO sampling.
2. **Iteration 2 & Final (`after`) calibration (all 15 sheets + live Studio/Landscape re-inspected):**
   - Replaced `socket_contact` UV displacement with C∞ analytic bark-flow whorls (`bark_coords_collar`) while keeping `socket_contact` strictly for smooth fork runoff and contact darkening; stair-stepping vanished completely.
   - Calibrated neutral photographic AgX to `AGX_CONTRAST = 1.08`, `AGX_SATURATION = 1.03`, `EXPOSURE = 0.86`, `CINEMA_STRENGTH = 0.10`; applied physical rough-dielectric Fresnel `(1 - rough)^2 * cavity` and `wood_ambient_ibl` `0.72` scale so bark crevices hold deep photographic contrast with zero blue sky glare.
   - Overhauled Studio ground (`scene.wgsl`) with golden-angle isotropic meadow turf/soil micro-detail, grazing-angle micro-normal attenuation, rich dark moist root-collar earth, and two overlapping layers of small irregular dark weathered duff/twigs; pushed aerial horizon out cleanly so foreground meadow stays rich.
   - Tightened GTAO inner quadratic steps (`radius_m = clamp(0.14 * z0, 0.24, 2.00)`, viewport-proportional cap, `pow(raw, 1.50)`).

## RTX 3080 Performance (1920×1080, 4× MSAA, `verdict: valid`)

| Pose | Base `p50` | After `p50` | Delta | Total `p50` | Budget (`<= +1.20 ms`) |
|---|---:|---:|---:|---:|---|
| `oregon-white-oak-whole` | `0.654 ms` | `1.249 ms` | **`+0.595 ms`** | `1.966 ms` | PASS |
| `oregon-white-oak-close` | `1.138 ms` | `1.662 ms` | **`+0.524 ms`** | `6.318 ms` | PASS |
| `scots-pine-whole` | `4.522 ms` | `4.939 ms` | **`+0.417 ms`** | `6.094 ms` | PASS |
| `japanese-maple-whole` | `1.843 ms` | `2.220 ms` | **`+0.377 ms`** | `3.262 ms` | PASS |
| `yoshino-cherry-whole` | `1.164 ms` | `1.451 ms` | **`+0.287 ms`** | `2.200 ms` | PASS |
| 8-tree grove (`establishing-tiered`) | `1.355 ms` | `2.432 ms` | **`+1.077 ms`** | `2.434 ms` | PASS |

- **Clay byte-identicality (`oregon-white-oak-clay-base.png` vs `oregon-white-oak-clay-after.png`, 1920×1080 4× MSAA):** **`0 of 2,073,600` pixels differ (0.0000%)**.
- **Matched grove resolution:** Both `grove-establishing-base.png` and `grove-establishing-after.png` rendered at **`1920×1080`**, 4× MSAA (`26` draw calls including depth prepass, `85,208` foliage instances).
- **Grove 8-tree GPU memory:** `268.38 MB` (wood `35.81 MB`, foliage `8.55 MB`, table `0.04 MB`, hero `12.09 MB`, HDR float + owned sampleable depth + half-res SSAO).

## Live WebGPU Browser Proofs

- **MergeFoundry session browser check:** Opened `http://127.0.0.1:4189/` via `browser_open` and probed `navigator.gpu.requestAdapter()`; returned `"null adapter"` (no hardware WebGPU adapter exposed in the session browser), so live WebGPU verification ran via headless Vulkan Chromium (`tests/browser/landscape.mjs` + Playwright Studio check) per `AGENTS.md`.
- **256-tree Landscape (`landscape.html` -> [landscape-live.jpg](landscape-live.jpg)):**
  - `node scripts/test-landscape.mjs`: `PASS: landscape.html live headless streaming QA` — `treesMature: 256`, `errors: 0`, `growthP95: 50 ms <= 55 ms`, `movingRafP50Ms: 16.7 ms` / `movingRafP95Ms: 16.8 ms` (**locked 60 FPS**), `maxHeroesInMotion: 11`, `settledMb: 477.5 MB`.
  - Post-Round-1 re-verification on rebuilt Wasm (headless Chrome 159 Vulkan): `treesMature: 256`, `errors: 0`, `totalFrames: 1,179`, `tourTime: 21.95 s`, `p50: 16.7 ms`, `p95: 16.8 ms` (**locked 60 FPS**), `gpuMb: 469.0 MB`, `hero: 12`, `mid: 29`, `far: 39`, `foliageInstances: 505,582`.
- **Tree Studio (`index.html` -> [studio-lit.jpg](studio-lit.jpg)):** Verified live with `errors: 0` (European beech 64,641 instances + Oregon white oak lit & Colliders overlay `297 capsules`, max fit error `3.6 cm`, razor-sharp over the toned HDR frame with zero bloom bleed).

## Staged Comparison Sheets (Base Left vs. After Right)

- Oak: [oregon-white-oak-macro-after-sheet.jpg](oregon-white-oak-macro-after-sheet.jpg), [oregon-white-oak-close-after-sheet.jpg](oregon-white-oak-close-after-sheet.jpg), [oregon-white-oak-whole-after-sheet.jpg](oregon-white-oak-whole-after-sheet.jpg)
- Scots Pine: [scots-pine-macro-after-sheet.jpg](scots-pine-macro-after-sheet.jpg), [scots-pine-close-after-sheet.jpg](scots-pine-close-after-sheet.jpg), [scots-pine-whole-after-sheet.jpg](scots-pine-whole-after-sheet.jpg)
- Japanese Maple: [japanese-maple-close-after-sheet.jpg](japanese-maple-close-after-sheet.jpg), [japanese-maple-whole-after-sheet.jpg](japanese-maple-whole-after-sheet.jpg)
- Yoshino Cherry: [yoshino-cherry-close-after-sheet.jpg](yoshino-cherry-close-after-sheet.jpg), [yoshino-cherry-whole-after-sheet.jpg](yoshino-cherry-whole-after-sheet.jpg)
- Weeping Willow: [weeping-willow-macro-after-sheet.jpg](weeping-willow-macro-after-sheet.jpg), [weeping-willow-close-after-sheet.jpg](weeping-willow-close-after-sheet.jpg)
- Silver Birch: [silver-birch-macro-after-sheet.jpg](silver-birch-macro-after-sheet.jpg), [silver-birch-close-after-sheet.jpg](silver-birch-close-after-sheet.jpg)
- 8-tree Grove (1920×1080 matched): [grove-establishing-after-sheet.jpg](grove-establishing-after-sheet.jpg)

## Automated Checks

- `cargo fmt --all --check`: PASS
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: PASS (2 passed, 0 failed)
- `cargo test --profile ci -p telperion-render --lib compile_size`: PASS
- `cargo nextest run --cargo-profile ci --profile gate -p telperion-render` (full 483-test sweep + post-Round-1 236-test focused sweep including `hdr::tests`, `ibl::tests`, `ssao::tests::render_attachment_only_caller_depth_validates_for_studio_and_forest`, `shadow::kernel_test::pcss_penumbra_tightens_for_closer_blockers` with fractional `shadowFilterTexels = 0.5` truncation, `material_atlas::bark::live` 10/10, `bark_displacement`, `bark_resolution`, `smooth_bark`, `canopy_light`, `lobe_shade`, `prefix_lod`, `leaf_mirrors`, `petal_white`, `environment`, `neutral_light`, `conformance`, `forest`, `socket_cavity`, `timing`): PASS
- `npm run build` + `node scripts/artifact-budgets.mjs`: PASS (`telperion.wasm` 1,072,127 B <= 1,338,000 B)
- `npm run render:build` + `npm run typecheck`: PASS
- `npm test`: PASS (53 files, 540 tests)
- `npm run test:bindings`: PASS (10/10 binding checks)
