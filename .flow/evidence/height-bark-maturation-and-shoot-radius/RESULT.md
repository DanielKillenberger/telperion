# Height-graded bark maturation and unclamped shoot radius — Result

## Summary
- **R1 (`/material/shootRadius` ceiling):** Widened `shoot_radius` in `crates/telperion-core/src/material/params.rs` from `Bounds::closed(0.0, 0.1)` to `Bounds::closed(0.0, 2.0)` m, matching `mature_radius`. Updated `material/tests.rs` and `tests/material_detail.rs`; all 8 `presets/*.values` files and values in `[0.0, 0.1]` remain unchanged.
- **R2 (continuous height-graded bark maturation, dormant at `0.0`):** Added `/material/upperBarkHeight` (`wire: 456`, rank `111`, `[0.0, 100.0]` m, default `0.0`) and `/material/upperBarkSpan` (`wire: 457`, rank `112`, `[0.0, 100.0]` m, default `0.0`) in `crates/telperion-core/src/material/params.rs`, scaled by `supernatural.scale()` in `Family::drawn_material()`, and mirrored at the stem base in `Inputs::grown`.
  - Hero `wood.wgsl` packs `[mature_radius, mature_span, upper_bark_height, upper_bark_span]` into the existing `Uniforms::mature_radius` slot (zero uniform size growth) and evaluates tree-local rest height (`position.y` via `Varying.radius_height.y`).
  - Batched `forest_wood.wgsl` adds `bark_height: vec4<f32>` to `ForestMaterialGpu` (`352 -> 368` B, 16-byte aligned, matched in `forest_foliage.wgsl` and `gpu_table.rs`) and evaluates the identical height maturation law against tree-local rest height (`in.radius_depth_height.z`).
  - At `upperBarkHeight == 0.0`, both shaders execute bit-for-bit identical arithmetic to base.

## Verification (post-merge against `origin/master` `fd3bd312b`)
- `cargo fmt --all -- --check` — passed
- `cargo test --profile ci -p telperion-core --test generation_limit_guard` — 2 passed, 0 failed
- `cargo test --profile ci -p telperion-core --test catalogue_identity` — 5 passed, 0 failed
- `cargo test --profile ci -p telperion-render --lib compile_size` — 2 passed, 0 failed
- `cargo test --profile ci -p telperion-render --lib shader_tests` — 4 passed, 0 failed (all shipped WGSL parsed and validated by naga, storage buffer limits held)
- `cargo test --profile ci -p telperion-render --lib forest::gpu_table` — 3 passed, 0 failed (naga struct span & field offsets verified against both `forest_wood.wgsl` and `forest_foliage.wgsl`)
- `cargo test --profile ci -p telperion-render --lib scene::frame` — 4 passed, 0 failed (hero `Uniforms::mature_radius` packing and naga offset verified)
- `cargo test --profile ci -p telperion-core --lib material`, `catalogue`, `supernatural`, `shoulder_tests`, `every_wire_parameter_a_preset_moves_is_walked`, `--test parameter_reference`, `--test material_detail`, and `--no-default-features` — all passed
- `cargo test --profile ci -p telperion-wasm` — 10 lib + 1 boundary trybuild passed
- `cargo test --profile ci -p telperion-render --test height_bark --no-run` & `--test bark_parallax --no-run` — compiled cleanly with 0 warnings
- `npm run build` & `node scripts/artifact-budgets.mjs`:
  - `dist/telperion.wasm`: `1,049,217` B (ceiling `1,338,000` B)
  - `dist/telperion.js`: `2,544` B (ceiling `200,000` B)
  - `dist/presets.js`: `90,552` B (ceiling `200,000` B)
  - `dist/field.js`: `1,269` B (ceiling `16,000` B)
  - `dist/voxelize.js`: `4,573` B (ceiling `16,000` B)
  - `dist/three.js`: `12,586` B (ceiling `16,000` B)
  - `growth path`: `310,229` Brotli B (`1,066,837` raw)
- `npm run typecheck` — passed
- `npm test` — 49/49 test files, 456/456 tests passed

## Host GPU Limitation & Rulings
- **Local GPU tests (`height_bark`, `mature_bark`, `shoot_colour`) — inconclusive locally:** Host NVIDIA Vulkan ICD (`/usr/lib/libGLX_nvidia.so.620.85.02`) failed `vkCreateDevice` with `ERROR_INITIALIZATION_FAILED` (`Parent device is lost` on `Gpu::request`, reproduced on `vulkaninfo --summary` and untouched `shoot_colour.rs`). Per host ruling (S3 declined locally), `height_bark.rs` is kept compiled and naga-validated locally, and GitHub Actions CI's `render` job executes `height_bark`, `mature_bark`, and `shoot_colour` on the Draft PR.
- **Catalogue preset serialization (S2 declined by host ruling):** Emitting `"upperBarkHeight": 0, "upperBarkSpan": 0` (+38 B/preset) in `src/browser/presets.generated.ts` is the expected, required additive single-catalogue serialization matching all prior `/material/*` rows and the generated TypeScript `Family` type; all 8 `presets/*.values` files and dormant grown/rendered outputs remain unchanged.
