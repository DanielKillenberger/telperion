# Core Unified Path B Materials & UE5 Visual Parity Sync — Verification Result

Spec: [.flow/specs/core-unified-path-b-materials.md](../../specs/core-unified-path-b-materials.md)  
Base revision: `d834c24606ed2792fe76289b79782aa819364d16` (`origin/master`)

## Architecture Summary

- **`crates/telperion-materials`**: Single engine-neutral Path B source of truth (`default = []`, `cpu = ["dep:rayon"]`, `hlsl = ["dep:naga"]`):
  - Canonical WGSL bake sources (`material_bake.wgsl`, `bark_bake.wgsl`, `leaf_bake.wgsl`) and close-up PBR shader math (`material_math.wgsl`: `bark_age_eval`, `bark_coords_collar`, `bark_pom_fade`, `bark_pom_refine`, `bark_horizon_step`, `bark_horizon_shade`, `bark_micro_fibre`, `bark_rosette_patina`, `bark_roughness_eval`, `bark_displacement_offset`, `leaf_alpha_eval`, `leaf_pigment`, `cuticle_glint`, `leaf_transmittance_albedo`, `leaf_scatter`, `volumetric_sky_occlusion`).
  - Deterministic input packers (`BarkBakeInputs`, `LeafAnatomy`, `LeafBakeInputs`, 64-bit FNV-1a `param_hash()`).
  - Parallel CPU 4-pass fracture bark and 1024² SDF palmate/lobed/serrated leaf + mip-chain synthesizers (`cpu` feature).
  - `naga` WGSL -> HLSL SM6 transpiler emitting `plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush`, enforced by CI drift-guard unit test `ue5_material_math_ush_matches_canonical_wgsl_without_drift`.
- **`crates/telperion-render`**: Consumes canonical WGSL sources, shared shader math, and input packers from `telperion-materials` (`default-features = false`), deleting duplicated `bark_bake.wgsl`, `leaf_bake.wgsl`, `material_bake.wgsl`, and `transmission.wgsl`.
- **`crates/telperion-ffi`**: 100% ABI v1 backward-compatible additive exports for runtime CPU map synthesis (`telperion_bake_bark_maps`, `telperion_bake_leaf_maps`, `telperion_baked_maps_view`, `telperion_baked_maps_free`), per-vertex wood radii + volumetric `sky_visibility` (`telperion_mesh_wood_attributes`), per-instance foliage volumetric `sky_visibility` (`telperion_mesh_foliage_attributes`), and full continuous Path B parameters + hashes (`telperion_mesh_material_params_v2`).
- **`plugins/unreal/Telperion`**: Registers `/Plugin/Telperion` virtual shader directory (`PostConfigInit` + `OnPostEngineInit`), includes `/Plugin/Telperion/Private/TelperionMaterialMath.ush`, synthesizes & weak-caches runtime 1024² linear RGBA8 mip-chain `UTexture2D` bark & leaf atlases per 64-bit parameter hash (**zero static bitmaps on disk** — reuses the existing float32 identity limb-pose kinematics LUT as linear compile placeholder), wires canonical `bark_age_eval` + POM + directional POM horizon self-shadowing (`bark_horizon_step` / `bark_horizon_shade` driven by `directional_occlusion` and `AtmosphericLightVector`, folded solely into `OutAO`) + `fwidth`-clamped micro-fibre + lichen rosettes + clean pure-pigment matte bark PBR (`OutRoughness` in `[0.78, 0.98]`, `OutSpecular <= 0.38`, `OutAO` in `[0.38, 1.0]`, zero baked shadow/AO darkening on `BaseColor`) + girth-gated 3D trunk silhouette displacement on bark, and wires `BLEND_Masked` 1024² SDF palmate/lobed cutouts + bullation/venation normals + pure-pigment front/back face albedo + physical dielectric cuticle reflectance (`cuticleF0` + bounded non-Fresnel `leaf_sheen` modulation capped `<= 0.50`, zero double-Fresnel sheen injection) & natural leaf roughness (`[0.48, 0.94]`) + unboosted `1.0×` canonical `leaf_transmittance_albedo` Beer-Lambert SSS (`OutSSS`) + volumetric `sky_visibility` (`OutAO`) on foliage. Re-cooked all 3 `.uasset` assets on UE 5.9 (`M_TelperionDefaultBark`, `M_TelperionDefaultFoliage`, `T_TelperionIdentityLimbPose`), carrying a `TelperionPathBGraphVersion` (`2.0`) sentinel so cached legacy Path B assets under `/Game/TelperionDefaults/` automatically regenerate on load.

