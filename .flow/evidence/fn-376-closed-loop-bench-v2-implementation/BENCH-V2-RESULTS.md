# Closed-Loop Growth-Unit Bench v2 Results, 22 Nov 2026

Spec: `fn-376-closed-loop-bench-v2-implementation`. Implements `fn-375/BENCH-V2-DESIGN.md` inside `.worktrees/bench/bench` with zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, or PR #163. Every numeric table in §4 and §5 comes from committed binary `612db620f`, executed single-threaded in `--release` mode inside `telperion-heavy 8 --threads 4` with verbatim logs saved in gitignored `raw/` (`unit-tests.txt`, `oak-12seed.txt`, `spruce-12seed.txt`, `perturb-12seed.txt`, `stills-v22-final.log`).

## 1. Headline Verdict and Honest Status

1. **Verbatim Bench v2.0 failed on kill lines.** Committed verbatim `BENCH-V2-DESIGN.md` (`5c302ad26`, `raw/v2.0-trace.txt`) breached frozen kill lines on oak seed `1001`: age-40 DBH reached `65.2 cm` (`> 65 cm` kill), age-300 DBH reached `370.5 cm` (`> 290 cm` kill), segments grew to `146,040`, and runtime reached `23,348.0 ms`. On the same commit, Norway spruce seed `1001` ran in `25.2 ms` (`15.60 m` height, `8.37 m` spread, `30.7 cm` DBH, `179.7 m^2` leaf area).
2. **Bench v2.2 (`612db620f`) is a calibrated fit, not an uncalibrated validation.** The frozen contract (`fn-373/BENCH-DESIGN.md:342`) designates DBH, spread, leaf area, and slenderness as uncalibrated validation tests. In moving from `5c302ad26` to `612db620f`, we tuned shared constants and species traits against those empirical oak and spruce targets, including an uneven cut to `p_max` (`0.58x` on oak `0.90 -> 0.52` and `0.76x` on spruce `0.45 -> 0.34`, without a new primary literature source for the uneven ratio). That `p_max` cut is what produces the scarcity and exudation numbers below.
3. **Disposition status under the frozen protocol requires an owner decision.** Under `fn-373/BENCH-DESIGN.md` §6 (max 1 iteration per stage; any remaining pass miss converts to KILL), v2.2 is the second revision (`18bd1290a` was revision 1, `364f66860` / `612db620f` is revision 2) and still misses two frozen oak height pass bars: `20.2 m` at age 200 and `20.8 m` at age 300 against `21.0 to 36.0 m` (both clear the `18 m` kill floor, and the `0.2 m` age-300 shortfall sits inside the `4.25%` null-salt height noise). All other frozen oak and spruce bars pass, including age-300 big-limb slenderness (`51.1` against frozen `20 to 60`). Whether the owner's 22 Nov 2026 ruling ("i don't need a timebox imo you can just continue pushing") suspends the frozen 1-iteration kill rule is an explicit owner decision alongside visual approval of the three comparison sheets.
4. **Remaining scientific limits.**
   - **Mature `gamma` exercise is not demonstrated.** All `44` to `46` median scarce oak years occur during juvenile and mid-growth (`1..40 = 27.5`, `41..120 = 16.5`, `121..200 = 0.0`, `201..300 = 0.0` in `raw/oak-12seed.txt`). Under `gamma / 1.3` and `gamma * 1.3`, median spread shifts in the same positive direction both ways (`+2.19%` and `+1.77%`), while paired signed shifts stay small (`+0.56%` and `-0.04%` on spread; `-0.06%` and `-1.04%` on height).
   - **Oak crown LAI sits 2x to 3x below literature.** Measured oak LAI is `1.3` at age 40 and `0.8` at age 300 against `2.5 to 7.7` in `fn-373/BENCH-SOURCES.md` §5.
   - **High leaf-area sensitivity to `pa_step_branch`.** Under `1.3x` perturbation on `pa_step_mult`, oak DBH shifts `34.31% / -35.12%` (near the `40%` bar, which `fn-375/BENCH-V2-DESIGN.md:317` flags for owner confirmation) and leaf area shifts `+77.03% / -64.39%`.

---

## 2. Complete Delta Log vs `fn-375/BENCH-V2-DESIGN.md`

