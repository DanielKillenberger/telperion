Verdict:
NEEDS_WORK

The ledger and the section algebra are sound, but eight rules or bars would decide Stage 1 for reasons other than the economy. All are fixable on paper. I ran `paper_check.py` (it reproduces every table) and my own scratch arithmetic. I did not re-read the sources or run any build.

## Blocking findings

**1. The fork exponent compounds along every chain (`BENCH-DESIGN.md`, Pass 3 step 2).**
- `D^γ` is applied at each annual node, so a tip's share depends on how many growth units lie below it.
- On a 300-node oak chain with equal lateral demand, the leader gets 0.14% of its demand-proportional share at γ = 0.75. Across the 1.3x band it runs from 3.6e-8 to 0.67 of that share.
- Halving the growth-unit length changes the share 11-fold; at γ = 1 it does not change.
- The paper check tests one symmetric fork and cannot see this. The γ perturbation would likely breach the 60% kill line on a rule defect.
- Fix: sum weights bottom-up and split in proportion to them, keeping λ as the per-order discount. Put any concavity on the individual sink, or drop γ.

**2. The commit corrects over-spend only (Pass 4b), and under-funding kills apexes (Pass 4a).**
- `c_apex_max` prices 4 of the 9 fine shoots an oak flush builds with its laterals (8 of 24 for spruce) and omits load wood.
- It also charges full-path pipe where ancestors hold slack sapwood.
- When the estimate runs high, the unspent carbon goes to reserve and exudation while apexes sit below `L_shoot_max`.
- An apex with `ℓ_new < 0.01 m` is retired for good. A deficit year skips Pass 3 and kills none; a year with `C_avail` just above zero kills all. The crown plateau would then come from this cliff.
- Fix: solve one scale `s ≥ 0` with each apex at `min(L_max, s·ℓ_prop)` so that `C_growth(s) = C_avail`, exuding only when every sink is saturated. An under-funded apex stays alive; only shade or abort kills it.
- Define `C_growth(0) = 0`, with all tentative bearer shoots dropped.

**3. The loop closes at the tree but not at the branch (Pass 2, replacement test).**
- Ring renewal, sapwood upkeep and load wood are paid from the pooled budget before allocation. The replacement test charges only leaf and fine-shoot wood.
- An oak leaf then passes down to 1.7 to 3.8% light, a crown LAI of 6.6 to 8.1 by Beer-Lambert.
- In the 0D sketch, LAI 6.0 and 7.8 give DBH 62 and 70 cm at age 40 (kill line 65) and 291 and 321 cm at 300 (kill line 300).
- No leaf or fine-root respiration exists; the 0D oak keeps 66% of gross carbon as biomass.
- Fix: test each shoot against its full yearly cost on its path: `c_leaf_tot/leaf_years + L_path/(R_LS·1e4)·(c_wood(1+r_croot)/N_sap + ρ_C·r_m)`. That gives break-even light of 7% low in the crown and 72% at 25 m, so the height limit and self-pruning come from one law.

**4. Three event-order holes (§4).**
- Pass 2 commits baseline sections, then Pass 4b runs `SolveSections` again. Unless it starts from the start-of-year `(T, S)` snapshot, sapwood retires twice a year.
- `peak_distal_leaf` is updated after litterfall. For a deciduous tree `A_above` is zero there, so the peak never rises and the wake trigger is dead.
- Bud decay sits inside Pass 3, so it stops in deficit years.
- Fix: make `SolveSections` a pure function of the snapshot with growth cost as total minus baseline; update the peak from the leaf area that photosynthesised; move bud decay to the unconditional step.

**5. `order` stands for trunk identity, and the abort rule breaks that (§6 metrics).**
- With `sympodial_abort = 0.12` the oak's order-0 axis ends near 3 m. Abort is allowed above 1.0 m and DBH is read at 1.3 m, so some seeds have no DBH.
- The relay stem is order 1 or higher. It enters the slenderness set as a "limb", and "one order-1 limb above 75% of leaf" can call a healthy tree collapsed.
- "Run" is undefined. The epicormic rule `min(o_i, 1)` gives order 0 on the trunk.
- Fix: define the main stem as the root-to-highest-tip path and limbs as subtrees leaving it, and use that in DBH, slenderness, collapse and shedding.

