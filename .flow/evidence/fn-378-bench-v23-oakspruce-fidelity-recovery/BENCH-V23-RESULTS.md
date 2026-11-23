# Bench v2.3 Oak and Spruce Fidelity Recovery Results (fn-378)

Bench v2.3 (`ba41da31a`, branch `fn-376-closed-loop-bench-v2-implementation`, `.worktrees/bench/bench/`) recovers oak and Norway spruce fidelity on top of the zero-branch `fn-376` closed-loop engine while staying well inside every Stage 1 runtime, memory, conservation, and allometry bar.

## 1. Structural and Algorithm Deltas from fn-376

Four localized upgrades landed inside `bench/src/` with zero edits outside `bench/` and zero species branches. Every `.rs` source file stays below 400 lines (18 files, largest `light.rs` at 399 lines).

1. **Hoisted light sweep (`bench/src/light.rs`, 399 lines including test-only naive reference).** Precomputed per-ray bilinear offsets and weights, added a branch-free interior 4-neighbor sweep and zenith fast path, and skipped `exp(-d)` at zero optical depth. Light time at age 300 dropped from `2,898 ms` (`fn-376`) to `837.8 ms` on a larger crown (`26,418` vs `15,132` segments).
2. **Continuous wind-drag moment and reusable solver scratch (`bench/src/mechanics.rs`, 323 lines; `bench/src/solver.rs`, 285 lines).** Added 3D leaf-area aerodynamic drag moment (`wind_drag_pa = 30.0 Pa` in `ModelConstants`) combined in quadrature with gravity moment inside `solve_mechanical_section`, plus a 2-step fixed-point fast path before bisection fallback. Added `SectionScratch` buffer reuse and safeguarded secant-bisection (`solver_max_probes = 8`, `1.5%` early-stop tolerance) so scarce years converge without multi-megabyte heap churn per probe.
3. **Deterministic carried-twig realization (`bench/src/twigs.rs`, 253 lines; `bench/src/adapter.rs`, 303 lines).** Expanded each bearer's carried `Cohort` shoot count into keyed 2-segment tapered twigs (up to 9 realized twigs per bearer) with two forked secondary twiglets steered by continuous `traits.twig_droop` and `traits.insertion_rad`, seating foliage instances along those twigs (`MAX_INSTANCES = 450,000`).
4. **Continuous trait and shared constant calibration (`bench/src/traits.rs`, 382 lines).** Calibrated shared `ModelConstants` (`beta_hyd`: `1.05 -> 1.10`, `relay_pa_frac`: `0.42 -> 0.36`, `relay_dom_angle_frac`: `0.42 -> 0.34`, `relay_sis_angle_frac`: `0.78 -> 0.74`, `spray_pack = 4.6`, `d_bark_m = 0.060`, `theta_relax_frac = 0.98`, `abort_min_h = 3.4`, `wind_drag_pa = 30.0`, `solver_max_probes = 8`), oak continuous traits (`p_max = 0.515`, `light_half = 0.095`, `height_scale = 36.2`, `shoot_max_m = 0.415`, `branch_readiness = 1.25`, `pa_step_branch = 0.345`, `pa_aging_rate = 0.0049`, `insertion_rad = 0.80`, `lateral_angle_target = 0.88`, `tropism = 0.54`, `phototropism = 0.18`, `wander_rad_per_m = 0.52`, `sympodial_abort = 0.16`, `twig_droop = 0.18`), and spruce continuous traits (`p_max = 0.37`, `shoot_max_m = 0.56`, `apical_control = 0.72`, `branch_readiness = 5.4`, `pa_step_branch = 0.195`, `insertion_rad = 1.18`, `lateral_angle_target = 0.0`, `phototropism`: `0.08 -> 0.10`, `fine_shoot_leaf_m2 = 0.024`, `twig_droop = 0.85`). No species enum or conditional branch exists anywhere in `bench/src/`.

## 2. Post-Commit Verification Summary (`ba41da31a`)

All logs below were generated post-commit from `ba41da31a` inside `telperion-heavy 8 --threads 4` (CPU suites) and `telperion-heavy 12 --gpu 2 --threads 4` (GPU stills). Raw verbatim logs sit in `.flow/evidence/fn-378-bench-v23-oakspruce-fidelity-recovery/raw/` (`unit-tests.txt`, `oak-12seed.txt`, `spruce-12seed.txt`, `perturb-12seed.txt`, `stills-v23.log`).

### 2.1 Unit Tests (`raw/unit-tests.txt`)

