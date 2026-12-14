---
id: core-unified-path-b-materials
title: Core Unified Path B Materials & UE5 Visual Parity Sync
---

## Goal

Establish a single engine-neutral source of truth in core (`crates/telperion-materials`) for Telperion's Path B 100% mathematical procedural material synthesis (4-pass fracture bark + 1024² SDF palmate/serrated leaf + bullation/veins/thickness) and close-up PBR shader math (POM, `fwidth`-clamped micro-fibre, branch-collar knot swirl, girth-gated trunk silhouette displacement, dual-lobe cuticle specular, thickness-driven SSS, and volumetric `sky_visibility`). Consume this single source identically in WebGPU (`telperion-render`) and Unreal Engine 5.9 (`telperion-ffi` + `plugins/unreal/Telperion`) via `naga` WGSL -> HLSL transpilation and runtime CPU map synthesis so UE5 achieves visual parity with WebGPU Studio with zero static bitmap textures and zero species branches.

## Acceptance Criteria

- **R1 — Core Material Synthesis & Shared WGSL Math (`crates/telperion-materials`):**
  - New workspace crate `crates/telperion-materials` exposes:
    1. Canonical WGSL bake sources (`BARK_BAKE`, `LEAF_BAKE`, `MATERIAL_BAKE`) and pure canonical close-up PBR shader math (`MATERIAL_MATH`: POM step/refine, `fwidth`-clamped 3-octave micro-fibre, branch-collar knot swirl, girth-gated 3D displacement offset, Oren-Nayar diffuse, Charlie sheen NDF, chalky lichen rosettes, companded SDF leaf alpha/margin, dual-lobe cuticle GGX glint, slab-refraction SSS, and volumetric `sky_visibility` occlusion) alongside deterministic input packers (`BarkBakeInputs`, `LeafBakeInputs`, `LeafAnatomy`, and 64-bit parameter hashes) with zero CPU-bake bloat when `default-features = false`.
    2. Feature-gated (`cpu`) deterministic CPU synthesis matching the canonical 4-pass fracture bark model (height, slope-blur curvature + 8-direction horizon cavity AO, Scharr normal + lichen rosettes + biological roughness + detail, and periodic 4×4 tent Toksvig mip chain) and 1024² SDF palmate/serrated leaf model (blade silhouette/mask, multi-order venation, bullation normal, optical depth, grain/mottle, and coverage-preserving mip chain with normal variance) driven purely by `MaterialParams` and `Element`.
    3. Deterministic `naga` WGSL -> HLSL transpilation from `material_math.wgsl` to `plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush`, enforced by a CI unit test that fails if the checked-in `.ush` diverges from canonical WGSL.
  - `telperion-core --no-default-features` check/test, `generation_limit_guard`, `compile_size`, and Wasm `artifact-budgets.mjs` ceilings all stay green with zero bloat.

- **R2 — `telperion-render` Consumes Core Canonical Math:**
  - `crates/telperion-render/src/material_atlas*` and `crates/telperion-render/src/shaders/{bark,foliage,wood,forest_foliage,forest_wood,canopy,transmission,leaf,common}.wgsl` consume canonical WGSL sources, shared shader math, and input packers from `telperion-materials` (`default-features = false`), removing duplicated bake and close-up math definitions.
  - WebGPU Studio and Forest GPU-baked atlas visuals and performance exhibit zero regression (verified via before/after WebGPU Studio stills and CPU-vs-GPU bake parity test).

- **R3 — `telperion-ffi` Procedural Map Synthesis & Volumetric `sky_visibility` Export:**
  - All existing `TELPERION_ABI_VERSION == 1` C structs and functions remain 100% binary and source backward-compatible.
  - Additive C99 ABI functions expose runtime CPU synthesis (`telperion_bake_bark_maps`, `telperion_bake_leaf_maps`, `telperion_baked_maps_view`, `telperion_baked_maps_free`), per-vertex wood `radii` + volumetric `sky_visibility` (`telperion_mesh_wood_attributes`), per-instance foliage volumetric `sky_visibility` (`telperion_mesh_foliage_attributes`), and full unified Path B parameters + cache hashes (`telperion_mesh_material_params_v2`).
  - `crates/telperion-ffi/tests/ffi_smoke.cpp` verifies bark/leaf map synthesis, parameter hashing, maple 7-ray SDF coverage, oak 5-lobe SDF coverage, wood/foliage `sky_visibility` range, and backward compatibility.

- **R4 — Unreal Engine 5.9 Plugin Full Parity Sync & Re-Cooked `.uasset`s:**
  - `plugins/unreal/Telperion` registers `/Plugin/Telperion` virtual shader directory (`PostConfigInit` + `OnPostEngineInit` asset setup, `/Shaders/...` in `FilterPlugin.ini`) and includes `/Plugin/Telperion/Private/TelperionMaterialMath.ush` in `M_TelperionDefaultBark` and `M_TelperionDefaultFoliage`.
  - `UTelperionTreeComponent` synthesizes runtime linear `UTexture2D` bark and leaf PBR atlas pairs (with full mip chains) via `telperion-ffi`, cached per 64-bit parameter hash with zero static bitmaps on disk.
  - Bark wires dual-chart seam-free projection, knot swirl, POM height march + horizon self-shadowing, `fwidth`-clamped micro-fibre, chalky lichen rosettes, girth-gated 3D trunk silhouette ridge displacement in WPO (0.0 on twigs and smooth/papery bark), and per-vertex volumetric `sky_visibility` (`UV2.y`).
  - Foliage switches to `BLEND_Masked` (`OpacityMaskClipValue = 0.5`) wired to the 1024² SDF leaf atlas (`float2(UV0.x, 0.5 + 0.5 * UV0.y)`), multi-order venation + bullation normal, canonical cuticle roughness/dielectric reflectance + thickness-driven SSS (`leaf_transmittance_albedo` -> UE5 `SubsurfaceColor`), and per-instance volumetric `sky_visibility` (`PerInstanceCustomData[4]`), preserving `Section.MaterialIndex == 0`, `bCastDynamicShadow = true`, and `SeasonFraction = 1.0f` (see Host R4 Decision Context below).
  - `plugins/unreal/Telperion/Content/Materials/*.uasset` are re-cooked on real `/home/daniel/UnrealEngine/UE_5.9`, carry a graph version sentinel (`TelperionPathBGraphVersion`) so cached legacy Path B defaults auto-regenerate on load, and `RunUAT.sh BuildPlugin` succeeds cleanly with clean `${ORIGIN}` `ldd` resolution.

