---
id: organic-per-blade-leaf-orientation-shape-and-color-variation
title: Organic Per-Blade Leaf Orientation Shape and Color Variation
---

## Goal

Eliminate the mechanical, cloned appearance of foliage across both WebGPU (Studio and Forest) and Unreal Engine 5 by fixing the shared structural root causes in `telperion-core`, `telperion-materials`, `telperion-render`, and `plugins/unreal` — with **zero extra draw calls** and **zero extra per-instance bytes**:

1. **Per-blade identity inside multi-leaf sprays & decorrelated variation channels** (`crates/telperion-materials/src/shaders/material_math.wgsl`, `crates/telperion-materials/src/cpu/variation.rs`, and naga-generated UE5 `.ush`):
   - Production crowns place rigid 2–5 leaf composite sprays (`crates/telperion-core/src/pipeline/grow/spray.rs`) where `shaft_seed` (`material_math.wgsl:636-641`) currently returns the instance seed unchanged for flat blades, giving all 2–5 neighboring leaves identical hue, brightness, flush, curl, width, length, and droop.
   - Extend per-blade identity in `shaft_seed` to flat blades using each blade's own local `frame.xyz` (plus element index / base-to-tip position along the spray), and draw independent decorrelated hash channels (`vary(seed ^ k)`) so width/length, hue/brightness, droop, twist, and surface gloss are no longer locked to the same two random numbers.
2. **Per-blade petiole pose law & spray chirality** (shared core math in `telperion-materials`, applied identically in `foliage.wgsl`, `forest_foliage.wgsl`, `shadow.wgsl`, `caster.wgsl`, and `TelperionDefaultMaterials.cpp`):
   - Rotate each blade independently around its petiole attachment from three botanical developmental causes:
     - **Sky-exposure inclination** (from the existing packed `sky` byte: shaded interior leaves orient flatter to harvest diffuse sky; sunlit outer leaves tilt steeper to reduce heat/photoinhibition).
     - **Lamina-load droop** (continuous gravitational bend/pitch proportional to lamina span and petiole slenderness, not a narrow downward-only constant).
     - **Petiole twist and yaw** (continuous organic freedom scaled by authored `/canopy/scatter` and petiole slenderness `connectorLength / length`, breaking the rigid spray template without detaching blades from their twig).
   - Add a **50/50 per-spray chirality flip** (mirroring spray X from one seed bit) to represent natural left/right spiral phyllotaxis handedness per shoot.
   - Pad foliage bounds conservatively by blade reach where needed so frustum/shadow culling never clips posed blades.
3. **Fix `place_carried_sprays` orientation & size wiring** (`crates/telperion-core/src/pipeline/grow/foliage_pack.rs`):
   - Fix the roll-arc centering bug (`foliage_pack.rs:909-911`) where blending `[0, 2π)` with `[-π/2, π/2)` centers sprays off to one side (`+π(1 - lightBias)`, ~`+77°` for European beech) instead of centered around up: use a symmetric centered arc `phi = (u - 0.5) * PI * (2.0 - light_bias)`.
   - Wire authored `/canopy/scatter` and `/canopy/sizeVariation` (currently dead on carried crowns at `foliage_pack.rs:451-469`) into carried-spray orientation freedom and scale spread (replacing hard-coded `±0.15`), and give single-leaf (`k = 1`) sprays natural roll freedom instead of locking `roll = 0`.
4. **Multi-scale color, surface & close-up normal fidelity** (`telperion-materials`, `foliage.wgsl`, `forest_foliage.wgsl`, `TelperionDefaultMaterials.cpp`):
   - **Shoot/branch-cohort pigment variation:** Add a shared shoot-cluster color/value shift (using limb ID where bound — `foliage_limbs`, `limb_morph`, UE `CustomData[0]` — with a smooth quantized local-position neighborhood fallback when static Studio omits `foliage_limbs`), replacing the forest-only sine wave with one shared core law.
   - **Base-to-tip spray age gradient:** Younger distal blades on a shoot read slightly fresher/brighter than older basal blades.
   - **Per-blade pigment, roughness, gloss & translucency spread:** Broaden natural per-blade hue/luminance/chroma variation beyond the current ~2 L* perceptual threshold, and vary cuticle roughness/gloss and backlighting translucency by sky exposure (sun leaves thicker/glossier, shade leaves thinner/more translucent) plus per-blade seed.
   - **Distance-aware `canopy_normal` fade (owner-approved):** Fade WebGPU's crown-ellipsoid normal blending (`canopyNormal`) down as individual leaves resolve at close/mid range (driven by the existing `subpixel` footprint), so close-up crowns show full orientation-driven light/shadow contrast across individual blades while distant silhouettes retain coherent canopy mass shading.
5. **Per-blade silhouette individuality** (`telperion-materials`, `foliage.wgsl`, `forest_foliage.wgsl`, `shadow.wgsl`, `caster.wgsl`, `TelperionDefaultMaterials.cpp`):
   - Apply cheap per-blade SDF domain warp inside the blade frame (bilateral asymmetry, slight lobe/tooth phase shift, and wider independent length/width/camber/twist variety) plus a subtle season-linked natural edge-imperfection/weathering mask (strictly subtractive inside the carrier quad) applied identically across lit, depth, shadow, and UE5 alpha-mask passes.

## Acceptance Criteria

