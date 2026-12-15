---
id: across-seed-botanical-diversity
title: Across-Seed Botanical Diversity
---

## Goal

Eliminate across-seed clone collapse in the closed-loop botanical grower (`crates/telperion-core/src/pipeline/grow/`) so different seeds at the same species point in Telperion's tree space diverge organically in macro-architecture—stature, aspect ratio, crown asymmetry, bole sweep, fork heights, scaffold counts, and vertical tier rhythm—through real developmental and ecological causes alone, with zero new catalogue rows, zero wire changes, and 100% smooth fixed-seed parameter-walk continuity.

The baseline audit (`.flow/evidence/across-seed-botanical-diversity/BEFORE_AUDIT.md`, measured on `origin/master` @ `6bb189b63`) established that one 1D root scalar (`drive`) drives `84–97%` of height variance (`r(drive, H) = +0.986` silver birch, `+0.974` norway spruce, `+0.917` european beech), crown CoM horizontal asymmetry collapses to `1.2–1.6%` of crown width on 3 of 5 benchmark species, spruce width CV collapses to `2.1%`, lower trunks are ironed vertical, and Macro-Envelope Silhouette IoU reaches `0.797` on spruce and `0.59–0.60` on birch, beech, and maple.

## Botanical Checks (`STRATEGY.md`, "Botanical causes, not sculpted outcomes")

1. **Developmental causes, never geometric outcomes:** All five levers act strictly through biological/ecological causes—intraspecific genetic & microsite trait plasticity, asymmetric local sky light, seedling emergence tilt and coherent bole sweep with realistic lignified reaction wood, continuous early bud-fate and primary-limb competition, inter-annual weather variation, and rare developmental terminal bud hesitation—with zero outcome counters, silhouette cages, or post-hoc mesh warps.
2. **Generalize existing organs before adding new mechanisms:** Removing the hard `z = 2.0 m` sympodial exclusion floor and fixing the vanishing `v * (1 - v)` vigor term at low PA allow existing lateral and sympodial organs to express low forks, codominant races, and uneven whorls naturally without inventing new organ types or species branches.
3. **Species are propensities, not blueprints:** Fixed-seed walks remain strictly smooth (every draw keyed on `(seed, lineage_key, year)` acting continuously on `Traits`), while different seeds at one point span natural intraspecific architectural diversity.

## Acceptance Criteria

- **R1 (Multi-Axis Genetic & Microsite Plasticity):** `GrowthSession::begin` replaces the single 1D `drive` trait perturbation with 4 orthogonal, zero-mean, smoothly bounded seedling draws keyed by `key_mix(seed, 0, TAG_GENOTYPE, axis)`—(0) vigor / site fertility (`shoot_max_m`, `height_scale`, weak `p_max` coupling), (1) apical dominance & branching-order plasticity (`apical_control`, `pa_step_branch`), (2) branching habit & posture (`branch_readiness`, `lateral_angle_target`, `lateral_pitch_hi`, `insertion_rad`, attenuated smoothly as `branch_activity() -> 0`), and (3) crown-base / self-pruning plasticity (`crown_clear_frac`, dormant at `0.0`). Every perturbation stays strictly continuous in `Traits`, stays within valid botanical bounds, and leaves unbranched axes (`branch_readiness == 0`) unaffected by branching traits.
- **R2 (Microsite Directional Sky Asymmetry & Persistent Juvenile Trunk Sweep):**
  - `LightField` modulates non-zenith sky-ray weights by a zero-sum, seed-keyed directional microsite bias (`phi_site`, modest `a_site`, renormalized to sum to `1.0`) so Beer-Lambert shading and phototropism organically grow realistic asymmetric crowns (target `~5–13%` CoM offset of crown width, unbiased zero mean across seeds, while preserving `side_light(p) == [0, 0]` under open sky and exact external-canopy / occluder shading).
  - Year-0 seedling receives a subtle emergence tilt; `propose.rs` uses a lower spatial frequency coherent stem sweep (`~0.20` instead of self-cancelling `0.55`); `sag.rs` softens lower-bole reaction-wood straightening so gentle organic bole sweep persists while peak stem lean stays botanically believable (`< ~15%` of height across `N=16` seeds, zero fallen/drunken trunks).
