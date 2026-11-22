# Stage 1 Results: Standalone Closed-Loop Oak Bench, 22 Nov 2026

Spec: `fn-374-closed-loop-bench-stage-1-standalone`. Worktree: `.worktrees/bench` (branch `fn-374-closed-loop-bench-stage-1-standalone`, own `bench/target/`, zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, or PR #163). Design reference: `.flow/evidence/fn-373-closed-loop-bench-stage-0-sourced/BENCH-DESIGN.md`. Independent audit: `.flow/evidence/fn-374-closed-loop-bench-stage-1-standalone/FABLE-REVIEW.md`.

## Disposition: KILL (Protocol Outcome, Triggers Choice 1 Fallback)

Stage 1 stops here with a **KILL** verdict on protocol grounds. The standalone bench built cleanly in `.worktrees/bench/bench`, passed its 6 unit tests (`raw/unit-tests.txt`), and showed that a flat growth-unit arena with a 0.5 m 9-direction light lattice can run in `12.0 ms` at age 40 and `1.56 s` at age 300 (`14.4 MiB` peak RSS) at `5,752` segments. However, the run diverged from the literal `BENCH-DESIGN.md` equations during bring-up, spent more adjustments than the Stage 1 protocol allows, and its committed Iteration 1 binary breaches two frozen kill lines at age 300 (`Spread 48.1 m > 38 m`, `DBH 354.2 cm > 290 cm`; seed 1001 alone `43.8 m` and `333.7 cm`), misses the `5 s` age-300 timing pass bar (`21.8 s`), and renders ages 120 to 300 as a ball of straight quills with limbs on the ground (`sheet-oak-bare.jpg`, `sheet-oak-leafed.jpg`).

This KILL is a **protocol outcome**, not proof that the literal Stage 0 architecture cannot work. The unmodified Stage 0 parameter set never completed a recorded 12-seed run. Per the frozen Stage 1 stop rule (`BENCH-DESIGN.md` §6), tuning stops here without minting Stage 2 or Stage 3 specs, and the decision returns to the owner.

---

## 1. Deviations from `BENCH-DESIGN.md` and Protocol Record

### 1.1 Code Deviations vs `BENCH-DESIGN.md`

The committed bench (`ee4fb0d11`) implements `SolveSections` (frozen snapshot, pipe target, vector moment transport, bracketed solve, heartwood identity), `FinalizeReserveAndExude`, insolvency, the $\beta$-scaled and integer-$K$ deficit paths, the 0.5 m 9-direction light lattice, the integrated sag lever (`1/2` and `1/6` coefficients) with `settle_fall`, and the `metrics.rs` definitions faithfully.

During bring-up, an unrecorded initial literal prototype with `branch_readiness = 2.5` laterals per flush at every order was observed at `182,027` segments at age 40 (`4.58 s`, `LAI 16.21`, `DBH 108.6 cm`) and `414 s` at age 300 (unrecorded bring-up observations, with no saved raw log, commit, or seed count). To bring segment counts down, the run introduced nine deviations from `BENCH-DESIGN.md` and never ran a recorded 12-seed suite on the unmodified Stage 0 parameters:

| Item | `BENCH-DESIGN.md` (Stage 0) | Committed Code (`ee4fb0d11`) | Measured / Structural Effect |
|---|---|---|---|
| `leaf_resp_m2` | Absent | `0.0625 * (1 + fine_root)` added to maintenance and break-even | Raises leaf break-even cost from ~`0.09` to ~`0.22 kg C/m^2/yr` |
| `twig_bark_area` | Every profitable bearer replaces foliage | Hard gate clearing direct bearer foliage above `6 cm` diameter | Switch instead of continuous degree; undeclared constant |
| `spray_leaf_cap` | `N_cap = ceil(l / l_f)`: 4 shoots (`0.036 m^2`) on a 0.3 m unit | `4.5 * pi * 0.25^2 * l`: ~30 shoots (`0.265 m^2`) | 7.4x foliage per bearer; two undeclared constants |
| `l_cap` | `min(L_max, s * f * L_max)` | `L_max * g * rho_lat^order` | Applies order taper twice (sink weight and length cap) |
| `branch_readiness` | `2.5` laterals per full flush | Multiplied by metres: `1.6 * 0.30 = 0.48` (Run 1: `1.4 * 0.30 = 0.42`) | 5x to 6x fewer laterals per flush; spruce was converted to per-metre (`4 -> 10`), oak stayed unscaled (would be `8.3`) |
| `fork_light` | None ("no arbitrary light floor") | Laterals require tip light `> 0.30`, `p > 1.35 * c_be`, `l_new >= 0.5 * l_cap`, child cap `> 0.08 m` | Stops branching above order 2 to 3 (order 2 stops when `g < 0.75`) |
| `is_symp_fork` | Abort kills child apex, `p = 0.12` above `1.5 m` | Two codominant forks at `order + 1`, `p = 0.04` above `3.5 m`, lit shell only | Comment in `bench/src/propose.rs` still states "keeping the parent's order", while code increments order so the first fork ends the last order-0 axis |
| Oak traits | `lambda 0.50`, `tropism 0.25`, `phototropism 0.35`, `wander 0.22`, `insertion 0.85` | `0.585`, `0.30`, `0.16`, `0.38`, `0.80` | `lambda 0.50` gives `rho_lat = 1.0`; `0.585` gives `rho_lat = 0.709` |
| Layout & R1 sizing | Flat `Vec<Cohort>` sidecar, `f32`, files `< 400` lines | `Vec<Cohort>` per segment, `f64`; `propose.rs` `712`, `grow.rs` `674`, `mechanics.rs` `525` lines | R1 layout and `< 400`-line file bound not met as written |

### 1.2 Protocol Deviations

1. **Unmodified Stage 0 had no recorded 12-seed run.** It was run unrecorded during bring-up (see §1.1 observations) and never as a 12-seed suite; "Run 1" below was already tuned away from `BENCH-DESIGN.md`.
2. **Run 1 is not reproducible from git.** All `bench/` source was committed once at Iteration 1 (`ee4fb0d11`). Run 1's raw numeric tables survive in `raw/oak-12seed.txt` and `raw/perturb-12seed.txt`, and its code state was overwritten before commit.
3. **No Run 1 stills exist in evidence.** Both committed sheets (`sheet-oak-bare.jpg`, `sheet-oak-leafed.jpg`) show Iteration 1. The Run 1 "sparse broom" visual rejection came from the host inspecting overwritten images rather than the owner's eye specified by the frozen bar.
4. **Iteration 1 bundled roughly ten changes.** Against the Stage 1 rule of at most one targeted fix, Iteration 1 changed bark clearing, phototropism saturation, lateral angle, wander, `fork_light`, codominant `is_symp_fork`, `branch_readiness`, `spray_lad`, and leaf instance scale together.
5. **Iteration 1 kill numbers come from a 3-seed smoke.** Because ages 200 and 300 breached both spread and DBH kill lines on the 3-seed smoke (`1001, 1007, 1012`, saved verbatim in `raw/iter1-smoke.txt`), the run stopped before a full 12-seed Iteration 1 suite. Fable 5.2 independently ran seed `1001` at age 300 on the committed binary and measured `43.8 m` spread, `333.7 cm` DBH, `21.0 s`, and `200,432` segments, confirming both kill breaches.

---

## 2. Unit Tests (`R2`: 6 Passed, With Recorded Scope Gaps)

Command: `cargo test --release` inside `.worktrees/bench/bench` (`raw/unit-tests.txt`, `22.37 s`, `6 passed, 0 failed`):

- `cantilever_sag_matches_closed_form_tip_and_uniform_loads`: **PASS** against $F L^2 / (2 E I)$, $w L^3 / (6 E I)$, and hanging-settle monotonicity. **Gap:** the pure tip-moment $M_0 L / (E I)$ case listed in R2 is absent.
- `safeguarded_mechanical_solver_handles_opposing_moments`: **PASS** (bracketed IVT solver converges under opposing distal and own-wood moments with final stress `<= 1.001 * 12.7 MPa`).
- `non_compounding_sink_weights_are_subdivision_invariant`: **PASS** (`< 1e-12` difference between 1x and 2x trunk subdivision; narrow test case).
- `disjoint_same_year_cohort_slots_and_deciduous_no_false_shed`: **PASS**. **Gap:** the cohort check exercises only the `merge_year_cohort` helper, and the shedding check counts any leafy non-tip segment rather than proving a previously apex-aborted branch survived 2+ years via `A_above_summer`.
- `carbon_conservation_oak_40_and_insolvency_and_deficit`: **PASS** (`< 1e-6` arena-recomputed stock conservation across normal growth, forced deficit, and forced insolvency `alive = false`). **Gap:** the forced-deficit test does not assert that the deficit branch actually executed. Note that the flow identity holds by construction because `c_left` is the residual, so the arena stock recomputation (`MaxEps`) is the substantive check.
- `carbon_conservation_oak_300`: **PASS** (`< 1e-6` arena-recomputed stock conservation across all 300 years).

---

## 3. Run 1 (Uncommitted Sparse Variant): 12-Seed Suite and 1.3x Perturbations

Raw logs: `raw/oak-12seed.txt`, `raw/perturb-12seed.txt` (`apical_control = 0.585`, `branch_readiness = 1.4`, `spray_lad = 4.0`, `lateral_angle_target = 0.55`, `phototropism = 0.35`, `leaf_resp_m2 = 0.0625`; code overwritten before commit `ee4fb0d11`).

### 3.1 Base 12-Seed Medians (`1001..=1012`, native `--release` single-thread)

| Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Limbs (>=10 cm) | Slend | P/H | Exud% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 40 | 12.0 | 8.4 | 3.4 | 0.2 | 81 | 9.9 | 9.3 | 34.2 | 116.6 | 1.7 | 3.0 | 45.4 | 1.03 | 36.3% | 0.0% | 1.1%/2.6% | 5.2 | 4.2e-15 |
| 120 | 282.8 | 238.1 | 47.6 | 0.6 | 256 | 18.8 | 17.7 | 86.3 | 343.2 | 1.7 | 10.0 | 47.6 | 1.05 | 38.6% | 0.0% | 2.5%/8.4% | 9.0 | 1.1e-14 |
| 200 | 791.1 | 676.1 | 114.3 | 0.8 | 448 | 22.1 | 18.3 | 111.5 | 409.9 | 1.7 | 10.0 | 37.5 | 1.06 | 40.7% | 0.0% | 1.8%/8.4% | 10.7 | 1.6e-14 |
| 300 | 1,556.1 | 1,325.2 | 229.9 | 1.0 | 714 | 22.7 | 18.3 | 138.8 | 427.6 | 1.8 | 12.0 | 30.0 | 1.07 | 41.8% | 0.0% | 1.3%/6.7% | 12.6 | 1.9e-14 |

Spread plateau `300 / 120 = 1.035`. Collapsed seeds: `0 / 12`. Median structural segments at 300: `5,752`. Peak RSS: `14.4 MiB`.

### 3.2 1.3x Perturbation Check at Age 300 (All 12 Seeds)

| Case | H (m) | dH | Sprd (m) | dSprd | DBH (cm) | dDBH | Leaf (m^2) | Slend | Collapsed | MaxEps | Status |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| `base` | 22.7 | 0.0% | 18.3 | 0.0% | 138.8 | 0.0% | 427.6 | 30.0 | 0/12 | 1.9e-14 | baseline |
| `alpha_p / 1.3` | 24.5 | 8.2% | 19.3 | 5.8% | 143.9 | 3.7% | 562.6 | 29.5 | 0/12 | 2.1e-14 | PASS |
| `alpha_p * 1.3` | 21.2 | 6.5% | 18.0 | 1.6% | 141.4 | 1.9% | 458.8 | 29.7 | 0/12 | 1.7e-14 | PASS |
| `gamma / 1.3` | 22.7 | 0.0% | 18.3 | 0.0% | 138.8 | 0.0% | 427.6 | 30.0 | 0/12 | 1.9e-14 | **not exercised** (`Exud% = 41.8%`) |
| `gamma * 1.3` | 22.7 | 0.0% | 18.3 | 0.0% | 138.8 | 0.0% | 427.6 | 30.0 | 0/12 | 1.9e-14 | **not exercised** (`Exud% = 41.8%`) |
| `r_wake / 1.3` | 22.7 | 0.2% | 18.1 | 0.8% | 134.3 | 3.2% | 430.9 | 30.7 | 0/12 | 1.7e-14 | PASS |
| `r_wake * 1.3` | 22.5 | 0.7% | 18.6 | 1.6% | 140.6 | 1.4% | 574.5 | 30.0 | 0/12 | 2.0e-14 | PASS |

**Reading of Run 1:** Run 1 did not exercise the closed carbon loop. Because `41.8%` of gross carbon was exuded, every growth sink was saturated and $\gamma$ produced `0.0%` shift. Its numeric passes reflect a rule-limited grower with a carbon ledger attached, and its visuals were rejected by the host on overwritten stills (never committed or shown to the owner).

---

## 4. Iteration 1 (Committed Binary `ee4fb0d11`): 3-Seed Smoke and Stills

Raw log: `raw/iter1-smoke.txt` (`cargo run --release -- smoke`, seeds `1001, 1007, 1012`).

| Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Limbs (>=10 cm) | Slend | P/H | Exud% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 40 | 22.8 | 13.2 | 9.1 | 0.5 | 101 | 10.6 | 11.6 | 48.9 | 249.5 | 2.6 | 9.0 | 37.5 | 1.03 | 22.4% | 0.0% | 0.9%/2.3% | 7.9 | 5.4e-15 |
| 120 | 964.9 | 589.6 | 346.3 | 5.8 | 341 | 18.4 | 28.0 | 165.1 | 2,016.4 | 3.4 | 21.0 | 38.7 | 1.13 | 17.2% | 0.3% | 3.9%/8.3% | 14.9 | 3.3e-14 |
| 200 | 5,202.2 | 2,401.0 | 2,782.3 | 18.9 | 766 | 21.5 | 40.7 | 256.8 | 2,905.4 | 2.5 | 24.0 | 37.6 | 1.10 | 11.2% | 3.0% | 7.7%/14.1% | 17.8 | 5.1e-14 |
| 300 | 21,822.3 | 6,526.9 | 15,250.2 | 45.2 | 1,521 | 22.3 | **48.1 (KILL)** | **354.2 (KILL)** | 3,776.4 | 2.1 | 24.0 | 33.3 | 1.11 | 7.9% | 4.3% | 9.0%/16.7% | 17.2 | 7.3e-14 |

Independent spot check by Fable 5.2 on seed `1001` at age 300: `43.8 m` spread, `333.7 cm` DBH, `21.0 s`, `200,432` segments. Post-sag stress in Iteration 1 reaches `17.2 to 17.8 MPa` against the `12.7 MPa` working stress (`Sag dM p90` up to `16.7%`). Peak RSS was not measured for Iteration 1 because the `smoke` subcommand does not print `VmHWM`.

Comparison sheets (4 rows = ages 40, 120, 200, 300; 3 columns = seeds `1001, 1007, 1012`; PR #163 framing boxes from `LOAD-WOOD-RESULT.md` line 114):
- `sheet-oak-bare.jpg`
- `sheet-oak-leafed.jpg`

---

## 5. Measured Facts vs Unproven Hypotheses

### 5.1 What Stage 1 Measured

1. **Iteration 1 breaches two kill lines and fails visually at 120 to 300.** On the committed binary, 3-seed median age-300 spread reaches `48.1 m` (`> 38 m` kill), DBH reaches `354.2 cm` (`> 290 cm` kill), time reaches `21.8 s` (`> 5 s` pass), and post-sag stress reaches `17.2 to 17.8 MPa` (`12.7 MPa` working stress). On `sheet-oak-bare.jpg` and `sheet-oak-leafed.jpg`, age 40 is plausible, while ages 120 to 300 form a dense ball of straight radiating quills with lower limbs resting on the ground.
2. **The straight quills come partly from Iteration 1's own `fork_light` gate.** That gate halted branching above order 2 to 3 while existing terminal tips kept extending at `0.05 to 0.15 m/yr`. Because `BENCH-DESIGN.md` placed `2.5` laterals on every full flush at every order, "they stop forking and keep extending" describes this variant rather than the unmodified Stage 0 design.
3. **Run 1 measured flat-arena speed under surplus carbon.** At `5,752` segments, the flat growth-unit arena plus 0.5 m light lattice and safeguarded mechanics ran in `12.0 ms` at age 40 and `1.56 s` at age 300 (`14.4 MiB` RSS), with arena-recomputed carbon conservation `< 2e-14`. Because `41.8%` of carbon was exuded, Run 1 never put the closed carbon loop under scarcity.

### 5.2 Hypotheses (Not Proven by Stage 1)

1. **Whether literal Stage 0 also overshoots limb spread.** Fable 5.2's paper estimate from `BENCH-DESIGN.md`'s own formulas indicates a full-sun horizontal limb at `8 m` height stays profitable to roughly `50 m` of path length (hidden in the 0D sketch behind fixed `spread_ratio`), which puts Stage 0's own limb-reach ceiling 2x to 3x beyond a real oak limb. This remains unmeasured on a literal Stage 0 run.
2. **Which mechanism would fix mature oak form.** Botanical axis differentiation (determinate higher-order shoot lifespan), adding a mechanical-cost term into break-even, and raising path-cost weight $\alpha_p$ above `0.5` are competing hypotheses. Stage 1 only sampled two points differing in roughly ten settings at once, which does not show whether a middle regime exists.
3. **Diagnostic cost if revisited later.** A logged single-seed run of the literal `BENCH-DESIGN.md` equations (with exact `branch_readiness` units and zero undeclared switches) can test those hypotheses before designing any 0.3.0 grower. If the unrecorded bring-up timing (`414 s` at age 300) holds, a single seed takes roughly 7 minutes (and a 12-seed run roughly 80 minutes single-thread) while breaching the `30 s` time kill line and the `65 cm` age-40 DBH kill line immediately.

---

## 6. Frozen Bar Verdict Table

| Bar | Run 1 (12 seeds, uncommitted) | Iteration 1 (3 seeds, `ee4fb0d11`) | Verdict |
|---|---|---|---|
| Age 40 grow time (`< 50 ms`, kill `> 150 ms`) | 12.0 ms | 22.8 ms | PASS |
| Age 300 grow time (`< 5 s`, kill `> 30 s`; RSS `< 1 GiB`) | 1.56 s (`14.4 MiB`) | 21.8 s (RSS not measured) | MISS (Iter 1; RSS open) |
| Arena stock conservation (`< 1e-5` all seeds/years) | `1.9e-14` | `7.3e-14` | PASS |
| Height 40/120/200/300 | `9.9 / 18.8 / 22.1 / 22.7 m` | `10.6 / 18.4 / 21.5 / 22.3 m` | PASS |
| DBH 40/120/200/300 (kill 300 `> 290 cm`) | `34.2 / 86.3 / 111.5 / 138.8 cm` | `48.9 / 165.1 / 256.8 /` **`354.2 cm`** | **KILL (Iter 1)** |
| Spread 120/200/300 (kill 300 `> 38 m`) | `17.7 / 18.3 / 18.3 m` (`1.035x`) | `28.0 / 40.7 /` **`48.1 m`** (`1.72x`) | **KILL (Iter 1)** |
| Slenderness (`20 to 60`, `>= 3` limbs) | `30.0` (`12` limbs) | `33.3` (`24` limbs) | PASS |
| 1.3x Perturbation (`< 40%`, 0 collapsed) | `alpha_p`, `r_wake` PASS (max `8.2%`); **`gamma` not exercised** (`41.8%` exud) | Not run (stopped on kill) | INCOMPLETE |
| Visual form on bare + leafed stills | No stills committed (rejected by host, not owner) | Age 40 plausible; 120 to 300 quill ball with grounded limbs (host + Fable 5.2 reading) | **PENDING OWNER EYE** (numeric KILL stands regardless) |
| **Overall Stage 1 Disposition** | Deviated from Stage 0 | **KILL** | **KILL (protocol outcome -> Choice 1 fallback)** |