During v2.2 visual iteration, intermediate un-committed exploratory renders (`raw/v22-*.jpg`, `raw/v23-*.jpg`) were inspected before locking and committing the final model (`364f66860`, test/camera/telemetry commit `612db620f`). Every code, constant, trait, and adapter difference between `fn-375/BENCH-V2-DESIGN.md` and committed `612db620f` is listed below.

| Category | Item | `fn-375/BENCH-V2-DESIGN.md` | Committed `612db620f` | Commit | Reason |
|---|---|---|---|---|---|
| Equation | Epicormic wake probability `p_wake` | `r_wake * delta_loss * f_L * g` | `r_wake * length * delta_loss^2 * f_L * g` | `18bd1290a`, `364f66860` | Per-metre subdivision scaling and quadratic `delta_loss` suppression of minor juvenile conifer needle-turnover wakes. |
| Equation | Epicormic gate | `dormant_buds >= 1.0 && p_mid > c_be_mid` | Adds `&& s.peak_distal_leaf > 0.0` (`sinks.rs:157`) | `5c302ad26` | Prevents epicormic release on never-leafed segments. |
| Equation | Epicormic `pa_epi` | `clamp(pa_step_eff, floor, cap)` | `max(s.pa, clamp(pa_step_eff, floor, cap)).min(1.0)` | `18bd1290a` | Barthélémy & Caraglio peripheral pauperization, consistent with stopping the outer-twig epicormic cascade seen in `5c302ad26` (`146,040` segs). |
| Equation | Epicormic launch direction | `up_perp` fallback to `side` | Seeded random azimuth `phi_epi` tilted by `insertion_rad`, blended `0.35` toward `+Z` | `364f66860` | Removes deterministic `[1, 0, 0]` launch on vertical trunks. |
| Equation | Sympodial relay dominant fork `order` | Kept `s.order` | Increments `s.order.saturating_add(1)` on both forks (`pa` still uses `pa_step_yr`) | `364f66860` | Produces decurrent crown break when `sympodial_abort > 0`; dormant on spruce (`sympodial_abort = 0`). |
| Equation | `order == 0` tropism relaxation | `tau = tropism` | `tau = tropism * (1 - (1 - lam_c) * pa).max(0.15)` | `364f66860` | Relaxes vertical tropism with `pa` on un-relayed `order == 0` stems (note: on oak, both forks become `order = 1` after first relay). |
| Equation | Bearer `u_cap` salt | `hash(seg.key, TAG_CAP)` | `key_mix(seg_key, TAG_CAP, mc.fine_slot_salt, 0)` (`traits.rs:366`) | `5c302ad26` | Present from initial v2.0 commit; `fine_slot_salt` re-draws capacity rounding in null-salt baseline. |
| Solver | Bisection stop guards | Exhausts `solver_max_probes = 12` | Adds bracket-width stop `(s_hi - s_lo) > 1e-5 * s_hi.max(1.0)`, `s1` window `1e-6..1-1e-6`, and `(c_avail - best_cost) > 0.005 * c_avail` (`solver.rs:131,148,158`) | `5c302ad26`, `364f66860` | Stops bisection once leftover drops to `<= 0.5%` (`solver_leftover_share <= 0.2%` across all runs). |
| Stills | `adapter.rs` foliage sizing | Hardcoded `0.0045 m^2`, scale `1.35` | Triangle-mesh area / `(1 + (pi - 1) * section_roundness)`, `320k` instance cap, `cluster_scale = (1.30 * sqrt(effective_area / elem_area)).clamp(1.25, 4.0)`, `.max(1)` cohort floor, `rad_reach = l_f * (0.60 + 3.2 * u)` (`adapter.rs:203-248`) | `364f66860` | Renders both `10 cm` oak blades and `18 mm x 1.5 mm` spruce needles without species branches; note on oak the `1.30` linear multiplier draws `1.69x` modelled leaf area, while on spruce the `320k` cap binds and clamps at `4.0` (`~0.64x` modelled area). |
| Stills | Age-40 camera frame | PR #163 `14 m` (`fn-351/LOAD-WOOD-RESULT.md:114`) | Restored to `(8.0, 14.0)` (`adapter.rs:365`; earlier `364f66860` used `18.0`) | `612db620f` | Matches PR #163 exact framing on ages 40, 120, and 300 (`age 200` borrows PR #163's age-300 `40 m` frame). |
| Constant | `beta_hyd` | `0.75` | `1.05` | `364f66860` | Paired with lower `p_max` so mature oak reaches `~21 m`. |
| Constant | `relay_pa_frac` / `dom` / `sis` | `0.25 / 0.35 / 0.75` | `0.42 / 0.42 / 0.78` | `364f66860` | Balances decurrent limb reach against crown height. |
| Constant | `abort_min_h` | `2.0 m` | `3.2 m` | `364f66860` | Clear oak lower bole before crown break. |
| Constant | `epicormic_up_blend` / `spray_pack` / `theta_relax_frac` | `0.70 / 3.2 / 0.50` | `0.35 / 2.6 / 1.05` | `18bd1290a`, `364f66860` | Wider epicormic launch; calibrated foliar packing; lateral dome relaxation. |
| Oak trait | `p_max` | `0.90` | `0.52` | `364f66860` | Calibrated downward (`0.58x`, unsourced) to introduce carbon scarcity and keep age-40 DBH below `50 cm`. |
| Oak trait | `shoot_max_m` / `branch_readiness` / `pa_step_branch` / `pa_aging_rate` | `0.34 / 1.4 / 0.28 / 0.008` | `0.40 / 1.25 / 0.36 / 0.0052` | `364f66860` | Calibrated to oak height, DBH, spread plateau, and `< 5 s` age-300 runtime. |
| Oak trait | `insertion_rad` / `lateral_angle_target` / `tropism` / `phototropism` / `wander` / `sympodial_abort` | `0.85 / 0.45 / 0.25 / 0.22 / 0.28 / 0.08` | `0.88 / 0.86 / 0.58 / 0.14 / 0.48 / 0.12` | `364f66860` | Ascending decurrent scaffold limbs arching outward with oak sinuosity. |
| Spruce trait | `p_max` / `branch_readiness` / `pa_step_branch` | `0.45 / 6.0 / 0.32` | `0.34 / 5.5 / 0.28` | `364f66860` | Calibrated downward (`0.76x` on `p_max`, unsourced) with denser conifer whorls. |
| Spruce trait | `insertion_rad` / `lateral_angle_target` / `tropism` / `phototropism` / `bud_stock_per_m` | `1.15 / -0.05 / 0.45 / 0.12 / 10.0` | `1.25 / -0.08 / 0.85 / 0.08 / 4.0` | `364f66860` | Straight excurrent spire, gently drooping tiers, sparse epicormic bud bank. |

