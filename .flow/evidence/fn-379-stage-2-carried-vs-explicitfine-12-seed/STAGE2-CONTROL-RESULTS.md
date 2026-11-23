# Stage 2 Carried vs ExplicitFine 12-Seed Control Results (fn-379)

Stage 2 (`b487f3f0a`, branch `fn-376-closed-loop-bench-v2-implementation`, `.worktrees/bench/bench/`) compares Telperion's counted fine-shoot economy (`Carried`) against a spatial explicit fine-shoot control (`ExplicitFine`) across 12 oak seeds (`1001..=1012`) at ages 40 and 120. Under the ratified leaf-centroid midpoint control (`0.5 * fine_shoot_len_m`) on the cell-centered light lattice (`+0.5` cells in `x, y`), every G4 equivalence bar passes at both ages, and every G2/G3 oak, spruce, and 14-case perturbation bar continues to pass post-commit. Under the distal-tip sensitivity control (`1.0 * fine_shoot_len_m`), three bars miss narrowly by `0.08` to `1.19` percentage points (`Age 40` leaf `+5.08%` median / `6.19%` paired abs; `Age 120` spread `+5.76%` median).

## 1. Control Design, Lattice Phase, and Stage 3 Transfer Requirement

`bench/src/explicit.rs` (`353` lines) adds two explicit fine-shoot modes (`FineMode::ExplicitFine` at `0.5 * fine_shoot_len_m` and `FineMode::ExplicitFineTip` at `1.0 * fine_shoot_len_m`) sharing the exact same `Traits`, `ModelConstants`, `LightField`, `mechanics::solve_sections`, `sag_tree`, and Pass 3/4 solver, differing only in how fine shoots interact with the `0.5 m` light lattice:

1. **Pass 1 light deposit (`collect_light_deposits`).** Each living cohort shoot slot `(s.key, birth_year, slot, fine_slot_salt)` deposits `leaf_area / shoot_count` at `fine_shoot_sample_point` (`attach + shoot_frac * fine_shoot_len_m * dir`, tilted by `traits.insertion_rad` around random phyllotactic azimuth `phi`).
2. **Pass 2a summer assimilation (`explicit_seg_gross`).** Each shoot samples `LightField` at its own 3D sample point and hydraulic path length and sums `per_shoot * gross_per_m2` across all slots on the bearer.
3. **Pass 2b per-shoot break-even turnover (`explicit_seg_rep_want`).** Each shedding shoot slot evaluates its own `p_slot > c_be_mid` at its 3D sample point rather than applying a bearer-wide binary threshold.

### Lattice-Phase Finding and Stage 3 Requirement

`bench/src/light.rs` cell-centers `(x, y)` by `+0.5` cells (`sx = p[0] / CELL + 0.5`, `sy = p[1] / CELL + 0.5`) across `build`, `sample`, and `build_naive_reference`. That is an intentional departure from `crates/telperion-space/src/light.rs` (lines 6-8), which anchors the lattice at the world origin (`shift = 0.0`). On the origin-anchored lattice, a stem rooted at `(0.0, 0.0, z)` falls directly on a grid vertex (`fx = 0, fy = 0`), placing `100%` of trilinear leaf weight onto one grid column instead of splitting `25%` across four corners. As measured independently in `FABLE-REVIEW.md` (R1 scratch audit on `b547c3e11`), the G4 equivalence result depends on avoiding that vertex-aligned phase:

- On the origin-anchored production lattice (`shift = 0.0`), Age-40 leaf equivalence fails even at the midpoint (`+11.00%` median / `5.58%` paired abs; `+17.00%` / `11.03%` at the distal tip).
- At a quarter-cell shift (`0.25`) and at the committed half-cell shift (`0.5`), midpoint equivalence passes all Age-40 and Age-120 bars.

**Stage 3 transfer caveat:** This equivalence pass does **not** transfer automatically to `crates/telperion-space/src/light.rs` while production remains origin-anchored (`shift = 0.0`) with stems rooted at `(0, 0, z)`. Stage 3 integration must either cell-center the production light lattice in `(x, y)` or offset the stem root off grid vertices before porting the counted fine-shoot economy.

## 2. Post-Commit Stage 2 Control Results (`b487f3f0a`)

All five logs below were generated post-commit from `b487f3f0a` inside `telperion-heavy 8 --threads 4` and saved verbatim in `.flow/evidence/fn-379-stage-2-carried-vs-explicitfine-12-seed/raw/` (`unit-tests.txt`, `stage2-control.txt`, `oak-12seed-recheck.txt`, `spruce-12seed-recheck.txt`, `perturb-12seed-recheck.txt`).

### 2.1 Unit Tests (`raw/unit-tests.txt`)