1. **Zero-bloat contract:**
   - Zero additional GPU draw calls and zero additional per-instance bytes across WebGPU (Studio, Forest) and UE5.
   - `cargo test --profile ci -p telperion-core --test generation_limit_guard` and `cargo test --profile ci -p telperion-render --lib compile_size` pass.
   - All shared variation/pose/color/silhouette math lives in `telperion-materials` (CPU Rust parity + WGSL + naga-generated UE5 `.ush`), with zero species/preset name branches anywhere in generator, shader, or plugin code.
2. **Quantitative organic-variation tests (new narrow core/material tests, red on base `88112df68` and green after):**
   - **Roll-arc symmetry:** Carried sprays on European beech and English oak have mean roll azimuth centered near 0° (within ±15°, eliminating the +77° one-sided lean bias) and non-zero roll spread on `k = 1` single-leaf crowns.
   - **Authored parameter responsiveness:** Changing `/canopy/scatter` and `/canopy/sizeVariation` on a carried crown measurably changes leaf-orientation angular dispersion and blade scale standard deviation (no longer dead rows).
   - **Per-blade independence inside a spray:** Two blades belonging to the same spray instance produce distinct seeds, distinct decorrelated color/hue/luminance, distinct petiole pose angles (non-zero pairwise normal/angle divergence inside a spray), and distinct SDF silhouette warp values, while remaining deterministic for the same seed.
   - **Multi-scale color spread:** Measured per-blade linear luminance standard deviation and hue/chroma spread across a mature deciduous crown exceed the old ~2 L* flat baseline while preserving botanical species identity (no rainbow noise).
   - **Shadow & UE5 parity:** `shadow.wgsl`, `caster.wgsl`, and `TelperionDefaultMaterials.cpp` share the same pose/silhouette/alpha-mask contract so shadow silhouettes match lit blades and the UE5 plugin compiles cleanly against updated `.ush` / FFI headers.
3. **Visual QA (mandatory before PR):**
   - Capture paired before (`88112df68`) vs after native stills (whole-tree + tight macro crown close-ups) on at least **European Beech**, **English Oak**, **Japanese Maple**, **Silver Birch**, and **Yoshino Cherry** (verifying PR #307 spring blossoms stay clean with zero spiky leaves and zero detached/floating blades!).
   - Visually inspect every still to confirm blades inside sprays visibly diverge in orientation, shape, and color/value, close-up lighting reveals rich normal-driven leaf contrast, distant canopy mass stays cohesive, and no silhouette/shadow mismatch or clipping occurs.
4. **Verification & CI:**
   - Run targeted tests while iterating, then verify once through `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` (noting any inherited base-identical local renderer failures transparently if present, without loosening any assertions), plus Studio/web browser build & tests (`npm run typecheck`, `npm run build`, `node scripts/artifact-budgets.mjs`).
   - Open a Draft PR with clear Change / Proof / Look here / Decisions / Open sections (`docs/pr-format.md`) and complete Flow-Next One review to `SHIP`.

## Boundaries

- Do **not** split sprays into 2–5× separate CPU instances unless a proven defect makes per-blade GPU pose impossible (escalate first if so).
- Do **not** add new species-specific branches or switches; all behavior must be continuous and driven by existing botanical parameters (`/canopy/scatter`, `/canopy/sizeVariation`, `leafFormVariation`, `leafChromaVariation`, `connectorLength / length`, `sky`, season clock).
- Do **not** regress PR #307 seasonal phenology, Yoshino Cherry's zero-spike spring bloom, or `LimbPoseTex` GPU wind/branch-push compatibility in WebGPU or UE5.
- Do **not** modify or touch `/tmp/telperion-ue-photoreal-grove/pt_frames/` or `/home/daniel/Videos/telperion-launch-story/`.
- Do **not** merge the PR; leave it open and ready for operator review/approval once review returns `SHIP` and checks pass.

## Decision Context

- **Root-cause basis:** Verified by Fable 5.2 investigation (`s-1779`) on `master` `88112df68` and host code checks (`crates/telperion-render/src/lib.rs`, `studio_wire.rs`, `shadow.wgsl`, `TelperionDefaultMaterials.cpp`, `TelperionTreeComponent.cpp`).
- **Owner approvals (2026-12-20):**
  - Approved building this 5-part shared-core architecture, including distance-aware `canopy_normal` fade at close range (`subpixel` footprint).
  - Requested building with **Gemini Neon** (`gemini-4-neon`).
  - Confirmed organic leaves land before re-shooting the upgraded UE5 showcase demo.
- **Generator evolution policy (`AGENTS.md`):** Intentional fidelity improvements may change packed bytes and seeded visual output; retain determinism on repeat runs and update affected golden/byte tests with measured visual and numerical evidence.
- **UE5 HWRT note:** `TelperionDefaultMaterials.cpp:899` and `TelperionTreeComponent.cpp:93,838` already set `bAlwaysEvaluateWorldPositionOffset = true` and `bEvaluateWorldPositionOffset = true`. Confirm during build whether UE5 HWRT Lumen reflects the per-blade WPO pose or requires `bEvaluateWorldPositionOffsetInRayTracing` / blade-level fallback, and document the measured finding in the PR.

## Open Questions

- Pivot reconstruction vs shared per-vertex pivot attribute on the spray template mesh: prefer clean frame/base reconstruction if accurate on cupped blades; if cupped blades show noticeable petiole detachment, adding one static per-vertex pivot attribute on the shared template (a few KB per species, zero per-instance cost) is approved — choose the cleaner option and prove zero detachment in macro close-ups.
- Single unified seed law vs preserving PR #307's axis-x autumn cohort ordering: prefer decorrelating per-blade channels cleanly while keeping PR #307's autumn phenology tests green (update only if a unified hash demonstrably improves autumn stagger without breaking phenology acceptance).
