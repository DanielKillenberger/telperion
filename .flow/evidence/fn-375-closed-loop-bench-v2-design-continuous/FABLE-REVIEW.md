# Fable 5.2 review: fn-375 Bench v2 design

## Verdict: `NEEDS_WORK`

The paper check runs clean and every number in §6 of the design matches its output. But it does not test the design as written: it leaves the sympodial relay out of the height and carbon checks, and its segment-count model freezes ageing. With both corrected, the oak stops at about 19 m by age 120, never reaches carbon scarcity, and `gamma` would be unexercised again. Six items block code.

## Paper check

- **Run:** `paper_check_v2.py` exits with zero assertion failures. §6.1 (all eight rows and the four conservation figures), §6.2 (both species), §6.3 (all three species) and the bark table match to the digit.
- **Sources:** the arithmetic reproduces 1.40 and 0.95 from the stated inputs. I could not read `PMC6980561` or `PMC7888599`: web access is not granted in this session and no excerpt is stored in `raw/`. The inputs 0.46 µmol, 0.218 kg C/kg N/day and C:N 42 are unverified here.
- **Scarcity claim:** the script's own oak exudation is zero only from 80 to 160, then returns at 16 to 23 kg C/yr from 170 to 300. §6.1 reports "by age 80 to 120" and omits the return.

My own scratch runs, using the script's functions with nothing written to the repo:

| Quantity | Doc | Design as written | Frozen bar |
|---|--:|--:|---|
| Oak best-lineage height, 200 to 300 | 26.9 m (order 0), 25.1 m (0D) | median 19.1 to 19.5 m, range 16.9 to 21.3 | pass ≥ 21.0, kill < 18 |
| Oak 0D exudation, 80 to 300 | 0.0 at 80 and 120 | 58 to 85 kg C/yr, never 0 | `gamma` must bind |
| Oak live apexes at 120 | 77 | 0 to 2 | none |
| Oak segments at 300 | 34,991 | 17,731 | none |
| Spruce segments at 40 / 80 | 5,150 / 21,197 | 3,006 / 7,239 | none |
| Spruce leaf at 40 | 206 m² (0D) | 85 m² unshaded | 100 to 320 m² |

- **Height:** 12 seeds, full sun, unlimited carbon, relay exactly as in §5.2.
- **Exudation:** the 0D run with the relay's expected `pa` step added to the leader.
- **Apexes and segments:** the script's count model with a four-decimal `pa` key.
- **Spruce leaf:** a rule-only tree grown by §5 with pipe sizing, no light, carbon or shedding. Treat it as an estimate that the paper check should reproduce.

## Blocking findings

1. **The relay ages every trunk lineage, and the paper check leaves it out.**
   - Each relay adds `0.25 * pa_step_branch = 0.07` to both forks, against 0.002 to 0.014 for a normal year. A relaying lineage reaches `pa = 1` at a median 110 years, not 164.
   - Fix: put the relay into the order-0 trajectory and the 0D leader, and assert the 12-seed median clears 21 m at 200 and 300.
   - Then change the rule. The simplest version lets one fork continue at `pa_step_yr(pa)` and gives the sister the relay step, which restores the 26.9 m bound. Keeping both forks symmetric needs `relay_pa_frac` re-derived against the same assertion. That choice is the host's.

2. **Foliage capacity has two laws and a dead zone.**
   - `n_init = max(1, round(20 l))` but `N_cap = round(20 l exp(-d/d_bark))`. Below 0.025 m, `N_cap` is 0 at any diameter, so the note "`>= 1` on thin outer twigs" is false.
   - Full flushes fall below 0.025 m from `pa` 0.84 for oak at `g = 0.45`, and from `pa` 0.55 to 0.67 for spruce. In the rule-only spruce, 40% of segments are that short and 39% are leafless.
   - A new 0.30 m oak segment is born with 6 sprays and drops to 4 next year. That reads as 33% distal loss and feeds the epicormic wake draw.
   - `room` is zero except after a deficit, because `n_init >= N_cap` and `T` only grows. Once apexes die there is no sink left.
   - Fix: one law for both, `x = spray_per_m * l * exp(-d/d_bark)`, `N = floor(x) + (u_key < frac(x))` with a fixed per-segment draw, and `n_init = N` at `d = 0`.
   - If a segment can then be born leafless, replace the `1e-6` guard in `s_eff` with the pipe floor when `peak_distal_leaf == 0`. Otherwise mechanical sapwood over zero leaf retires the apex.
   - Reword test 6: an integer cannot decline "without a step". Assert steps of at most 1.
   - Add a rule-only leaf census to the paper check, asserting unshaded leaf above each bar's floor.

