# Verification & Visual QA Summary — Photorealistic Deep-Furrow Bark, LOD0 Silhouette Relief, and Root-Flare Flow

## Artifact & Geometry Budgets

| Metric | Measured | Budget / Baseline | Status |
| --- | --- | --- | --- |
| `dist/telperion.wasm` | `1,329,947 B` | `<= 1,338,000 B` (`8,053 B` headroom) | PASS |
| `dist/telperion.js` | `2,544 B` | `<= 200,000 B` | PASS |
| `dist/presets.js` | `132,339 B` | `<= 200,000 B` | PASS |
| `dist/field.js` / `voxelize.js` / `three.js` | `1,269 / 4,573 / 15,973 B` | `<= 16,000 B` each | PASS |
| UE 5.9 48-tree grove wood verts | `13,333,103` | `13,299,621` Before (`+33,482` / `+0.25%`, strictly furrowed lower trunks & primary roots) | PASS |
| UE 5.9 smooth bark (`european-beech`, `silver-birch`, `japanese-maple`) | `0` extra verts (`wood_coarse = None`) | `0` extra verts | PASS |
| UE 5.9 bark WPO / HWRT BLAS refit | `0.0 ms` extra (rest-pose baked LOD0) | `0.0 ms` extra | PASS |

## UE 5.9 Visual QA & HWRT Lumen Grove

- **Default `.uasset` recook (`scripts/ue-visual-qa.sh --skip-cargo --recook-defaults` on `origin/master` `ae58b414a`):** All 4 assets (`M_TelperionDefaultBark.uasset`, `M_TelperionDefaultFoliage.uasset`, `M_TelperionDefaultFoliageRt.uasset`, `T_TelperionIdentityLimbPose.uasset`) compiled and saved cleanly in isolated staging (`0` material/shader errors, `0` warnings), combining PR #310's `TelperionClearance.ush` / `LiveCount` continuous collider clearance with Graph `5.4` bark/root-flare shading.
- **`scripts/ue-visual-qa.sh --skip-cargo` (`oregon-white-oak` age 40 + `japanese-maple` + PR #310 live clearance sweep):** **OVERALL: PASS** (14/14 gates + `Collider sweep passed 22140 samples`):
  - `Bark Texture & Relief`: `coverage=69.0%`, `mean_luma=0.528`, `std_norm=0.289 (>=0.14)`, `grad_norm=0.143 (>=0.10)`, `p90-p10=0.425 (>=0.06)`
  - `Bark Directional Response`: `trunk_px=224044`, `mean_abs_luma_diff=0.264 (>=0.04)`
  - `Bark Parity & Shadow Floor`: `oak03 med=0.567`, `oak03b med=0.269`, `oak01_trunk med=0.456`, `maple08 med=0.579`
  - `Japanese Maple Bark Close-Up`: `coverage=33.2%`, `std_norm=0.222`, `grad_norm=0.064`, `fps=205.9`
  - `Age-40 Vulkan Performance`: `gpu_fps=236.9 (>=60)`, `gpu_frame_ms=4.221 ms`, `cpu_tick_ms=0.7019 ms`
- **48-Tree 1080p HWRT Lumen Grove (`/tmp/telperion-ue-photoreal-grove/bark_after_hwrt`):**
  - `BLAS wood=48 leaf=48 flower=1 RT=1 HWRT=1`, `ENV_AUDIT pt=0 components=27 fallback=0`
  - `~41 FPS` real-time HWRT Lumen excluding synchronous PNG write (~27 FPS including disk PNG write across 20-tick HWRT shots)

## Visually Inspected Comparison Sheets

All four Before/After sheets were inspected directly:
- [webgpu-scots-pine-trunk-roots-silhouette.jpg](./webgpu-scots-pine-trunk-roots-silhouette.jpg): Braided anastomosing ridges, warm cinnamon inner crevices, jagged 3D silhouette relief, and velvet moss inside root-flare valleys.
- [webgpu-oak-and-smooth-beech-birch.jpg](./webgpu-oak-and-smooth-beech-birch.jpg): Deeply sculpted braided oak bark + mossy root collars, with zero smooth-bark regressions on `european-beech` and `silver-birch`.
- [ue5-bark-and-root-qa.jpg](./ue5-bark-and-root-qa.jpg): UE 5.9 rest-pose baked LOD0 macro silhouette relief, un-clamped deep fissure AO/VSM self-shadowing, intact exfoliation strips, and untouched smooth Japanese maple bark.
- [ue5-hwrt-lumen-grove-and-pine.jpg](./ue5-hwrt-lumen-grove-and-pine.jpg): 48-tree 1080p HWRT Lumen grove parity (`fallback=0`) and UE 5.9 `scots-pine` age-60 lower-bole relief.

## Gate & Cross-Family Review Summary

- **Pre-gate guards & package/Node/core suites:** `cargo fmt --all --check`, `generation_limit_guard` (2/2), `compile_size` (2/2), `telperion-materials --all-features` (14/14), `telperion-ffi` (10/10), C++17 `ffi_smoke` (7/7), `package` (`npm run build` + `artifact-budgets.mjs`: `dist/telperion.wasm = 1,329,947 B <= 1,338,000 B`), `core --no-default-features --lib` (198/198), and `node` (`npm test`: 70/70 files, 767/767 tests) all PASS.
- **Full local gate (`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`):** Ran full nextest workspace suite; fixed all 13 branch-caused failures (9 Rust + 4 Node) and verified every single one green (`wind::grid::alignment`, `forest::curve_arena::tests` + `relief`, `bark_detail`, `bark_structure_colour`, `smooth_bark`, `bark_displacement`, `material_atlas`, `catalogue_identity`, `retire_bit_identity`, `color-picker.test.ts`, `fit.test.ts`). Only the 5 pre-existing base renderer failures inherited unmodified from `master` / PR #307 (documented in PR #308's `RESULT.md`) remain open without loosening their assertions:
  - `telperion-render::bark_resolution::grazing_trunks_agree_with_a_box_reduction_at_half_resolution`
  - `telperion-render::lobe_shade::a_lobe_s_face_keeps_its_light_and_its_underside_falls_into_shade`
  - `telperion-render::petal_white::a_white_petal_draws_near_white_at_the_whole_tree_view`
  - `telperion-render::prefix_lod::crown_coverage_is_preserved_across_prefixes`
  - `telperion-render::thinning::a_crown_of_small_leaves_draws_fewer_and_covers_the_same`
