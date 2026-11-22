Verdict:
NEEDS_WORK

Stage 1 would require the implementer to invent core allocation, deficit, and state-update rules. The design is repairable, but its claimed carbon conservation and paper verification do not yet hold.

## Blocking findings

1. **New growth has no auditable wood charge.**  
   `BENCH-DESIGN.md`, Passes 2–4, lines 105–136. Pass 2 prices existing foliage; Pass 4 adds foliage requiring immediate pipe growth along every ancestor. `c_per_m` has no equation, and neither the resulting sections nor their carbon charges are defined. Shared ancestors and mechanical reserve make independent path charges liable to overcount; deferring sections until next year can omit or charge construction twice.  
   **Fix:** specify a proposed-growth transaction that computes final foliage and sections, charges each segment’s incremental volume exactly once, and commits only funded growth. Define `c_wood = rho_dry*f_C*(1+r_g)` locally, leaf area per metre, and treatment of existing spare sapwood and mechanical wood.

2. **Deficit handling cannot establish conservation.**  
   `BENCH-DESIGN.md`, lines 118–128, 145. “No growth globally, or local growth” leaves the central rule undecided. Shedding biomass does not supply carbon for maintenance already incurred. Reducing foliage also changes income and pipe demand; the specified two-/three-year shedding delays cannot guarantee immediate solvency.  
   **Fix:** freeze annual event ordering and one deficit algorithm, including recomputation, termination, and the case where maintenance alone exceeds income. Define reserves or explicit death if necessary. Separate assimilated carbon, respiration, biomass changes, storage, and litter export. Define the relative-error denominator near zero and reconcile the `1e-6` invariant with Section 6’s `1e-5` bar.

3. **Fork allocation conserves a split, but leaves sinks and leftovers unresolved.**  
   `BENCH-DESIGN.md`, lines 122–136. For equal demand and `m` laterals, the main continuation receives
   \[
   \lambda/[\lambda+m(1-\lambda)].
   \]
   With spruce’s `lambda=0.75` and four laterals, that is **43%, not 75%**. This is valid if intended, but it is a per-child preference, not a fixed apical share. Zero demand, missing continuation, endpoint `lambda`, bearer-local foliage, saturated shoots, and unaffordable minimum flushes lack rules. `SampleKeyed` can round an affordable fractional count upward into an unaffordable integer.  
   **Fix:** define group-versus-child weighting, all degenerate cases, competing local sinks, and an explicit destination for unused carbon. Specify a budget-safe sampling distribution and debit actual sampled costs.

4. **Mechanical sizing omits the load created by its own solution.**  
   `BENCH-DESIGN.md`, lines 105–114, 148. Added wood increases self-weight; new shoots increase ancestor moments. A moment computed from old sections does not prove the final sections meet working stress. Leaf wet mass is unavailable from leaf carbon alone. MPa-to-Pa and GPa-to-Pa conversions are implicit. `4*rho_green*g/E` has units **1/m**, so it is a coefficient, not a sag displacement or complete sag law.  
   **Fix:** define vector moment transport, own wood at its centre of mass, foliage wet mass, final-load sizing with a convergence criterion, and its carbon charge. Specify the sag equation, reference geometry, and whether settled geometry feeds back into growth. `LOAD-WOOD-RESULT.md`, “What was built,” explicitly solved section against its own mass; this design omits that step.

5. **The paper evidence is stale and models a different economy.**  
   `paper_check.py`, lines 29–73, 93, 107; `BENCH-DESIGN.md`, Section 5. Running the supplied script gives:

   | Oak age | Document H / DBH | Supplied script H / DBH |
   |---|---|---|
   | 40 | 11.3 m / 50.2 cm | 14.1 m / 60.7 cm |
   | 120 | 25.0 m / 134.6 cm | 26.6 m / 150.7 cm |
   | 300 | 29.6 m / 248.4 cm | 29.6 m / 257.6 cm |

   The script uses `L_shoot_max=0.40`; changing it **in memory** to the documented `0.30` reproduces the base oak table. Additional assumptions include `0.65` form length, `0.7` crown path, `1.5` pipe multiplier, `0.75` surplus allocation, species-specific LAI/spread ratios, and heuristic deficit shrinkage. There is no closed carbon ledger, mechanical sizing, or sibling-fork experiment. Increasing effective length also increases represented wood volume without an explicit corresponding volume charge.  
   **Fix:** synchronize inputs and regenerate tables; label and justify every approximation. Supply the missing fork calculation behind lines 186–187. Add a reconciled stock/flow and wood-volume calculation, or explicitly limit the script’s claims to a heuristic feasibility sketch.

