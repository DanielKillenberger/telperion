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
| `oregon-white-oak-whole` | `0.654 ms` | `1.247 ms` | **`+0.593 ms`** | `1.964 ms` | PASS |
| `oregon-white-oak-close` | `1.138 ms` | `1.666 ms` | **`+0.528 ms`** | `6.328 ms` | PASS |
| `scots-pine-whole` | `4.522 ms` | `4.909 ms` | **`+0.387 ms`** | `6.063 ms` | PASS |
| `japanese-maple-whole` | `1.843 ms` | `2.234 ms` | **`+0.391 ms`** | `3.237 ms` | PASS |
| `yoshino-cherry-whole` | `1.164 ms` | `1.466 ms` | **`+0.302 ms`** | `2.216 ms` | PASS |
| 8-tree grove (`establishing-tiered`) | `1.355 ms` | `2.398 ms` | **`+1.043 ms`** | `2.401 ms` | PASS |

- Grove 8-tree GPU memory: `235.82 MB` (wood `35.81 MB`, foliage `7.62 MB`, table `0.04 MB`, hero `12.09 MB`).

## Live WebGPU Browser Proofs

- **MergeFoundry session browser check:** Opened `http://127.0.0.1:4189/` via `browser_open` and probed `navigator.gpu.requestAdapter()`; returned `"null adapter"` (no hardware WebGPU adapter exposed in the session browser), so live WebGPU verification ran via headless Vulkan Chromium (`tests/browser/landscape.mjs` + Playwright Studio check) per `AGENTS.md`.
- **256-tree Landscape (`landscape.html` -> [landscape-live.jpg](landscape-live.jpg)):** `PASS: landscape.html live headless streaming QA` — `treesMature: 256`, `errors: 0`, `growthP95: 50 ms <= 55 ms`, `movingRafP50Ms: 16.7 ms` / `movingRafP95Ms: 16.8 ms` (**locked 60 FPS**), `maxHeroesInMotion: 11`, `settledMb: 477.5 MB`.
- **Tree Studio (`index.html` -> [studio-lit.jpg](studio-lit.jpg)):** Oregon white oak rendered cleanly with `errors: 0`; Colliders overlay (`297 capsules`, max fit error `3.6 cm`) rendered razor-sharp over the toned HDR frame with zero bloom bleed.

## Staged Comparison Sheets (Base Left vs. After Right)

- Oak: [oregon-white-oak-macro-after-sheet.jpg](oregon-white-oak-macro-after-sheet.jpg), [oregon-white-oak-close-after-sheet.jpg](oregon-white-oak-close-after-sheet.jpg), [oregon-white-oak-whole-after-sheet.jpg](oregon-white-oak-whole-after-sheet.jpg)
- Scots Pine: [scots-pine-macro-after-sheet.jpg](scots-pine-macro-after-sheet.jpg), [scots-pine-close-after-sheet.jpg](scots-pine-close-after-sheet.jpg), [scots-pine-whole-after-sheet.jpg](scots-pine-whole-after-sheet.jpg)
- Japanese Maple: [japanese-maple-close-after-sheet.jpg](japanese-maple-close-after-sheet.jpg), [japanese-maple-whole-after-sheet.jpg](japanese-maple-whole-after-sheet.jpg)
- Yoshino Cherry: [yoshino-cherry-close-after-sheet.jpg](yoshino-cherry-close-after-sheet.jpg), [yoshino-cherry-whole-after-sheet.jpg](yoshino-cherry-whole-after-sheet.jpg)
- Weeping Willow: [weeping-willow-macro-after-sheet.jpg](weeping-willow-macro-after-sheet.jpg), [weeping-willow-close-after-sheet.jpg](weeping-willow-close-after-sheet.jpg)
- Silver Birch: [silver-birch-macro-after-sheet.jpg](silver-birch-macro-after-sheet.jpg), [silver-birch-close-after-sheet.jpg](silver-birch-close-after-sheet.jpg)
- 8-tree Grove: [grove-establishing-after-sheet.jpg](grove-establishing-after-sheet.jpg)

## Automated Checks

- `cargo fmt --check`: PASS
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: PASS (2 passed, 0 failed)
- `cargo test --profile ci -p telperion-render --lib compile_size`: PASS
- `cargo nextest run --cargo-profile ci --profile gate -p telperion-render`: PASS (469 passed in full sweep + all 14 fixes re-verified: `material_atlas::bark::live` 10/10, `canopy_light` 4/4, `lobe_shade` 2/2, `prefix_lod` 5/5, `conformance` selection check, `bark_displacement` 1/1, `bark_resolution` 3/3)
- `npm run build` + `node scripts/artifact-budgets.mjs`: PASS (`telperion.wasm` 1,072,127 B <= 1,338,000 B)
- `npm run render:build` + `npm run typecheck`: PASS
- `npm test`: PASS (53 files, 540 tests)
- `npm run test:bindings`: PASS (10/10 binding checks)
