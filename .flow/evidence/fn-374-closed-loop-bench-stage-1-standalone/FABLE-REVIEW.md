# Fable 5.2 review: fn-374 Stage 1 closed-loop oak bench

## Verdict: `NEEDS_WORK`

Stopping the tuning is right, and I found no coding bug behind the result. But `STAGE1-RESULTS.md` tells Daniel that the Stage 0 model was built, tested and found architecturally lacking, and the evidence does not support that. The bench that ran is not the Stage 0 design, the protocol was not followed as recorded, and the stated root cause is partly an artefact of rules added during the run. Fix the document before closing `fn-374.1`.

## Code & Design Deviations Audited

**Faithful to `BENCH-DESIGN.md`:**
- `SolveSections`: frozen snapshot, pipe target, moment transport, bracketed solve, heartwood identity.
- `FinalizeReserveAndExude`, insolvency, the β-scaled and integer-K deficit paths.
- The 0.5 m 9-direction light lattice.
- The sag lever (½ and ⅙ coefficients) and the settle map.
- The metric definitions in `metrics.rs`.

**Not in the design, and not listed as deviations anywhere in the results:**

| Item | Design | Code | Effect |
|---|---|---|---|
| `leaf_resp_m2` | absent | 0.0625 × (1 + fine root) added to maintenance and break-even | Break-even cost at the leaf rises from about 0.09 to about 0.22 kg C/m²/yr |
| `twig_bark_area` | every profitable bearer replaces foliage | hard gate at 6 cm diameter | A switch, not a degree; undeclared constant |
| `spray_leaf_cap` | `N_cap = ceil(l/l_f)`: 4 shoots (0.036 m²) on a 0.3 m unit | 4.5 × π × 0.25² × l: about 30 shoots (0.265 m²) | 7.4 times the foliage per bearer; two undeclared constants |
| `l_cap` | `min(L_max, s·f·L_max)` | `L_max · g · ρ_lat^order` | Order factor applied twice (weight and length) |
| `branch_readiness` | 2.5 laterals per full flush | multiplied by metres: 1.6 × 0.30 = 0.48 (Run 1: 0.42) | 5 to 6 times fewer laterals; spruce was converted to per-metre (4 → 10), oak was not (would be 8.3) |
| `fork_light` | none ("no arbitrary light floor") | laterals need tip light > 0.30, `p > 1.35·c_be`, `l_new ≥ 0.5·l_cap`, child cap > 0.08 m | No axis of order 3 or more ever forks (order 2 stops when g < 0.75) |
| `is_symp_fork` | abort kills the child apex, p = 0.12 above 1.5 m | two codominant forks at order + 1, p = 0.04 above 3.5 m, lit shell only | Comment says "keeping the parent's order"; code adds one, so the first fork ends the last order-0 axis |
| Oak traits | λ 0.50, tropism 0.25, phototropism 0.35, wander 0.22, insertion 0.85 | 0.585, 0.30, 0.16, 0.38, 0.80 | λ 0.50 gives ρ_lat = 1; 0.585 gives 0.709 |
| Layout | flat `Vec<Cohort>` sidecar, f32; files under 400 lines | `Vec<Cohort>` per segment, f64; `propose.rs` 712, `grow.rs` 674, `mechanics.rs` 525 | R1 as written is not met |

## Assessment of the KILL Verdict & Root Cause

**No plain bug made the sea urchin.** The committed binary reproduces the Iteration 1 table, the conservation ledger holds, and the stills show what the text says: age 40 is plausible, and 120 to 300 is a ball of straight quills with limbs running along the ground.

**The quills come from the iteration's own rules.** The fork gate stops branching above order 2 to 3 while those axes keep extending at up to 0.05 to 0.15 m a year. Stage 0 would put 2.5 laterals on every full flush at every order, so "they stop forking but keep extending" describes this variant, not the design.

**The spread overshoot is probably real in Stage 0 too, but nobody measured it.** My paper estimate from the design's own formulas: a full-sun limb at 8 m height stays profitable to roughly 50 m of path. The 0D sketch hid this behind a fixed `spread_ratio`. The design's only limit on limb reach sits two to three times beyond a real oak limb.

**"Bimodal trap" rests on two points that differ in about ten settings at once.** Nothing shows there is no middle regime.

**Run 1 did not exercise the closed loop.** 42% of gross carbon was exuded, every sink was saturated, and γ had exactly 0.0% effect. Its numeric passes are those of a rule-limited grower with a ledger attached.

**The KILL holds as a protocol outcome, not as a finding about the architecture.** The run used more attempts than the protocol allows and still failed.

## Findings

### Blocking

1. **The results misstate what was tested.** They cite `BENCH-DESIGN.md` as the design and blame "the Stage 0 single-axis closed-loop model". Add the deviation table and say plainly that the Stage 0 parameter set was never run, or run it; it takes minutes.
2. **The protocol was not followed as recorded.**
   - "Official Run 1" was already tuned away from Stage 0.
   - Iteration 1 bundles about ten changes, constant tuning included, against "at most one targeted fix".
   - The kill numbers come from a 3-seed smoke with no raw log, not the 12-seed suite.
   - My check of seed 1001 at 300 with the committed binary gives 43.8 m spread, 333.7 cm DBH, 21.0 s and 200,432 segments. Both kill lines are breached, and age 120 matches the table exactly.
3. **Run 1 cannot be reproduced.** Its code state was never committed (one commit holds all of `bench/`), and no Run 1 stills exist; both sheets are Iteration 1. The "sparse broom" visual failure rests on images not in evidence, and the host judged it where the frozen bar names the owner's eye.
4. **Reword the root cause.** Separate what is measured (this variant breaches spread and DBH) from what is hypothesis (Stage 0 lacks a limb-reach limit). Drop "bimodal trap" or label it as two samples.

### Non-blocking

- **Boundaries hold.** There are no edits under `crates/`, `src/`, `harness/` or the root `Cargo.toml`. The bench has its own `[workspace]` and `target/`, raw output is gitignored, and the still frames match `LOAD-WOOD-RESULT.md` line 114.
- **The flow identity is true by construction**, because `c_left` is the residual. The stock check recomputed from the arena is the real test, and it is sound.
- **R2 tests are weaker than claimed:**
  - The `M₀L/(EI)` case is missing.
  - The "forced deficit" test never asserts that the deficit branch ran.
  - The shedding test counts any leafy non-tip segment, so it cannot catch the regression it names.
  - The cohort test only exercises a merge helper.
  - The subdivision test is valid but narrow.
- **The γ perturbation is vacuous** and should read "not exercised", not PASS.
- **Post-sag stress in Iteration 1 reaches 17.2 to 17.8 MPa** against a 12.7 MPa working stress.
- **The whole stage ran in about 70 minutes** (17:22 to 18:32 by file times).

## Recommendation to Daniel

Stop here: further tuning belongs to the owner, not the run. Choice 1 for 0.2.0 is defensible on protocol grounds. The claim that a redesign needs "axis differentiation" is one hypothesis among several; the missing mechanical-cost term in break-even and the path weight α_p = 0.5 are others. A recorded Stage 0-faithful 12-seed run is the cheapest way to tell them apart before anyone specs a redesign.
