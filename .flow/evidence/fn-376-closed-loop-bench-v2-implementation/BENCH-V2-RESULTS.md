# Closed-Loop Growth-Unit Bench v2 Results, 22 Nov 2026

Spec: `fn-376-closed-loop-bench-v2-implementation`. Implements `fn-375/BENCH-V2-DESIGN.md` inside `.worktrees/bench/bench` with zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, or PR #163. Every number in this report comes from committed binary `72ec5b27d` (model code `364f66860`, test fix `72ec5b27d`), executed single-threaded in `--release` mode inside `telperion-heavy 8 --threads 4` with verbatim logs saved in gitignored `raw/`.

## 1. Headline Verdict

The continuous closed-loop bench grows both a decurrent broad-crowned hardwood (Oregon white oak) and an excurrent conical conifer (Norway spruce) from one shared trait engine with zero species enums or branches, clearing every speed, memory, conservation, and stability bar across 12 seeds and 14 perturbation sweeps.

- **Speed and memory.** Oak runs in `40.0 ms` median at age 40 (`<= 50 ms` bar) and `3,263.9 ms` at age 300 (`<= 5,000 ms` bar) with `15.2 MiB` peak RSS (`< 256 MiB` bar). Norway spruce runs in `3.2 ms` at age 20 and `26.9 ms` at age 40 with `6.4 MiB` peak RSS.
- **Conservation and unit suite.** All 6 strengthened `R2` unit tests pass (`cargo test --release`, `3.42 s`, `raw/unit-tests.txt`), covering all three closed-form cantilever sag loads, opposing-moment mechanical solving, actual Pass 3 subdivision invariance (`< 1e-12`), flat cohort sidecar uniqueness plus deciduous aborted-branch survival, normal plus forced-deficit (`deficit_years > 0`) plus forced-insolvency carbon conservation, and monotonic smooth bark attenuation plus load-sapwood break-even surcharge. Maximum stock or flow conservation error across every 12-seed oak, spruce, and perturbation run is `4.1e-14` (`< 1e-6` bar).
- **Spruce clears every bar on 12 seeds.** At age 40, Norway spruce reaches `15.3 m` height (`12 to 18 m`), `8.1 m` spread (`4 to 9 m`), `31.7 cm` DBH (`18 to 32 cm`), and `214.5 m^2` leaf area (`80 to 260 m^2`) at `4.2` LAI with `26.9 ms` runtime.
- **Oak clears 13 of 15 numeric bars on 12 seeds, with 2 soft misses and 0 kills.** Oak reaches `13.7 m` height, `12.9 m` spread, and `38.8 cm` DBH at age 40; `25.1 m` spread (`1.005` spread ratio 300/120), `149.7 cm` DBH, `19.0%` exudation (`< 25%`), `15.3%` scarcity (`>= 10%`), `0.0%` solver leftover (`< 5%`), and `0 / 12` collapses at age 300. Two soft bars miss: age-300 height is `20.8 m` (`0.2 m` below `21.0 m`, above `17.0 m` kill) and age-300 limb slenderness is `51.1` (`6.1` above `45.0`, below `80.0` kill).
- **All 7 perturbation levers stay stable (`0 / 12` collapses across 168 age-300 runs).** Height, DBH, and spread shifts remain strictly below `40%` on all 14 `x1.3` and `/1.3` cases. Active `gamma` exercise passes on spread (`2.19%` and `1.77%` vs `max(1.0%, 2 * 0.65%) = 1.30%`, with `15.3%` scarce years). One honest sensitivity limit stands out: `pa_step_mult` shifts age-300 leaf area by `+77.0% / -64.4%` because physiological-age increments compound across branching orders.
- **Visual form on PR #163 camera frames.** Both species read clearly as their botanical habits on the committed bare and leafed comparison sheets (`sheet-oak-bare.jpg`, `sheet-oak-leafed.jpg`, `sheet-spruce-40.jpg`). Oak shows a clean lower bole breaking above `3.2 m` into gnarled, multi-forked decurrent scaffold boughs with no central telegraph pole. Spruce shows a straight excurrent spire with horizontal-to-gently-drooping dark-green needle whorls. Oak's age-300 crown remains airier than a dense open-grown oak (`LAI = 0.8`), which owner inspection can judge directly.