`cargo test --release` passes `8/8` tests with zero warnings on `cargo check --release --all-targets --all-features`. `size_of::<Segment>() == 128` holds, all three cantilever sag closed-form loads pass within `1%`, wind drag increases section while holding stress `<= 1.001 * sigma_work`, a two-segment L-frame test verifies 3D wind lever-arm parallel-axis accumulation in `solve_sections` against the exact hand formula within `0.1%`, the hoisted `LightField::build` sweep matches the naive `bilinear()` reference within `1e-5` across an off-origin asymmetric canopy, a thin horizontal slab, and a one-cell lattice, non-compounding subdivision invariance holds to `< 1e-12`, sunlit survival plus 2-bare-year shade shedding holds on an apex-free branch, conservation holds across normal oak 40, oak 300, forced deficit (`deficit_years > 0`), and forced insolvency (`alive == false`), and smooth bark attenuation plus actual sapwood break-even pass.

### 2.2 Oak 12-Seed Suite (`1001..=1012`, `raw/oak-12seed.txt`)

| Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Limbs | Slend | P/H | Exud% | Scarce% | Left% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 40 | 25.4 | 5.7 | 19.4 | 0.4 | 334 | 1,963 | 11.9 | 9.1 | 42.3 | 181.2 | 3.0 | 7.5 | 44.6 | 1.05 | 0.0% | 97.5% | 2.2% | 0.0% | 0.8%/1.6% | 5.5 | 5.4e-15 |
| 120 | 720.4 | 143.3 | 560.4 | 3.6 | 903 | 19,184 | 20.3 | 21.5 | 123.4 | 937.1 | 2.5 | 27.5 | 47.9 | 1.09 | 0.0% | 90.0% | 0.9% | 0.5% | 1.2%/3.7% | 10.5 | 2.1e-14 |
| 200 | 1,786.4 | 435.1 | 1,248.6 | 4.4 | 1,169 | 23,549 | 22.0 | 23.0 | 175.1 | 1,034.5 | 2.4 | 30.0 | 36.6 | 1.11 | 4.1% | 57.8% | 0.4% | 0.3% | 0.9%/2.7% | 10.7 | 3.6e-14 |
| 300 | 3,185.8 | 837.8 | 2,153.8 | 5.2 | 1,468 | 26,418 | 23.4 | 24.1 | 213.8 | 1,001.6 | 2.3 | 33.0 | 32.7 | 1.13 | 8.5% | 38.5% | 0.2% | 0.2% | 0.7%/2.1% | 10.9 | 3.6e-14 |

- Spread ratio `300/120 = 1.124` (bar `<= 1.45`, PASS).
- Collapsed seeds `0/12`, peak RSS `26.8 MiB` (bar `< 256 MiB`, PASS).
- Scarce years by band (12-seed median) are `1..40 = 39.0`, `41..120 = 75.0`, `121..200 = 3.5`, `201..300 = 0.0` (mature scarcity `121..300 > 0`, PASS; years 201..300 remain sink-limited with `8.5%` cumulative exudation).

### 2.3 Frozen Stage 1 and Bench v2.3 Oak Scorecard

| Metric | Frozen Bar | fn-376 (v2.2) | fn-378 (v2.3) | Status |
|---|---|---|---|---|
| Runtime @40 / @300 | `< 50 ms` / `< 5,000 ms` | `15.7 ms` / `3,551 ms` | `25.4 ms` / `3,185.8 ms` | PASS |
| Peak RSS | `< 256 MiB` | `12.6 MiB` | `26.8 MiB` | PASS |
| Max conservation error | `< 1e-5` | `1.1e-14` | `3.6e-14` | PASS |
| Oak H @40 / 120 / 200 / 300 (m) | `7.5-16.3` / `16.5-35.0` / `21-36` / `21-36` | `11.6` / `19.6` / `20.3` (fail) / `20.6` (fail) | `11.9` / `20.3` / `22.0` / `23.4` | PASS |
| Oak DBH @40 / 120 / 200 / 300 (cm) | `21-50` / `62-136` / `91-190` / `117-240` | `35.4` / `94.5` / `125.7` / `153.5` | `42.3` / `123.4` / `175.1` / `213.8` | PASS |
| Oak Sprd @120 / 200 / 300 (m) | `14-26` / `16-30` / `16-32` | `18.3` / `19.1` / `19.2` | `21.5` / `23.0` / `24.1` | PASS |
| Oak Sprd 300/120 | `<= 1.45` | `1.049` | `1.124` | PASS |
| Oak Limbs / Slend @300 | `>= 3` / `20-60` | `19.0` / `21.1` | `33.0` / `32.7` | PASS |
| Oak LAI @40 / @300 | `>= 2.0` / `>= 2.0` | `3.9` / `1.4` (fail) | `3.0` / `2.3` | PASS |
| Oak Mech% @300 | `> 0%` | `0.0%` (fail) | `0.2%` | PASS |
| Mature scarcity (121..300) | `> 0 yr` | `0.0 yr` (fail) | `3.5 yr` | PASS |
| Exudation / Leftover @300 | `< 25%` / `< 5%` | `18.2%` / `0.0%` | `8.5%` / `0.2%` | PASS |
| 7-lever 1.3x collapses | `0/12` on all 14 cases | `0/12` | `0/12` on all 14 cases | PASS |

