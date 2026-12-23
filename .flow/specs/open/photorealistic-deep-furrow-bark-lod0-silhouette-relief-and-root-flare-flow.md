# Photorealistic Deep-Furrow Bark, LOD0 Silhouette Relief, and Root-Flare Flow

## Goal

Raise Telperion's procedural bark and root-flare fidelity across WebGPU (Hero Studio & Forest) and Unreal Engine 5.9 to photorealistic old-growth standards whenever a species' continuous bark parameters call for deep fissures, gnarled root buttresses, inner-periderm color contrast, crustose lichen, and basal woodland moss—while keeping smooth-bark species (beech, birch, young stems), twigs, mid/far LODs, Wasm size budgets, and real-time 40–52 FPS UE 5.9 HWRT Lumen performance intact.

All new behavior must remain 100% continuous, dormant where structure is absent (`0` = no change), free of species or template switches, and anchored in canonical shared math (`telperion-core` / `telperion-materials` -> transpiled `TelperionMaterialMath.ush`) so WebGPU and UE 5.9 advance together.

## Acceptance Criteria

### Phase 1 — Scale-Aware Anastomosing Bark Atlas & Calibrated Height/Normals (Core + Materials)
1. **Scale-aware tile physical dimensions (`crates/telperion-materials/src/shaders/material_math.wgsl`, `bark_bake.wgsl`, `crates/telperion-materials/src/cpu/bark.rs`):**
   - Stop hardcoding `0.36 × 0.48 m` tile width / `4.0 cm` spacing regardless of `ridgeScale`. Derive physical tile width smoothly from `ridgeScale` (anchored at `0.36 m` for `ridgeScale <= 0.03 m`, scaling linearly up to `1.44 m` for coarse `ridgeScale = 0.12 m`, with `tile_y = tile_x * 1.333`), passed consistently into `bark_coords`, Pass-3 Scharr normal denominator, and CPU parity bake.
   - Add low-frequency rest-space domain warp (`~1.2–1.8 m` wavelength) so massive `1.2–1.5 m DBH` trunks show zero visible circumferential wallpaper tiling.
2. **True braided/anastomosing macro ridges + meso sub-plates in `total_h`:**
   - Replace the 9 non-crossing parallel sinusoidal tracks in `bark_bake.wgsl` (and CPU parity `cpu/bark.rs`) with a 2D-periodic anisotropic Voronoi / ridge-skeleton network warped by helical tension + knot deflection, continuously controlled by `ridgeScale`, `plateScale`, and `furrowStrength`, so primary fissures naturally fork, weave diagonally, and merge into irregular `5–15 cm` spindle ridges when coarse/deep parameters are authored.
   - Promote meso stepped exfoliating sub-plates (`strata_detail`, `lifted_flank`, `shingle_lip`) and irregular diagonal/horizontal cross-checks into `total_h` (not only `fibre_signal`) so Pass-2 curvature, 8-direction horizon AO, Pass-3 Scharr normals, and POM all resolve crisp stepped sub-plate cliffs.
   - Calibrate Pass-3 Scharr normals to physical relief depth (`furrowStrength * ridgeScale`) rather than hardcoded `6.6 mm`, and store linear un-squashed signed height in `BarkAtlasA.z` (removing the `h / (1.0 + 2.2 * abs(h))` double-compression in `bark.wgsl` and `TelperionDefaultMaterials.cpp`).
   - Keep `1024²` as the canonical default atlas resolution across WebGPU/Wasm/Forest; preserve UE 5.9's existing optional `2048²` hero bake support in `telperion_bake_bark_maps`.

### Phase 2 — Inner-Periderm Stratification, Un-Clamped UE5 Cavity Contrast, Sharper POM & Physically Driven Velvet Moss / Lichen
3. **Continuous inner-periderm / cork color & roughness stratification (`crates/telperion-core/src/material/params.rs`, `material_math.wgsl`, `bark.wgsl`, `TelperionDefaultMaterials.cpp`):**
   - Expose continuous developmental parameters (dormant at `0` so existing presets retain backward-compatible defaults) for exposed inner periderm/cork tissue (`innerBarkRed/Green/Blue` + `innerBarkExposure` or equivalent canonical continuous rows) blending cleanly along deep unweathered fissure walls and fresh cross-crack faces (`-height` × `(1 - weathering)`), contrasting against weathered ash-grey outer ridge crowns (`weatheringStrength` + convex curvature + sun exposure).
4. **Un-clamp UE 5.9 deep crevice AO, albedo, and roughness contrast (`plugins/unreal/Telperion/Source/TelperionRuntime/Private/TelperionDefaultMaterials.cpp`):**
   - Lower UE5's `OutAO` floor from `0.32` down to `0.06` where deep cavity & horizon shade warrant it; remove the `max(albedo, baseCol * 0.45)` clamp that washes out deep fissure troughs; raise `horizonAo` weight from `0.44` to `~0.80`; widen `OutRoughness` range from `[0.78, 0.98]` to `[0.52, 0.98]` so freshly fractured inner-cork crevices retain natural dry-wood contrast against chalky `0.94–0.98` weathered outer ridge crests and lichen.
   - Recook all 4 UE 5.9 default `.uasset` materials cleanly (`0` errors, `0` warnings) while preserving PR #309's Vulkan RT-safe `Texture2DSample` + `RayTracingQualitySwitch` + `M_TelperionDefaultFoliageRt.uasset`.