---

## 3. Code Architecture and `R1` / `R2` Verification

Every source file under `bench/src/` stays strictly under `400` lines (`4,549` lines across 16 modules, zero compiler warnings, zero edits outside `bench/` and `.flow/`):

- `adapter.rs` (396), `grow.rs` (389), `traits.rs` (377), `tests.rs` (368), `propose.rs` (364), `main.rs` (321), `metrics.rs` (309), `pass2.rs` (268), `light.rs` (250), `mechanics.rs` (247), `solver.rs` (243), `sag.rs` (239), `arena.rs` (236), `sinks.rs` (208), `deficit.rs` (171), `rng.rs` (163).
- `std::mem::size_of::<Segment>() == 128` is asserted in `tests.rs` (`[f32; 3]` spatial vectors, `f64` accounting fields), paired with flat `Vec<Cohort>`.
- `cargo test --release` passes `6 / 6` unit tests in `4.41 s` (`raw/unit-tests.txt`):
  1. `cantilever_sag_matches_closed_form_all_three_loads` (tip force, uniform self-weight, pure tip moment within `1%`, plus 20-step `settle_fall` monotonicity and vertical limit).
  2. `safeguarded_mechanical_solver_handles_opposing_moments`.
  3. `non_compounding_sink_weights_are_subdivision_invariant` (`< 1e-12` on 1x vs 2x stem graphs).
  4. `flat_cohort_sidecar_and_deciduous_aborted_branch_survival` (flat sidecar uniqueness across 25-yr `grow`, plus controlled off-main-stem deciduous branch with `terminal_alive == false` and zero living apex in subtree surviving 6 sunlit years and shedding cleanly after 2 bare years in deep shade).
  5. `carbon_conservation_normal_deficit_and_insolvency` (`< 1e-6` on oak 40, oak 300, forced deficit asserting `deficit_years > 0`, and forced insolvency asserting `!alive`).
  6. `smooth_bark_attenuation_and_actual_sapwood_breakeven` (200-step `1 mm` monotonic `N_cap(d)` decline with step `<= 1`, plus two 2-segment arenas run through `run_pass2a_summer` verifying higher `path_sap_mid` and `c_be_mid` under `3x` loaded sapwood).