### 2.4 Norway Spruce 12-Seed Suite (`1001..=1012`, `raw/spruce-12seed.txt`)

| Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | P/H | Exud% | Scarce% | Left% | Mech% | MaxMPa | MaxEps |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 20 | 3.0 | 0.3 | 2.6 | 0.1 | 145 | 410 | 5.2 | 2.3 | 12.4 | 34.8 | 8.5 | 1.01 | 0.0% | 100.0% | 0.6% | 36.0% | 1.7 | 2.0e-15 |
| 40 | 35.3 | 3.4 | 31.4 | 0.5 | 285 | 2,569 | 12.4 | 6.1 | 31.3 | 194.6 | 6.7 | 1.01 | 0.0% | 100.0% | 0.4% | 35.0% | 2.8 | 6.1e-15 |

Spruce peak RSS is `5.2 MiB`. Every age-40 spruce bar passes near mid-range (`35.3 ms < 50 ms`, `H 12.4 m` in `10-17 m`, `DBH 31.3 cm` in `20-38 cm`, `Sprd 6.1 m` in `4-10 m`, `Leaf 194.6 m^2` in `100-320 m^2`).

### 2.5 7-Lever 1.3x Perturbation Check at Age 300 (`raw/perturb-12seed.txt`)

Null-salt noise (salt 0 vs 1, 12 oak seeds at age 300) measures `dH = 2.26%`, `dDBH = 1.65%`, `dSprd = 4.49%`, `dLeaf = 9.94%`. Peak RSS across the full perturbation run is `45.6 MiB`. All 14 perturbation cases produce `0/12` collapses.

| Case | Med H shift | Med DBH shift | Med Sprd shift | Med Leaf shift | Paired abs (H / DBH / Sprd / Leaf) | Collapsed |
|---|--:|--:|--:|--:|---|--:|
| `alpha_p / 1.3` | +0.17% | +0.59% | +5.59% | -5.50% | 2.05% / 0.76% / 3.32% / 7.11% | 0/12 |
| `alpha_p * 1.3` | -1.36% | -0.51% | +0.94% | +0.39% | 2.50% / 1.60% / 3.34% / 7.24% | 0/12 |
| `beta_hyd / 1.3` | -17.95% | -11.58% | -15.38% | -32.51% | 18.13% / 11.26% / 12.75% / 31.08% | 0/12 |
| `beta_hyd * 1.3` | +13.74% | +8.86% | +19.96% | +27.91% | 14.79% / 8.99% / 21.17% / 29.54% | 0/12 |
| `gamma / 1.3` | -1.32% | -1.25% | +1.18% | +1.90% | 1.77% / 2.19% / 5.81% / 9.61% | 0/12 |
| `gamma * 1.3` | +0.97% | +0.32% | +0.72% | -1.81% | 4.03% / 1.83% / 3.08% / 6.48% | 0/12 |
| `r_wake / 1.3` | -1.58% | -2.08% | +1.37% | -5.57% | 1.54% / 2.21% / 3.89% / 10.38% | 0/12 |
| `r_wake * 1.3` | +0.39% | +2.62% | +8.08% | +6.82% | 2.57% / 1.81% / 4.50% / 12.45% | 0/12 |
| `pa_step / 1.3` | -0.32% | +14.13% | +2.72% | +32.62% | 2.81% / 11.28% / 5.21% / 25.00% | 0/12 |
| `pa_step * 1.3` | -4.74% | -22.27% | -2.36% | -43.59% | 4.37% / 23.02% / 11.44% / 48.80% | 0/12 |
| `pa_rate / 1.3` | +0.09% | +8.40% | +9.96% | +26.87% | 2.16% / 7.23% / 10.65% / 25.13% | 0/12 |
| `pa_rate * 1.3` | -0.57% | -9.73% | -5.75% | -21.23% | 3.35% / 10.50% / 10.21% / 21.21% | 0/12 |
| `relay_pa / 1.3` | -0.70% | +1.91% | -0.63% | +5.63% | 2.50% / 2.14% / 7.59% / 9.12% | 0/12 |
| `relay_pa * 1.3` | -0.89% | -5.58% | +1.09% | -19.48% | 1.72% / 5.11% / 5.25% / 19.17% | 0/12 |

