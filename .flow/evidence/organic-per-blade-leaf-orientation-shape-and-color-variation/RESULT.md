# Organic per-blade leaf orientation, shape, and color variation proof

On 21 Dec 2026 Antigravity (`gemini-4-neon`, high effort) implemented all five parts of the shared-core organic foliage architecture across `telperion-materials`, `telperion-core`, `telperion-render`, `telperion-ffi`, and `plugins/unreal/Telperion` with zero extra GPU draw calls, zero extra per-instance bytes, and zero species or preset branches.

1. **Per-blade identity & decorrelated channels (`telperion-materials`):** Extended `shaft_seed` to flat blades and added `vary_ch`, `blade_seed`, and `leaf_flush_seed` over per-vertex template frames and petiole pivots (`frames_and_pivots` -> `(origin.xyz, along_spray)`), decorrelating shape, pose, color, silhouette warp, and chirality channels.
2. **Per-blade petiole pose & chirality (`telperion-materials`, Studio, Forest, UE5):** Added `leaf_blade_pose` (sky-exposure inclination, lamina-load gravitational droop, petiole twist/yaw with chirality-aware `spray_up`) around each blade's exact petiole pivot, 50/50 whole-spray X chirality (`leaf_chirality`, with chirality-corrected face winding and bottom-up Forest cluster anchor chirality propagation in unused `ClusterNodeGpu::sky_vis` bit 16), and conservative frustum-only culling bounds padding (`cull_sphere` via `thin.y` in Studio `Select` with `last_selection` invalidation on zero-crossing, Forest `bucket.sphere`, and UE5 `UStaticMesh` bounds extension) without disturbing exact LOD/thinning `sphere.w`.
3. **Carried-spray orientation & size wiring (`telperion-core`):** Fixed `place_carried_sprays` roll-arc centering (`phi = (u - 0.5) * PI * (2.0 - light_bias)`), wired authored `/canopy/scatter` (keeping exact opposite insertion at `opp == 1.0`) and `/canopy/sizeVariation` (honoring the full validated `0.90` ceiling), and added natural roll freedom on `k = 1` single-leaf crowns.
4. **Multi-scale color, surface optics & close-up normal fidelity (`telperion-materials`, WebGPU, UE5):** Added shared shoot/branch-cohort variation (`leaf_cohort_shift` using limb ID + 0.85 m smooth spatial fallback), base-to-tip spray age gradient (`pivot.w`), broadened per-blade color (`leaf_blade_color`), sky-exposure + per-blade cuticle roughness & translucency (`leaf_surface_variation`), and owner-approved distance-aware `canopy_normal_weight` fade at close range while keeping `View::Leaf` single-leaf inspection pure authored leaf.
5. **Per-blade silhouette individuality (`telperion-materials`, WebGPU, UE5):** Added bounded SDF domain warp (`leaf_sdf_warp_coord`) and strictly subtractive season-linked edge weathering (`leaf_edge_cut`), applied identically across lit, depth prepass, Studio/Forest shadow casters (including seasonal curl fold and Clay/Whole + phenology cache invalidation), and UE5 `OpacityMask`.

## Native paired before/after stills