## Verification Measurements

### 1. Core Materials, CPU-vs-GPU Parity, and WebGPU Zero-Regression Proof

| Check | Result |
|---|---|
| `cargo test --profile ci -p telperion-materials --all-features` | **4 passed, 0 failed** (WGSL parse/validate, `.ush` drift guard, deterministic bark relief, Maple 7-ray / Oak 5-lobe / Spruce opaque leaf SDF) |
| CPU vs GPU 4-pass fracture bark bake (`material_atlas::bark::tests`) | Max mip MAD across all 11 mips: **0.5000 / 255** |
| CPU vs GPU 1024² SDF leaf bake (`material_atlas::leaf::tests`) | Mip 0 MAD: Japanese Maple **0.0117 / 255**, Oregon White Oak **0.0273 / 255**, Norway Spruce **0.0234 / 255** |
| WebGPU Studio before/after stills (`path_b_parity`, 5/5 before/after baseline PNGs + after-only Age-20 Maple bark visual reference) | **MAD = 0.000000 / 255, max = 0 / 255** across all 5/5 before/after baseline shots (bit-exact zero regression; `webgpu_maple_bark.png` is an after-only visual reference) |
| `cargo test --profile ci -p telperion-core --no-default-features --lib` | **165 passed, 0 failed** |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | **2 passed, 0 failed** |
| `cargo test --profile ci -p telperion-render --lib compile_size` | **2 passed, 0 failed** |
| `npm run build && node scripts/artifact-budgets.mjs` | **PASS** (`dist/telperion.wasm`: 1,098,190 B / 1,338,000 B ceiling; zero growth) |
| `cargo test --profile ci -p telperion-ffi` + C++17 `ffi_smoke` | **7 Rust tests + 7/7 C++17 ABI smoke sections PASS** (Oak age-40 `wood_sky=[0.05, 1.00]`, `leaf_sky=[0.04, 1.00]`, `bark_h=[0, 236]`, `oak_lobes=5`, `maple_rays=7`, `maple_sdf_io=31550/48471`) |
| `RunUAT.sh BuildPlugin` (UE 5.9 Editor + Game Dev/Shipping) + `ldd` | **PASS** — packaged `Shaders/Private/TelperionMaterialMath.ush` (23,488 B) + 3 `.uasset`s (zero static bitmaps); `libtelperion_ffi.so => .../Binaries/Linux/libtelperion_ffi.so` via `${ORIGIN}` |

### 2. Real Unreal Engine 5.9 Offscreen Vulkan Visual QA (`1280×720`)

Serialized via `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~` (`scripts/ue-visual-qa.sh`):

