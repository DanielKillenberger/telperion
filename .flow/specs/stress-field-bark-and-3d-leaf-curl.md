---
id: stress-field-bark-and-3d-leaf-curl
after: core-unified-path-b-materials
title: Stress-Field Procedural Bark, 3D Leaf Curl & Volumetric Lighting Parity
---

## Goal

Advance Telperion's single-source Path B mathematical procedural material engine (`crates/telperion-materials`) and keep WebGPU Studio (`crates/telperion-render`) and Unreal Engine 5.9 (`plugins/unreal/Telperion`) synced identically with zero static bitmaps and zero species branches:

1. Replace Voronoi `F2 - F1` bark cellularity with a radial-growth circumferential hoop-tension stress-field fracture model featuring long craggy axial fissures, ridge-bounded tapering cross-cracks, asymmetric lifted flake edges & micro-undercuts, branch-whorl collar swirl, and horizontally taut jagged torn lenticels.
2. Add analytic per-blade 3D physical leaf deformation (`leaf_blade_curl`: midrib arch/droop + transverse V-fold/cupping + asymmetric margin curl/twist) with exact analytical normal perturbation, C1-clamped to `0` at the petiole (`s = 0`) and continuously rigid on thick conifer needles, wired into both WebGPU Studio and UE 5.9 WPO + tangent normals while keeping Clay mode 100% byte-identical.
3. Upgrade WebGPU bark IBL to calibrated rough-dielectric GGX (`bark_ibl_ggx_weights`), deepen volumetric canopy interior contrast with chlorophyll-filtered bounce (`canopy_interior_bounce` + `sky_visibility`), and close the UE 5.9 ACES vs WebGPU AgX Japanese Maple vibrancy gap via physically grounded anthocyanin forward scatter in `leaf_transmittance_albedo` with re-cooked UE 5.9 `.uasset` defaults.

## Acceptance Criteria

- **R1 — Directional Hierarchical Stress-Field Bark Fissuring (`crates/telperion-materials`, `crates/telperion-render`, `plugins/unreal/Telperion`):**
  - `crates/telperion-materials/src/shaders/bark_bake.wgsl` and `crates/telperion-materials/src/cpu/bark.rs` replace Voronoi `F2 - F1` ridges with 9-track primary + 15-track secondary circumferential stress fissures (`stress_fissure_field` with continuous across-ridge `ridge_u`), ridge-bounded tapering cross-cracks (`cross_crack_field` with continuous `plate_v`), asymmetric lifted flake edges & shadow micro-undercuts, branch-whorl flow deflection (`stress_knot_warp`), and horizontally taut jagged torn lenticels (`torn_lenticels`).
  - Periodic wrap error across `x` and `y` atlas seams stays `< 1e-4`, CPU vs GPU mip-chain parity stays `< 1.5 / 255` MAD, and close-up stills across Oak, Birch, Cherry, Maple, and Spruce show zero Voronoi tiling.
- **R2 — Analytic Per-Blade 3D Physical Leaf Deformation (`crates/telperion-materials`, `crates/telperion-render`, `plugins/unreal/Telperion`):**
  - Canonical `leaf_blade_curl` in `crates/telperion-materials/src/shaders/material_math.wgsl` transpiles via `naga` into `plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush` (`ue5_material_math_ush_matches_canonical_wgsl_without_drift` passes).
  - Wired into WebGPU `foliage.wgsl` and `forest_foliage.wgsl` (vertex displacement + analytical normal perturbation `N' = normalize(N - dz/ds * T - dz/dv * B)`, gated off for Clay mode, flower organs, and stalks) and UE 5.9 `TelperionDefaultMaterials.cpp` (`BuildLimbPoseWPO` + `FoliagePbr` `OutNormal`).
  - Zero leaf-petiole detachment (`s = 0` displacement and slope vanish smoothly to `0`), rigid conifer needles driven continuously by `thickness` (zero species branches), and `0` differing pixels in Clay mode.
- **R3 — Rough-Dielectric GGX Bark IBL, Deeper Volumetric Canopy Contrast & Natural Maple Parity:**
  - `bark_ibl_ggx_weights` (Lazarov 2013 split-sum GGX + Fdez-Aguera multi-scattering energy conservation, `F0 = 0.035`, zero plastic rim highlight) replaces the crude `(1 - r)^2 * cavity` bark IBL specular approximation in `wood.wgsl` and `forest_wood.wgsl`.
  - `canopy_interior_bounce` and deeper `sky_visibility` interior occlusion in both WebGPU (`wood.wgsl`, `forest_wood.wgsl`, `foliage.wgsl`, `forest_foliage.wgsl`) and UE 5.9 (`TelperionDefaultMaterials.cpp`) separate sunlit outer crown clusters from shadowed interior pockets with warm chlorophyll/anthocyanin transmitted bounce.
  - `leaf_transmittance_albedo` adds physically grounded anthocyanin red-band forward scatter (zero change on green foliage), closing the UE 5.9 ACES vs WebGPU AgX Japanese Maple luminance gap while keeping `orange_clip <= 2%`, `purple == 0%`, and Oak/bark parity intact.
  - All 3 UE 5.9 `.uasset` files in `plugins/unreal/Telperion/Content/Materials/` are re-cooked (`TelperionPathBGraphVersion = 3.0`), `RunUAT.sh BuildPlugin` succeeds with clean `${ORIGIN}` `ldd` resolution, and 14/14 UE 5.9 Vulkan Visual QA gates pass.