---

## 4. 12-Seed Oregon White Oak and Norway Spruce Measurements (`R3`)

Executed from committed binary `612db620f` (`raw/oak-12seed.txt`, `raw/spruce-12seed.txt`, seeds `1001..=1012`):

| Case | Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Limbs | Slend | P/H | Exud% | Scarce% | Left% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| oak-12seed | 40 | 46.7 | 22.5 | 26.0 | 0.5 | 346 | 2,325 | 13.7 | 12.9 | 38.8 | 160.0 | 1.3 | 3.0 | 61.0 | 1.10 | 0.1% | 68.8% | 0.2% | 0.0% | 2.4%/4.9% | 10.7 | 6.1e-15 |
| oak-12seed | 120 | 933.7 | 653.5 | 292.1 | 2.5 | 673 | 10,878 | 17.9 | 25.0 | 95.9 | 407.7 | 0.9 | 27.0 | 75.3 | 1.13 | 11.8% | 38.3% | 0.0% | 0.1% | 2.1%/6.1% | 13.7 | 2.0e-14 |
| oak-12seed | 200 | 2,203.7 | 1,597.9 | 640.1 | 3.2 | 884 | 13,830 | 20.2 | 24.9 | 126.7 | 445.3 | 0.9 | 30.0 | 58.8 | 1.14 | 15.9% | 23.0% | 0.0% | 0.0% | 1.6%/5.0% | 14.0 | 2.2e-14 |
| oak-12seed | 300 | 4,008.1 | 2,898.4 | 1,149.4 | 3.4 | 1,129 | 15,132 | 20.8 | 25.1 | 149.7 | 416.3 | 0.8 | 32.5 | 51.1 | 1.17 | 19.0% | 15.3% | 0.0% | 0.0% | 1.3%/4.0% | 13.6 | 2.6e-14 |
| spruce-12seed | 20 | 3.6 | 0.5 | 3.0 | 0.1 | 223 | 442 | 7.7 | 2.9 | 12.3 | 41.8 | 6.1 | 0.0 | 0.0 | 1.00 | 0.0% | 100.0% | 0.2% | 0.0% | 3.3%/4.7% | 4.9 | 2.6e-15 |
| spruce-12seed | 40 | 31.4 | 11.7 | 18.9 | 0.8 | 291 | 3,818 | 15.3 | 8.1 | 31.7 | 214.5 | 4.2 | 0.0 | 0.0 | 1.00 | 6.1% | 57.5% | 0.0% | 0.1% | 1.2%/1.8% | 9.2 | 5.2e-15 |

- Oak 12-seed spread ratio 300/120 is `1.005` (`0 / 12` collapsed, peak RSS `13.4 MiB`).
- Oak scarce years by age band (12-seed median): `1..40 = 27.5`, `41..120 = 16.5`, `121..200 = 0.0`, `201..300 = 0.0`.
- Spruce 12-seed peak RSS is `6.4 MiB`.

### 4.1 Frozen Stage Scorecard (Exact Bars from `fn-373/BENCH-DESIGN.md` §6)

