---
id: physical-3d-detached-curling-bark-strips
title: Physical 3D detached curling bark strips
---

## Goal

Grow physically lifted 3D bark strips, curling ribbons, and loose shaggy plates from the same exfoliation field that ages and colors the underlying wood. At close range, bark breaks the silhouette, reveals its underside, casts physical shadows across younger tissue, and stays attached as the tree bends in wind. At distance, the geometry returns continuously to shader-only exfoliation without visible popping.

Prerequisite (not yet on master): `multi-age-bark-exfoliation` (PR #280).

## Botanical Scope

One continuous parameter space dormant at zero, with zero species branches and zero artificial strip limits:
- **Broad-leaved Paperbark:** Thin, overlapping cream/tan papery sheets with irregular lifted margins and curled tips.
- **Shagbark Hickory:** Long, substantial axial plates retained near the middle or one end with projecting loose ends.
- **River Birch:** Fine transverse bands curling back on themselves and exposing contrasting younger tissue.
- **Eucalyptus:** Long, narrow hanging ribbons interspersed with smooth exposed wood.
- **Madrone:** Broad, thin cinnamon-colored flakes rolling away from the smoother surface beneath.

## Architecture & Existing Codebase Analysis

Checked against `origin/master` (`50534dbc5`) and PR #280 (`39def77ad`):
- `crates/telperion-materials/src/shaders/exfoliation.wgsl`: Canonical rest-space plate sites, exposure ages, directional stretch, and maturation gates. Physical release must derive directly from this shared rest-space field so sheet roots stay locked to shader exfoliation and never slide under camera-filtered material noise.
- `crates/telperion-core/src/pipeline/surface/` (`build.rs`, `frames.rs`, `curve.rs`, `curve/tessellate.rs`, `encode.rs`) & `mesh.rs`: Preserve the structural closed wood shell; attach sparse curve-anchored sheet descriptors that evaluate against actual displaced wood surface frames (flutes, forks, buttresses) rather than nominal cylinders.
- `crates/telperion-render/src/curve.rs`, `curve/target.rs`, `forest/curve_arena.rs`: Expand physical sheets adaptively within per-view pixel budgets on GPU, stream through `ForestCurveArena` with unique ownership across overlapping pages, and select the exact dormant pipeline when inactive.
- `crates/telperion-export/src/wood.rs` & `rig.rs`, `crates/telperion-ffi/src/mesh.rs`, `plugins/unreal/.../TelperionTreeComponent.cpp`: Materialize sheets inheriting owning limb wind/skinning bindings with valid underside normals/winding for glTF and live UE5.

## Proposed Continuous Parameter Surface

Reuse existing PR #280 rows (`exfoliation`, `peelCurl`, `plateCellScale`, `plateElongation`, `plateEdgeLift`, `ridgeScale`, succession pigments) and add minimal continuous release controls (default `0`, dormant at `0`):
- `/material/barkRelease` (`0..=1`, default `0`): Physical detachment and outward curl lift of older exfoliating plates.
- `/material/barkThickness` (`0..=1`, default `0`): Physical thickness of the released outer bark sheet (papery -> substantial shaggy plate).
- `/material/barkTatter` (`0..=1`, default `0`): Susceptibility of released margins to irregular tearing and free-edge contour variation.

## Acceptance Criteria

- **R1 — Physical geometry:** At close range, active bark emits real triangles with visible silhouette separation, readable undersides, curved free edges, and cast shadows onto exposed younger wood.
- **R2 — Botanical continuity:** Walk new parameters smoothly from `0` to `1` across all five reference habits without discrete jumps.
- **R3 — Surface attachment:** Every sheet keeps a retained attachment on its owning wood surface; zero floating fragments, zero Z-fighting, no inverted normals, and no trunk self-intersection.
- **R4 — Motion & shadows:** Hero, streamed Forest, and live UE5 carry sheets with owning limbs under strong wind with coherent raking shadows.
- **R5 — Continuous LOD:** Continuous approach, retreat, and orbit transition smoothly between physical 3D strips and shader-only exfoliation without visible popping.
- **R6 — Consumer parity:** CPU reference, Hero GPU, Forest GPU, glTF export, and live UE5 agree on retained sites, attachment side, and curl direction.
- **R7 — Dormancy & performance:** 11/11 shipped presets byte-identical at `0`; <=0% dormant GPU change independently on Hero and Forest (RTX 3080 ABBA); Wasm under ceiling and 3.5 GiB distribution memory gate.

## Boundaries & Open Owner Decisions Before Build

- **In scope:** Partially released 3D bark sheets on mature trunks and boughs across Hero, Forest, CPU, GLB, and UE5.
- **Out of scope:** Fallen ground debris, soft-body cloth simulation, new catalogue species, artificial strip count caps.
- **Owner decisions before unparking:**
  1. Confirm minimal release parameter set (start with `/material/barkRelease` alone vs all three).
  2. Active GPU and memory cost envelope for close-up Hero and mixed Forest views.
  3. Whether secondary wind flutter on free tips is required or rigid wood-coupled motion suffices.
  4. Exact binary descriptor layout and distance-handoff tolerance between physical strips and shader exfoliation.