All 14 median H, DBH, and spread shifts remain within `[-22.27%, +19.96%]` (paired absolute DBH shift reaches `23.02%` under `pa_step * 1.3`, still well below the `40%` bar). Leaf area shifts `-43.59%` median (`48.80%` paired abs) under `pa_step * 1.3` because raising the branching senescence step by 30% sharply reduces higher-order twig counts and crown leaf area while keeping `H`, `DBH`, and `Sprd` shifts within `23.02%` and `0/12` collapses.

## 3. Visual Inspection of Committed Stills (`ba41da31a`)

All 30 PNG stills were rendered post-commit on PR #163's exact camera frames (`±8 x 14 m` for age 40, `±20 x 30 m` for age 120, `±32 x 40 m` for ages 200 and 300; peak RSS `402.5 MiB`, `raw/stills-v23.log`) and inspected directly on the three committed contact sheets.

- `sheet-oak-bare.jpg`: At age 40 (row 1), all three seeds still carry a straight dominant central leader with tiered laterals (seed 1007 reaches roughly 14 m as a tall central pole), and the lowest lateral limbs start near the 1.75 m figure rather than leaving a clear 2-3 m bole. Raising `abort_min_h` to `3.4 m` removed the 1/12 perturbation collapse caused by low two-stem forks, at the cost of keeping age-40 saplings more monopodial than an ideal decurrent young oak. Ages 120, 200, and 300 show dense woody scaffolding with muscular primary limbs (`Slend = 32.7`) and fine carried twigs (`74,728` to `96,924` curve points at age 300).
- `sheet-oak-leafed.jpg`: Forked carried-twig realization (`twigs.rs`) substantially fills out the sparse bare-segment silhouettes from `fn-376` (`169,974` to `199,215` leaf instances at age 300), though at ages 120-300 the foliage still reads as leaf-coated radial boughs with the interior woody scaffold visible through the crown rather than a solid opaque dome.
- `sheet-spruce-40.jpg`: All three age-40 Norway spruces show a straight excurrent leader, tiered horizontal-to-gently-drooping whorls with visible order-2 herringbone twigs (`22,471` to `25,313` curve points), and feathery conical foliage (`449,400` to `450,234` needle instances) fitting inside the `14 m` PR #163 frame beside the 1.75 m human.

## 4. Honest Limitations and Calibrated Inputs

- Shared `ModelConstants` retuned in `fn-378` (`beta_hyd`: `1.05 -> 1.10`, `relay_pa_frac`: `0.42 -> 0.36`, `relay_dom_angle_frac`: `0.42 -> 0.34`, `relay_sis_angle_frac`: `0.78 -> 0.74`, `wind_drag_pa = 30.0`, `spray_pack = 4.6`, `d_bark_m = 0.060`, `abort_min_h = 3.4`, `theta_relax_frac = 0.98`, `solver_max_probes = 8`) and architectural traits (`branch_readiness`, `pa_step_branch`, `pa_aging_rate`, `lateral_angle_target`, `twig_droop`, and spruce `phototropism`: `0.08 -> 0.10`) are bench-calibrated rather than directly literature-sourced. Physical wood density, MOE, working stress, LMA, sapwood rings, and leaf-to-sapwood ranges stay within the sourced oak and spruce bands from `fn-351`.
- Oak `Mech%` at age 300 is `0.2%` (non-zero, active on main load-bearing junctions, up from `0.0%` in `fn-376`, though thin enough to drop to `0.0%` under three perturbation cases), while spruce age-40 `Mech%` is `35.0%` because wind drag scales with lever arm times needle area on slender tall conifers.
- Years `201..300` remain sink-limited (`0.0` median scarce years in `201..300`, `3.5` in `121..200`, `8.5%` cumulative exudation).
- Young age-40 oak silhouette remains more monopodial than ideal due to `abort_min_h = 3.4 m`, flagged openly for owner visual inspection alongside PR #163 in the morning viewer.
- `twigs.rs` caps realized twigs at 9 per bearer with display lengths of `4.2-7.8x fine_shoot_len_m` for stills rendering only; Stage 2 `Carried` vs `ExplicitFine` equivalence in the next child must not treat this stills realization as a physical reference.
- Stage 2 `Carried` vs `ExplicitFine` equivalence and third-species silver birch generalization are owned by the next two children of `fn-377`.
