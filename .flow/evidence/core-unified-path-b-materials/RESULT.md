# Core Unified Path B Materials & UE5 Visual Parity Sync — Verification Result

Spec: [.flow/specs/core-unified-path-b-materials.md](../../specs/core-unified-path-b-materials.md)  
Base revision: `d834c24606ed2792fe76289b79782aa819364d16` (`origin/master`)

## Architecture Summary

- **`crates/telperion-materials`**: Single engine-neutral Path B source of truth (`default = []`, `cpu = ["dep:rayon"]`, `hlsl = ["dep:naga"]`):
  - Canonical WGSL bake sources (`material_bake.wgsl`, `bark_bake.wgsl`, `leaf_bake.wgsl`) and close-up PBR shader math (`material_math.wgsl`: `bark_age_eval`, `bark_coords_collar`, `bark_pom_fade`, `bark_pom_refine`, `bark_horizon_step`, `bark_horizon_shade`, `bark_micro_fibre`, `bark_rosette_patina`, `bark_roughness_eval`, `bark_displacement_offset`, `leaf_alpha_eval`, `leaf_pigment`, `cuticle_glint`, `leaf_scatter`, `volumetric_sky_occlusion`).
  - Deterministic input packers (`BarkBakeInputs`, `LeafAnatomy`, `LeafBakeInputs`, 64-bit FNV-1a `param_hash()`).
  - Parallel CPU 4-pass fracture bark and 1024² SDF palmate/lobed/serrated leaf + mip-chain synthesizers (`cpu` feature).
  - `naga` WGSL -> HLSL SM6 transpiler emitting `plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush`, enforced by CI drift-guard unit test `ue5_material_math_ush_matches_canonical_wgsl_without_drift`.
- **`crates/telperion-render`**: Consumes canonical WGSL sources, shared shader math, and input packers from `telperion-materials` (`default-features = false`), deleting duplicated `bark_bake.wgsl`, `leaf_bake.wgsl`, `material_bake.wgsl`, and `transmission.wgsl`.
- **`crates/telperion-ffi`**: 100% ABI v1 backward-compatible additive exports for runtime CPU map synthesis (`telperion_bake_bark_maps`, `telperion_bake_leaf_maps`, `telperion_baked_maps_view`, `telperion_baked_maps_free`), per-vertex wood radii + volumetric `sky_visibility` (`telperion_mesh_wood_attributes`), per-instance foliage volumetric `sky_visibility` (`telperion_mesh_foliage_attributes`), and full continuous Path B parameters + hashes (`telperion_mesh_material_params_v2`).
- **`plugins/unreal/Telperion`**: Registers `/Plugin/Telperion` virtual shader directory (`PostConfigInit` + `OnPostEngineInit`), includes `/Plugin/Telperion/Private/TelperionMaterialMath.ush`, synthesizes & weak-caches runtime 1024² linear RGBA8 mip-chain `UTexture2D` bark & leaf atlases per 64-bit parameter hash (**zero static bitmaps on disk** — reuses the existing float32 identity limb-pose kinematics LUT as linear compile placeholder), wires canonical `bark_age_eval` + POM + `fwidth`-clamped micro-fibre + lichen rosettes + clean matte bark PBR (`OutRoughness` in `[0.78, 0.98]`, `OutSpecular <= 0.38`, `OutAO` in `[0.55, 1.0]`, clean `BaseColor` without baked `dirSelfShadow`, `AtmosphericLightVector` sun orientation) + girth-gated 3D trunk silhouette displacement on bark, and wires `BLEND_Masked` 1024² SDF palmate/lobed cutouts + bullation/venation normals + physical dielectric cuticle reflectance (`cuticleF0 / 0.08`, zero double-Fresnel sheen injection) & natural leaf roughness (`[0.48, 0.94]`) + Beer-Lambert chlorophyll-absorbed transmittance albedo `OutSSS` + volumetric `sky_visibility` on foliage. Re-cooked all 3 `.uasset` assets on UE 5.9 (`M_TelperionDefaultBark`, `M_TelperionDefaultFoliage`, `T_TelperionIdentityLimbPose`), with automatic legacy `/Game/TelperionDefaults/` upgrade detection for UE 5.4–5.8.

## Verification Measurements

### 1. Core Materials, CPU-vs-GPU Parity, and WebGPU Zero-Regression Proof

