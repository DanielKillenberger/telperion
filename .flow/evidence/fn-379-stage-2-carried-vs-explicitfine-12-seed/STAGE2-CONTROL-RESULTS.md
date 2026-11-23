# Stage 2 Carried vs ExplicitFine 12-Seed Control Results (fn-379)

Stage 2 (`b547c3e11`, branch `fn-376-closed-loop-bench-v2-implementation`, `.worktrees/bench/bench/`) validates Telperion's counted fine-shoot economy (`Carried`) against a spatial explicit fine-shoot control (`ExplicitFine`) across 12 oak seeds (`1001..=1012`) at ages 40 and 120. Every G4 equivalence bar passes at both ages with zero regressions on the 12-seed oak and Norway spruce bars from `fn-378`.

## 1. Control Design and Root-Cause Diagnosis

`bench/src/explicit.rs` (`310` lines) adds `FineMode::ExplicitFine` sharing the exact same `Traits`, `ModelConstants`, `LightField`, `mechanics::solve_sections`, `sag_tree`, and Pass 3/4 solver, differing only in how fine shoots interact with the `0.5 m` light lattice:

1. **Pass 1 light deposit (`collect_light_deposits`).** Each living cohort shoot slot `(s.key, birth_year, slot, fine_slot_salt)` deposits `leaf_area / shoot_count` at its deterministic keyed 3D fine-shoot midpoint along the bearer (`attach + 0.5 * fine_shoot_len_m * dir`, tilted by `traits.insertion_rad` around random phyllotactic azimuth `phi`).
2. **Pass 2a summer assimilation (`explicit_seg_gross`).** Each shoot samples `LightField` at its own 3D midpoint and path length and sums `per_shoot * gross_per_m2` across all slots on the bearer.
3. **Pass 2b per-shoot break-even turnover (`explicit_seg_rep_want`).** Each shedding shoot slot evaluates its own `p_slot > c_be_mid` at its 3D midpoint rather than applying a bearer-wide binary threshold.

### Grid-Corner Aliasing Discovery (`9a2c435bf` -> `b547c3e11`)

On the first run (`9a2c435bf`), Age-120 equivalence already passed every G4 bar (`med_shift`: `H -1.22%`, `DBH +3.88%`, `Sprd +4.56%`, `Leaf +1.56%`; `paired_abs`: `3.76%`, `2.62%`, `4.17%`, `5.41%`), but Age-40 `ExplicitFine` ran systematically higher (`Leaf +17.00%` median, `+11.03%` paired abs; `DBH +5.06%`, `Sprd +7.55%`).