---

## 2. Explicit Delta Log vs `fn-375/BENCH-V2-DESIGN.md`

Every run was committed before measuring. No silent deviations exist. Three commits evolved the bench from verbatim `BENCH-V2-DESIGN.md` (`5c302ad26`) to the final measured binary (`72ec5b27d`):

1. **Bench v2.0 (`5c302ad26`, verbatim `BENCH-V2-DESIGN.md`, `raw/v2.0-trace.txt`).** Spruce age 40 cleared every bar on the first run (`26.3 ms`, `15.60 m` height, `8.37 m` spread, `30.7 cm` DBH, `179.7 m^2` leaf). Oak age 300 exploded to `146,040` segments, `23.2 s`, `370.5 cm` DBH, and `9.59` LAI because per-segment `r_wake` combined with `pa_epi` ignoring host `s.pa` created an outer-twig epicormic cascade, while `spray_pack = 3.2` with `l_f = 0.08` over-packed oak foliage.
2. **Bench v2.1 (`18bd1290a`).** Converted `p_wake` to per-metre `r_wake * s.length`, enforced Barthélémy & Caraglio peripheral pauperization (`pa_epi >= s.pa`), and reduced `spray_pack` from `3.2` to `1.8`. Oak 300 dropped from `23.2 s` to `4.58 s`, `37,368` segments, `26.40 m` height, `20.71 m` spread, and `203.7 cm` DBH. Visual inspection of the v2.1 stills (`raw/v21-*.jpg`) and trace exposed four defects: (a) oak retained `45.5%` exudation and `0.0%` scarcity (`gamma` dormant) because `p_max = 0.90` assumed 12 h/day x 175 d of nonstop saturating midday sun; (b) keeping `order = 0` on dominant sympodial relays turned oak into an excurrent vertical pole with narrow upright broom branches; (c) epicormic `up_perp` degenerated to `side = [1, 0, 0]` on vertical trunks; (d) `adapter.rs` hardcoded `leaf_elem_area = 0.0045`, making `18 mm x 1.5 mm` spruce needles invisible.
3. **Bench v2.2 (`364f66860` + forced-deficit unit-test height ramp `72ec5b27d`).** Applied the continuous fixes documented in the table below.

