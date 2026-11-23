## Audit of fn-379 (Child 2, G4) at `d8985f19f`, code `b547c3e11`

The code is clean and every reported number is real, but the unqualified claim "every G4 bar passes" does not survive two probes. It holds only for a control definition and a lattice phase that were both changed after the first run failed. The same control fails at the spec's wording ("tip") and at the lattice phase production uses, and the results doc records neither.

### What checks out

- **Scope and structure:** `9fcd5e6c6..b547c3e11` touches only seven files under `bench/src/`, and `d8985f19f` adds only the results doc. There are no species enums or branches (`FineMode` is a mode enum). All 19 files are under 400 lines, with `light.rs` at 392.
- **Build and tests:** `cargo check --release --all-targets --all-features` gives 0 warnings after a forced rebuild, and `cargo test --release` passes 9/9.
- **ExplicitFine wiring:** each shoot is deposited, sampled and break-even-tested at its own keyed point (`explicit.rs:79-90`, `:109-121`, `:147-169`). Traits, `LightField`, mechanics and Pass 3/4 are shared. Pass 2b reads the un-aged arena cohorts, so the per-shoot shed fraction reduces exactly to the Carried count when every slot is positive.
- **Cell-centering:** the `+0.5` shift in x and y is applied identically in `build` (`light.rs:58`, `:86-87`), `sample` (`:232-233`) and `build_naive_reference` (`:303`, `:321`). Bounds hold, and z is unshifted everywhere.
- **Tables against logs:** every number in sections 2.2, 2.3 and 3 matches the four raw logs. Their mtimes (02:33:32 to 02:36:00) post-date the commit (02:33:28). Rerunning `control`, `oak` and `spruce` at HEAD reproduced every simulation value exactly; only timings and RSS differ.
- **G2/G3 numeric bars:** all pass. The age-300 oak LAI printed as `2.0` is 2.035 unrounded, so it is a real pass with a thin margin.
- **Perturbation matrix:** the child skipped it, so I ran it at HEAD. It shows 0/12 collapses in all 14 cases, and the largest H, DBH or spread shift is +21.0% (`beta_hyd * 1.3` spread), under the 40% bar.

### Blocking findings

I made the lattice shift and the shoot fraction switchable in a scratch copy of `b547c3e11` under `/tmp/fn379-audit`. The scratch copy reproduces the committed numbers exactly at shift 0.5 with the midpoint.

| Control point | Lattice x,y shift | Age 40 leaf: median shift / paired abs | Age 120 | G4 |
|---|---|---|---|---|
| midpoint | 0.5 (committed) | +2.61% / 3.32% | spread +4.06% | pass |
| midpoint | 0.25 | +4.14% / 3.84% | leaf paired 6.63% (bar 8.53%) | pass |
| midpoint | 0.0 (origin-anchored) | +11.00% / 5.58% | passes | fail |
| distal tip | 0.5 | +5.08% / 6.19% | spread +5.76% | fail |
| distal tip | 0.0 (`9a2c435bf`) | +17.00% / 11.03% | passes | fail |

1. **The G4 pass depends on redefining the control from tip to midpoint (`bench/src/explicit.rs:51-53`).**
   - The child spec (Context, C1) and fn-377 G4 both say per-shoot tip. With the tip on the final lattice, three bars miss narrowly.
   - The midpoint is a defensible leaf-centroid choice, but it was made after a failing run and the tip result is not in the doc.
   - C3 requires recording the exact finding. The doc should state G4 as met under the midpoint control and missed by up to 1.2 points under the tip control.
   - The host needs to ratify the control definition in the spec text.
   - `fine_shoot_tip` and the comments at `explicit.rs:2`, `:22`, `:57`, `:97` and `:130` still say "tip" for what is now a midpoint.

2. **The equivalence fails at the lattice phase production uses (`bench/src/light.rs:1`, `:58`, `:86-87`, `:232-233`).**
   - `light.rs:1` still says the lattice matches `telperion-space/src/light.rs`, which is "anchored at the world's origin" (`crates/telperion-space/src/light.rs:6-8`).
   - At that phase the age-40 leaf bars fail (+11.00% median, 5.58% paired).
   - The quarter-cell pass supports the doc's diagnosis that the vertex-aligned phase is the degenerate one. The doc must still say the result does not transfer to the production lattice as it stands, since that decides Stage 3.
   - The header comment needs correcting.

3. **The delta log is incomplete and some claims have no log (`STAGE2-CONTROL-RESULTS.md` sections 1, 3 and 4).**
   - The `9a2c435bf` first-run numbers have no file in `raw/`. I reproduced them, so they are true but unlogged.
   - "Roughly 20% artificial self-shading" has no measurement behind it.
   - Section 4 reports "less than 2%" movement for age 300 only. The same commit moved the age-40 Carried baseline far more:

     | Baseline | Leaf area | Height | DBH |
     |---|---|---|---|
     | Oak, age 40 | 181.2 → 219.1 m² (+21%) | 11.90 → 12.33 m (+4%) | 42.27 → 45.26 cm (+7%) |
     | Spruce, age 40 | 194.6 → 230.4 m² (+18%) | 12.4 → 13.8 m (+11%) | 31.3 → 34.5 cm (+10%) |

     All are in band, but they are larger than the 5% bar under test.
   - Section 3's "every G2 and G3 bar continues to pass" was written without the perturbation run. It does pass, but it needs a committed-SHA log.

### Non-blocking

- **Zero-offset test (`tests_v23.rs:150-172`):** it is not vacuous (`c_gross` is 0.1044 at light 0.92). It reaches `< 1e-12` only because the point (1, 2, 3) is dyadic on the lattice. At a generic point with 7 shoots the difference is 6.4e-10, from f32 deposit order. The identity also needs a zero-length bearer, which the doc states.
- **Line counts:** the under-400 rule holds for hand-compressed text only. `rustfmt` output is 448 lines for `light.rs`, 420 for `grow.rs` and 558 for `tests.rs`. This predates the child (399 against 443 for `light.rs` at the base).
- **Spruce speed margin:** age-40 spruce is 44.7 ms in the log and 43.5 ms on my rerun, against a 50 ms bar; it was 35.3 ms before this commit.
- **Deficit test input:** the `tests.rs:298` change keeps its `deficit_years > 0` assertion, so nothing was loosened.
- **Audit side effect:** I ran `touch -c` on `bench/src/main.rs` to force a real recheck. That changed its mtime only; the tree is otherwise as I found it.

VERDICT: NEEDS_WORK
