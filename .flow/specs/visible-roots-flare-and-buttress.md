---
id: visible-roots-flare-and-buttress
title: Visible surface roots, flare ridges, and buttresses in the one wood pipeline
---

## Goal

Trees in Telperion meet the ground with a circular trunk flare alone, leaving mature oaks, beeches, spruces, and birches without structural surface roots, fluted collar ridges, or plank buttresses. This spec adds botanically accurate, visually convincing surface roots, flare ridges, and buttresses as continuous points in Telperion's tree space, integrated into the single `surface::Curve` wood pipeline with zero new GPU buffers, zero extra per-point words, and zero species switches.

## Acceptance Criteria

- **R1. Continuous tree-space rows (`/traits/roots/*`, wire IDs 449–455).** Add seven linear-blended `RootTraits` rows under `GrowthTraits::roots`, dormant by default at `plate = 0`:
  - `plate` (`0..=1`, default `0`): share of stem bending capacity carried by surface laterals; `plate = 0` or `count = 0` emits zero root runs and produces byte-identical output to base (`origin/master`) on `date-palm` and `Family::default()`.
  - `count` (`0..=16`, default `6.5`): real-valued major laterals placed at golden-angle azimuths `θ_k = θ_seed + k · 137.5° ± 11°` with fractional presence `p_k = clamp(count - k, 0, 1)`.
  - `buttress` (`0..=30`, default `1.0`): section height-over-width ratio at the trunk collar minus 1 (`α = 1 + buttress`).
  - `exposure` (`0..=1`, default `0.5`): surface root exposure along the lateral outside the collar (controlling outward buttress-ridge drop scale `ridge_scale = zrt_scale · (0.20 + 0.80 · exposure)` and round-root burial/exposure `q_round(exposure) ∈ [-1, +0.4]` past the collar, while the collar buttress itself stays anchored `0.6 a` below ground at `y_collar = b · (1 - 0.6 / (1 + buttress))` per the zero-extra-word emitter rule; `plate = 0` is the dormant zero-root point).
  - `reach` (`0..=40`, default `7.0`): nominal plan length from the collar to the buried tip, varying per root, in collar radii `r0`.
  - `sinuosity` (`0..=1.5`, default `0.35`): horizontal heading wander (radians) and gentle vertical undulation.
  - `forking` (`0..=3`, default `0.6`): expected fork sites per 1.2 m of root.
  Invalid values outside bounds are refused by name through the catalogue's `Traits` validation site. `docs/parameters.md`, `src/browser/parameters.generated.ts`, and `src/browser/presets.generated.ts` stay synchronized with the catalogue.

- **R2. Exact biomechanical section-modulus law and biomass bound.** Primary lateral collar half-width `a_k` and vertical half-height `b_k` satisfy:
  `a_k = r0 · (plate · w_k / α²)^(1/3)`, `b_k = α · a_k`, with `Σ a_k b_k² = plate · r0³` to within `1e-9` relative error (for `count >= 1`, `plate > 0`, `coarseRootRatio > 0`). Total drawn root volume stays `<= coarseRootRatio · V_shoot` by smoothly capping distal reach when needed without violating collar section modulus.

- **R3. Continuity and space-locked multi-age growth.** Walking any `/traits/roots/*` parameter produces continuous geometry with no jumps; a new root entering as `count` crosses an integer starts below `0.2 mm` radius. Growing a tree across ages `10 -> 40 -> 120` uses fixed spatial plan paths keyed only by `(seed, k)` so the plan path is an exact spatial prefix across ages and collar width, ridge height, and reach are non-decreasing with zero sliding.

- **R4. One wood path, zero new GPU buffers, and CPU/GPU ring parity.** Lateral roots and their area-conserving forks (`a_child² + a_parent² = a²`) live in a side table `Tree::roots` (not appended to `tree.nodes`, leaving clump/stem/flare/foliage readers unaffected) and flow through `surface::Curve` and `surface::build`. One free flag bit marks root runs (`CurveRun::root`, cluster bit 4 in `packed_clusters`, record bit `ROOT = 128` in `curve_walk.wgsl`/`curve_emit.wgsl`, segment bit `FLAG_SURFACE_ROOT = 8` in `forest_curve.wgsl`, and bit 1 in `forest/wire.rs`). Root-flagged rings are exempt from the `y = 0` ground clamp and share the mirrored oval rule across CPU (`surface/build.rs`, `surface/curve/tessellate.rs`) and both GPU emitters (`curve_emit.wgsl`, `forest_curve.wgsl`): store vertical half-height `b` as `radius`, compute `a = clamp((r - y) / 0.6, r / 32, r)` and oval load `(r / a)² - 1`. Geometry hygiene holds on every root run: first ring sits inside the trunk, last ring and end cap sit wholly below ground (`y < ground_y`), and no above-ground end cap is exposed.