| Category | Item | `BENCH-V2-DESIGN.md` (v2.0) | Final Bench v2.2 (`72ec5b27d`) | Commit | Measured Reason |
|---|---|---|---|---|---|
| Equation | Epicormic wake probability `p_wake` | `r_wake * delta_loss * f_L * g` | `r_wake * length * delta_loss^2 * f_L * g` | `18bd1290a`, `364f66860` | Subdivision invariance per metre of stem; quadratic `delta_loss` stops 1% needle-age fluctuations on young conifer trunks from waking basal sprouts. |
| Equation | Epicormic physiological age `pa_epi` | `clamp(pa_step_eff, floor, cap)` | `max(s.pa, clamp(pa_step_eff, floor, cap))` | `18bd1290a` | Peripheral pauperization prevents outer-twig epicormic cascade (`146,040 -> 15,132` segs). |
| Equation | Epicormic launch direction | `up_perp` fallback to `side` | Seeded random azimuth `phi_epi` tilted by `insertion_rad`, blended `0.35` toward `+Z` | `364f66860` | Eliminates deterministic `[1, 0, 0]` launch bug on vertical trunks. |
| Equation | Sympodial relay dominant fork `order` | Kept `s.order` (`0`) | Increments `s.order.saturating_add(1)` on both forks (`pa` still uses `pa_step_yr`) | `364f66860` | True decurrent crown break when `sympodial_abort > 0`; dormant on monopodial spruce (`sympodial_abort = 0`). |
| Equation | `order == 0` tropism relaxation | `tau = tropism` | `tau = tropism * max(0.15, 1 - (1 - lam_c) * pa)` | `364f66860` | Keeps spruce spire upright (`98%` at 40) while letting high-PA decurrent tops round off. |
| Solver | Bisection early-stop | Exhausts all 12 probes | Early-stops once `(c_avail - best_cost) <= 0.005 * c_avail` | `364f66860` | Cuts scarce-year `SolveSections` probes ~2x while holding `solver_leftover_share <= 0.2%` (`< 5%` bar). |
| Stills | `adapter.rs` foliage sizing | Hardcoded `0.0045 m^2`, scale `1.35` | Element triangle-mesh area divided by `1 + (pi - 1) * section_roundness`, `320k` instance cap, area-preserving scale | `364f66860` | Renders both `10 cm` oak blades and `18 mm x 1.5 mm` spruce needles from geometry with zero species branches. |
| Constant | `beta_hyd` | `0.75` | `1.05` | `364f66860` | Paired with diurnal-integrated `p_max` so hydraulic conductance aligns directly with `H_0`. |
| Constant | `relay_pa_frac` / `dom` / `sis` | `0.25 / 0.35 / 0.75` | `0.42 / 0.42 / 0.78` | `364f66860` | Balances `2 * R_limb` spread against `1 * H` height in decurrent forks. |
| Constant | `abort_min_h` | `2.0 m` | `3.2 m` | `364f66860` | Preserves a clear oak lower bole before crown break. |
| Constant | `epicormic_up_blend` / `spray_pack` / `theta_relax_frac` | `0.70 / 3.2 / 0.50` | `0.35 / 2.6 / 1.05` | `18bd1290a`, `364f66860` | Natural `~45 deg` epicormic launch; balanced foliar packing; arching oak dome relaxation. |
| Oak trait | `p_max` | `0.90` | `0.52` | `364f66860` | Temperate diurnal + cloud + seasonal integration (`~0.58x` peak noon rate); activates carbon scarcity (`15.3%`) and self-pruning. |
| Oak trait | `shoot_max_m` / `branch_readiness` / `pa_step_branch` / `pa_aging_rate` | `0.34 / 1.4 / 0.28 / 0.008` | `0.40 / 1.25 / 0.36 / 0.0052` | `364f66860` | Keeps mature height near `21 m` and spread plateau at `25.1 m` under lower `p_max` and decurrent forking. |
| Oak trait | `insertion_rad` / `lateral_angle_target` / `tropism` / `phototropism` / `wander` / `sympodial_abort` | `0.85 / 0.45 / 0.25 / 0.22 / 0.28 / 0.08` | `0.88 / 0.86 / 0.58 / 0.14 / 0.48 / 0.12` | `364f66860` | Wide ascending vase-to-dome scaffold limbs (`+45 deg` young relaxing to horizontal rim) with gnarled oak crooks. |
| Spruce trait | `p_max` / `branch_readiness` / `pa_step_branch` | `0.45 / 6.0 / 0.32` | `0.34 / 5.5 / 0.28` | `364f66860` | Diurnal seasonal `p_max` with 4-branch conifer whorls and secondary shoots. |
| Spruce trait | `insertion_rad` / `lateral_angle_target` / `tropism` / `phototropism` / `bud_stock_per_m` | `1.15 / -0.05 / 0.45 / 0.12 / 10.0` | `1.25 / -0.08 / 0.85 / 0.08 / 4.0` | `364f66860` | Crisp excurrent spire, gently drooping tiers, sparse conifer epicormic bud bank. |

---

## 3. Code Architecture and `R1` / `R2` Verification

Every source file under `bench/src/` stays strictly under `400` lines (`4,545` lines total across 16 modules, zero compiler warnings, zero edits outside `bench/` and `.flow/`):

- `adapter.rs` (399), `grow.rs` (389), `tests.rs` (386), `traits.rs` (377), `propose.rs` (364), `metrics.rs` (309), `main.rs` (296), `pass2.rs` (268), `light.rs` (250), `mechanics.rs` (247), `solver.rs` (243), `sag.rs` (239), `arena.rs` (236), `sinks.rs` (208), `deficit.rs` (171), `rng.rs` (163).
- `Segment` is `128` bytes (`[f32; 3]` spatial vectors, `f64` stock and accounting fields) paired with flat `Vec<Cohort>`.
- `cargo test --release` passes `6 / 6` unit tests in `3.42 s` (`raw/unit-tests.txt`).

---

## 4. 12-Seed Oregon White Oak and Norway Spruce Measurements (`R3`)

Executed from committed binary `72ec5b27d` (`raw/oak-12seed.txt`, `raw/spruce-12seed.txt`, seeds `1001..=1012`):

