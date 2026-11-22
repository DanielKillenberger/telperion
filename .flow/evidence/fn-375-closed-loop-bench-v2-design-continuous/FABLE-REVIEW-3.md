# Fable 5.2 review, round 3: fn-375 Bench v2 design

## Verdict: `SHIP`

Finding 7 is closed, all six same-pass fixes are in the design, and the three cleanup items are done. `paper_check_v2.py` exits 0 with no assertion failures, and every number in §6 matches its output. What remains is seven one-line nits, none blocking.

## Check table

| Item | Status | Check |
|---|---|---|
| **7. Trunk orthotropy** | `RESOLVED` | §5.2 steers `order == 0` to `+z` at full `tropism`, as fn-373 §4 does, and the dominant relay fork keeps its parent's `order`. `w_ortho` is gone from the design. |
| **7. Height asserted on `z`** | `RESOLVED` | The script integrates the 3D heading rule with wander and persistent relay tilt over 12 seeds and asserts on `z`. My own integrator, written from the §5.2 text, agrees (table below). |
| Stage 0 carry-over and deletions | `RESOLVED` | §5 states that the rest of fn-373 §4 stands and names the four deleted rules. I read fn-373 §4 Pass 3 and Pass 4 against it and found no Stage 0 rule left in conflict. |
| `c_est`, all three | `RESOLVED` | Apex, bearer and epicormic formulas are written out, and units are consistent. `c_shoot` carries over from fn-373. One symbol is undefined (nit 1). |
| Solver termination and probes | `RESOLVED` | Returns the best affordable `(s_best, state_best)`. `Cost(1.0)` and `Cost(s_sat)` count toward the 12, and refinement is bisection. Two small gaps remain (nit 2). |
| `h_xy` fallback threshold | `RESOLVED` | `hypot(h_x, h_y) > eps_vec`, then the XY projection of `side`, then `(1, 0)`. `eps_vec` is declared in §3.2. |
| `eta` distribution | `RESOLVED` | Uniform on the unit disk perpendicular to the heading, from a keyed angle and `sqrt` radius. The script draws it the same way. |
| `Segment` size | `RESOLVED` | The fields sum to 127 bytes, which pads to 128 under Rust's default layout (nit 4). |
| Census wording | `RESOLVED` | The docstring, the printed label and §6.3 all say fixed-attenuation proxy, not pipe-sized. §2 no longer claims a realistic 1,200 m². |
| Oak age-40 girth note | `RESOLVED` | §6.2 states 54.0 cm against the 50 cm pass bar and cites the 64 to 67 cm pipe run. The bars match fn-373 §6. |
| `alpha_p` and `beta_hyd` labels | `RESOLVED` | Two separately labelled sweeps, and §6.3 reports both with matching numbers. |

## Finding 7, independent numbers

| Case | Design doc | My integrator |
|---|--:|--:|
| Oak 300, rule only | none | 27.06 m, vertical |
| Oak 300, old rule in the same integrator | none | 23.55 m at 30°, the R2 defect |
| Oak 300, 12 seeds | 26.27 m (25.95 to 26.75) | 26.18 m (25.27 to 26.69) |
| Oak 300, 500 seeds | none | median 26.38 m, 5th percentile 25.63 m, worst 24.81 m |
| Spruce 80, 12 seeds | 27.31 m, 88.4° | 27.31 m, 88.4° |
| Spruce 80, 500 seeds | none | 27.29 to 27.32 m, median 88.5°, worst 85.1° |

- **Margin:** the worst of 500 oak seeds, cut by the 0D carbon limit's 9%, is about 22.7 m against the 21.0 m pass floor.
- **"Zero seeds below 25.95 m":** true for seeds 1001 to 1012 on the script's draw order only.
- **Oak lean that remains:** the leader's final heading is a median 9° off vertical and 2.7 m off the base; the worst of 500 seeds is 32° and 8.4 m. It comes from relay elbows and wander that stop correcting as flushes shorten, not from ageing. That is the designed sympodial form and a question for the owner's stills.

## Nits

1. **`l_lat_full`** is used in `c_apex_est` and never defined. The only reading is `lat_flush_ratio * shoot_max_m * v_lat * g_tip`.
2. **Solver:**
   - Say the doubling loop reuses probe 2 when `s_hi == s_sat`.
   - Say `s_1` replaces the bracket end it lands on.
   - Without these, two coders differ by one bisection step.
3. **Relay tilt:** say it applies to the updated heading `h'`, as the script does.
4. **Struct size:** 128 bytes holds for the default layout only; `#[repr(C)]` in the declared order gives 136.
5. **Paper-check assertions:**
   - The spruce `>= 88.0°` median passes on the committed seeds but fails on 67 of 200 other 12-seed sets. Asserting `z` against axis length would be sturdier.
   - The oak assertion reads the median only, so a low seed would pass unseen.
6. **Subdivision claims:**
   - The script's docstring item 4 lists a subdivision check the script no longer contains.
   - §6.3 says "Verified" for a test that exists for Stage 1's weights (`bench/src/tests.rs:172`) and has not run on v2's `v(pa)` weights.
7. **Seed shoot:** the 3D check starts one shoot above the ground, which adds 0.16 m to the oak median at age 300 (26.38 m with it, 26.22 m without). This is why spruce reads 16.19 m against the census 15.81 m.

The sources (`PMC6980561`, `PMC7888599`) were not re-read this round, so R2's caveat stands. No files were modified.