| Check | Result |
|---|---|
| `cargo test --profile ci -p telperion-materials --all-features` | **4 passed, 0 failed** (WGSL parse/validate, `.ush` drift guard, deterministic bark relief, Maple 7-ray / Oak 5-lobe / Spruce opaque leaf SDF) |
| CPU vs GPU 4-pass fracture bark bake (`material_atlas::bark::tests`) | Max mip MAD across all 11 mips: **0.5000 / 255** |
| CPU vs GPU 1024² SDF leaf bake (`material_atlas::leaf::tests`) | Mip 0 MAD: Japanese Maple **0.0117 / 255**, Oregon White Oak **0.0273 / 255**, Norway Spruce **0.0234 / 255** |
| WebGPU Studio before/after stills (`path_b_parity`, 5 baseline PNGs + Age-20 Maple bark) | **MAD = 0.000000 / 255, max = 0 / 255** across all 5 baseline shots (bit-exact zero regression) |
| `cargo test --profile ci -p telperion-core --no-default-features --lib` | **165 passed, 0 failed** |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | **2 passed, 0 failed** |
| `cargo test --profile ci -p telperion-render --lib compile_size` | **2 passed, 0 failed** |
| `npm run build && node scripts/artifact-budgets.mjs` | **PASS** (`dist/telperion.wasm`: 1,098,190 B / 1,338,000 B ceiling; zero growth) |
| `cargo test --profile ci -p telperion-ffi` + C++17 `ffi_smoke` | **7 Rust tests + 7/7 C++17 ABI smoke sections PASS** (Oak age-40 `wood_sky=[0.05, 1.00]`, `leaf_sky=[0.04, 1.00]`, `bark_h=[0, 236]`, `oak_lobes=5`, `maple_rays=7`, `maple_sdf_io=31550/48471`) |
| `RunUAT.sh BuildPlugin` (UE 5.9 Editor + Game Dev/Shipping) + `ldd` | **PASS** — packaged `Shaders/Private/TelperionMaterialMath.ush` (22,492 B) + 3 `.uasset`s (zero static bitmaps); `libtelperion_ffi.so => .../Binaries/Linux/libtelperion_ffi.so` via `${ORIGIN}` |

### 2. Real Unreal Engine 5.9 Offscreen Vulkan Visual QA (`1280×720`)

Serialized via `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~` (`scripts/ue-visual-qa.sh`):

| Gate | Status | Measured |
|---|---|---|
| Material Slot & Shadow Flags | **PASS** | `leaf_idx=0`, `cherry_leaf_idx=0`, `cherry_flower_idx=0` (120 flowers), `maple_leaf_idx=0` (6,550 leaves at Age 20), `cast_shadow=True`, `wpo=True` |
| Oak Leaf Shadow A/B Proof | **PASS** | `darkened_ground=17.58%` (>=5%), `footprint_luma_drop=54.41%` (>=20%) |
| Oak Bark Texture & Relief | **PASS** | `coverage=57.9%`, `mean_luma=0.138`, `std_norm=0.647` (>=0.14), `grad_norm=0.216` (>=0.14), `p90-p10=0.240` (>=0.06) |
| Oak Bark Directional Response | **PASS** | `trunk_px=202,246`, `mean_abs_luma_diff=0.072` (>=0.04) across +95° sun azimuth rotation |
| Oak Canopy Outward Shading | **PASS** | `leaf_cov=61.8%` (>=12%), `mean_luma=0.259` (>=0.08), `p90-p10=0.234` (>=0.10) |
| Japanese Maple (Age 20) SDF & Shadows | **PASS** | `leaf_cov=60.5%`, `bg_gaps=26.0%`, `p90-p10=0.190`, `shadow_ground=24.47%` (`drop=41.8%`), **`156.1 FPS`** (`6.40 ms`) |
| Japanese Maple (Age 20) Bark Close-Up | **PASS** | `coverage=46.0%` (>=12%), `mean_luma=0.442`, `std_norm=0.263` (>=0.08), `grad_norm=0.068` (>=0.05) |
| Shadow Floor & Neutral Daylight Cast | **PASS** | Oak `mean_y=0.342`, `p10=0.265`, `b_ex=0.031`, `B/R=1.14`; Maple `mean_y=0.338`, `p10=0.299`, `b_ex=0.030`, `B/R=1.14` (fails old broken renders: Oak `y=0.070, B/R=3.44`; Maple `b_ex=0.181, B/R=1.68`) |
| Bark Shadow Floor (No Obsidian Crush) | **PASS** | Oak `crushed(<0.03)=0.47%` (<=8%), `p10=0.062` (>=0.04); Maple `crushed=0.00%`, `p10=0.253` (fails old broken Oak: `42.65%`, `p10=0.000`) |
| Foliage No Metallic Wash | **PASS** | Oak `blue=0.00%` (<=1.5%); Maple `blue=0.00%` (<=1.5%), `purple=0.00%` (<=2.0%) (fails old broken renders: Oak `blue=5.97%`, Maple `blue=15.28%, purple=20.29%`) |
| Frame Health & Zero Magenta | **PASS** | All 11 PNGs `1280×720` (16-bit float `RTF_RGBA16f` + `SCS_FinalToneCurveHDR`), `min_mean_luma=0.258`, `0` magenta pixels |
| Age-40 Oak Vulkan Performance | **PASS** | **252,472 wood verts, 30,728 leaves**, 120 GPU-synced animated frames, **`75.9 FPS`** (`13.168 ms`), `cpu_tick_ms=2.02 ms` |

## Visual Inspection Contact Sheets

All 11 UE 5.9 PNGs and all 6 WebGPU Studio PNGs were visually inspected via `read_file` (full-resolution PNGs retained locally in `/tmp/telperion-gallery/core-unified-path-b-materials/`):

![WebGPU Studio vs UE 5.9 Vulkan Path B Parity](webgpu_vs_ue5_parity.jpg)

![UE 5.9 Leaf Shadows, Directional POM Horizon, and Japanese Maple Verification](ue5_shadows_and_maple.jpg)
