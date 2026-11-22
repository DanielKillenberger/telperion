# Fable 5.2 review: `fn-376-closed-loop-bench-v2-implementation`

The model code is sound and every table reproduces, but this is not ready to ship. The scorecard judges the run against bars that are not the frozen ones, the delta log misses changes, and two of the six R2 tests do not test what R2 claims.

**What I ran:**
- `cargo test --release` in `bench/` passes 6 of 6 in 3.45 s.
- I re-ran `oak`, `spruce` and `perturb` from the committed binary; `bench/` is identical between `72ec5b27d` and `HEAD`. Every non-timing column matches the raw logs, and peak RSS differs by 0.1 to 1.2 MiB.
- A script compared all 318 table cells in `BENCH-V2-RESULTS.md` §4 and §5 with the raw logs: 0 mismatches.
- `flowctl validate` returns valid.
- I viewed all three sheets.

**What I could not run:** the reviewer sandbox is read-only, so I ran no mutation tests. The test findings below come from reading the code.

## Checklist

| Axis | Result | Basis |
|---|---|---|
| 1. Boundary and cleanliness | PASS | Zero edits outside `bench/` and `.flow/`. All 16 files are under 400 lines (`adapter.rs` is 399). No species enum, name match or branch in shared code. Flat `Vec<Segment>` plus `Vec<Cohort>`; 128 bytes by field arithmetic, though no test asserts it. |
| 2. Mathematical and physics correctness | PASS | No defect found in Pass 2 to 5 or the adapter's area rule. Maximum conservation error is 4.1e-14. |
| 3. Zero-deviation and delta honesty | FAIL | Findings 2 and 6. |
| 4. R2 test strength | FAIL | Finding 3. |
| 5. Numbers and honesty | FAIL | Tables match digit for digit; the scorecard bars and several prose claims do not hold (findings 1, 4, 5, 6). |
| 6. Prose contract | FAIL | Zero em dashes. Unsupported claims are in finding 6. |

## Blocking findings

**1. The scorecard's bars are not the frozen bars** (`BENCH-V2-RESULTS.md:74-95`).

`BENCH-V2-DESIGN.md:316` says the bars carry over from `fn-373/BENCH-DESIGN.md` §6 (lines 347-357). Of the 20 scorecard rows, 1 matches that table, 15 differ and 4 have no counterpart in it.

| Metric | Results doc bar / kill | Frozen bar / kill | Measured | Effect |
|---|---|---|---|---|
| Height at 200 | row absent | 21.0 to 36.0 m | 20.2 m | unreported miss |
| Height at 300 | 21 to 29 / below 17 | 21.0 to 36.0 / below 18 | 20.8 m | miss; kill line misquoted |
| Slenderness at 300 | 25 to 45 / above 80 | 20 to 60 / below 10 or above 90 | 51.1 | passes; reported as a miss |
| DBH at 300 | 100 to 210 | 117 to 240 | 149.7 cm | pass either way |
| Spread at 300 | 14 to 26 | 16 to 32 | 25.1 m | pass either way |
| Spruce H / DBH / leaf | 12 to 18 / 18 to 32 / 80 to 260 | 10 to 17 / 20 to 38 / 100 to 320 | 15.3 / 31.7 / 214.5 | pass either way |

- **The true result:** two height misses (ages 200 and 300), not "height and slenderness". The 120 and 200 rows for DBH and spread are missing, and all pass.
- **"Soft miss" does not exist in the frozen protocol.** `fn-373/BENCH-DESIGN.md:326-327` allows one iteration and turns a remaining pass miss into KILL; v2.2 is the second revision.
- **Fix:** rebuild the scorecard from the frozen table at all four ages and label the added bars (exudation, leftover, 256 MiB, age-40 spread) as host-proposed.
- **Owner decision needed:** does "continue pushing" suspend the kill rule? The doc must state the answer either way.

**2. Undocumented deltas.** `BENCH-V2-RESULTS.md:20` says "No silent deviations exist". These are missing from §2:

- **Camera frame:** `bench/src/adapter.rs:368` changes the age-40 frame from 14 m to 18 m high and drops the comment citing its source. PR #163 uses 14 m (`fn-351/LOAD-WOOD-RESULT.md:114`). The three oak-40 cells and all six spruce cells are therefore not on PR #163's frame, which R4 requires.
- **Null-noise salt:** `bench/src/traits.rs:366` mixes `fine_slot_salt` into `u_cap`, where the design has `hash(seg.key, TAG_CAP)`. It is already in `5c302ad26`, so v2.0 was not verbatim either. It means null noise only re-draws capacity rounding, and that sets the `gamma` threshold.
- **Epicormic gate:** `bench/src/sinks.rs:157` adds `peak_distal_leaf > 0.0`. The Stage 0 formula gives full wake probability there.
- **Solver stops:** `bench/src/solver.rs:131,148,158` add a bracket-width stop and an `s1` window beside the documented 0.5% stop.
- **Foliage scale:** `bench/src/adapter.rs:227-228` scales by 1.30 linear, clamped to 1.25 to 4.0. That draws at least 1.56 times the modelled leaf area, so "area-preserving scale" (`BENCH-V2-RESULTS.md:34`) is wrong. Lines 244 (`.max(1)` instance per cohort) and 251-252 (new `rad_reach`) are unlisted.
- **Fix:** list each one with old and new value, or restore the 14 m frame and re-render.

**3. Two R2 tests do not test their claim** (`bench/src/tests.rs`).

