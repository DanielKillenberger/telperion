# Stage 1 Results: Standalone Closed-Loop Oak Bench, 22 Nov 2026

Spec: `fn-374-closed-loop-bench-stage-1-standalone`. Worktree: `.worktrees/bench` (branch `fn-374-closed-loop-bench-stage-1-standalone`, own `bench/target/`, zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, or PR #163). Design reference: `.flow/evidence/fn-373-closed-loop-bench-stage-0-sourced/BENCH-DESIGN.md`.

## Disposition: KILL (Triggers Choice 1 Fallback per Frozen Stage 1 Protocol)

The standalone closed-loop oak bench built cleanly, passed all 6 unit tests (`1.63 s` to `22.37 s`, exact carbon conservation `< 1.2e-13` across every year), and proved that a flat growth-unit arena with a 0.5 m light lattice and bearer-carried foliage can run in **12.0 ms at age 40** and **1.56 s at age 300** (`14.4 MiB` peak RSS).

However, the Stage 0 single-axis closed-loop model failed the combined numeric and visual gate across its official 12-seed run and its single allowed iteration:
- **Official Run 1 (12 seeds, sparse regime):** Passed every numeric pass bar (`12.0 ms` at 40, `1.56 s` at 300, `H 9.9 to 22.7 m`, `Spread 9.3 to 18.3 m`, `DBH 34.2 to 138.8 cm`, `Slenderness 30.0`, `0/12` collapsed), **but failed visual inspection** (sparse vertical broom / pipe-cleaner sticks, `LAI 1.7 to 1.8`, `Exud 41.8%` leaving $\gamma$ non-binding).
- **Iteration 1 (visual fix, multi-order dome regime):** Fixed age-40 fullness (`23.2 ms`, `H 10.6 m`, `Spread 11.6 m`, `DBH 48.9 cm`, `LAI 2.6`, `Slenderness 37.5`), **but breached three Stage 1 kill/pass lines at age 300** (`Spread 48.1 m > 38 m` kill, `DBH 354.2 cm > 290 cm` kill, `Time 22.0 s > 5 s` pass) **and still failed visual inspection at 120 to 300** (dense porcupine / sea-urchin ball of straight radiating lateral quills with no clear trunk bole and no distinct massive gnarled boughs).

Per the frozen Stage 1 disposition protocol (`BENCH-DESIGN.md` §6: immediate KILL on any kill line breach or pass miss after 1 iteration), the closed-loop bench route stops here cleanly. Stage 2 and Stage 3 specs are **not** minted.

---

## 1. Unit Tests (`R2` — All 6 Passed)

Command: `cargo test --release` inside `.worktrees/bench/bench` (`raw/unit-tests.txt`):
- `cantilever_sag_matches_closed_form_tip_and_uniform_loads`: **PASS** (matches closed-form $F L^2 / (2 E I)$ and $w L^3 / (6 E I)$ within 1%, plus analytic hanging-settle monotonicity).
- `safeguarded_mechanical_solver_handles_opposing_moments`: **PASS** (bracketed IVT solver converges under opposing distal and own-wood moments with final stress `<= 1.001 * 12.7 MPa`).
- `non_compounding_sink_weights_are_subdivision_invariant`: **PASS** (`< 1e-12` difference between 1x and 2x trunk subdivision).
- `disjoint_same_year_cohort_slots_and_deciduous_no_false_shed`: **PASS** (one merged cohort per `(bearer, birth_year)` and leafy apex-aborted deciduous branches stay alive via `A_above_summer`).
- `carbon_conservation_oak_40_and_insolvency_and_deficit`: **PASS** (`< 1e-6` flow and arena-recomputed stock conservation across normal growth, forced deficit, and forced insolvency `alive = false`).
- `carbon_conservation_oak_300`: **PASS** (`< 1e-6` flow and arena-recomputed stock conservation on all 300 years).

---

## 2. Official Run 1: 12-Seed Oak Suite & 1.3x Perturbations (Sparse Regime)

Raw logs: `raw/oak-12seed.txt`, `raw/perturb-12seed.txt` (`apical_control = 0.585`, `branch_readiness = 1.4`, `spray_lad = 4.0`, `lateral_angle_target = 0.55`, `phototropism = 0.35`, `leaf_resp_m2 = 0.0625`).

### 2.1 Base 12-Seed Medians (`1001..=1012`, native `--release` single-thread)

| Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Limbs (>=10 cm) | Slend | P/H | Exud% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 40 | 12.0 | 8.4 | 3.4 | 0.2 | 81 | 9.9 | 9.3 | 34.2 | 116.6 | 1.7 | 3.0 | 45.4 | 1.03 | 36.3% | 0.0% | 1.1%/2.6% | 5.2 | 4.2e-15 |
| 120 | 282.8 | 238.1 | 47.6 | 0.6 | 256 | 18.8 | 17.7 | 86.3 | 343.2 | 1.7 | 10.0 | 47.6 | 1.05 | 38.6% | 0.0% | 2.5%/8.4% | 9.0 | 1.1e-14 |
| 200 | 791.1 | 676.1 | 114.3 | 0.8 | 448 | 22.1 | 18.3 | 111.5 | 409.9 | 1.7 | 10.0 | 37.5 | 1.06 | 40.7% | 0.0% | 1.8%/8.4% | 10.7 | 1.6e-14 |
| 300 | 1,556.1 | 1,325.2 | 229.9 | 1.0 | 714 | 22.7 | 18.3 | 138.8 | 427.6 | 1.8 | 12.0 | 30.0 | 1.07 | 41.8% | 0.0% | 1.3%/6.7% | 12.6 | 1.9e-14 |

Spread plateau `300 / 120 = 1.035`. Collapsed seeds: `0 / 12`. Median structural segments at 300: `5,752`. Peak RSS: `14.4 MiB`.

### 2.2 1.3x Perturbation Check at Age 300 (All 12 Seeds)

| Case | H (m) | dH | Sprd (m) | dSprd | DBH (cm) | dDBH | Leaf (m^2) | Slend | Collapsed | MaxEps |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `base` | 22.7 | 0.0% | 18.3 | 0.0% | 138.8 | 0.0% | 427.6 | 30.0 | 0/12 | 1.9e-14 |
| `alpha_p / 1.3` | 24.5 | 8.2% | 19.3 | 5.8% | 143.9 | 3.7% | 562.6 | 29.5 | 0/12 | 2.1e-14 |
| `alpha_p * 1.3` | 21.2 | 6.5% | 18.0 | 1.6% | 141.4 | 1.9% | 458.8 | 29.7 | 0/12 | 1.7e-14 |
| `gamma / 1.3` | 22.7 | 0.0% | 18.3 | 0.0% | 138.8 | 0.0% | 427.6 | 30.0 | 0/12 | 1.9e-14 |
| `gamma * 1.3` | 22.7 | 0.0% | 18.3 | 0.0% | 138.8 | 0.0% | 427.6 | 30.0 | 0/12 | 1.9e-14 |
| `r_wake / 1.3` | 22.7 | 0.2% | 18.1 | 0.8% | 134.3 | 3.2% | 430.9 | 30.7 | 0/12 | 1.7e-14 |
| `r_wake * 1.3` | 22.5 | 0.7% | 18.6 | 1.6% | 140.6 | 1.4% | 574.5 | 30.0 | 0/12 | 2.0e-14 |

**Honest reading of Official Run 1:** Every numeric pass bar cleared, but `Exud% = 41.8%` kept the tree sink-saturated so $\gamma$ was non-binding (`0.0%` shift), `LAI` stayed thin (`1.7 to 1.8`), and visual inspection of the rendered stills showed a vertical poplar-like broom of thin ascending sticks rather than massive spreading oak boughs.

---

## 3. Iteration 1: Visual Fix Attempt (Sunlit-Shell Multi-Order Branching + Bark Clearing + Saturated Phototropism)

Changes tested: cleared direct bearer foliage from barked wood (`diameter > 6 cm`), saturated lateral phototropism (`g / (||g|| + 0.15)`, `phototropism = 0.16`, `lateral_angle_target = 0.45`, `wander = 0.38`), gated lateral branching smoothly by sunlit shell irradiance (`fork_light`), added dichotomous codominant crown forks on `sympodial_abort = 0.04` above `3.5 m`, and fixed single-leaf instance scale in `adapter.rs`.

### 3.1 3-Seed Smoke Table (`1001, 1007, 1012` — Stopped Before 12-Seed Suite After Kill Breaches)

| Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Limbs (>=10 cm) | Slend | P/H | Exud% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 40 | 23.2 | 13.3 | 9.4 | 0.5 | 101 | 10.6 | 11.6 | 48.9 | 249.5 | 2.6 | 9.0 | 37.5 | 1.03 | 22.4% | 0.0% | 0.9%/2.3% | 7.9 | 5.4e-15 |
| 120 | 955.2 | 582.8 | 340.8 | 5.9 | 341 | 18.4 | 28.0 | 165.1 | 2,016.4 | 3.4 | 21.0 | 38.7 | 1.13 | 17.2% | 0.3% | 3.9%/8.3% | 14.9 | 3.3e-14 |
| 200 | 5,252.6 | 2,435.2 | 2,798.1 | 19.3 | 766 | 21.5 | 40.7 | 256.8 | 2,905.4 | 2.5 | 24.0 | 37.6 | 1.10 | 11.2% | 3.0% | 7.7%/14.1% | 17.8 | 5.1e-14 |
| 300 | 22,035.1 | 6,562.9 | 15,426.0 | 46.2 | 1,521 | 22.3 | **48.1 (KILL)** | **354.2 (KILL)** | 3,776.4 | 2.1 | 24.0 | 33.3 | 1.11 | 7.9% | 4.3% | 9.0%/16.7% | 17.2 | 7.3e-14 |

Comparison sheets (4 rows = ages 40, 120, 200, 300; 3 columns = seeds 1001, 1007, 1012; PR #163 exact framing boxes):
- `sheet-oak-bare.jpg`
- `sheet-oak-leafed.jpg`

---

## 4. Root Cause of the Stage 1 Kill (Architectural Finding)

Inspecting `sheet-oak-bare.jpg` and `sheet-oak-leafed.jpg` beside the Run 1 and Iteration 1 tables isolates the exact structural flaw of the Stage 0 single-axis closed-loop model:

1. **No determinate lateral shoot aging / axis differentiation.** Every structural segment whose terminal apex stays in sunlit space continues extending straight outward until it reaches the whole-tree hydraulic/path break-even ceiling (~38 to 42 m path length). Once order-2 and order-3 laterals drop below the branching threshold, they stop forking **but keep extending straight outward for 200+ years**, turning the 120 to 300-year oak into a 48 m sea-urchin ball of thousands of straight radiating quills (`Spread 48.1 m`, `DBH 354 cm`, `22.0 s`).
2. **Bimodal trap between sparse broom and sea urchin.** Choking multi-order branching (Official Run 1) restores `< 15 ms` / `1.56 s` speed and all numeric bars, but produces sparse vertical sticks (`LAI 1.7`, `Exud 42%`, non-binding $\gamma$). Opening multi-order branching (Iteration 1) makes age 40 lush and realistic (`23.2 ms`), but breaks age 120 to 300 into the 48 m sea urchin.
3. **What succeeded and carries forward.** The closed-loop carbon ledger (`< 1e-13`), pure frozen-snapshot `SolveSections`, safeguarded self-weight mechanics, integrated cantilever sag, and 0.5 m light lattice + bearer-carried foliage proved **100x faster** than PR #163's phytomer engine (`12 to 23 ms` at age 40, `1.56 s` at age 300 when segment counts stay near 6,000). A future 0.3.0 architecture needs **both** this closed-loop growth-unit economy **and** botanical axis differentiation (determinate lifespan/senescence on higher-order shoots plus clear trunk/primary-bough hierarchy).

---

## 5. Frozen Bar Verdict Table

| Bar | Official Run 1 (12 seeds) | Iteration 1 (3 seeds) | Verdict |
|---|---|---|---|
| Age 40 grow time (`< 50 ms`, kill `> 150 ms`) | 12.0 ms | 23.2 ms | PASS |
| Age 300 grow time (`< 5 s`, kill `> 30 s`) | 1.56 s (14.4 MiB) | 22.0 s | MISS (Iter 1) |
| Carbon conservation (`< 1e-5` all seeds/years) | 1.9e-14 (all 12 seeds) | 7.3e-14 | PASS |
| Height 40/120/200/300 | 9.9 / 18.8 / 22.1 / 22.7 m | 10.6 / 18.4 / 21.5 / 22.3 m | PASS |
| DBH 40/120/200/300 (kill 300 `> 290 cm`) | 34.2 / 86.3 / 111.5 / 138.8 cm | 48.9 / 165.1 / 256.8 / **354.2 cm** | **KILL (Iter 1)** |
| Spread 120/200/300 (kill 300 `> 38 m`) | 17.7 / 18.3 / 18.3 m (`1.035x`) | 28.0 / 40.7 / **48.1 m** (`1.72x`) | **KILL (Iter 1)** |
| Slenderness (`20 to 60`, `>= 3` limbs) | 30.0 (12 limbs) | 33.3 (24 limbs) | PASS |
| 1.3x Perturbation (`< 40%`, 0 collapsed) | max 8.2%, 0/12 ($\gamma$ dormant) | Not run (stopped on kill) | PASS (Run 1; $\gamma$ caveat) |
| Visual form on bare + leafed stills | Failed (sparse vertical broom) | Failed (48 m sea-urchin ball at 120 to 300; age 40 good) | **FAIL** |
| **Overall Stage 1 Disposition** | ITERATE (visual) | **KILL** | **KILL -> Choice 1 Fallback** |
