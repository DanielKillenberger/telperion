# Audit of fn-378 (Bench v2.3), code `ba41da31a`, HEAD `1b3de2a27`

The code is correct and every number in the results doc matches the logs, but acceptance criterion C1 is not met as written and the results doc has two inaccuracies. Verdict is NEEDS_WORK, with three small fixes.

## What holds

- **Scope and structure:** the diff `c29bf1c00..ba41da31a` touches 10 files, all under `bench/src/`. The largest files are 389 lines, there is no species enum or branch in the growth code, and `size_of::<Segment>() == 128` is asserted at `tests.rs:193`.
- **Reproduction:** `bench/` at HEAD is identical to `ba41da31a`. I re-ran it inside `telperion-heavy 8 --threads 4`: 6/6 tests pass, and the oak and spruce tables reproduce digit for digit on every non-timing column. Timings land within noise (oak 300 at 3,171 ms, spruce 40 at 37.4 ms). `cargo check --release --all-targets --all-features` gives 0 warnings.
- **Tables against logs:** every cell in §2.2, §2.3, §2.4 and §2.5 matches the raw logs, including the still counts and RSS figures. The perturb `base` row equals the oak 300 row. All logs post-date the commit (01:53:45).
- **Unit-test log timing:** `unit-tests.txt` is stamped 4 s after the commit with a 4.11 s run, so that binary was built from the pre-commit tree. My re-run at HEAD closes this.
- **`light.rs`:** the interior loop indexes stay in bounds for all nine rays, including the rays with tiny negative offsets. The weight layout matches `bilinear()`, and the zenith and zero-depth shortcuts are exact. I compared the old sweep against the new one on 63 random canopies (661k samples): maximum absolute difference 2.7e-7, which is f32 rounding only.
- **`mechanics.rs`:** both fast-path returns are guarded by `req_at(hi) <= 1.0002 * hi` on the value actually returned (lines 99 and 106). That bounds stress at 1.0003 × `sigma_work`, inside the 1.001 limit. The wind lever-arm transfer to the parent (lines 308–310) is a correct parallel-axis shift.
- **`solver.rs`:** the secant step only chooses where to probe, clamped to 8–92% of the bracket and alternating with bisection. Only evaluated proposals with cost ≤ `c_avail` are ever committed, and the scratch buffers are zeroed on every call. Conservation error stays at 3.6e-14.
- **`twigs.rs`:** it reads only `insertion_rad`, `twig_droop`, `phyllotaxis_rad` and `fine_shoot_len_m`. Everything is derived from `key_mix(s.key, …)`, so it is deterministic. `MAX_INSTANCES` rescales leaf density rather than truncating, so no part of the tree goes bare.
- **Sheets:** all three exist (353 KB, 448 KB, 178 KB) and I viewed each.

## Blocking

1. **C1's light-equivalence test does not exist** (`bench/src/tests.rs:377-387`). What landed is a single zenith-column check (`l_under < 0.85`) that would pass with transposed weights or wrong `i_lo`/`i_hi` seams. The reference sweep was deleted in the same diff, so nothing pins the rewrite. The fix is to keep the plain `bilinear()` sweep as a test-only reference and assert the maximum node difference is at most 1e-5 on an off-origin canopy, a thin slab and a one-cell lattice.
   - The wind test (`tests.rs:105-111`) has the same weakness: it feeds a scalar moment to `solve_mechanical_section` and never exercises the lever-arm accumulation at `mechanics.rs:270-276`. One two-segment case with a hand-computed moment would cover it.

2. **The results doc omits four retuned shared constants** (`BENCH-V23-RESULTS.md:12` and `:95`, under "Honest Limitations and Calibrated Inputs"):
   - `beta_hyd` 1.05 → 1.10 (`traits.rs:61`)
   - `relay_pa_frac` 0.42 → 0.36 (`traits.rs:66`)
   - `relay_dom_angle_frac` 0.42 → 0.34 (`traits.rs:72`)
   - `relay_sis_angle_frac` 0.78 → 0.74 (`traits.rs:73`)

   Two of these are perturbation levers, and `beta_hyd` is the most sensitive one in §2.5 (−18% / +14% height). Spruce `phototropism` 0.08 → 0.10 (`traits.rs:236`) is also unlisted.

3. **The §3 visual claim for young oak is contradicted by the sheet** (`BENCH-V23-RESULTS.md:89`). The doc says age-40 oaks show "irregular decurrent crowns rather than a conifer pole". On `sheet-oak-bare.jpg` row 1, all three seeds carry one straight dominant leader with tiered laterals, and seed 1007 is a pole of about 14 m. The lowest limbs start near the height of the 1.75 m figure, not above a clear 2–3 m bole.
   - "Full billowing" at ages 120–300 (line 90) is also overstated: the leafed sheet shows leaf-coated radial spokes with the scaffold visible through the crown.
   - The fix is to rewrite §3 to say what the sheets show. Whether the spec's "decurrent young oak silhouette" goal is met is a call for the host and owner; on these stills I would say it is not.

## Non-blocking

- **Thin margins:** several bars pass by the letter only.
  - Mech% at oak 300 is 0.2% against a bar of > 0, and prints 0.0% under three perturbations.
  - Mature scarcity is a 3.5-year median in 121..200 and 0.0 in 201..300.
  - The `pa_step / 1.3` case runs 5,570 ms; the 5 s bar applies to the base case only.
  - Oak age 40 slowed from 15.7 ms to 25.4 ms.
- **Twig realization is not count-faithful:** `twigs.rs:85` draws at most 9 twigs per bearer whatever the carried count, and twig length is an invented 4.2–7.8 × `fine_shoot_len_m` (line 108). This is acceptable for a stills adapter, but the next child's Carried-versus-ExplicitFine comparison should not treat it as a reference.
- **Stale header comment:** `solver.rs:1-2` still says `solver_max_probes = 12` and "pure bisection"; it is now 8 with a secant step.
- **Doc wording at `BENCH-V23-RESULTS.md:83`:** it says shifts stay "below 23%", but the paired-absolute DBH shift is 23.02%.
- **Line width:** `twigs.rs:154-166` has lines up to about 180 columns.
- **Forced-deficit test input:** `tests.rs:298` was steepened (0.010 → 0.005) so the deficit branch still triggers. The assertion is unchanged, so this is fine.

I changed nothing in the repository; the empty untracked `FABLE-REVIEW.md` was already there. The comparison harness is in `/tmp/lighteq-fn378/`.

VERDICT: NEEDS_WORK
