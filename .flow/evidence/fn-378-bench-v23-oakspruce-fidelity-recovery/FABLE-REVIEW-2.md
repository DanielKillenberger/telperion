# R2 audit of fn-378 (Bench v2.3), HEAD `2e3c7d145`

All three R1 blockers are fixed at HEAD `2e3c7d145`, but not at `10dcd6427`, the commit I was asked to audit: its new wind test fails. HEAD moved during the audit to `2e3c7d145`, a one-line test fix on top (`wind_pa` 30 → 400 in `tests_v23.rs:60`). The verdict below is for `2e3c7d145`.

## Blocking #1: reference tests — fixed

- **Tests at HEAD:** 8/8 pass in a scratch export of `2e3c7d145` under `telperion-heavy 8 --threads 4`. The committed `raw/unit-tests.txt` is stamped 02:18:19, the same second as the commit, so my re-run is what closes the timing question.
- **`10dcd6427` is red:** with `wind_pa = 30.0` the wind test panics at `tests_v23.rs:122` (`mech_bound_count == 2`), because the pipe requirement exceeds the wind section at that load.
- **Light test:** `build_naive_reference` and `raw_nodes` are `#[cfg(test)]`, and the reference uses the plain `bilinear()` sweep. The three cases reach the interior loop, the two-layer top boundary and the `i_lo >= i_hi` fallback. All six mutations I made to the fast sweep fail the test: swapped weights, both seam bounds, a wrong `above_rho` index, the zenith path and the top layer.
- **Wind test:** the hand formula is right (limb `30 · 20 · 1.5`, trunk `30 · hypot(30, 80)` scaled to the test load). Dropping the `off_z` transfer or the child's own moment fails it.
- **Physics unchanged since `ba41da31a`:** the diff under `bench/src/` is test-only code, one `mod` line, the `solver.rs` header and the `twigs.rs` rewrap, which is token-identical after whitespace normalisation. I re-ran `oak` and `spruce` at HEAD: every non-timing column, the spread ratio and the scarce-year bands match the committed logs digit for digit. I did not re-run `perturb` or the stills.

## Blocking #2: constants — fixed

- §1 item 4 and §4 list `beta_hyd`, `relay_pa_frac`, `relay_dom_angle_frac`, `relay_sis_angle_frac` and spruce `phototropism` with old and new values.
- I checked every changed line of `traits.rs` since `c29bf1c00` against the doc; none is missing.
- Line 83 now gives the correct range `[-22.27%, +19.96%]` and names the `23.02%` paired-absolute DBH shift.

## Blocking #3: visual report — fixed

I viewed all three sheets again.

- **Oak bare:** §3 now states the straight leader, the roughly 14 m pole on seed 1007, the limbs starting near figure height and the `abort_min_h = 3.4` trade-off. §4 repeats it for the owner.
- **Oak leafed:** "leaf-coated radial boughs with the interior woody scaffold visible" matches what the sheet shows.
- **Spruce:** the description is fair, and every count in §3 matches `raw/stills-v23.log`.
- **One adjective left:** "muscular primary limbs" at ages 120–300 (line 89) is generous. The sheet shows fairly slender radial limbs on a swollen butt.

## Non-blocking polish — done

- Every `bench/src/*.rs` file is under 400 lines; `light.rs` is the largest at 399.
- The `solver.rs` header now says 8 probes and secant plus bisection.
- `twigs.rs` now peaks at 110 columns, down from about 180.
- `cargo check --release --all-targets --all-features` gives 0 warnings at HEAD.
- §4 now records the 9-twig cap, Mech% falling to 0.0% under three perturbations, and 0.0 scarce years in 201..300.

## Still open, none blocking

- **Wind test covers only part of the transfer:** two of my four `mechanics.rs` mutants survive — dropping the `off_x` transfer (line 308) and dropping a segment's own `mid_dz` term. No y term is exercised either. The geometry is axis-aligned with the limb based on the trunk axis; a leaning trunk carrying leaf plus an oblique limb with a y component would close all of these.
- **Doc provenance:** §2 says all logs come from `ba41da31a`, but the 8-test log is from `2e3c7d145`. The doc names neither later commit.
- **Unmentioned timing:** `pa_step / 1.3` runs 5,570 ms; the doc still does not say so. The 5 s bar applies to the base case only.
- **Line widths elsewhere:** `light.rs` reaches 399 lines with nine lines over 100 columns, and `main.rs` has five lines over 150 columns, up to 291, which predate this child.

I changed nothing in the repository. My scratch export, mutation script and fresh logs are in `/tmp/fn378-r2/`.

VERDICT: SHIP