- **R3 (Stochastic Early Bud-Fate & Competitive Primary-Limb Races):**
  - `sinks.rs` replaces the hard `z = 2.0 m` sympodial exclusion floor with a continuous smooth ramp starting low on the bole (preserving tall clean boles where `crown_clear_frac` / `apical_relax_height_m` clear them, while enabling organic fork-height variation on decurrent/opportunistic species).
  - `arena.rs` (`Segment::extension`) fixes the vanishing `v * (1 - v)` `drive` term so young vigorous primary limbs race each other for dominance.
  - `propose.rs` widens lateral initial length vigor distribution and adds smooth per-bud keyed dormancy/suppression attenuation so conifer whorls vary organically (3–6 uneven limbs with realistic gaps instead of uniform 5-spoke wheels).
- **R4 (Inter-Annual Growing-Season Fluctuation):** `engine.rs` / `sinks.rs` compute a smooth, zero-mean AR(1)-correlated annual growth-year multiplier `yr_mod(root, year)` (bounded inside `[0.78, 1.22]`, normalized so mean mature height stays calibrated) breaking clockwork vertical whorl/tier spacing while preserving carbon conservation (`max_eps_flow < 1e-11`, `max_eps_stock < 1e-11`) and fixed-seed continuity.
- **R5 (Rare Developmental Terminal Bud Hesitation):** `sinks.rs` / `propose.rs` apply a smooth, rare keyed terminal-flush check (~5% of flushes, attenuated by `branch_activity()` so dormant on unbranched palms) allowing subtle bayonet crooks or occasional twin tops on wild excurrent trees with zero discontinuous pops.
- **R6 (Zero Catalogue / Wire Changes & Full Continuity):** Zero new parameters, zero changes to `docs/parameters.md`, `catalogue_identity` wire counts, or `apps/studio/trees.ts`. Fixed-seed parameter walks remain 100% smooth with zero pops; same seed produces bit-exact deterministic trees; pause/resume (`release_growth_scratch`) stays bit-identical.
- **R7 (Quantitative Diversity Gains, Botanical Sanity, and Test Suite):**
  - Across `N=16` seeds on all 5 benchmark species (`oregon-white-oak`, `european-beech`, `silver-birch`, `japanese-maple`, `norway-spruce`), `|r(drive, H)|` drops sharply from `0.92–0.99`, spruce crown width CV rises substantially from `2.1%`, CoM asymmetry rises from `1.2–1.6%` into realistic `5–13%`, Macro-Envelope Silhouette IoU drops meaningfully on all 5 species, and mean mature heights/widths stay calibrated to species targets with zero NaN/panics/extreme lean (`< 15%` of `H`).
  - Dedicated unit tests (`across_seed_diversity_tests.rs`) verify `N=16` diversity, fixed-seed continuity, determinism, and mechanical sanity.
  - All 12 shipped presets build through every artifact and pass `old_tree`, `crown_tests`, `wind`, `twig_flex_tests`, `generation_limit_guard`, `compile_size`, `--no-default-features` lib, `npm run build` + artifact budgets, Vitest, typecheck, and `cargo fmt --all --check`.
- **R8 (Cross-Family Review & Fresh RTX 3080 Visual Proof):**
  - 3-lens code + security review on `Main Codex` (`gpt-6.3-astra`) reaches `<verdict>SHIP</verdict>` on the final production commit prior to final gallery rendering.
  - Fresh RTX 3080 AFTER gallery (40 `1024×1024` PNGs + 10 4-seed strips + 10 BEFORE-vs-AFTER stacked comparison strips + `N=16` metrics + pairwise IoU) rendered strictly after the `SHIP`-reviewed production commit using the identical shared trunk-collar camera protocol, recorded in `.flow/evidence/across-seed-botanical-diversity/RESULT.md` with compact JPG contact sheets, visually verified, and 14/14 GitHub Actions CI checks green on an unmerged Draft PR.

## Boundaries

- **Out of scope:** New catalogue parameters, wire-id changes, preset value-table edits (`crates/telperion-core/src/presets/`), renderer shader or studio UI changes, `apps/studio/trees.ts`, `docs/parameters.md`.
- **No weakening of safety/physical assertions:** Carbon conservation (`1e-11`), ground clearance (`ground_reach`), continuity (`readiness_walk`, `relay_walk`, `first_lateral_and_relay_begin_at_vanishing_length`, `branching_is_dormant_on_an_unbranched_axis`), and `side_light_tests` invariants remain intact. Pinned arena digests (`crown_tests.rs`) are rebaselined only where intentional grower evolution changed them, with before/after evidence recorded per `STRATEGY.md`.

