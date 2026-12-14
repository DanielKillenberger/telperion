# Core Unified Path B Materials & UE5 Visual Parity Sync — Verification Result

Spec: [.flow/specs/core-unified-path-b-materials.md](../../specs/core-unified-path-b-materials.md)  
Base revision: `d834c24606ed2792fe76289b79782aa819364d16` (`origin/master`)

## Architecture Summary

- **`crates/telperion-materials`**: Single engine-neutral Path B source of truth (`default = []`, `cpu = ["dep:rayon"]`, `hlsl = ["dep:naga"]`):
  - Canonical WGSL bake sources (`material_bake.wgsl`, `bark_bake.wgsl`, `leaf_bake.wgsl`) and close-up PBR shader math (`material_math.wgsl`).
  - Deterministic input packers (`BarkBakeInputs`, `LeafAnatomy`, `LeafBakeInputs`, 64-bit FNV-1a `param_hash()`).
  - Parallel CPU 4-pass fracture bark and 1024² SDF palmate/lobed/serrated leaf + mip-chain synthesizers (`cpu` feature).
  - `naga` WGSL -> HLSL SM6 transpiler emitting `plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush`, enforced by CI drift-guard unit test `ue5_material_math_ush_matches_canonical_wgsl_without_drift`.
- **`crates/telperion-render`**: Consumes canonical WGSL sources, shared shader math, and input packers from `telperion-materials` (`default-features = false`), deleting duplicated `bark_bake.wgsl`, `leaf_bake.wgsl`, `material_bake.wgsl`, and `transmission.wgsl`.
- **`crates/telperion-ffi`**: 100% ABI v1 backward-compatible additive exports for runtime CPU map synthesis (`telperion_bake_bark_maps`, `telperion_bake_leaf_maps`, `telperion_baked_maps_view`, `telperion_baked_maps_free`), per-vertex wood radii + volumetric `sky_visibility` (`telperion_mesh_wood_attributes`), per-instance foliage volumetric `sky_visibility` (`telperion_mesh_foliage_attributes`), and full continuous Path B parameters + hashes (`telperion_mesh_material_params_v2`).
- **`plugins/unreal/Telperion`**: Registers `/Plugin/Telperion` virtual shader directory (`PostConfigInit` + `OnPostEngineInit`), includes `/Plugin/Telperion/Private/TelperionMaterialMath.ush`, synthesizes & caches runtime 1024² linear RGBA8 mip-chain `UTexture2D` bark & leaf atlases per 64-bit parameter hash (zero static bitmaps on disk), wires POM + `fwidth`-clamped micro-fibre + lichen rosettes + girth-gated 3D trunk silhouette displacement on bark, and wires `BLEND_Masked` 1024² SDF palmate/lobed cutouts + bullation/venation normals + cuticle optics + thickness-driven SSS + volumetric `sky_visibility` on foliage. Re-cooked all 4 `.uasset` assets on UE 5.9 (`M_TelperionDefaultBark`, `M_TelperionDefaultFoliage`, `T_TelperionIdentityLimbPose`, `T_TelperionNeutralAtlas`).

## Verification Measurements

### 1. Core Materials, CPU-vs-GPU Parity, and WebGPU Zero-Regression Proof

| Check | Result |
|---|---|
| `cargo test --profile ci -p telperion-materials --all-features` | **4 passed, 0 failed** (WGSL parse/validate, `.ush` drift guard, deterministic bark relief, Maple 7-ray / Oak 5-lobe / Spruce opaque leaf SDF) |
| CPU vs GPU 4-pass fracture bark bake (`material_atlas::bark::tests`) | Max mip MAD across all 11 mips: **0.5000 / 255** |
| CPU vs GPU 1024² SDF leaf bake (`material_atlas::leaf::tests`) | Mip 0 MAD: Japanese Maple **0.0117 / 255**, Oregon White Oak **0.0273 / 255**, Norway Spruce **0.0234 / 255** |
| WebGPU Studio before/after stills (`path_b_parity`, 5 PNGs: Oak whole/bark/leaf + Maple whole/leaf) | **MAD = 0.000000 / 255, max = 0 / 255** (bit-exact zero regression) |
| `cargo test --profile ci -p telperion-core --no-default-features --lib` | **165 passed, 0 failed** |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | **2 passed, 0 failed** |
| `cargo test --profile ci -p telperion-render --lib compile_size` | **2 passed, 0 failed** |
| `npm run build && node scripts/artifact-budgets.mjs` | **PASS** (`dist/telperion.wasm`: 1,098,190 B / 1,338,000 B ceiling; zero growth) |
| `cargo test --profile ci -p telperion-ffi` + C++17 `ffi_smoke` | **7 Rust tests + 7/7 C++17 ABI smoke sections PASS** (Oak age-40 `wood_sky=[0.05, 1.00]`, `leaf_sky=[0.04, 1.00]`, `bark_h=[0, 236]`, Maple 1024² SDF partition verified) |
| `RunUAT.sh BuildPlugin` (UE 5.9 Editor + Game Dev/Shipping) + `ldd` | **PASS** — packaged `Shaders/Private/TelperionMaterialMath.ush` + 4 `.uasset`s; `libtelperion_ffi.so => .../Binaries/Linux/libtelperion_ffi.so` via `${ORIGIN}` |

### 2. Real Unreal Engine 5.9 Offscreen Vulkan Visual QA (`1280×720`)

Serialized via `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~` (`scripts/ue-visual-qa.sh`):

| Gate | Status | Measured |
|---|---|---|
| Material Slot & Shadow Flags | **PASS** | `leaf_idx=0`, `cherry_leaf_idx=0`, `cherry_flower_idx=0` (120 flowers), `maple_leaf_idx=0` (4,538 leaves), `cast_shadow=True`, `wpo=True` |
| Oak Leaf Shadow A/B Proof | **PASS** | `darkened_ground=16.24%` (>=5%), `footprint_luma_drop=86.01%` (>=20%) |
| Oak Bark Texture & Relief | **PASS** | `coverage=55.1%`, `std_norm=0.789` (>=0.14), `grad_norm=0.495` (>=0.14), `p90-p10=0.243` (>=0.06) |
| Oak Canopy Outward Shading | **PASS** | `leaf_cov=50.4%` (>=12%), `mean_luma=0.211` (>=0.08), `p90-p10=0.304` (>=0.10) |
| Japanese Maple SDF & Shadows | **PASS** | `leaf_cov=20.7%`, `bg_gaps=54.3%`, `p90-p10=0.335`, `shadow_ground=20.40%` (`drop=40.5%`), **`149.8 FPS`** (`6.68 ms`) |
| Frame Health & Zero Magenta | **PASS** | All 9 PNGs `1280×720`, `min_mean_luma=0.283`, `0` magenta pixels |
| Age-40 Oak Vulkan Performance | **PASS** | **252,472 wood verts, 30,728 leaves**, 120 GPU-synced animated frames, **`74.6 FPS`** (`13.41 ms`), `cpu_tick_ms=1.63 ms` |

## Visual Inspection Contact Sheets

All 9 UE 5.9 PNGs and all 5 WebGPU Studio PNGs were visually inspected via `read_file` (full-resolution PNGs retained locally in `/tmp/telperion-gallery/core-unified-path-b-materials/`):

![WebGPU Studio vs UE 5.9 Vulkan Path B Parity](webgpu_vs_ue5_parity.jpg)

![UE 5.9 Leaf Shadows and Japanese Maple Verification](ue5_shadows_and_maple.jpg)