| Gate | Status | Measured |
|---|---|---|
| Material Slot & Shadow Flags | **PASS** | `leaf_idx=0`, `cherry_leaf_idx=0`, `cherry_flower_idx=0` (120 flowers), `maple_leaf_idx=0` (6,550 leaves at Age 20), `cast_shadow=True`, `wpo=True` |
| Sun Light Calibration | **PASS** | `sun_pitch_deg=-30.0` (`-30.0±1.0`), `sun_yaw_deg=140.0` (`140.0±1.0`) — eliminates UE 5.9 `ADirectionalLight` `-46°` root-pitch composition bug across Oak `01–04` and Maple `05–08` |
| Oak Leaf Shadow A/B Proof | **PASS** | `darkened_ground=21.45%` (>=5%), `footprint_luma_drop=36.16%` (>=20%) |
| Oak Bark Texture & Relief | **PASS** | `coverage=56.8%`, `mean_luma=0.442` (WebGPU `0.435`), `std_norm=0.285` (>=0.14), `grad_norm=0.130` (>=0.10, WebGPU `0.127`), `p90-p10=0.350` (>=0.06) |
| Oak Bark Directional Response | **PASS** | Strict eroded interior trunk intersection (`03` vs `03b`, directional sunlight/normal lighting response across +95° sun azimuth rotation at constant `-30°` pitch): `trunk_px=155,483` (zero background leakage), `mean_abs_luma_diff=0.243` (>=0.04) |
| Oak Canopy Outward Shading | **PASS** | `leaf_cov=61.2%` (>=12%), `mean_luma=0.383` (>=0.08), `p90-p10=0.234` (>=0.10) |
| Japanese Maple (Age 20) SDF & Shadows | **PASS** | `leaf_cov=79.2%`, `bg_gaps=19.8%`, `p90-p10=0.193`, `shadow_ground=21.97%` (`drop=35.2%`), **`203.3 FPS`** (`4.92 ms`) |
| Japanese Maple (Age 20) Bark Close-Up | **PASS** | `coverage=45.8%` (>=12%), `mean_luma=0.523`, `std_norm=0.210` (>=0.08), `grad_norm=0.062` (>=0.05) |
| Shadow Floor & Neutral Daylight Cast | **PASS** | Oak `mean_y=0.336`, `p10=0.306`, `b_ex=0.053`, `B/R=1.21`; Maple `mean_y=0.329`, `p10=0.306`, `b_ex=0.053`, `B/R=1.22` |
| Bark Parity & Shadow Floor | **PASS** | Oak `03` `med=0.475` (`>=0.25`, `<0.10=0.0%`, `<0.03=0.00%`); Oak `03b` `med=0.228` (`>=0.20`); Oak `01` trunk `med=0.472` (`>=0.20`, `<0.10=0.0%`); Maple `08` `med=0.553` (in `[0.38, 0.62]`) — fails vetoed `3b84bac5f` (`03=0.096`, `03b=0.083`, `01=0.060`) |
| Foliage Daylight Parity | **PASS** | Lower AND upper bounds: Oak `01` (`med=0.435`, `spr=67<=72`, `g>175=0.17%<=2.5%`), Oak `04` (`med=0.385` in `[0.32, 0.50]`, `spr=59<=65`, `g>175=0.03%<=2.0%`), Maple `05` (`med=0.245`, `spr=69<=85`, `orange_clip=0.00%<=2%`), Maple `06` (`med=0.246` in `[0.22, 0.42]`, `<0.10=0.4%<=15%`) — fails both dark `3b84bac5f` (`04=0.261`, `06=0.105`) and boosted lime/orange `7a9423373` (`01 g>175=45.5%`, `04 g>175=34.1%`, `05 oclip=10.2%`) |
| Foliage No Metallic Wash | **PASS** | Local-smoothness-guarded foreground: Oak `04` `blue=0.33%` (<=1.5%); Maple `06` `blue=0.99%`, `purple=0.00%`; Maple `06b` grazing `blue=0.38%` (<=1.5%), `purple=0.04%` (<=2.0%) |
| Frame Health & Zero Magenta | **PASS** | All 12 PNGs `1280×720` (16-bit float `RTF_RGBA16f` + `SCS_FinalToneCurveHDR`), `min_mean_luma=0.300`, `0` magenta pixels |
| Age-40 Oak Vulkan Performance | **PASS** | **252,472 wood verts, 30,728 leaves**, 120 GPU-synced animated frames, **`211.9 FPS`** (`4.720 ms`), `cpu_tick_ms=0.87 ms` |

## Visual Inspection Contact Sheets

All 12 UE 5.9 PNGs and all 6 WebGPU Studio PNGs were visually inspected via `read_file` (full-resolution PNGs retained locally in `/tmp/telperion-gallery/core-unified-path-b-materials/`):

![WebGPU Studio vs UE 5.9 Vulkan Path B Parity](webgpu_vs_ue5_parity.jpg)

![UE 5.9 Leaf Shadows, Directional Bark Response, and Grazing Maple Verification](ue5_shadows_and_maple.jpg)
