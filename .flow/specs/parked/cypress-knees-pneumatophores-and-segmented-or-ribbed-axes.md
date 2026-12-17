---
id: cypress-knees-pneumatophores-and-segmented-or-ribbed-axes
title: Cypress knees, pneumatophores and segmented or ribbed axes
---

## Goal

Extend Telperion's continuous botanical space to grow the remaining two classes of specialized structural axes identified in the 30-hard-species audit:
1. **Upward root pneumatophores:** Broad Bald Cypress knees and slender Black Mangrove breathing roots emerging upward from established horizontal surface roots under waterlogged conditions.
2. **Segmented & ribbed non-woody/specialized axes:** Periodic developmental nodal ridges and internode constrictions along Giant Bamboo culms, plus persistent longitudinal ribs along columnar cacti and euphorbia.

Prerequisite (not yet on master): `adventitious-aerial-roots` (PR #278) for upward root initiation.

## Botanical Scope & Recommended Split When Unparked

These two mechanisms are orthogonal and should split cleanly into two independent build specs when unparked, keeping this parked document as the umbrella audit record:
- `upward-root-initiation` (depends on `adventitious-aerial-roots`): root lineage, wet-site eligibility, upward growth/thickening, allocation, and grounded motion.
- `segmented-and-ribbed-stem-sections` (depends only on existing shared surface pipeline): developmental nodal landmarks, radial profile composition, sampling, and Hero/Forest/CPU executor parity.

## Architecture & Existing Codebase Analysis

Checked against `origin/master` (`50534dbc5`) and PR #278 (`ccfe91863`):
- `crates/telperion-core/src/pipeline/roots.rs` & `roots/aerial.rs`: Horizontal root runs carry lateral oval cross-sections and terrain elevation tracking. Upward pneumatophores must represent circular cross-sections independently of elevated aerial-root attachment, anchor into parent surface roots with continuous fillets, and remain ground-rooted under wind (`wind/rig.rs`, `wind.rs`).
- `crates/telperion-core/src/pipeline/surface/` (`curve.rs`, `rings.rs`, `fluting.rs`, `curve/tessellate.rs`) & `crates/telperion-render/src/shaders/` (`curve_walk.wgsl`, `forest_curve.wgsl`): Existing cambial fluting decays with height and follows root buttresses rather than persisting uniformly up ribbed photosynthetic stems or marking developmental internode landmarks. Resolving landmarks before render sampling and preserving significant nodal extrema through `ForestCurveArena` packed segment reduction prevents Forest LOD from dropping narrow bamboo nodal rings or causing grazing rib aliasing.
- Zero species branches, zero artificial count caps, 100% dormant at zero.

## Proposed Continuous Parameter Surface

Four continuous developmental parameters (all default `0`, dormant at `0`):
- `/traits/roots/pneumatophores` (`0..=1`, default `0`): Propensity of eligible horizontal root tissue to initiate upward breathing projections under wet conditions.
- `/traits/roots/upwardRootThickening` (`0..=1`, default `0`): Relative secondary thickening allocation of established upward projections (slender mangrove pencil roots -> broad conical cypress knees).
- `/surface/nodalReinforcement` (`0..=1`, default `0`): Local radial nodal ridge / diaphragm constriction strength around developmental internode landmarks (Giant Bamboo culms).
- `/surface/longitudinalFolding` (`0..=1`, default `0`): Persistent circumferential longitudinal rib depth along stem axes (columnar cacti / euphorbia).

## Acceptance Criteria

- **R1 — Upward roots (Bald Cypress & Black Mangrove):** Continuous upward emergence from horizontal roots with smooth thickening, grounded sockets, and stable wind motion across 4 seeds and developmental ages.
- **R2 — Segmented culms (Giant Bamboo):** Developmentally anchored nodal ridges and smooth internodes preserved across CPU, Hero GPU, and Forest curve simplification without travelling rings or popping.
- **R3 — Ribbed axes (Columnar Cactus / Euphorbia):** Persistent longitudinal ribs through growth and stem bends with angular curvature demand and grazing anti-aliasing.
- **R4 — Continuity & parity:** Independent parameter walks from `0` to `1`, CPU/Wasm/Hero/Forest agreement (profile error within spec tolerance), and zero artificial limits.
- **R5 — Dormancy & performance:** 11/11 shipped presets byte-identical at `0`; <=0% dormant GPU change independently on Hero and Forest (RTX 3080 ABBA); Wasm under ceiling.

## Boundaries & Open Owner Decisions Before Build

- **In scope:** Attached upward pneumatophores from horizontal roots; external nodal rings/constrictions and persistent longitudinal stem ribs across Hero, Forest, CPU, and Wasm.
- **Out of scope:** Water surface hydrology simulation, detached floating roots, hollow interior mesh cavities unless explicitly chosen, new shipped presets.
- **Owner decisions before unparking:**
  1. Confirm splitting into `upward-root-initiation` and `segmented-and-ribbed-stem-sections` when unparked.
  2. How wet-site eligibility is expressed (continuous waterlogging trait vs water elevation / environment input).
  3. Whether external bamboo nodal rings/constrictions suffice or physically hollow culms with internal diaphragms are needed.
  4. Acceptable active geometry, memory, and RTX GPU frame budgets for dense knee fields and ribbed stems.