- **R5. Terrain-conformance hook and Landscape slope retraction.** `pipeline/roots.rs` lays out roots against a terrain-height callback `ground_y: impl Fn(f64, f64) -> f64`, defaulting to flat `|_, _| 0.0` for standalone trees and verified by unit test on a non-flat sloped callback. In Landscape (`forest/landscape/` + `apps/landscape/`), sloped sites smoothly retract root reach/plate based on terrain mesh drop around the tree so no exposed root ring’s bottom floats more than `3 cm` above terrain on sloped sites.

- **R6. Motion, LOD, and no-geometry compliance.** Root limbs carry `compliance = 0` in `MotionHierarchy` and attach rigidly to the trunk base in `WindSolver`; root vertices at `y <= 0` remain stationary (`0 mm` drift) at wind strength `1.0`, and above-ground collar ridge vertices track the trunk at their height within `1 mm`. Existing LOD cluster error ladders and forest ribbon fade apply unchanged. `cargo build` and `cargo test --lib` on `telperion-core --no-default-features`, `generation_limit_guard`, `compile_size`, and `node scripts/artifact-budgets.mjs` all pass.

- **R7. Preset calibration and visual evidence.** Calibrate shipped presets (`oregon-white-oak`, `european-beech`, `silver-birch`, `norway-spruce`, `ordinary`, plus the distinct fluted `telperion` and `laurelin` of PR #207, and `date-palm` byte-identical at `plate = 0`). Update `docs/pipeline.md`. Capture visual evidence stills (close-up oak 120 collar, beech 120 ground-level grazing, oak 10/40/120 progression, and all 8 preset collars) when GPU VRAM permits, or record VRAM block plainly.

- **R8, owner close-up check.** Inspect oak 10/40/120, grazing beech 120 and all eight presets at 1024 × 768. The collar should sweep into the stem, bark should keep its scale through that bend and curved laterals should enter the soil before the terminal cone.

- **R9, owner v3 close-up refinement.** The collar turns down inside the trunk and sweeps along each primary’s own azimuth. Only crests remain above grade as the lateral leaves the flare. Presets keep some exposed wood while the outer taper dives below grade. Preserve the section law, spatial growth and terrain tests. Inspect all twelve R8 views against v2 with the same cameras.
- **[inferred] R9 checks.** On ordinary, oak and beech, require a downward component greater than 0.8 on the initial unit tangent. Beyond 2.4 stem radii the primary axes lie at or below ground. Some crest must be visible outside each preset’s flare.

## Boundaries

- Stilt, prop, and aerial roots are deferred to a follow-up spec (owner decision, 2026-12-13).
- Full per-tree terrain-conforming root generation in Landscape (passing terrain height callbacks into worker builds) is deferred to a follow-up spec; Phase 1 ships the `ground_y(x, z)` hook in `pipeline/roots.rs` plus smooth slope-based root retraction in Landscape.
- No second underground meristem grower, no species or template branches in generator or renderer, no new GPU buffers or per-point words, and no package version or `CHANGELOG.md` edits.

## Decision Context

- **2026-12-13 (Owner):** Approved collar-driven layout with space-locked plan paths (`Σ a_k b_k² = plate · r0³`), deferring stilt/prop/aerial roots, and flat ground for Phase 1 with a `ground_y(x, z)` hook plus Landscape slope-based retraction (`<= 3 cm` float).
- **Cubic presence weighting:** Using bending share `w_k ∝ p_k³ · u_k` (with `plate_eff = plate · min(count, 1)³` for `count < 1`) makes collar radius `a_k ∝ p_k` linear at integer crossings of `count` so newly emerging roots start smoothly below `0.2 mm` while keeping `Σ a_k b_k² = plate · r0³` exact for all `count >= 1`.
- **Run ordering:** Root runs are appended after stem/branch runs (sorted widest-first among themselves, parent before child) so `Curve::runs[0]` remains the trunk run (`base_radius`, `hier.limbs[0].parent == u32::MAX`) even when extreme `buttress` makes a root's vertical half-height `b_k` larger than `r0`, while preserving the `<= 2` descending-radius segments invariant in `suite/mesh.rs`.
- **Root oval clamp:** Clamping emitter half-width `a = clamp((r - y) / 0.6, r / 32, r)` matches `1 + max(buttress) = 31` with headroom and prevents division by zero or NaN when `y >= r` (for example on uphill terrain callbacks).
- **Wind anchoring:** Clamping trunk cantilever `p0.y >= 0` in `WindSolver`, mapping root runs onto the trunk limb (`limb 0`), and evaluating trunk cantilever coordinate `s = clamp(pos.y * inv_len, 0, 1)` on ground-rooted limbs keeps all `y <= 0` vertices exactly stationary while locking ridge vertices (`y > 0`) to the trunk at their height.
- **2026-12-13 (Host, R3 S9 Option A):** Under the zero-extra-word emitter rule `a = clamp((r - y) / 0.6, r / 32, r)`, a single ring's centerline height `y` and emitted aspect `α = b / a` are algebraically coupled. Keep `y_collar = b · (1 - 0.6 / (1 + buttress))` unconditionally at `d_collar` so `b / a_emitted == 1 + buttress` and `Σ a_emitted · b² == plate · r0³` hold to `1e-9` across all `(buttress, exposure)` with `C^∞` continuity at `buttress = 0`, zero piecewise kink, and zero new GPU buffers or per-point words; `exposure` controls outward buttress-ridge drop scale and lateral surface root elevation past the collar, while `plate = 0` is the dormant zero-root point.
- **13 Dec 2026, PR #204 polish.** PR #207 already occupies wires 446–448 and gives each legend its own form even with light disabled. R1 now appends 449–455. The owner's request for distinct root calibration on the new silver and amber trunks supersedes R7's old beech equality. The same seven rows remain available on every preset.
- The rebased oak 120 test measured a 3.729× maximum ratio of swept crest chord to centreline distance. The sweep may extend the bark distance to cover the crest, preserving the anatomical centreline in RootSample. R2–R6 still apply.
- **13 Dec 2026, visual loop.** The ring around the lower trunk strengthened with flare radius. Fading the socket curvature contribution at the foot removed it. This affects near-ground standalone contact lighting even when roots are dormant. Dormancy still means identical wood geometry and no surface root runs. The tree-space layout keeps its fork split and section law. The relative elevation of a daughter now stays at or below its parent at the split, including after the parent enters the soil.

- **13 Dec 2026, Daniel’s v2 verdict.** “they don't blend in nicely into the trunk also probably too much above the surface?” The ordinary fixture on `832357cd0` measured a minimum downward tangent of −0.243 and a maximum axis height of 0.413 local radii beyond the flare. R9 addresses that combination. R2’s section at 0.9 stem radii stays fixed.

- **v3 geometry.** The inset stations start at 0.14 and 0.30 stem radii when the full biomass budget fits. The descending sweep turns outward along each primary’s own plan. Engulfed forks retain intermediate plan bends after the first fork, fixing a measured 11.0 mm drift with the new anchor. The round-section elevation ratio is now linear from −1 to +0.4. The plunge ends by 70% of nominal reach, before the terminal taper. Forks inherit their parent’s burial and sink sooner.
- **v3 shading.** Both GPU tessellators and their CPU reference fit a cone through the foot and first exposed stem ring. Below grade the contact radius stays fixed at the foot. Only root vertices within one local root radius of that wall blend toward its normal. The standalone ring record reuses the unshaped section index pair and spare word. The forest reads the first trunk segment of the existing job. Mesh topology, point stride, buffer count and the stem’s own normals are unchanged. This is a contact blend between overlapping sweeps.
- **v3 terrain proof.** Earlier burial makes absolute midpoint heights unreliable on uphill slopes. An intermediate beech failed the old +5 cm check. The updated test verifies the signed terrain displacement to 1e−9 m and unchanged radii for every station, keeps the ±15 cm terrain span and buried-tip assertions, and keeps the Landscape 3 cm limit for every exposed ring. The new first ring on Ridge tree 10011 measured 5.27 cm above terrain inside solid wood. Either of the first two rings may clear 3 cm only if every vertex is strictly inside the actual trunk. The test proves that using the radial projection of every side of the bracketing trunk rings. Every later ring must meet 3 cm unconditionally. Landscape placement and slope retraction stay unchanged.

## Evidence

[Comparison and checks](../evidence/visible-roots-flare-and-buttress/RESULT.md)

## Friction

On 13 Dec 2026 two standalone captures lost about 20 seconds to the local Vulkan device limit. The browser proof lost about three minutes to unavailable WebGPU and contention with the render tests. Run every capture separately and reserve a separate interval for browser verification. The v3 gate also lost 30 seconds to device refusals and required a two-minute isolated run of the 46 single-device cases. Use CI for concurrent device requests until the driver is reset. The driver issue belongs to this machine.
