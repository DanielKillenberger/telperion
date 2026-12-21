# Verification & Visual QA Summary — Photorealistic Deep-Furrow Bark, LOD0 Silhouette Relief, and Root-Flare Flow

## Artifact & Geometry Budgets

| Metric | Measured | Budget / Baseline | Status |
| --- | --- | --- | --- |
| `dist/telperion.wasm` | `1,328,439 B` | `<= 1,338,000 B` (`9,561 B` headroom) | PASS |
| `dist/telperion.js` | `2,544 B` | `<= 200,000 B` | PASS |
| `dist/presets.js` | `132,339 B` | `<= 200,000 B` | PASS |
| `dist/field.js` / `voxelize.js` / `three.js` | `1,269 / 4,573 / 15,973 B` | `<= 16,000 B` each | PASS |
| UE 5.9 48-tree grove wood verts | `13,333,103` | `13,299,621` Before (`+33,482` / `+0.25%`, strictly furrowed lower trunks & primary roots) | PASS |
| UE 5.9 smooth bark (`european-beech`, `silver-birch`, `japanese-maple`) | `0` extra verts (`wood_coarse = None`) | `0` extra verts | PASS |
| UE 5.9 bark WPO / HWRT BLAS refit | `0.0 ms` extra (rest-pose baked LOD0) | `0.0 ms` extra | PASS |

## UE 5.9 Visual QA & HWRT Lumen Grove

- **Default `.uasset` recook (`scripts/ue-visual-qa.sh --recook-defaults`):** All 4 assets (`M_TelperionDefaultBark.uasset`, `M_TelperionDefaultFoliage.uasset`, `M_TelperionDefaultFoliageRt.uasset`, `T_TelperionIdentityLimbPose.uasset`) compiled and saved cleanly (`0` errors, `0` warnings on `/Telperion/Materials/*`).
- **`scripts/ue-visual-qa.sh` (`oregon-white-oak` age 40 + `japanese-maple`):** **OVERALL: PASS** (14/14 gates):
  - `Bark Texture & Relief`: `coverage=70.6%`, `mean_luma=0.518`, `std_norm=0.287 (>=0.14)`, `grad_norm=0.140 (>=0.10)`, `p90-p10=0.416 (>=0.06)`
  - `Bark Directional Response`: `trunk_px=228296`, `mean_abs_luma_diff=0.262 (>=0.04)`
  - `Bark Parity & Shadow Floor`: `oak03 med=0.554`, `oak03b med=0.262`, `oak01_trunk med=0.441`, `maple08 med=0.579`
  - `Japanese Maple Bark Close-Up`: `coverage=33.4%`, `std_norm=0.222`, `grad_norm=0.064`, `fps=219.0`
  - `Age-40 Vulkan Performance`: `gpu_fps=238.1 (>=60)`, `gpu_frame_ms=4.200 ms`, `cpu_tick_ms=0.6796 ms`
- **48-Tree 1080p HWRT Lumen Grove (`/tmp/telperion-ue-photoreal-grove/bark_after_hwrt`):**
  - `BLAS wood=48 leaf=48 flower=1 RT=1 HWRT=1`, `ENV_AUDIT pt=0 components=27 fallback=0`
  - `~41 FPS` real-time HWRT Lumen excluding synchronous PNG write (~27 FPS including disk PNG write across 20-tick HWRT shots)

## Visually Inspected Comparison Sheets

All four Before/After sheets were inspected directly:
- [webgpu-scots-pine-trunk-roots-silhouette.jpg](./webgpu-scots-pine-trunk-roots-silhouette.jpg): Braided anastomosing ridges, warm cinnamon inner crevices, jagged 3D silhouette relief, and velvet moss inside root-flare valleys.
- [webgpu-oak-and-smooth-beech-birch.jpg](./webgpu-oak-and-smooth-beech-birch.jpg): Deeply sculpted braided oak bark + mossy root collars, with zero smooth-bark regressions on `european-beech` and `silver-birch`.
- [ue5-bark-and-root-qa.jpg](./ue5-bark-and-root-qa.jpg): UE 5.9 rest-pose baked LOD0 macro silhouette relief, un-clamped deep fissure AO/VSM self-shadowing, intact exfoliation strips, and untouched smooth Japanese maple bark.
- [ue5-hwrt-lumen-grove-and-pine.jpg](./ue5-hwrt-lumen-grove-and-pine.jpg): 48-tree 1080p HWRT Lumen grove parity (`fallback=0`) and UE 5.9 `scots-pine` age-60 lower-bole relief.