All 11 before (`d93acecec` / PR #307) vs after (`73e88d698`) 1024×1024 RTX 3080 stills (seed 42, `--no-figure`) were captured with pixel-exact matching cameras (`MACRO={"azimuth":115,"elevation":8,"fill":6.5,"targetHeight":0.72,"fov":28}`, `CHERRY_MACRO={"azimuth":115,"elevation":8,"fill":4.5,"targetHeight":0.70,"fov":28}`) into ignored `.flow/evidence/organic-per-blade-leaf-orientation-shape-and-color-variation/raw/{before,after}/` and visually inspected individually and side-by-side.

| Species | View | Foliage instances | Florets | Draw calls (before -> after) |
|---|---|---:|---:|---:|
| European beech | whole / macro | 58,498 | 0 | 11 -> 11 |
| Oregon white oak | whole / macro | 26,096 | 0 | 15 -> 15 |
| Japanese maple | whole / macro | 20,064 | 0 | 15 -> 15 |
| Silver birch | whole / macro | 38,417 | 0 | 14 -> 14 |
| Yoshino cherry (spring) | whole / macro | 2,525 | 24,736 | 28 -> 28 |
| Yoshino cherry (summer) | macro | 15,958 | 0 | 14 -> 14 |

Macro comparisons show distinct per-blade tilt, droop, twist, silhouette variation, warmer/cooler shoot cohorts, fresh lighter distal shoot tips, and rich close-up normal lighting contrast with zero detached blades; Yoshino cherry spring blossoms remain clean with zero spiky leaves, and distant whole-tree crowns retain coherent canopy mass and shadows.

![Paired before (left) vs after (right) macro stills: beech, oak, maple, birch, cherry spring, cherry summer.](before-after-macro.jpg)

![Paired before (left) vs after (right) whole-tree stills: beech, oak, maple, birch, cherry spring.](before-after-whole.jpg)

## Unreal Engine 5.9 & HWRT finding

- **Shared math & graph versioning:** Regenerated `plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush` via naga (`ue5_material_math_ush_matches_canonical_wgsl_without_drift` passes). Split `CurrentPathBBarkMaterialGraphVersion = 4.8f` (leaving `M_TelperionDefaultBark.uasset` untouched and valid in packaged builds) from `CurrentPathBFoliageMaterialGraphVersion = 4.9f`, recooked `M_TelperionDefaultFoliage.uasset` with world-space normals (`bTangentSpaceNormal = false`), UV3/UV4 blade pivots (`telperion_mesh_leaf_pivots`), `LeafPoseParams` (`telperion_mesh_leaf_pose_params`), and `NumCustomDataFloats = 6` unchanged.
- **HWRT Lumen finding:** `UStaticMeshComponent::bEvaluateWorldPositionOffsetInRayTracing = true` is available in UE 5.9 (`StaticMeshComponent.h:195`, inherited by `UInstancedStaticMeshComponent`) and enabled on both `LeafInstances` and `FlowerInstances`, so HWRT Lumen reflects the per-blade WPO pose directly without splitting sprays into separate CPU instances.
- **Live offscreen Vulkan Visual QA (`scripts/ue-visual-qa.sh`):** 13/14 gates PASS on RTX 3080 (Age-40 oak 131.5 FPS / 7.603 ms, maple 179.8 FPS, leaf shadow A/B 11.75% ground darkening / 33.45% luma drop, untouched 4.8 bark texture/relief/directional/parity all PASS, zero metallic wash, zero magenta pixels, and `maple06` close-up luma improved from pre-existing base fail `0.203` to PASS `0.227`). Only `maple05` whole-tree luma (`0.195` vs `>= 0.22`) remains the known pre-existing base burgundy-maple threshold from PR #307. All close-ups visually inspected.

![UE 5.9 Vulkan close-ups: Oregon White Oak (left) and Japanese Maple (right) on Graph 4.9 with crisp VSM shadows.](ue5-closeup.jpg)

## Browser & package checks

- **Artifact budgets:** `npm run typecheck`, `npm run build`, and `node scripts/artifact-budgets.mjs` PASS (`dist/telperion.wasm`: 1,320,701 / 1,338,000 B, 17,299 B headroom via `#[cfg_attr(target_arch = "wasm32", inline(never))]` on `rng::key_mix`; `dist/three.js`: 15,973 / 16,000 B). `npm run test:dist` passed all 33 Wasm presets + gift-card tests.
- **Live browser verification:** MergeFoundry's session browser returned no hardware WebGPU adapter, so hardware Vulkan Chromium ran per `AGENTS.md`: `RENDER_HEADLESS=1 npm run test:render` PASSED (11 presets, parameter changes, views, 2 timing sessions [oak p50 1.738 ms, spruce p50 24.370 ms], 2 orbit sessions [601 frames, wall p50 16.70 ms]); warm `npm run test:landscape` streamed 256 mature trees over 10,120 steps (`firstTreeMs: 4158 ms`, `growthP95: 50 ms`, `movingRafP50Ms: 16.7 ms`, `nonBlank: true`, `postStopHeroDelta: 0`, `maxHeroesInMotion: 8`, only pre-existing local `/api/landscape/gifts` 404).

## Review & verification gate

- **Code review (`gpt-6.3-astra`, 3 lenses: correctness, contracts, integration):** Reached unanimous `SHIP` in round 4 at `ee34bfad1`, then after fixing 12 gate failures and addressing all round 5 findings (`Renderer::set_material` `last_selection` invalidation + stationary-camera test, restored felling `> 400` assertion at age 22, removed redundant `LEAF_SHEET` wrappers with narrow `conformance.rs` canonical-call allowlist), reached unanimous `SHIP` again in round 6 at `73e88d69892047dd3942f462b4c628a1619664c7`. Zero findings declined.
- **Pre-gate guards & narrow suites:** `generation_limit_guard` (2/2), `compile_size` (2/2), `telperion-materials` cpu+hlsl (14/14), `telperion-core` `organic_tests` (2/2, verified RED on base `d93acecec`), `carried_single_leaf_opposite_pairs_conserve_area_and_twist_decussate`, `fluting_dormancy_tests`, `retire_bit_identity` (12/12 `curve` & `wood` hashes bit-identical to `master`), `telperion-render` `conformance`, `shader_tests` (16/16), `select::tests` + `forest::foliage_select::tests` (30/30), `submit` (9/9), `rim_at_distance`, `blade_colour` (2/2), `canopy_terms` (11/11), `felling::tests::gpu`, `telperion-ffi` Rust (8/8) + C++ `ffi_smoke.cpp` (7/7) all PASS.
- **Full local gate (`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`):**
  - `package` (`npm run build` + `artifact-budgets.mjs`): **PASS** (5 s, `dist/telperion.wasm` 1,320,701 / 1,338,000 B).
  - `core without geometry` (`cargo build/test --no-default-features --lib`): **PASS** (198 passed, 0 failed, 4 ignored, 66 s).
  - `node` (`npm test` + `npm run typecheck`): **PASS** (70/70 test files, 767/767 tests, `render:build`, `studio-export:build`, `tsc --noEmit`, 163 s).
  - Nextest workspace suite (`ee34bfad1` full 1,489-test run + `73e88d698` rerun of failed set + 2 new tests): **1,486 passed, 0 new failures**, 5 inherited pre-existing base renderer failures (identical to unmodified `master` / PR #307):

| Pre-existing base check (inherited from `master` / PR #307) | Status |
|---|---|
| `telperion-render::bark_resolution::grazing_trunks_agree_with_a_box_reduction_at_half_resolution` | Inherited open |
| `telperion-render::lobe_shade::a_lobe_s_face_keeps_its_light_and_its_underside_falls_into_shade` | Inherited open |
| `telperion-render::petal_white::a_white_petal_draws_near_white_at_the_whole_tree_view` | Inherited open |
| `telperion-render::prefix_lod::crown_coverage_is_preserved_across_prefixes` | Inherited open |
| `telperion-render::thinning::a_crown_of_small_leaves_draws_fewer_and_covers_the_same` | Inherited open |

Per `AGENTS.md`, none of the 5 inherited assertions were loosened, and the spec remains in `.flow/specs/open/` on this Draft PR for operator review.