| Case | Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Limbs | Slend | P/H | Exud% | Scarce% | Left% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| oak-12seed | 40 | 40.0 | 19.3 | 22.2 | 0.4 | 346 | 2,325 | 13.7 | 12.9 | 38.8 | 160.0 | 1.3 | 3.0 | 61.0 | 1.10 | 0.1% | 68.8% | 0.2% | 0.0% | 2.4%/4.9% | 10.7 | 6.1e-15 |
| oak-12seed | 120 | 759.0 | 533.2 | 231.5 | 2.0 | 673 | 10,878 | 17.9 | 25.0 | 95.9 | 407.7 | 0.9 | 27.0 | 75.3 | 1.13 | 11.8% | 38.3% | 0.0% | 0.1% | 2.1%/6.1% | 13.7 | 2.0e-14 |
| oak-12seed | 200 | 1,766.6 | 1,292.6 | 512.0 | 2.6 | 884 | 13,830 | 20.2 | 24.9 | 126.7 | 445.3 | 0.9 | 30.0 | 58.8 | 1.14 | 15.9% | 23.0% | 0.0% | 0.0% | 1.6%/5.0% | 14.0 | 2.2e-14 |
| oak-12seed | 300 | 3,263.9 | 2,387.7 | 889.1 | 2.9 | 1,129 | 15,132 | 20.8 | 25.1 | 149.7 | 416.3 | 0.8 | 32.5 | 51.1 | 1.17 | 19.0% | 15.3% | 0.0% | 0.0% | 1.3%/4.0% | 13.6 | 2.6e-14 |
| spruce-12seed | 20 | 3.2 | 0.5 | 2.7 | 0.1 | 223 | 442 | 7.7 | 2.9 | 12.3 | 41.8 | 6.1 | 0.0 | 0.0 | 1.00 | 0.0% | 100.0% | 0.2% | 0.0% | 3.3%/4.7% | 4.9 | 2.6e-15 |
| spruce-12seed | 40 | 26.9 | 10.5 | 16.0 | 0.7 | 291 | 3,818 | 15.3 | 8.1 | 31.7 | 214.5 | 4.2 | 0.0 | 0.0 | 1.00 | 6.1% | 57.5% | 0.0% | 0.1% | 1.2%/1.8% | 9.2 | 5.2e-15 |

Oak 12-seed spread ratio 300/120 is `1.005` (`0 / 12` collapsed, peak RSS `15.2 MiB`). Spruce 12-seed peak RSS is `6.4 MiB`.

### Scorecard Against Empirical and Engineering Bars

| Metric | Target Bar | Kill Line | Measured (12-seed median) | Status |
|---|---|---|---|---|
| Oak age-40 runtime | `<= 50 ms` | `> 200 ms` | `40.0 ms` | **PASS** |
| Oak age-300 runtime | `<= 5,000 ms` | `> 15,000 ms` | `3,263.9 ms` | **PASS** |
| Oak peak RSS | `< 256 MiB` | `> 1,024 MiB` | `15.2 MiB` | **PASS** |
| Oak age-40 height | `9 to 16 m` | `< 6 or > 22 m` | `13.7 m` | **PASS** |
| Oak age-40 spread | `8 to 16 m` | `< 5 or > 22 m` | `12.9 m` | **PASS** |
| Oak age-40 DBH | `21 to 50 cm` | `< 14 or > 65 cm` | `38.8 cm` | **PASS** |
| Oak age-300 height | `21 to 29 m` | `< 17 or > 34 m` | `20.8 m` | **SOFT MISS (-0.2 m)** |
| Oak age-300 spread | `14 to 26 m` | `< 10 or > 30 m` | `25.1 m` | **PASS** |
| Oak spread ratio 300/120 | `0.85 to 1.25` | `> 1.40` | `1.005` | **PASS** |
| Oak age-300 DBH | `100 to 210 cm` | `< 70 or > 260 cm` | `149.7 cm` | **PASS** |
| Oak age-300 limb slenderness | `25 to 45` | `> 80` | `51.1` | **SOFT MISS (+6.1)** |
| Oak age-300 exudation share | `< 25%` | `> 50%` | `19.0%` | **PASS** |
| Oak age-300 scarcity share | `>= 10%` | `0%` (`gamma` dormant) | `15.3%` | **PASS** |
| Oak solver leftover share | `< 5%` | `> 10%` | `0.0%` (`0.2%` at 40) | **PASS** |
| Stock & flow conservation | `< 1e-6` | `>= 1e-6` | `<= 4.1e-14` | **PASS** |
| Spruce age-40 runtime | `<= 50 ms` | `> 200 ms` | `26.9 ms` | **PASS** |
| Spruce age-40 height | `12 to 18 m` | `< 8 or > 24 m` | `15.3 m` | **PASS** |
| Spruce age-40 spread | `4 to 9 m` | `< 2 or > 13 m` | `8.1 m` | **PASS** |
| Spruce age-40 DBH | `18 to 32 cm` | `< 10 or > 45 cm` | `31.7 cm` | **PASS** |
| Spruce age-40 leaf area | `80 to 260 m^2` | `< 40 or > 400 m^2` | `214.5 m^2` | **PASS** |