- **R4 — Performance & Visual Evidence:**
  - RTX 3080 Studio GPU frame time delta stays `<= +0.45 ms` over master `aa615be53` across whole-tree, bark close-up, and leaf close-up views; UE 5.9 Vulkan stays `>= 180 FPS` on both Age-40 Oregon White Oak and Japanese Maple.
  - Matched BEFORE (`aa615be53`) vs AFTER full-res 1024×1024 WebGPU Studio PNGs (Oak bark/leaf/whole/clay, Birch bark/whole, Maple leaf/whole/bark, Cherry bark, Spruce bark/crown) and UE 5.9 Vulkan QA shots (`01`..`08` including `02b`, `03b`, `06b`, `07b`) are staged in `/tmp/telperion-gallery/stress-field-bark-and-3d-leaf-curl/{before,after}/`, visually self-audited, and summarized in `.flow/evidence/stress-field-bark-and-3d-leaf-curl/RESULT.md`.

## Boundaries

- **Strictly owned paths:** `crates/telperion-materials/**`, `crates/telperion-render/src/material_atlas/**`, `crates/telperion-render/src/shaders/{bark,leaf,wood,foliage,forest_wood,forest_foliage}.wgsl`, `plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush`, `plugins/unreal/Telperion/Source/TelperionRuntime/Private/TelperionDefaultMaterials.cpp`, `plugins/unreal/Telperion/Content/Materials/*.uasset`, `.flow/specs/stress-field-bark-and-3d-leaf-curl.md`, and `.flow/evidence/stress-field-bark-and-3d-leaf-curl/**`.
- **Untouched:** `crates/telperion-core/**`, `crates/telperion-render/src/shaders/{wind,common,shadow,forest_shadow}.wgsl`, `crates/telperion-ffi/**`, `plugins/unreal/Telperion/Source/TelperionRuntime/{Public,Private}/TelperionTreeComponent.{h,cpp}`, and `src/**`.
- **Non-negotiables:** 100% Path B mathematical/procedural (zero static bitmaps, zero species branches), Clay mode 100% byte-identical (`0` differing pixels).

## Decision Context

- **Pure circumferential stress tracks without linear Y track-index drift:** A linear `helicity * q.y` shift inside the track index breaks tile Y-periodicity across `y -> y + 1`. Keeping tracks periodic in `q.x` with smooth `2*pi`-periodic axial meander preserves `< 1e-4` wrap continuity on both axes while `bark_coords_collar` supplies seamless cylindrical helicity and branch-collar deflection on the mesh.
- **Continuous compliance & unified blade scale via canonical `leaf_blade_curl` (zero species branches):** Both WebGPU Studio/Forest and Unreal Engine 5.9 call the identical canonical `leaf_blade_curl(coord, seed, thickness)` (`68 mm` reference blade length, `30 mm` half-width, exact analytical derivatives matching central finite differences, displaced along vertex normal), where broadleaves (`thickness` `0.45–0.65`) receive full analytic 3D arch/cup/twist and thick conifer needles (`thickness` `~3.0`) smoothly damp to `0.0` via `1.0 - smoothstep(1.15, 2.20, thickness)`.
- **Grazing shadow receiver bias for curved blades (`shadow.wgsl` untouched):** Because `shadow.wgsl` is outside owned paths and renders undisplaced silhouettes, `foliage.wgsl` and `forest_foliage.wgsl` floor the receiver normal bias denominator (`max(abs(sun_dot), 0.35)`) so curved blades avoid self-shadow acne against their own shadow depth.
- **Strict red-dominant anthocyanin forward scatter in `leaf_transmittance_albedo`:** Previously, `leaf_transmittance_albedo` only modeled green chlorophyll mesophyll scatter (`green = max(g - 0.5*(r+b), 0)`), which evaluated to `0` on red Japanese Maple foliage and left UE 5.9 ACES Maple darker than WebGPU AgX. Adding strict red-dominant `red_antho = saturate(r - max(g, b))` forward scatter lifts UE 5.9 Maple vibrancy (`maple05` median `0.238 -> 0.288`) while evaluating to exact `0.0` on all green-dominant species.
- **Follow-up documentation note (outside owned paths):** `docs/unreal-plugin.md:82` still describes `M_TelperionDefaultFoliage` `SubsurfaceColor` as unboosted transmittance; updating that line to mention `transmissionStrength`-gated `canopy_interior_bounce` and `leaf_blade_curl` WPO/normal is deferred to an authorized docs follow-up because `docs/unreal-plugin.md` is outside this branch's owned paths.