5. **Upgraded close-up POM + horizon self-shadowing (`bark.wgsl`, `TelperionDefaultMaterials.cpp`, `material_math.wgsl`):**
   - Scale `bark_depth` ceiling smoothly with `ridgeScale * furrowStrength` (up to `~0.055 m` on giant furrowed trunks when `ridgeScale >= 0.08 m`, unchanged `<= 0.034 m` for smaller `ridgeScale`).
   - Within close-up hero distance (`< 4.5 m`), run adaptive 8–12 step POM at sharper mip LOD (`log2(max(1.0, 2.0 * dist))`), smoothly stepping down to 4 steps and `0` beyond `5–8 m` so mid/far forest performance is unaffected.
6. **Canonical velvet moss overcoat & macro-clumped crustose lichen (`material_math.wgsl`, `bark.wgsl`, `TelperionDefaultMaterials.cpp`):**
   - Unify `bark_weathering` in canonical `material_math.wgsl` (shared by WebGPU and UE 5.9 HLSL).
   - Replace dark multiplicative moss tinting (`1.0 - moss * vec3(...)`) with a physically layered bryophyte overcoat (`mix(albedo, moss_albedo, moss_mask)`) driven continuously by collar height, upward surface normal, shade/aspect, bark crevice fill, and **root-buttress valley concavity** (Phase 4), softening normals toward fuzzy upward micro-tufts, raising roughness to `~0.95`, and adding velvety grazing sheen.
   - Extend crustose lichen (`bark_rosette_patina`) visibility continuously out to `~6–8 m` (Nyquist-gated rather than hard `2.35 m` cutoff), modulate colonies by rest-space macro clumping (`~0.8–2.0 m`) to break tile repetition, and add subtle raised thallus rim normal.