3. **The paper check has three defects of its own.**
   - `round(pa, 2)` as the state key swallows annual steps under 0.005. Ageing is frozen for `pa` 0.00 to 0.24 (oak) and 0.00 to 0.49 (spruce). The counts stay upper bounds but run two to three times high.
   - `sink_share` discards `chain_nodes`, so the subdivision result is 0 by construction.
   - The 0D leader uses an undeclared `max(0.05, v)` floor.
   - Fix: key at four decimals, make the subdivision check build the chain or drop the claim, and remove or declare the floor.

4. **§3 does not hold "zero hidden constants".**
   - Undeclared in §5: `0.85` in `pa_epi`, `0.5` in `theta_target`, the exponent 2 in the tropism blend (used twice), the `0.05 / 0.95` clamp, and the `1e-6` guard.
   - Changed from `BENCH-SOURCES.md` with no row in §2:
     - `shoot_max_m` 0.30 → 0.34 and 0.40 → 0.44. These are the two calibrated height inputs, and the cell still cites the source that says 0.30 and 0.40.
     - `branch_readiness` 2.5 → 1.8 and 4.0 → 6.5.
     - Spruce `apical_control` 0.75 → 0.72.
     - `phototropism` 0.35 → 0.22 and 0.15 → 0.12.
     - Oak `wander_rad_per_m` 0.22 → 0.28.
     - `sympodial_abort` 0.12 → 0.08.
     - `abort_min_h` 1.5 → 2.0 and `seed_init_shoots` 5 → 3.
   - Fix: declare or delete each constant, and list each change in §2 with old value, new value and reason.

5. **The frozen bars do not test v2's levers.**
   - "Non-zero measurable response" has no number, and one binding year in 300 satisfies it.
   - The normalisation cancels `alpha_p` on vertical paths, so its 1.3x sweep moves 0D height by 1%.
   - Height, reach and segment count are now set by `pa_step_branch`, `pa_aging_rate`, `relay_pa_frac` and `beta_hyd`, and none of them is perturbed.
   - Fix: define the `gamma` bar as a logged share of years with `s_best < s_sat`, plus exudation share by age and a response above the null-salt noise. Add `beta_hyd` and the three `pa` constants to the 1.3x set. The thresholds are the owner's to set.

6. **Four rules cannot be coded verbatim.**
   - `u_trop`: vector blend or angle blend. A vector blend gives spruce laterals an equilibrium of about 39° above horizontal at `pa = 0.32`.
   - Epicormic flush length and `c_est` under v2.
   - Whether `pa` ages in a year whose flush is omitted. As written it does not, so `pa_aging_rate` is per flush, not per year.
   - The tie rule for `round`: Python and Rust differ at 0.5.

## Non-blocking observations

- **Oak girth runs hot.** The 0D gives 54.0 cm at 40 against a 50 cm pass bar. The unshaded pipe estimate is 60 cm against a 65 cm kill line.
- **The load-sapwood term is mostly dormant.** Stage 1 measured 0 to 4.3% mechanically bound segments, so `s_eff` sits at the pipe floor and reach is limited by `pa`. The 17.3 m "3x" ceiling is hypothetical. Also, `max(A_above_summer, peak_distal_leaf)` is just `peak_distal_leaf`.
- **Old-oak form rests on `r_wake` alone after about age 120.** The paper check has no epicormic model. `pa_epi` ignores the host's `pa`, and `dormant_buds >= 1.0` is a hard threshold.
- **Respiration provenance.**
  - Sapwood and fine roots are scaled to 10 °C with Q10 2.0; leaf `R_d` is not.
  - Oak's fine-root arithmetic, applied to spruce with the same C:N, gives 0.95. The doc uses 0.35 as an estimate without saying why.
- **Twig wood.** `v_f / a_f = l_f / R_LS` does not depend on `a_f`, so `l_f = 0.22` carries 2.75 times Stage 0's twig wood per m² of leaf. Rebuilt yearly, that is 16 to 23% of oak's leaf break-even cost. `path_sap_mid` also charges half the twig a second time, about 0.4%.
- **`f32`.** `S <= T` survives rounding, but stock error will sit near 1e-8, not 1e-14. Compute `dB_built` from the stored values. The struct is 104 bytes, not 88.
- **Solver.** `s_sat = max(1 / f_k)` grows without bound as a sink's `e` or `v` nears zero. Six probes over that bracket leave carbon unspent, which reads as exudation. Log the leftover share.
- **Speed.** Oak is about 8,300 segments at 40, against a 50 ms bar that Run 1 met at 12 ms with far fewer.
- **Spec.** The Verification paths and branch name drop `-continuous`, so both commands fail as written. `FABLE-REVIEW.md` is an empty file.

No files were modified.