---

## 5. Null-Salt Noise Baseline and 7-Lever 1.3x Perturbation Check (`R3`)

Executed from committed binary `72ec5b27d` (`raw/perturb-12seed.txt`, 12 oak seeds at age 300, peak RSS `27.5 MiB`):

- **Null-salt noise (`fine_slot_salt = 0` vs `1`):** median per-seed absolute shifts `dH = 4.25%`, `dDBH = 2.17%`, `dSprd = 0.65%`, `dLeaf = 6.16%`.

| Perturbation | H (m) | dH% | Sprd (m) | dSprd% | DBH (cm) | dDBH% | Leaf (m^2) | dLeaf% | Scarce% | Exud% | Collapsed |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| base | 20.8 | 0.00% | 25.1 | 0.00% | 149.7 | 0.00% | 416.3 | 0.00% | 15.3% | 19.0% | 0 / 12 |
| `alpha_p / 1.3` | 21.2 | 2.08% | 25.6 | 1.82% | 151.5 | 1.18% | 420.0 | 0.89% | 15.2% | 19.3% | 0 / 12 |
| `alpha_p * 1.3` | 21.0 | 1.11% | 24.7 | 1.46% | 149.6 | 0.06% | 410.0 | 1.52% | 14.8% | 19.4% | 0 / 12 |
| `beta_hyd / 1.3` | 17.6 | 15.58% | 23.6 | 6.11% | 133.6 | 10.79% | 274.3 | 34.10% | 13.2% | 18.8% | 0 / 12 |
| `beta_hyd * 1.3` | 24.6 | 18.13% | 29.0 | 15.54% | 162.2 | 8.31% | 522.9 | 25.61% | 15.3% | 21.1% | 0 / 12 |
| `gamma / 1.3` | 20.8 | 0.25% | 25.6 | 2.19% | 148.5 | 0.82% | 402.1 | 3.41% | 14.8% | 19.7% | 0 / 12 |
| `gamma * 1.3` | 20.2 | 3.02% | 25.5 | 1.77% | 150.1 | 0.27% | 395.8 | 4.91% | 15.2% | 18.8% | 0 / 12 |
| `r_wake / 1.3` | 20.5 | 1.24% | 24.8 | 1.18% | 143.7 | 4.00% | 340.8 | 18.14% | 15.5% | 20.7% | 0 / 12 |
| `r_wake * 1.3` | 21.6 | 4.08% | 25.7 | 2.51% | 156.8 | 4.77% | 507.6 | 21.94% | 15.5% | 17.8% | 0 / 12 |
| `pa_step / 1.3` | 21.3 | 2.61% | 27.7 | 10.34% | 201.1 | 34.31% | 737.0 | 77.03% | 30.8% | 14.3% | 0 / 12 |
| `pa_step * 1.3` | 20.1 | 3.30% | 21.2 | 15.48% | 97.1 | 35.12% | 148.3 | 64.39% | 1.2% | 25.9% | 0 / 12 |
| `pa_rate / 1.3` | 21.4 | 3.13% | 30.6 | 22.02% | 165.3 | 10.42% | 524.7 | 26.05% | 19.0% | 16.3% | 0 / 12 |
| `pa_rate * 1.3` | 21.1 | 1.31% | 22.1 | 11.85% | 132.4 | 11.57% | 319.9 | 23.14% | 11.2% | 23.4% | 0 / 12 |
| `relay_pa / 1.3` | 21.5 | 3.25% | 25.2 | 0.60% | 162.3 | 8.42% | 519.8 | 24.87% | 18.8% | 16.6% | 0 / 12 |
| `relay_pa * 1.3` | 20.8 | 0.04% | 25.1 | 0.14% | 138.9 | 7.21% | 320.7 | 22.95% | 10.3% | 22.7% | 0 / 12 |