6. **The trait table overstates sourcing and omits architectural laws.**  
   `BENCH-SOURCES.md`, Sections 3–5; `BENCH-DESIGN.md`, Section 2, lines 41–50. The sources do not establish the numerical apical control, branch readiness, insertion, tropism, abortion, oak fine-shoot length, or spruce bud stock. Bud persistence bounds do not determine the stated annual decay rates. Spruce shoot foliage area is also presented as a `leaf_area_unit`; its organ basis needs clarification. Annual oak assimilation incorporates assumed season/daytime exposure, and leaf construction inherits wood respiration overhead without an explicit justification.  
   **Fix:** tag these as estimates or supply measured provenance, including all proxy species. Define how traits generate leader/lateral orientation, branching and abortion, rather than merely naming them. Separate calibration observations from validation targets. Withdraw the unsupported prediction that 3D shading will reduce leaf area by 20–30% and rescue DBH.

7. **Carried foliage lacks the state needed for its claimed equivalence.**  
   `BENCH-DESIGN.md`, Sections 3–4, especially lines 70, 135–149. A cohort-area array does not define stable shoot identities, positions, wood mass, path length, or survival. Expanding by **cohort age** changes the key as a cohort ages unless an additional identity rule exists. Ring rotation, fractional longevity, replacement timing, and renewal-bud consumption are unspecified. Eight slots also impose an unexplained longevity bound.  
   Depositing foliage along its bearer is not equivalent to depositing explicit shoot tips. Trilinear weights change continuously **inside** a 0.5 m cell.  
   **Fix:** define cohort birth identities, indexing, retirement, funded replacement, bud lifecycle, and carried wood/load/conductance state. Freeze deposit/read rules and a representation-independent key scheme. State the approximation Stage 2 tests; remove the assertion that shared cells imply equivalent light physics.

8. **Several symbols and measurement contracts remain undefined.**  
   `BENCH-DESIGN.md`, Passes 2–5. `H_tree`, the full `R_LS(H_tree)` and `N_sap(y)` interpolation/clamping laws, apex demand normalization, and post-construction `S/T` updates are missing. Mechanical excess wood’s active/dead status affects next year’s respiration. Hydraulic sampling uses tip height while foliage light uses the midpoint.  
   **Fix:** define these explicitly, including initialization and the year’s read/write snapshots. State whether mechanical wood is immediately inactive, and account for it consistently.

9. **Pass/kill bars leave an undefined middle outcome.**  
   `BENCH-DESIGN.md`, Section 6. Examples include 50–150 ms timing, 5–10% parity drift, and 40–60% perturbation swings. “White/champion,” “systematically,” “collapse,” and “runaway” lack executable definitions. A tiny crown can pass the plateau ratio; an empty qualifying-limb set has no slenderness verdict. Age 200 has no numeric form gate.  
   **Fix:** freeze pass/fail/kill disposition and iteration limits, exact reference values, seeds, measurement geometry, timing scope, and aggregation. Define empty-set handling, absolute crown bounds, collapse metrics, and whether all seeds must satisfy carbon conservation.

## Non-blocking / advisory findings

- **Pre-sag error remains unknown for this bench.** `LOAD-WOOD-RESULT.md` reports sampled old-tree axis-tip reach differences within 0.36 m and node offsets up to 0.62 m. These are not mass-weighted moment-error bounds, and cover different trees. Measure pre/post-settle moments and stress on the bench before accepting the approximation.
- **Median parity can hide individual divergence.** Keep the agreed median gate, but also report paired per-seed differences and distribution tails.
- **Five arena passes do not establish total linear cost.** Light work scales with lattice volume; naïve ancestor charging scales with total path depth. Measure both explicitly.
- The claimed globally smooth hydraulic function includes `max(0,z)`, so the stated \(C^\infty\) property does not hold across that clamp boundary.

## Checked items that hold

- The pipe conversion \(A/(R_{LS}10^4)\) correctly returns square metres of sapwood.
- Maintenance uses active sapwood volume, dry density, carbon fraction, and annual respiration with consistent units.
- The pipe-only retirement algebra preserves total wood without double-counting heartwood:
  \[
  T_{\rm pipe}=T+\max(0,S_{\rm need}-S_{\rm kept}).
  \]
- The circular-beam diameter and section equations are dimensionally correct when stress is in Pa.
- Oak wood construction cost is correctly \(600\times0.472\times1.25=354\) kg C/m³.
- The light implementation has **0.5 m spacing and nine sky directions**, with trilinear deposits and density conversion by eight. This confirms the lattice description, not carried/explicit equivalence.
- The supplied script reproduces the spruce table. Its density input is nevertheless `351.0`, versus `351.4` in the design.

Only lightweight Python arithmetic was run; no builds or tests. Original publications were not independently revalidated. The review is returned here because the sandbox prevents recording it in the repository.