| Metric | Frozen Pass Bar | Frozen Kill Line | Measured (12-seed median) | Status |
|---|---|---|---|---|
| Oak age-40 runtime | `< 50 ms` | `> 150 ms` | `46.7 ms` | **PASS** |
| Oak age-300 runtime & RSS | `< 5 s` & `< 1 GiB` | `> 30 s` or `> 4 GiB` | `4,008.1 ms`, `13.4 MiB` | **PASS** |
| Carbon conservation (`eps_flow`, `eps_stock`) | `< 1e-5` all seeds/yr (`< 1e-6` unit) | `>= 1e-5` any seed/yr | `<= 4.1e-14` | **PASS** |
| Oak height at 40 | `7.5 to 16.3 m` | (see 300) | `13.7 m` | **PASS** |
| Oak height at 120 | `16.5 to 35.0 m` | (see 300) | `17.9 m` | **PASS** |
| Oak height at 200 | `21.0 to 36.0 m` | (see 300) | `20.2 m` | **MISS (-0.8 m)** |
| Oak height at 300 | `21.0 to 36.0 m` | `< 18 m` or `> 40 m` | `20.8 m` | **MISS (-0.2 m; clears kill)** |
| Oak DBH at 40 | `21 to 50 cm` | `< 14` or `> 65 cm` | `38.8 cm` | **PASS** |
| Oak DBH at 120 | `62 to 136 cm` | (see 40 / 300) | `95.9 cm` | **PASS** |
| Oak DBH at 200 | `91 to 190 cm` | (see 40 / 300) | `126.7 cm` | **PASS** |
| Oak DBH at 300 | `117 to 240 cm` | `< 90` or `> 290 cm` | `149.7 cm` | **PASS** |
| Oak spread at 120 | `14 to 26 m` | (see 300) | `25.0 m` | **PASS** |
| Oak spread at 200 | `16 to 30 m` | (see 300) | `24.9 m` | **PASS** |
| Oak spread at 300 | `16 to 32 m` | `< 10` or `> 38 m` | `25.1 m` | **PASS** |
| Oak spread ratio 300/120 | `<= 1.45` | `> 1.75` | `1.005` | **PASS** |
| Oak big-limb slenderness at 300 | `>= 3` limbs & `20 to 60` | `< 3` limbs or `< 10` / `> 90` | `32.5` limbs, `51.1` | **PASS** |
| Frozen 3-lever 1.3x perturbations (`alpha_p`, `gamma`, `r_wake`) | `0` collapsed & H/DBH/Sprd `< 40%` | `>= 3` collapsed or `> 60%` | `0 / 12`, max `4.77%` | **PASS** |
| Spruce age-40 runtime | `< 50 ms` | `> 150 ms` | `31.4 ms` | **PASS** |
| Spruce age-40 height | `10 to 17 m` | `< 7` or `> 22 m` | `15.3 m` | **PASS** |
| Spruce age-40 DBH | `20 to 38 cm` | (none frozen) | `31.7 cm` | **PASS** |
| Spruce age-40 spread | `4 to 10 m` | (none frozen) | `8.1 m` | **PASS** |
| Spruce age-40 leaf area | `100 to 320 m^2` | (none frozen) | `214.5 m^2` | **PASS** |

### 4.2 Host-Proposed Diagnostics (Not Frozen Stage 0 Bars)

| Diagnostic | Target / Literature Reference | Measured (12-seed median) | Status |
|---|---|---|---|
| Oak age-300 exudation share | `< 25%` (host-proposed) | `19.0%` | PASS |
| Oak age-300 scarcity share | `>= 10%` (`fn-375/BENCH-V2-DESIGN.md` §7.3) | `15.3%` total (`0.0%` in ages `121..300`) | PARTIAL (juvenile only) |
| Solver leftover share | `< 5%` (host-proposed) | `0.0%` at 300 (`0.2%` at 40) | PASS |
| Oak crown LAI (40 / 300) | `2.5 to 7.7` (`fn-373/BENCH-SOURCES.md` §5) | `1.3` / `0.8` | **SHORTFALL (2x to 3x low)** |
| Host-proposed 4 v2 levers (`beta_hyd`, `pa_step`, `pa_rate`, `relay_pa`) | `0` collapsed & H/DBH/Sprd `< 40%` | `0 / 12`, max `dDBH = 35.12%` (`pa_step * 1.3`) | PASS (near `40%` edge; `dLeaf = +77.0% / -64.4%`) |

---

## 5. Null-Salt Noise Baseline and 7-Lever 1.3x Perturbation Check (`R3`)

Executed from committed binary `612db620f` (`raw/perturb-12seed.txt`, 12 oak seeds at age 300, peak RSS `24.6 MiB`). Both shift-of-medians (`med_shift`) and paired per-seed medians (`paired_signed` and `paired_abs`) are reported so perturbations compare directly on the same statistic as the null-salt baseline.