- **R5 — Automated Offscreen UE 5.9 Visual QA & WebGPU Parity Proof:**
  - Offscreen UE 5.9 Vulkan Visual QA (`scripts/ue-visual-qa.sh`, `scripts/check-ue-visual-qa.py`, `TelperionVisualQACommandlet.cpp`) captures and verifies BOTH **Oregon White Oak** (whole + leaf shadow A/B + bark macro close-up + leaf close-up + Age-40 >= 60 FPS) AND **Japanese Maple** (whole + bark close-up + crisp 1024² SDF 7-ray palmate leaf close-up + shadows + GPU FPS), serialized under `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~`.
  - Matching WebGPU Studio before/after stills are captured for side-by-side parity proof.
  - Every captured UE5 and WebGPU PNG is visually inspected via `read_file`; clean PNGs are copied to `/tmp/telperion-gallery/core-unified-path-b-materials/` and compact JPEG contact sheets + `RESULT.md` are committed under `.flow/evidence/core-unified-path-b-materials/`.

## Boundaries

- **Strict parallel-builder ownership boundaries (DO NOT TOUCH):**
  - `crates/telperion-core/presets/**`
  - `crates/telperion-core/src/pipeline/grow/twigs.rs`
  - `crates/telperion-core/tests/pins/**`
  - `apps/**`
- **Out of scope for this PR:**
  - Replacing the 4-pass fracture bark model with stress-field fissures or adding 3D leaf curl (deferred to follow-up spec `stress-field-bark-and-3d-leaf-curl`).
  - Static or scanned bitmap textures anywhere in the repo or packaged UE5 plugin.
  - Any species or template branch in generator, material synthesis, FFI, or shaders.

## Decision Context

- **Separate `crates/telperion-materials` crate vs feature module in `telperion-core`:** Chosen `crates/telperion-materials` so `telperion-core --no-default-features` and `telperion-wasm` remain 100% untouched (zero Wasm byte growth, zero churn in `docs/generation-limits-inventory.json`). `telperion-render` depends on `telperion-materials` with `default-features = false` (WGSL sources + input packers only), while `telperion-ffi` enables `features = ["cpu"]` (rayon-parallelized 1024² CPU map synthesis).
- **Additive ABI v1 FFI structs:** Existing `TelperionWoodView`, `TelperionFoliageInstance`, `TelperionMaterialInfo`, and `TelperionProceduralPbrInfo` keep exact byte layouts; new views (`TelperionWoodAttributesView`, `TelperionFoliageAttributesView`, `TelperionUnifiedMaterialParams`, `TelperionBakedMaps`) are additive exports under `TELPERION_ABI_VERSION == 1`.
- **UE5 shader include & module loading phase:** `Telperion.uplugin` uses `LoadingPhase: "PostConfigInit"` so `AddShaderSourceDirectoryMapping("/Plugin/Telperion", ...)` runs before global/material shader compilation, while UObject/CDO/AssetRegistry default asset setup runs on `FCoreDelegates::OnPostEngineInit`.
- **Leaf UV convention alignment:** `telperion-core` stores leaf `Element.coords` as `(s in [0, 1], signed_side in [-1, 1])`, matching `foliage.wgsl`'s `vec2f(coord.x, 0.5 + 0.5 * coord.y)`. Updating `M_TelperionDefaultFoliage` to sample the 1024² SDF atlas at `float2(UV0.x, 0.5 + 0.5 * UV0.y)` fixes the prior `[0, 1]` UV assumption and gives exact oak lobe and Japanese maple 7-ray palmate cutouts.
- **R4 UE5 Native Deferred Shading Integration (Host, 2026-12-14):** In UE5's native deferred shading models (`MSM_DefaultLit` bark, `MSM_TwoSidedFoliage` foliage), UE5 owns direct/indirect PBR lighting and Schlick Fresnel evaluation from the GBuffer without custom engine shading models or synthetic Fresnel duplication:
  - Canonical bark POM horizon self-shadowing (`directional_occlusion` via `bark_horizon_step` / `bark_horizon_shade`) integrates cleanly via UE5 `AmbientOcclusion` (never darkening `BaseColor`).
  - Canonical foliage cuticle roughness and dielectric reflectance (`leaf_sheen` + `cuticleF0`) integrate cleanly into UE5's native single-lobe GGX+Fresnel `Roughness` / `Specular` pins (`OutRoughness` clamped `[0.48, 0.94]`, `OutSpecular <= 0.50`, zero Fresnel double-counting), and canonical unboosted thickness-driven transmission albedo (`leaf_transmittance_albedo`) feeds UE5 `MSM_TwoSidedFoliage` `SubsurfaceColor`.