**6. Several bars follow the sketch or an input (§6 table; `BENCH-SOURCES.md` §2, §3, §5).**
- DBH pass tops of 140, 200 and 250 cm sit just above the 0D outputs of 134.9, 193.1 and 244.9. The sources give 109, 152 and 192, and the champion is 233.
- The spread-ratio kill at 1.60 sits on the cited Pretzsch quantiles, which give 1.59 to 1.68.
- `height_scale` is the record height, and the spruce `shoot_max_m` is estimated from the 40-year height it is then judged on.
- Fix: derive each bar from §5 with one stated tolerance, name which spread source rules, and mark height as calibrated.

**7. The Stage 2 control cannot fail on aggregation (§3, Pass 1).**
- Both modes make every nonlinear decision at the bearer. They differ by a deposit offset of at most 10 cm in a 0.5 m cell.
- There is no null run, so a 5% gap between 12-seed medians cannot be told from seed noise.
- Fix: each explicit shoot reads its own light, earns and passes the replacement test itself. Add a `Carried` against `Carried` run with a changed slot salt, and set the bar on paired per-seed differences.

**8. Oak constants sit in shared code, and the estimate list is short (§2, `BENCH-SOURCES.md` §6).**
- The knots 10 m and 15 m in `R_LS` and 40 and 210 years in `N_sap` are oak data in the shared law, against the spec's boundary.
- Three model-form choices are listed; the equations hold at least twelve more. Examples: the 0.02 light floor, the 0.5 lateral flush, `0.5^(o-1)`, the 70% blend, `bare_years >= 2`, and the `>= 1.0` bud gate.
- Fix: make the knots traits, list every constant, and perturb the continuous ones.

## High-leverage warnings for Stage 1

- **Time:** 50 ms over 40 years is 1.25 ms a year. Up to 27 `SolveSections` passes a year from the 14- and 10-step bisections will not fit; log the count, and try a linear rescale plus one verify pass.
- **Sink limit:** 0D results at age 40 are identical for `P_max` 0.6 to 1.2. Log exudation share and crown LAI by year.
- **Slenderness:** load wood alone gives 180 for a bare 27 m oak limb, so girth must come from pipe plus heartwood. Log which term binds.
- **Spruce cone:** lateral lift is 0.1125 rad/m against the oak's 0.125, so tiers curve upward. There is no set-point angle trait, and `spread_ratio = 0.22` has no 3D counterpart.
- **Units:** `phototropism` in rad/m times a gradient in 1/m is not an angle; normalise the gradient.
- **Bud gate:** stock acts only as a timer, 114 years for oak and 17 for spruce, and depends on segment length.
- **`leaf_years`:** a value of 1.5 leaves 0.75 of the standing area that 1.0 or 2.0 gives, so the trait is not by degree.
- **Sag:** linear `ω` with a π/2 clamp can swing past hanging; `sag/turn.rs` settles instead.
- **Conservation:** the flow identity holds by construction. The real check is stock recomputed from the arena.
- **Adapter:** the spec names `telperion_space::Structure` and the design names `telperion_core::Tree`; whether either is reachable from outside the pipeline is unchecked.

## What holds up well

- Units in the pipe, upkeep, beam and sag formulas are right, and the heartwood identity is exact.
- The self-weight fixed point converges at ratio 2/3 or better, within the 32-step cap.
- Cohort timing is right: one season for oak, six for spruce.
- The Pass 4b transaction closes the ledger, and both bisections keep a feasible lower bound.
- Read-depth tags are honest and the tables reproduce. Codex's nine findings are addressed as written, though the 75% leader check is not the built case: four leader-sized laterals give 51.5%.