- **Test 4, lines 254-311:**
  - The "sheds 2 years after shading" half that R2 names is absent.
  - The survival half selects `order >= 1 && !terminal_alive()`, which matches every segment whose apex merely extended (`solver.rs:204-206`).
  - It does not exclude subtrees with a living apex, which `pass2.rs:207` protects regardless of leaf area.
  - It only needs one survivor.
  - Fix: select segments with no living apex in the subtree and off the geometric main stem, assert all of them survive 5 years, then shade them and assert death 2 years later.
- **Test 6, lines 377-384:** it asserts `break_even_c(3x) > break_even_c(x)` on a function linear in `path_sap`, which is a tautology. Fix: build a limb with `S > S_need`, run `run_pass2a_summer`, and compare `c_be_mid` with a pipe-only limb.

**4. The `gamma` pass holds by letter only** (`BENCH-V2-RESULTS.md:13,126`).

- **Scarce years are all juvenile.** The table's own numbers give a constant 46 scarce years: 38.3% of 120, 23.0% of 200, 15.3% of 300. No scarce year occurs after age 120. In the seed 1001 trace no decade sample after year 50 is scarce. `gamma` has no say in the old tree.
- **The spread response has the same sign both ways:** +2.19% for `/1.3` and +1.77% for `*1.3`. Leaf falls both ways.
- **Other levers move spread as much:** `alpha_p` by 1.82% and 1.46%, `r_wake` by 1.18% and 2.51%.
- **The statistics differ.** The null is a per-seed absolute median; the lever shift is a shift of medians.
- **Fix:** report scarce-year counts per age band and per-seed signed shifts, and state that active exercise is not shown for the mature tree.

**5. Calibration is reported as validation.**

- **The frozen contract** names DBH, spread, leaf area and slenderness as uncalibrated tests (`fn-373/BENCH-DESIGN.md:342`).
- **The delta log's own reasons show tuning to them:** "Keeps mature height near `21 m` and spread plateau at `25.1 m`" (`BENCH-V2-RESULTS.md:40`).
- **`p_max` was cut unevenly:** to 0.58 times for oak and 0.76 times for spruce, under one stated "diurnal" reason with no source. That cut is what produces the scarcity and exudation passes.
- **The verbatim design failed.** v2.0 breached kill lines: DBH 370.5 cm against 290 at 300, and 65.2 cm against 65 at 40 on seed 1001.
- **Fix:** say all of this in §1.

**6. Wrong or unsupported prose numbers** (`BENCH-V2-RESULTS.md`).

- **Line 20, "Every run was committed before measuring":** `raw/v22-*.jpg` (21:14) and `raw/v23-*.jpg` (21:18) were rendered with no commit between 20:56:12 and 21:23:00.
- **Line 22:** spruce "26.3 ms" is 25.2 ms in `raw/v2.0-trace.txt`; oak "23.2 s" is 23,348.0 ms. "Cleared every bar" rests on one seed.
- **Line 23:** the v2.1 numbers (4.58 s, 37,368 segments, 203.7 cm, 45.5%) have no raw log.
- **Line 29:** "146,040 -> 15,132" credits one change with the final count.
- **Line 33:** the "~2x" probe saving has no before-and-after log.
- **Line 133:** the stills run (359.9 MiB, instance counts) has no saved log.
- **Line 143:** "All three stem from the same trade-off" was never tested.
- **Oak leaf area has no scorecard row.** LAI is 1.3 at 40 and 0.8 at 300, against 2.5 to 7.7 in `fn-373/BENCH-SOURCES.md` §5. "Airier" understates a shortfall of two to three times.

## Non-blocking

- **Test 3** (`tests.rs:153-250`) switches off bearer and epicormic sinks, hand-feeds `path_sap`, and asserts a ratio in which `c_est` cancels. It passed unchanged on v2.0's per-segment `r_wake`, which the results doc itself calls subdivision-variant.
- **Test 1** checks `settle_fall` at two points, not monotonicity. The function is monotone by its closed form.
- **Test 2** opposes the distal moment by only about 1.5%.
- **Test 5:** the forced-deficit fixture was retuned three times; its assertions were never loosened. It does not assert which deficit sub-path ran. The insolvency year's `eps_flow` is hard-coded to 0.0 (`grow.rs:175`).
- **Perturbation edges:** `pa_step * 1.3` drops scarcity to 1.2% and lifts exudation to 25.9%. `pa_step / 1.3` runs 5,412 ms. DBH shifts of 34 to 35% sit near the 40% bar, which the design says needs owner confirmation.
- **Height noise:** the null run moves per-seed height by 4.25%, so a 0.2 m miss is inside the noise.
- **Tropism relaxation:** the `order == 0` rule cannot round off oak tops, because both relay forks become order 1 (`propose.rs:226-233`).
- **Bud threshold:** `dormant_buds >= 1.0` is still a per-segment gate.
- **Stale comments:** `traits.rs:145,194` and `sinks.rs:2` still say "verbatim" and "per §3.1".
- **Inline constants:** `0.15`, `0.005` and `1e-3` sit outside `ModelConstants`. `main.rs:1` allows dead code crate-wide.
- **Provenance:** the oak and spruce logs (21:24) predate `72ec5b27d` (21:25:33). The model code is the same.
- **Sheets:** oak at 40 shows a central pole with horizontal tiers. At 120 to 300 thin boughs sit on a 1.5 m trunk. "Read clearly as their botanical habits" is the owner's call.
- **Friction:** file writes were denied, so I could not save this review to the repo myself; the empty `FABLE-REVIEW.md` is left for the dispatcher to fill.

VERDICT: NEEDS_WORK