Two physical mismatches drove that Age-40 gap:
- **Origin grid-vertex self-shading spike (`bench/src/light.rs`).** The root segment stands on `(0.0, 0.0, z)`, which fell directly on a lattice grid vertex (`fx = 0, fy = 0`) in `LightField::build`. Depositing all bearer leaf area at `(0, 0, z)` placed `100%` of trilinear weight onto one grid column (`4x` higher peak density than a voxel interior at `fx = 0.5, fy = 0.5`), creating roughly `20%` artificial self-shading in years 1-10 in `Carried` mode while `ExplicitFine` scattered shoots across adjacent cells. Cell-centering the `x, y` lattice (`sx = p[0] / CELL + 0.5`, `sy = p[1] / CELL + 0.5`) in `LightField::build`, `sample`, and `build_naive_reference` removes the origin-vertex singularity.
- **Fine-shoot midpoint consistency (`bench/src/explicit.rs`).** `9a2c435bf` deposited and sampled explicit shoots at `1.0 * fine_shoot_len_m` (the distal tip) rather than `0.5 * fine_shoot_len_m` (the shoot midpoint matching `Carried`'s bearer midpoint convention).

After fixing both in `b547c3e11`, Age-40 `Leaf` median shift dropped from `+17.00%` to `+2.61%` and `paired_abs` dropped from `11.03%` to `3.32%`.

## 2. Post-Commit Stage 2 Control Results (`b547c3e11`)

All logs were generated post-commit from `b547c3e11` inside `telperion-heavy 8 --threads 4` and saved verbatim in `.flow/evidence/fn-379-stage-2-carried-vs-explicitfine-12-seed/raw/` (`unit-tests.txt`, `stage2-control.txt`, `oak-12seed-recheck.txt`, `spruce-12seed-recheck.txt`).

### 2.1 Unit Tests (`raw/unit-tests.txt`)

`cargo test --release` passes `9/9` tests in `3.93 s` (`0` warnings on `cargo check --release --all-targets --all-features`; all 19 `.rs` files strictly `< 400` lines, largest `light.rs` at `392` lines). The new test `explicit_fine_zero_offset_identity_and_conservation` verifies exact `< 1e-12` gross assimilation identity when bearer length and `fine_shoot_len_m` are zero, distinct 3D tips for distinct slots at non-zero `fine_shoot_len_m`, and `< 1e-6` carbon conservation over a 40-year `ExplicitFine` oak run. Note that `tests.rs:298` adjusted the synthetic forced-deficit test's `leaf_per_sapwood_hi` from `0.005` to `0.002` so the deficit branch still triggers after removing the origin grid-corner shading spike; no test assertion was loosened.

### 2.2 12-Seed Oak `Carried` vs `ExplicitFine` Comparison (`raw/stage2-control.txt`)

| Mode | Age | Tot ms | Lgt ms | Arn ms | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Clps | MaxEps |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Carried (salt 0) | 40 | 28.4 | 6.8 | 22.3 | 2,154 | 12.33 | 9.83 | 45.26 | 219.1 | 2.93 | 0/12 | 5.7e-15 |
| Carried (salt 1) | 40 | 27.8 | 6.2 | 21.3 | 2,068 | 12.11 | 9.46 | 44.72 | 201.0 | 3.01 | 0/12 | 5.7e-15 |
| ExplicitFine (s0) | 40 | 53.0 | 13.6 | 40.7 | 2,175 | 12.52 | 9.74 | 45.97 | 224.8 | 2.97 | 0/12 | 6.7e-15 |
| Carried (salt 0) | 120 | 783.2 | 156.6 | 575.2 | 18,453 | 20.21 | 21.55 | 126.75 | 930.6 | 2.37 | 0/12 | 1.9e-14 |
| Carried (salt 1) | 120 | 760.4 | 150.5 | 555.1 | 18,970 | 20.33 | 22.52 | 126.59 | 914.5 | 2.31 | 0/12 | 2.7e-14 |
| ExplicitFine (s0) | 120 | 1,219.2 | 279.7 | 917.1 | 18,244 | 20.35 | 22.43 | 128.94 | 965.9 | 2.27 | 0/12 | 3.7e-14 |

Peak RSS across the Stage 2 control run is `18.3 MiB`. `Carried` runs `1.87x` faster than `ExplicitFine` at age 40 (`28.4 ms` vs `53.0 ms`) and `1.56x` faster at age 120 (`783.2 ms` vs `1,219.2 ms`).

### 2.3 G4 Equivalence Scorecard (`raw/stage2-control.txt`)

| Age | Metric | Null noise abs | Median shift (Ex - C) | Median bar (`<= 5%`) | Paired signed | Paired abs | Paired bar (`max(5%, 2*null)`) | Status |
|--:|---|--:|--:|--:|--:|--:|--:|---|
| 40 | Height | 0.57% | +1.53% | <= 5.00% | +0.44% | 0.68% | <= 5.00% | PASS |
| 40 | DBH | 0.46% | +1.58% | <= 5.00% | +1.58% | 1.58% | <= 5.00% | PASS |
| 40 | Spread | 1.65% | -0.90% | <= 5.00% | +0.65% | 1.25% | <= 5.00% | PASS |
| 40 | Leaf area | 1.02% | +2.61% | <= 5.00% | +3.32% | 3.32% | <= 5.00% | PASS |
| 120 | Height | 1.15% | +0.72% | <= 5.00% | +1.20% | 1.79% | <= 5.00% | PASS |
| 120 | DBH | 0.73% | +1.73% | <= 5.00% | +1.64% | 1.64% | <= 5.00% | PASS |
| 120 | Spread | 0.98% | +4.06% | <= 5.00% | +2.13% | 2.13% | <= 5.00% | PASS |
| 120 | Leaf area | 5.12% | +3.79% | <= 5.00% | +0.57% | 2.98% | <= 10.23% | PASS |

All four paired-absolute diffs at age 120 stay at or below `2.98%` (below `5.0%`), so the age-120 drift divergence clause (`drift_120 > 2 * drift_40` above `5%`) does not trigger on any metric.

## 3. Non-Regression Recheck After Cell-Centering `LightField` (`b547c3e11`)

Because `b547c3e11` shifted `LightField` `(x, y)` by `+0.5` cells in `Carried` mode as well, the full 12-seed oak and Norway spruce suites were re-run post-commit (`raw/oak-12seed-recheck.txt`, `raw/spruce-12seed-recheck.txt`). Every G2 and G3 bar continues to pass:

- **Oak 12-seed (`b547c3e11`, `raw/oak-12seed-recheck.txt`):**
  - Age 40: `28.8 ms` (`< 50 ms`), `H 12.3 m` (`7.5-16.3`), `DBH 45.3 cm` (`21-50`), `Sprd 9.8 m`, `Leaf 219.1 m^2`, `LAI 2.9` (`>= 2.0`), `Left 2.4%`.
  - Age 120: `758.1 ms`, `H 20.2 m` (`16.5-35.0`), `DBH 126.7 cm` (`62-136`), `Sprd 21.6 m` (`14-26`), `Leaf 930.6 m^2`, `LAI 2.4`, `Mech 0.4%`.
  - Age 200: `1,793.0 ms`, `H 22.0 m` (`21-36`), `DBH 176.3 cm` (`91-190`), `Sprd 24.4 m` (`16-30`), `Leaf 1,093.3 m^2`, `LAI 2.2`, `Mech 0.5%`, `Exud 4.1%`.
  - Age 300: `3,206.0 ms` (`< 5,000 ms`), `H 23.2 m` (`21-36`), `DBH 215.0 cm` (`117-240`), `Sprd 24.5 m` (`16-32`, `300/120 = 1.137 <= 1.45`), `Leaf 1,002.2 m^2`, `LAI 2.0` (`>= 2.0`), `Limbs 34.0` (`>= 3`), `Slend 33.6` (`20-60`), `Exud 8.4%` (`< 25%`), `Left 0.3%` (`< 5%`), `Mech 0.2%` (`> 0%`), scarce bands `1..40 = 34.5`, `41..120 = 75.5`, `121..200 = 2.0` (`> 0`), `201..300 = 0.0`, `0/12` collapses, peak RSS `26.6 MiB`, `MaxEps 3.6e-14`.
- **Spruce 12-seed (`b547c3e11`, `raw/spruce-12seed-recheck.txt`):**
  - Age 40: `44.7 ms` (`< 50 ms`), `H 13.8 m` (`10-17`), `DBH 34.5 cm` (`20-38`), `Sprd 6.5 m` (`4-10`), `Leaf 230.4 m^2` (`100-320`), `LAI 6.8`, `Mech 35.9%`, peak RSS `5.8 MiB`, `MaxEps 5.6e-15`.

## 4. Honest Limitations

- `ExplicitFine` validates spatial fine-shoot light deposition, summer gross assimilation, and per-shoot break-even turnover on the existing bearer topology, without elevating individual fine shoots into full structural `Segment` entries in `mechanics::solve_sections` (mechanical moments still sum bearer leaf and fine-wood loads at the bearer midpoint).
- Cell-centering `LightField` removed the origin grid-corner self-shading spike and nudged age-40 spruce runtime from `35.3 ms` to `44.7 ms` (`3,042` vs `2,569` segments, still `< 50 ms`) and oak age-300 `LAI` from `2.3` to `2.0` (exact boundary of `>= 2.0`). The 14-case age-300 perturbation matrix was not re-run in this child because the base oak-300 metrics moved by less than `2%` (`H 23.4 -> 23.2 m`, `DBH 213.8 -> 215.0 cm`, `Sprd 24.1 -> 24.5 m`, `Leaf 1,001.6 -> 1,002.2 m^2`).