## Decision Context

- **Baseline archived:** `/tmp/telperion-gallery/seed-diversity-audit/AUDIT.md` copied to `.flow/evidence/across-seed-botanical-diversity/BEFORE_AUDIT.md`.
- **Owner approval (2026-12-15):** Daniel approved implementing all 5 ranked botanical-cause levers together on `feat/across-seed-botanical-diversity` off `origin/master` (`aeef5cdd6b15265a1a9292f6b5b62a39d9f612f8`).
- **Dormancy & external-sky contract:** Microsite sky weight modulation acts on the 9-ray Beer-Lambert lattice sweep (renormalized to sum to `1.0`, matching `outside = 1.0` at the grid edge) while leaving `sky_beyond` / `side_light` strictly reflecting external canopies and occluders (`side_light == [0, 0]` under open sky). Unbranched columnar monocots (`branch_activity() == 0.0`, e.g. `DatePalm`) keep Axis 0 vigor, Axis 1–3 branching plasticity, seedling tilt, `yr_mod`, and `term_check` dormant so monocot establishment stature (`establish.rs`) stays calibrated.
- **Polygenic distribution & log-alpha apical plasticity:** Each of the 4 orthogonal genotype axes uses a 3-locus additive polygenic draw (Irwin-Hall 3, C1 bell curve bounded in `[-1, 1]`, keyed via `key_mix(seed, 0, TAG_GENOTYPE, axis * 3 + k)`). Axis 1 perturbs `apical_control` in log-alpha space (`alpha = lam / (1 - lam)`) so dominance plasticity stays uniform from decurrent broadleaves to excurrent conifers without diverging near `lam -> 1`.
- **Beech centroid uprightness bound:** `sympodial_relay_keeps_crown_upright_and_isotropic` (`tests.rs:167`) enforces centroid lean `< 6.0 deg` on every tested `EuropeanBeech` seed (`cz ≈ 5.4 m`, `W ≈ 12.2 m`, capping single-seed Beech CoM at `~4.6%` of `W` and N=16 structural mean near `~2.5–3.0%` of `W`, >2× the `1.2%` baseline).
- **Test & baseline updates (no safety/continuity assertions loosened):**
  - `crown_tests.rs`: Rebaselined the 11 intentional arena digests (`PINS` & `NEWER_PINS`) after grower evolution; in `relaxation_broadens_the_mature_crown_and_spares_the_young_leader`, retained the strict `< 3%` sapling and `+5%/step` mature bar on `NorwaySpruce` (seed 42) and `SilverBirch` (seed 13, matching master's ~18.5 m mature birch regime) while also asserting strict monotonic broadening (`> 1.8×` total) on `SilverBirch` seed 42.
  - `old_tree_tests.rs`: Re-measured single-seed (`seed 42`) height/crown reference snapshots (`NorwaySpruce`, `SilverBirch`, `Laurelin`) after seed 42 decoupled from its old 1D `drive = -0.849` outlier (N=16 species means stay calibrated; all physical/mechanical assertions and tolerances untouched).
  - `tests.rs` (`incremental_growth_session_and_within_year_unfolding`): Checked living-wood bend/roll (`> 0.02 / > 0.01 rad`) on oak seed 1 (Studio's canonical seed, whose year-8 primary limbs survive to year 16 instead of self-pruning off the lower bole).
  - `cut_tests.rs`: Allowed 4-ULP (`4 * f64::EPSILON`) floating-point associativity tolerance on multi-pass cut reserve subtraction (`(reserve - d1) - d2` vs `reserve - (d1 + d2)`).
  - `wind/twig_flex_tests.rs`: Filtered `tip_and_brush` candidate twig tips to those clear of every limb chord (`> 0.36 m`), matching the test's own precondition (`// The sphere reaches no limb's chord`).
  - `docs/generation-limits-inventory.json`: Synced reviewed numeric trait-bound clamps in `engine.rs` and updated `.clamp(0.0, 1.0)` count in `sinks.rs`.
- **Review findings & measurements:** To be updated upon review and final RTX 3080 gallery capture.

## Open Questions

None.