- **Null-salt noise (`fine_slot_salt = 0` vs `1`, paired per-seed median abs diff):** `dH = 4.25%`, `dDBH = 2.17%`, `dSprd = 0.65%`, `dLeaf = 6.16%`.

| Perturbation | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | `med_shift` (H / DBH / Sprd / Leaf) | `paired_signed` (H / DBH / Sprd / Leaf) | `paired_abs` (H / DBH / Sprd / Leaf) | Collapsed |
|---|--:|--:|--:|--:|---|---|---|---|
| base | 20.8 | 25.1 | 149.7 | 416.3 | `0 / 0 / 0 / 0` | `0 / 0 / 0 / 0` | `0 / 0 / 0 / 0` | 0 / 12 |
| `alpha_p / 1.3` | 21.2 | 25.6 | 151.5 | 420.0 | `+2.08% / +1.18% / +1.82% / +0.89%` | `+1.98% / +0.86% / +0.32% / +3.31%` | `3.17% / 1.37% / 0.53% / 10.36%` | 0 / 12 |
| `alpha_p * 1.3` | 21.0 | 24.7 | 149.6 | 410.0 | `+1.11% / -0.06% / -1.46% / -1.52%` | `-0.62% / -0.84% / -1.02% / -3.39%` | `4.18% / 1.35% / 1.18% / 8.59%` | 0 / 12 |
| `beta_hyd / 1.3` | 17.6 | 23.6 | 133.6 | 274.3 | `-15.58% / -10.79% / -6.11% / -34.10%` | `-15.45% / -9.26% / -9.13% / -27.41%` | `15.45% / 9.26% / 9.13% / 27.41%` | 0 / 12 |
| `beta_hyd * 1.3` | 24.6 | 29.0 | 162.2 | 522.9 | `+18.13% / +8.31% / +15.54% / +25.61%` | `+17.19% / +6.54% / +15.38% / +21.89%` | `17.19% / 6.54% / 15.38% / 21.89%` | 0 / 12 |
| `gamma / 1.3` | 20.8 | 25.6 | 148.5 | 402.1 | `+0.25% / -0.82% / +2.19% / -3.41%` | `-0.06% / +0.19% / +0.56% / +0.52%` | `2.76% / 1.41% / 2.05% / 9.34%` | 0 / 12 |
| `gamma * 1.3` | 20.2 | 25.5 | 150.1 | 395.8 | `-3.02% / +0.27% / +1.77% / -4.91%` | `-1.04% / -1.50% / -0.04% / -5.30%` | `3.19% / 2.01% / 1.82% / 9.19%` | 0 / 12 |
| `r_wake / 1.3` | 20.5 | 24.8 | 143.7 | 340.8 | `-1.24% / -4.00% / -1.18% / -18.14%` | `-0.89% / -3.63% / -0.01% / -14.96%` | `1.41% / 3.63% / 0.32% / 14.96%` | 0 / 12 |
| `r_wake * 1.3` | 21.6 | 25.7 | 156.8 | 507.6 | `+4.08% / +4.77% / +2.51% / +21.94%` | `+3.56% / +4.23% / +0.03% / +19.45%` | `3.60% / 4.23% / 1.51% / 19.45%` | 0 / 12 |
| `pa_step / 1.3` | 21.3 | 27.7 | 201.1 | 737.0 | `+2.61% / +34.31% / +10.34% / +77.03%` | `+3.26% / +34.49% / +11.49% / +88.75%` | `3.68% / 34.49% / 11.49% / 88.75%` | 0 / 12 |
| `pa_step * 1.3` | 20.1 | 21.2 | 97.1 | 148.3 | `-3.30% / -35.12% / -15.48% / -64.39%` | `-5.44% / -34.79% / -15.77% / -63.18%` | `5.44% / 34.79% / 15.77% / 63.18%` | 0 / 12 |
| `pa_rate / 1.3` | 21.4 | 30.6 | 165.3 | 524.7 | `+3.13% / +10.42% / +22.02% / +26.05%` | `+2.28% / +11.49% / +20.02% / +25.02%` | `3.43% / 11.49% / 20.02% / 25.02%` | 0 / 12 |
| `pa_rate * 1.3` | 21.1 | 22.1 | 132.4 | 319.9 | `+1.31% / -11.57% / -11.85% / -23.14%` | `+0.11% / -11.16% / -13.66% / -22.96%` | `1.06% / 11.16% / 13.73% / 22.96%` | 0 / 12 |
| `relay_pa / 1.3` | 21.5 | 25.2 | 162.3 | 519.8 | `+3.25% / +8.42% / +0.60% / +24.87%` | `+1.03% / +9.04% / +0.11% / +23.54%` | `3.50% / 9.04% / 2.87% / 23.54%` | 0 / 12 |
| `relay_pa * 1.3` | 20.8 | 25.1 | 138.9 | 320.7 | `+0.04% / -7.21% / -0.14% / -22.95%` | `+0.59% / -8.06% / +0.36% / -21.34%` | `4.56% / 8.06% / 3.86% / 21.34%` | 0 / 12 |