`cargo test --release` passes `9/9` tests in `3.98 s` with `0` warnings on `cargo check --release --all-targets --all-features`. All 19 `bench/src/*.rs` files stay under 400 lines (largest `light.rs` at `394` lines). `explicit_fine_zero_offset_identity_and_conservation` verifies `< 1e-12` gross assimilation identity for a zero-length bearer with `fine_shoot_len_m = 0`, distinct 3D sample points for distinct shoot slots, and `< 1e-6` carbon conservation over a 40-year `ExplicitFine` oak run. In `tests.rs:298`, the synthetic forced-deficit test's `leaf_per_sapwood_hi` was steepened from `0.005` to `0.002` so the deficit branch continues to trigger on the cell-centered lattice; no assertion was loosened.

### 2.2 12-Seed Oak `Carried` vs `ExplicitFine` Runs (`raw/stage2-control.txt`)

| Mode | Age | Tot ms | Lgt ms | Arn ms | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Clps | MaxEps |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Carried (salt 0) | 40 | 29.1 | 6.8 | 21.7 | 2,154 | 12.33 | 9.83 | 45.26 | 219.1 | 2.93 | 0/12 | 5.7e-15 |
| Carried (salt 1) | 40 | 27.6 | 6.5 | 21.1 | 2,068 | 12.11 | 9.46 | 44.72 | 201.0 | 3.01 | 0/12 | 5.7e-15 |
| ExplicitFine (mid) | 40 | 58.3 | 14.2 | 42.5 | 2,175 | 12.52 | 9.74 | 45.97 | 224.8 | 2.97 | 0/12 | 6.7e-15 |
| ExplicitFine (tip) | 40 | 54.2 | 14.3 | 40.2 | 2,212 | 12.61 | 9.95 | 46.45 | 230.2 | 2.94 | 0/12 | 8.4e-15 |
| Carried (salt 0) | 120 | 779.0 | 155.9 | 563.4 | 18,453 | 20.21 | 21.55 | 126.75 | 930.6 | 2.37 | 0/12 | 1.9e-14 |
| Carried (salt 1) | 120 | 747.2 | 147.9 | 567.0 | 18,970 | 20.33 | 22.52 | 126.59 | 914.5 | 2.31 | 0/12 | 2.7e-14 |
| ExplicitFine (mid) | 120 | 1,208.8 | 274.4 | 920.2 | 18,244 | 20.35 | 22.43 | 128.94 | 965.9 | 2.27 | 0/12 | 3.7e-14 |
| ExplicitFine (tip) | 120 | 1,220.0 | 278.0 | 949.9 | 17,904 | 20.11 | 22.79 | 129.87 | 963.9 | 2.27 | 0/12 | 2.1e-14 |

Peak RSS across the full Stage 2 control run is `15.7 MiB`. `Carried` runs `2.00x` faster than `ExplicitFine (mid)` at age 40 (`29.1 ms` vs `58.3 ms`) and `1.55x` faster at age 120 (`779.0 ms` vs `1,208.8 ms`).

### 2.3 G4 Equivalence Scorecard: Ratified Midpoint (`0.5*L`) and Distal-Tip Sensitivity (`1.0*L`)

| Age | Metric | Null noise abs | Mid med shift | Mid paired abs | Tip med shift | Tip paired abs | Paired bar | Mid / Tip Status |
|--:|---|--:|--:|--:|--:|--:|--:|---|
| 40 | Height | 0.57% | +1.53% | 0.68% | +2.28% | 1.10% | <= 5.00% | PASS / PASS |
| 40 | DBH | 0.46% | +1.58% | 1.58% | +2.63% | 2.73% | <= 5.00% | PASS / PASS |
| 40 | Spread | 1.65% | -0.90% | 1.25% | +1.23% | 2.43% | <= 5.00% | PASS / PASS |
| 40 | Leaf area | 1.02% | +2.61% | 3.32% | +5.08% | 6.19% | <= 5.00% | PASS / FAIL (+0.08 / +1.19 pp) |
| 120 | Height | 1.15% | +0.72% | 1.79% | -0.47% | 1.72% | <= 5.00% | PASS / PASS |
| 120 | DBH | 0.73% | +1.73% | 1.64% | +2.46% | 2.94% | <= 5.00% | PASS / PASS |
| 120 | Spread | 0.98% | +4.06% | 2.13% | +5.76% | 2.51% | <= 5.00% | PASS / FAIL (+0.76 pp med) |
| 120 | Leaf area | 5.12% | +3.79% | 2.98% | +3.57% | 5.55% | <= 10.23% | PASS / PASS |

Under the ratified leaf-centroid midpoint control (`0.5 * fine_shoot_len_m`), all four paired-absolute diffs stay at or below `3.32%` at age 40 and `2.98%` at age 120 (`<= 5.00%` everywhere, so age-120 drift divergence does not trigger). Under the distal-tip sensitivity control (`1.0 * fine_shoot_len_m`), three bars miss narrowly by `0.08` to `1.19` percentage points.

## 3. Baseline Movement and Full Non-Regression Recheck (`b487f3f0a`)

