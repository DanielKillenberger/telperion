# Fable 5.2 review, round 2: fn-375 Bench v2 design

## Verdict: `NEEDS_WORK`

All six R1 findings are closed as raised. One new blocker came in with the fix to finding 6: the heading rule now bends the trunk as it ages, and the paper check's height assertion does not see it.

## Paper check

- **Run:** `paper_check_v2.py` exits 0 with no assertion failures. Every number in §6 matches its output.
- **Sources:** not verified. Web fetch and Firecrawl are both ungranted in this session, so 0.46 µmol, 0.218 kg C/kg N/day and C:N 42 / 58 remain unread by me. The arithmetic from those inputs reproduces 1.00 (0.99 unrounded), 0.95, 0.69 and 0.35.

## Blocking findings 1 to 6

| # | Finding | Status | Check |
|---|---|---|---|
| 1 | Relay ages every trunk lineage | `RESOLVED` | The dominant fork keeps `pa_step_yr`, the sister takes the relay step, and the 12-seed check includes the relay. Its 21 m assertion is reopened by finding 7. |
| 2 | Two foliage laws and a dead zone | `RESOLVED` | One keyed law, `n_init` from `N_cap(0)`, pipe floor for leafless segments, test 6 reworded. My pipe-sized run gives 2 to 6% leafless spruce segments, down from 39%. |
| 3 | Paper-check defects | `RESOLVED` | Four-decimal key and the `max(0.05, v)` floor are fixed. The subdivision check now builds the chain, but nothing in the weight reads it, so the result is still 0 by construction; unit test 3 carries the claim. |
| 4 | Hidden constants and silent trait changes | `RESOLVED` | Every R1 constant is declared and every changed Stage 0 value has a §2 row. `1e-9` (three places) and the `2.0` doubling are still inline, against §3's "zero inline magic numbers". |
| 5 | Bars do not test v2's levers | `RESOLVED` | Seven levers are in the 1.3x set, and the `gamma` bar has numbers (scarcity share at least 10%, response above `max(1%, 2 x null_noise)`). The thresholds are marked host-proposed, pending the owner. |
| 6 | Four rules not codable | `RESOLVED` | Angle blend, epicormic length and cost, per-flush ageing and half-up rounding are all stated. |

## New blocking finding

7. **The leader loses its orthotropy as it ages, and the height check counts axis length as height.**
   - `w_ortho` reads `pa / pa_step`, and the trunk's own `pa` drifts past `pa_step`: oak at about age 82, spruce at about 143. Stage 0 steered `order == 0` to vertical always.
   - I integrated the §5.2 heading rule for the leader, in full sun with unlimited carbon:

   | Case | Doc | As written |
   |---|--:|--:|
   | Oak 300, rule only | 26.9 m | 23.7 m, heading 33° above horizontal, 9.5 m off the base |
   | Oak 300, 12 seeds with relay tilt and wander | 27.0 m (26.96 to 27.02) | median 22.5 m (17.5 to 25.2), 3 of 12 seeds under 21 m |
   | Oak 300, same seeds, leader held vertical | none | median 26.0 m (25.1 to 26.3) |
   | Spruce 80, rule only | 27.0 m | 26.2 m, heading 55°, 4.4 m off the base |
   | Spruce 40, rule only | 15.8 m | 15.8 m, heading 82° |

   - These are upper bounds. The 0D carbon limit takes a further 9% (24.6 against 26.9 m), which puts the oak median near 20.5 m against a 21.0 m pass floor and an 18 m kill line.
   - The spruce bar is at age 40 and still passes, but the trunk is already leaning 8° and reaches 35° by 80.
   - The wander draw is my assumption (Gaussian, random perpendicular); neither design defines `eta`. The 23.7 m and both spruce rows do not depend on it.
   - Fix: the paper check must integrate the heading rule on the leader and assert height on `z`, with the relay tilt persisting in the heading. How the trunk keeps its orthotropy is the host's choice.

## Fix in the same pass

Each is a line or two. The first two change numbers if a coder guesses.

- **Stage 0 carry-over.** §5 declares only `SolveSections` and `FinalizeReserveAndExude` identical. State that the rest of fn-373 §4 stands unless replaced, and name what is deleted: the commit-time `sympodial_abort` test, `rho_lat^order`, `N_cap = max(1, ceil(l / l_f))`, and epicormic `order = 1`.
- **`c_est` for apexes and bearers.** Only `c_epi_est` is redefined. Stage 0 prices an apex at a full `L_shoot_max` flush, and `w_k` and `f_k` both read it.
- **Solver.** Say which value is returned when the probes run out, whether `Cost(1.0)` and `Cost(s_sat)` count toward the 12, and which refinement is used.
- **`h_xy` fallback.** Give the threshold for "vertical".
- **`eta`.** Define its distribution.
- **Struct size.** `Segment` is 128 bytes, not 120.

## Non-blocking observations

- **Oak leaf capacity is overstated.** The census uses fixed attenuation factors (0.65, 0.10, 0.80) with no diameters, though its docstring says pipe-sized. My pipe-sized run, on three seeds:

  | Age | Doc | Pipe-sized run |
  |---|--:|--:|
  | 40 | 782 m² | 408 to 644 m² |
  | 120 | 2,399 m² | 872 to 1,086 m² |
  | 200 | 2,416 m² | 682 to 846 m², still falling |

  The 0D holds 1,205 m² from 200 to 300, which the crown cannot carry without epicormic renewal. §2's "allows realistic 1,200 m²" is unsupported.
- **Spruce leaf holds.** 170 to 186 m² at 40 against the 100 to 320 bar, and pipe DBH 29 to 31 cm against 20 to 38.
- **Oak girth at 40 still runs hot.** The doc's own 0D gives 54.0 cm against a 50 cm pass bar, and §6 does not say so. My unshaded pipe run gives 64 to 67 cm against the 65 cm kill line.
- **Old-oak renewal is still unmodelled on paper.** Live apexes reach zero by about age 160. `pa_epi` ignores the host's `pa`, and `dormant_buds >= 1.0` is still a hard threshold.
- **Label.** The script prints "beta_hyd & alpha_p perturbation" but sweeps only `beta_hyd`.

No files were modified.