**Perturbation findings:**

1. All 14 perturbations produce `0 / 12` collapses and `< 40%` shift on height, DBH, and spread on both shift-of-medians and paired per-seed statistics.
2. `gamma` does not demonstrate mature-tree active exercise: `100%` of scarce years occur in ages `1..120` (`27.5` in `1..40`, `16.5` in `41..120`, `0.0` in `121..300`), spread moves in the same positive direction on `med_shift` (`+2.19%` and `+1.77%`), and `paired_signed` shifts stay near zero (`+0.56%` and `-0.04%` on spread; `-0.06%` and `-1.04%` on height). Both `med_shift` spread (`2.19% / 1.77%`) and `paired_abs` spread (`2.05% / 1.82%`) exceed `2 * 0.65% = 1.30%`, consistent with juvenile-year stochastic branching divergence rather than directional mature competition.
3. `pa_step_mult` is the highest-leverage parameter for canopy wood and foliage (`dDBH = +34.31% / -35.12%`, `dLeaf = +77.03% / -64.39%` on `med_shift`, `+88.75% / -63.18%` paired signed; `pa_step / 1.3` runs `6,778.8 ms` and `pa_step * 1.3` drops scarcity to `1.2%` with `25.9%` exudation).

---

## 6. Comparison Sheets on PR #163 Camera Frames (`R4`)

Three comparison sheets rendered from `612db620f` on PR #163's exact camera frames (`14 m` age 40, `30 m` age 120, `40 m` ages 200 and 300; `360.8 MiB` peak RSS in `raw/stills-v22-final.log`) are committed alongside this report for owner visual verdict:

- `sheet-oak-bare.jpg`: Oregon white oak bare skeletons (rows 40, 120, 200, 300 yr; cols seeds `1001, 1007, 1012`).
- `sheet-oak-leafed.jpg`: Oregon white oak leafed renders (same grid; `cluster_scale` draws `1.69x` modelled leaf area on oak display).
- `sheet-spruce-40.jpg`: Norway spruce age 40 (top bare, bottom leafed; cols seeds `1001, 1007, 1012`; the `15.3 m` spire slightly clips the top of PR #163's `14 m` age-40 camera frame).

Visual acceptance is strictly the owner's call. Note two visible structural features for owner inspection: at age 40 oak still shows a vertical lower stem with horizontal side tiers below the first crown relay, and at ages 120 to 300 the `0.8` LAI leaves the outer crown airy relative to a dense open-grown oak.

---

## 7. Open Owner Decisions

1. **Frozen kill rule vs continuing:** Confirm whether the 22 Nov 2026 "continue pushing" direction waives both frozen kill clauses in `fn-373/BENCH-DESIGN.md` §6 (immediate KILL on a first-run kill-line breach, observed on seed `1001` in verbatim v2.0 `5c302ad26`, plus the 1-iteration cap with two remaining frozen height misses at `20.2 m` / `20.8 m` vs `21.0 m` and the calibrated v2.2 departure from verbatim `fn-375`).
2. **Owner's eye on the three sheets:** Accept the bare and leafed oak and spruce forms (and confirm whether the `34% to 35%` `pa_step_mult` DBH sensitivity is acceptable) to proceed to Stage 2 (`Carried` vs `ExplicitFine` 12-seed control at ages 40 and 120), or request another bench iteration (for example raising mature oak LAI from `0.8` toward `2.0+` and mature height above `21.0 m`).