Cell-centering `LightField` `(x, y)` shifted the age-40 `Carried` baseline materially relative to `fn-378` (`ba41da31a`) while leaving age-300 oak H, DBH, spread, and leaf area within `2%` (crown LAI shifted `-11.5%` from `2.3` to `2.035` unrounded, printed `2.0`):

| Baseline (`Carried`) | `fn-378` (`ba41da31a`) | `fn-379` (`b487f3f0a`) | Shift | Bar Status |
|---|---|---|---|---|
| Oak age 40 (H / DBH / Leaf / ms) | `11.9 m` / `42.3 cm` / `181.2 m^2` / `25.4 ms` | `12.3 m` / `45.3 cm` / `219.1 m^2` / `30.3 ms` | `+3.4%` / `+7.1%` / `+20.9%` / `+19%` | PASS |
| Spruce age 40 (H / DBH / Leaf / ms) | `12.4 m` / `31.3 cm` / `194.6 m^2` / `35.3 ms` | `13.8 m` / `34.5 cm` / `230.4 m^2` / `44.8 ms` | `+11.3%` / `+10.2%` / `+18.4%` / `+27%` | PASS |
| Oak age 300 (H / DBH / Sprd / Leaf / LAI) | `23.4 m` / `213.8 cm` / `24.1 m` / `1,001.6 m^2` / `2.3` | `23.2 m` / `215.0 cm` / `24.5 m` / `1,002.2 m^2` / `2.0` | `-0.9%` / `+0.6%` / `+1.7%` / `+0.1%` / `-11.5%` | PASS |

All post-commit G2 and G3 verification suites pass on `b487f3f0a`:

- **Oak 12-seed (`raw/oak-12seed-recheck.txt`):** Age 40 `30.3 ms`, `H 12.3 m`, `DBH 45.3 cm`, `LAI 2.9`; Age 120 `771.7 ms`, `H 20.2 m`, `Sprd 21.6 m`, `DBH 126.7 cm`, `LAI 2.4`; Age 200 `1,758.7 ms`, `H 22.0 m`, `Sprd 24.4 m`, `DBH 176.3 cm`, `LAI 2.2`; Age 300 `3,220.3 ms`, `H 23.2 m`, `Sprd 24.5 m` (`300/120 = 1.137 <= 1.45`), `DBH 215.0 cm`, `Leaf 1,002.2 m^2`, `LAI 2.0` (`2.035` unrounded), `Limbs 34.0`, `Slend 33.6`, `Exud 8.4%`, `Left 0.3%`, `Mech 0.2%`, scarce bands `1..40 = 34.5`, `41..120 = 75.5`, `121..200 = 2.0`, `201..300 = 0.0`, `0/12` collapses, peak RSS `25.6 MiB`, `MaxEps 3.6e-14`.
- **Spruce 12-seed (`raw/spruce-12seed-recheck.txt`):** Age 40 `44.8 ms` (`< 50 ms`), `H 13.8 m` (`10-17`), `Sprd 6.5 m` (`4-10`), `DBH 34.5 cm` (`20-38`), `Leaf 230.4 m^2` (`100-320`), `LAI 6.8`, `Mech 35.9%`, peak RSS `5.9 MiB`, `MaxEps 5.6e-15`.
- **7-Lever 1.3x Perturbation (`raw/perturb-12seed-recheck.txt`):** Null-salt noise at age 300 is `dH = 4.63%`, `dDBH = 1.29%`, `dSprd = 3.90%`, `dLeaf = 8.48%`. All 14 cases produce `0/12` collapses, peak RSS `43.6 MiB`, and max median H/DBH/spread shifts of `H = +16.55%` (`beta_hyd * 1.3`), `DBH = -20.42%` (`pa_step * 1.3`, `23.02%` paired abs), and `Sprd = +20.99%` (`beta_hyd * 1.3`), all well under `40%`. Leaf area shifts `-44.39%` under `pa_step * 1.3` and runtime reaches `5,439.9 ms` under `pa_step / 1.3` (the `5 s` bar applies to the base case).

## 4. Honest Limitations

- `ExplicitFine` validates spatial fine-shoot light deposition, summer gross assimilation, and per-shoot break-even turnover on the existing bearer topology, without elevating individual fine shoots into full structural `Segment` entries in `mechanics::solve_sections`.
- G4 equivalence holds on the ratified leaf-centroid midpoint control (`0.5 * fine_shoot_len_m`) and cell-centered lattice (`shift = 0.5`), misses narrowly (`0.08-1.19 pp`) under the distal-tip sensitivity control (`1.0 * fine_shoot_len_m`), and does **not** hold on the origin-anchored production lattice (`shift = 0.0`).
- Cell-centering reduced the age-40 spruce runtime margin (`35.3 -> 44.8 ms` against `< 50 ms`) and oak age-300 `LAI` margin (`2.3 -> 2.035` against `>= 2.0`).
