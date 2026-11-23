## R2 audit of fn-379 (Child 2, G4) at `0e9e07a44`, code `b487f3f0a`

All three R1 blockers are fixed, and every number in the results doc matches a log I could reproduce from the committed code. Two small items below should be fixed at close; neither needs another audit round.

### What I ran

- **Build and tests:** `cargo check --release --all-targets --all-features` gives 0 warnings, and `cargo test --release` passes 9/9.
- **Reruns at HEAD:** `control`, `oak`, `spruce` and the full 14-case `perturb` reproduce every simulation value in the four `raw/` logs exactly; only timings and RSS differ.
- **Log provenance:** all five log mtimes (03:00:57 to 03:15:06) post-date the commit (03:00:52), and `0e9e07a44` changes only the results doc.
- **Scope:** `b487f3f0a` touches only `bench/src/`, the child spec and `FABLE-REVIEW.md`. All 19 files are under 400 lines (`light.rs` 394, `explicit.rs` 353).

### Blocking #1 (tip against midpoint): fixed

- **Code:** `fine_shoot_tip` is now `fine_shoot_sample_point` with a `shoot_frac` argument. `FineMode::ExplicitFine` is 0.5 and `FineMode::ExplicitFineTip` is 1.0, threaded through Pass 1, 2a and 2b. Every stale "tip" comment I listed in `explicit.rs` is corrected.
- **Spec:** the child spec's Context, C1 and C2 ratify the midpoint (dated 23 Nov 2026) and require the distal-tip row.
- **Doc:** the summary, section 2.3 and section 4 report the midpoint pass and the three tip misses. All 16 scorecard rows match `raw/stage2-control.txt`:

  | Tip miss | Value | Over the 5.00% bar |
  |---|---|---|
  | Age 40 leaf, median shift | +5.08% | +0.08 pp |
  | Age 40 leaf, paired abs | 6.19% | +1.19 pp |
  | Age 120 spread, median shift | +5.76% | +0.76 pp |

### Blocking #2 (lattice phase): fixed

- **Header:** `bench/src/light.rs:1-3` now says the lattice is cell-centered by +0.5 cells in x and y, as an intentional departure from origin-anchored production.
- **Doc:** section 1 says the pass does not transfer to `crates/telperion-space/src/light.rs` while it stays origin-anchored with stems at a vertex, and names the Stage 3 requirement. Section 4 repeats that G4 does not hold at shift 0.
- **Numbers:** the origin-anchored figures are attributed to my R1 scratch run. I re-measured them on HEAD's code with the shift set to 0, and they match:

  | Control at shift 0 | Age 40 leaf: median shift / paired abs |
  |---|---|
  | Midpoint | +11.00% / 5.58% |
  | Distal tip | +17.00% / 11.03% |

  At shift 0 the `Carried` baseline also returns exactly to fn-378's values (11.90 m, 42.27 cm, 181.2 m²).

### Blocking #3 (unlogged claims, delta log): fixed

- **Removed:** the "roughly 20% self-shading" claim and the unlogged first-run numbers are gone.
- **Baseline shifts:** the age-40 oak and spruce shifts are tabulated in section 3. The fn-378 column matches fn-378's raw logs and the fn-379 column matches the rechecks.
- **Recheck bullets:** every oak, spruce and perturbation figure matches its log, including 0/12 collapses in all 14 cases and the maxima (H +16.55%, DBH −20.42%, spread +20.99%, under the 40% bar).
- **LAI margin:** "LAI 2.0 (2.035 unrounded)" is not in a log, since the oak table prints one decimal. I printed four decimals in scratch and it is 2.0350, so the ≥ 2.0 bar passes.

### Fix at close, no re-audit needed

1. **Section 3 lead sentence overclaims.** It says cell-centering left age-300 oak "within 2%", but the same row shows LAI 2.3 → 2.0 (2.035, −11.5%), and the shift cell lists four values for five quantities. Section 4 does disclose the LAI margin, so the reader is not misled overall; add the LAI shift and reword the sentence.
2. **The goal spec still says "tip".** fn-377 G4 reads "per-shoot tip light sampling", and its goal log has no entry for the midpoint ratification. As G4 is literally worded, three bars miss. The host should log the ratification in fn-377 and flag it for the owner before G4 is ticked, since it changes the goal's stated bar.

### Non-blocking

- **Stale test wording:** `tests_v23.rs:175` and `:182` still say "tips" for points sampled at 0.5.
- **Rounding:** oak age-40 height shift is given as +3.4% from rounded values; unrounded (11.90 → 12.33) it is +3.6%.
- **Stage 3 evidence is thin on phase:** only shifts 0, 0.25 and 0.5 are measured. A forest puts stems at arbitrary phases, so Stage 3 should sweep phase rather than rely on "off the vertex" from two points.
- **No unit test for `ExplicitFineTip`:** it is exercised only by the control run (max conservation error 8.4e-15).
- **Audit side effects:** none in the tree. Scratch work is under `/tmp/fn379-r2`. I did not write `FABLE-REVIEW-2.md`; it is still the empty untracked file I found.

VERDICT: SHIP