### Phase 3 — Girth- & Furrow-Gated LOD0 3D Macro Silhouette Relief (Option A: Rest-Pose Baked Macro Geometry)
7. **Bidirectional macro 3D silhouette relief (`3–5.5 cm` peak-to-trough) without runtime WPO/HWRT refit cost:**
   - Unlock `bark_displacement_offset` distance fade proportional to trunk diameter (`near_hi = clamp(radius * 10.0, 2.35, 9.0)`), scale girth factor continuously up to old-growth trunks (`clamp(radius / 0.14, 0.35, 2.2)`), and enable bidirectional ridge protrusion + inward V-fissure carving (`h * amp`, clamped to `<= 0.15 * radius` to prevent thin-limb self-intersection).
   - **Adaptive lower-bole & primary-root density ONLY where `furrow_depth > 0.14` AND `radius > 0.10 m`:**
     - **UE 5.9 (`telperion-core` / `telperion-ffi` + PR #309 multi-LOD `UStaticMesh`):** Apply girth- & furrow-gated adaptive circumferential (`up to 96–144` sides) and axial (`~6–8 cm` rings on lower trunk `y < 6 m` and primary roots) subdivision **strictly on LOD0** (`~+20k` verts / `+35–40k` static tris on a giant `1.4 m DBH` hero trunk; `0` extra verts on LOD1/LOD2, smooth-bark species, branches, twigs, or young trees). Bake macro low/mid-frequency ridge relief directly into rest-pose LOD0 vertex positions and area-weighted geometric normals during mesh build (via `telperion-materials::cpu::bark` in `telperion-ffi` / core), yielding **exact VSM shadows**, **exact geometric normals**, **`0.0 ms` extra WPO**, and **`0.0 ms` extra HWRT BLAS refit cost**.
     - **WebGPU Hero (`curve_walk.wgsl`, `curve_emit.wgsl`) & Forest near band (`forest_curve.wgsl`):** Apply matching girth- & furrow-gated close-up tessellation (`dist < near_hi`, up to `192–256` sides Hero / `96–128` sides Forest closest hero band) with matching displaced rest-pose geometry + analytic/finite-difference normals so camera and shadow passes agree with zero detached shadows. Replace or subsume the crude legacy 5-lobe `FURROW_LOBES` sine wave cleanly where organic braided relief is active.

### Phase 4 — Seamless Root-Flare Fillet Welding, Buttress UV Flow & Valley Concavity
8. **Primary surface root `Fillet` welding & dual-chart UV blending (`crates/telperion-core/src/pipeline/surface/curve.rs`, `fillet.rs`):**
   - Include primary surface roots (`root.parent.is_none()`) in the existing 32-meridian `Fillet` + `contact_charts` welding pipeline so root buttresses transition smoothly out of the trunk wall with continuous dual-chart bark grain flow across the collar instead of hard tube-into-cylinder seams.
9. **Metric-accurate buttress & elliptical-root UVs + subtle root gnarl (`curve_emit.wgsl`, `build.rs`, `section.rs`, `fluting.rs`, `telperion-ffi/src/mesh.rs`):**
   - Pass effective buttressed radius `r_eff = p.radius + buttress.x` (not core `p.radius`) into vertex `radius` / `wood_radii` so bark ridges maintain uniform physical width across flared buttresses, with gentle collar-directed azimuth fanning into adjacent root exits as `y -> 0`.
   - Re-parameterize elliptical surface-root vertex `angle` by ellipse arc length (cumulative-chord / Ramanujan approximation) to eliminate up to `2.6×` flank stretch.
   - Relax `fluting.rs` `if is_root` hard-zero to a gentle girth-gated organic gnarl on thick exposed root shoulders (`radius > 0.10 m`).
10. **Root-buttress valley concavity for shading (`buttress.rs`, `collar.wgsl`, `TelperionDefaultMaterials.cpp`):**
    - Expose continuous root-valley concavity (where `buttress.x` sits low between adjacent collars) to `bark_weathering` so basal velvet moss and damp humus naturally creep highest inside recessed root-flare valleys.

### Phase 5 — Verification, Preset Calibration, Budgets & Visual Proof
11. **Old-growth conifer calibration & zero smooth-bark regression:**
    - Tune a deep-furrow old-growth reference preset point (e.g., mature lower-bole parameters on an appropriate coarse conifer preset or dedicated showcase specimen) demonstrating braided ash-grey ridges, warm cinnamon inner crevices, sage crustose lichen, and velvet moss in root-flare valleys, while verifying `european-beech` and `silver-birch` exhibit zero regressions (0 extra vertices on smooth bark, intact peeling strips).
12. **Budgets & Performance Gates:**
    - `dist/telperion.wasm` stays strictly within `scripts/artifact-budgets.mjs` (`<= 1,338,000 B`; keep heavy CPU macro-displacement evaluation in `telperion-materials`/`telperion-ffi` so Wasm growth stays `<= 4–6 KB`).
    - UE 5.9 real-time 48-tree HWRT Lumen grove stays `>= 30 FPS` (`0` material fallbacks, `0 ms` extra WPO/BLAS refit) and `scripts/ue-visual-qa.sh` passes all gates.
    - Before/After native WebGPU (`1024×1024`) AND UE 5.9 (`1080p` HWRT Lumen) close-up trunk + root-flare + silhouette + smooth-bark comparison sheets are visually inspected and staged under `.flow/evidence/photorealistic-deep-furrow-bark-lod0-silhouette-relief-and-root-flare-flow/` (curated summaries/sheets only; raw outputs in `raw/`).
    - Full local verification (`generation_limit_guard`, `compile_size`, `telperion-ffi` tests, C++ `ffi_smoke`, `scripts/ue-visual-qa.sh`, `scripts/gate.py` via `telperion-heavy 8 --threads 4 -- ...`) and cross-family Flow-Next One review reach `SHIP` before opening a Draft PR.

## Boundaries

- Do NOT introduce species-name or template-name branches anywhere in generator, materials, shaders, or UE plugin.
- Do NOT break PR #309's multi-LOD `UStaticMesh`, Vulkan RT-safe `Texture2DSample` / `M_TelperionDefaultFoliageRt.uasset`, GPU twig flex, or zero-rebuild `SetSeason`.
- Do NOT rely on Editor-only UE5 Nanite tessellation for the core runtime path (cooked Runtime/Shipping builds must get the full LOD0 relief).
- Do NOT touch `/tmp/telperion-ue-photoreal-grove/pt_frames/`, `/tmp/telperion-ue-photoreal-grove/hwrt_frames/`, or `/home/daniel/Videos/telperion-launch-story/`.
- Run all UE 5.9 GPU work as `telperion-heavy <GB> --card -- ...` (`docs/heavy-queue.md`) and wrap heavy Cargo commands in `telperion-heavy 8 --threads 4 -- ...`.
- Open a **Draft PR** only (do NOT merge).

## Decision Context

- **2026-12-21 (Owner):** Operator reviewed the deep-furrow old-growth bark & root-flare gap analysis (`s-1851`), confirmed Option A (rest-pose baked LOD0 macro silhouette relief, `~+20k` verts / `+35–40k` static tris strictly gated to thick furrowed lower trunks & primary roots, `0 ms` WPO / `0 ms` HWRT refit), and approved publishing & building **all 4 phases together** in `open/`.
- **Botanical check (AGENTS.md 2026-12-15):** Every new parameter models a developmental/environmental propensity (inner rhytidome exposure, bryophyte colonization, crustose lichen clumping), relaxes artificial core/shader restrictions (fixed 9 non-crossing tracks, surface root fillet skip, un-buttressed UV radius, UE5 AO/roughness clamps), and preserves organic per-seed macro diversity.

## Open Questions

- None blocking; if any shader budget or `dist/telperion.wasm` ceiling trade-off arises during implementation, escalate to host before relaxing any acceptance criterion.