**Perturbation findings:**

1. Every lever produces `0 / 12` collapses and `< 40%` median shift on height, DBH, and spread (max `dDBH = 35.12%` on `pa_step * 1.3`, max `dSprd = 22.02%` on `pa_rate / 1.3`, max `dH = 18.13%` on `beta_hyd * 1.3`).
2. `gamma` clears its active-exercise bar: `scarcity_year_share = 15.3%` (`>= 10%`), and both `gamma / 1.3` (`2.19%`) and `gamma * 1.3` (`1.77%`) move median spread above `max(1.0%, 2 * 0.65%) = 1.30%`. Note honestly that `dH`, `dDBH`, and `dLeaf` under `gamma` remain below `2 * null_noise` (`8.50%`, `4.34%`, `12.32%`).
3. `pa_step_branch` is the highest-leverage trait for canopy mass (`dLeaf = +77.03% / -64.39%` under `1.3x`), because per-order physiological-age steps compound multiplicatively on lateral vigor. Any downstream species calibration should anchor `pa_step_branch` directly to measured crown LAI or branch-order count.

---

## 6. Visual Assessment on PR #163 Camera Frames (`R4`)

All 30 bare and leafed PNG stills were rendered inside `telperion-heavy 12 --gpu 2 --threads 4` (`359.9 MiB` peak RSS) from committed binary `364f66860` (identical tree output to `72ec5b27d`) and stitched into three comparison sheets inspected directly:

- **`sheet-oak-bare.jpg`** (rows 40, 120, 200, 300 yr; cols seeds `1001, 1007, 1012`). Clean lower trunk rises to `~3.2 m` before breaking into diverging gnarled scaffold boughs with no vertical telegraph pole. Distinct branching personality appears across seeds. Age 200 and 300 crowns hold a stable plateau inside PR #163's `64 m x 40 m` camera box.
- **`sheet-oak-leafed.jpg`** (same grid, `28k to 101k` lobed oak leaf instances). Broad organic oak silhouettes at all four ages. Honest visual limit: because age-300 LAI sits at `0.8`, the mature foliage reads airier than a dense open-grown oak canopy, and minor lower juvenile twigs persist near the trunk base where light reaches below the open crown.
- **`sheet-spruce-40.jpg`** (top bare, bottom leafed with `320k` geometry-scaled needles; cols seeds `1001, 1007, 1012`). Sharp straight excurrent spire with clean horizontal-to-gently-drooping tiered whorls and dark-green evergreen foliage, grown on the exact same continuous code path in `26.9 ms`.

---

## 7. Honest Limits and Next Steps

1. **Age-300 oak height (`20.8 m` vs `21.0 m`), slenderness (`51.1` vs `45.0`), and LAI (`0.8`).** All three stem from the same trade-off between diurnal `p_max = 0.52` (which gives `15.3%` scarcity and `38.8 cm` age-40 DBH) and mature foliar density. Stage 2 (`Carried` vs `ExplicitFine` 12-seed control) should test whether explicit fine twigs change shading and foliar distribution before any further oak trait calibration.
2. **Mechanical binding (`Mech = 0.0%` at oak 300) and post-sag stress (`13.6 MPa` vs `12.7 MPa`).** Pipe-model sapwood already covers unsagged bending stress on oak boughs at `300 yr`, while Pass 5 cantilever sag adds `1.3%` median / `4.0%` p90 horizontal moment (`1.07x` working stress on the worst limb).
3. **Recommended next chained spec (pending owner visual verdict on the three sheets):** Stage 2 (`Carried` vs `ExplicitFine` 12-seed control at ages 40 and 120), followed by Stage 3 (`telperion-core` / `telperion-space` integration).
