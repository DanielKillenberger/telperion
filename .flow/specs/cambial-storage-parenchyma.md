---
id: cambial-storage-parenchyma
title: Cambial water-storage parenchyma
---

## Goal

A pachycaul (baobab *Adansonia*, bottle tree *Brachychiton*, silk floss *Ceiba*, the caudiciforms *Adenium* and *Pachypodium*) has a trunk far wider than its leaves' water needs: each year its cambium lays down thin-walled, water-filled parenchyma beside the conducting wood. Telperion's grower could only give a stem the girth its leaf area and its load pay for, so no point in the tree space was a bottle tree.

This spec adds that deposit as a cause inside the one growth cycle. The swelling accumulates year by year in the grower, so the years on the way (a swollen sapling, a bottle trunk, an old baobab) are real states of the same build, and each seed's silhouette follows its own branching history.

It replaces closed PR #247 (`caudex-swell`), which multiplied the finished bole's radius by a bell curve after growth: a sculpted outcome, removed by owner decision of 15 Dec 2026 (STRATEGY.md, "Botanical causes, not sculpted outcomes").

## Acceptance Criteria

- **R1 — two causal rows.** `/traits/wood/storageParenchyma` (wire 473, `m2/m2`, closed `[0, 12]`, default `0`): area of storage parenchyma the cambium deposits per unit area of structural wood it lays down that year. `/traits/wood/storageFocus` (wire 474, closed `[0, 1]`, default `0.5`): how far along the water column the deposit reaches, `0` held at the collar (caudex), `0.5` through the bole into the primary boughs (bottle), `1` along the whole column and its scaffolds (giant baobab). The catalogue has 475 rows on wires `0..=474`.
- **R2 — dormant at zero.** With `storageParenchyma == 0` every shipped preset grows the arena it grew on `929bdacd7`, bit for bit (the pinned digests), and `storageFocus` changes nothing. No shipped `.values` file or arena pin is edited. `Segment` stays 136 bytes.
- **R3 — deposited in the growth cycle.** `solve_sections` deposits the parenchyma each year on living segments already in the arena, in proportion to that segment's structural increment, to `secondary_growth`, and to a weight `w = f^0.25 * (1 - p)^b`: `f` is the segment's share of the tree's leaf area (its water flux), `p` its path position between collar and farthest tip, and `storageFocus` sets `b`. No stage after growth changes a radius; nothing reads a clear-bole height or a branch order. `seg.sapwood` stays on the pipe model.
- **R4 — carbon and load are paid.** Parenchyma costs its own dry mass (60 kg/m3 times the species' carbon fraction) with the same root and respiration overheads as wood, respires at the sapwood rate, weighs as green wood, and bears no load: the structural section alone meets the working stress and gives the sag its stiffness. The cycle's carbon checks (`max_eps_flow`, `max_eps_stock`) hold as on a dormant tree. Litter and cut wood return parenchyma at its own carbon.
- **R5 — it grows over time.** On a fixed seed the collar's radius never falls from one year to the next between ages 1 and 60, no living segment ever holds less parenchyma than the year before, and a year adds no more than a bounded share (no pop). The swollen specimen stays alive to 60.
- **R6 — it walks smoothly.** `storageParenchyma` walked `0 -> 12` and `storageFocus` walked `0 -> 1` give finite trees whose collar radius moves without a jump; the first step off `0` is as small as the step. At the row's bound the collar is 2.5 to 3.5 times as wide as its own structural wood. Against the dormant tree of the same seed the ratio is smaller, because the swollen tree pays for its parenchyma in crown and so in structural wood (Decision Context, "What it costs").
- **R7 — no pinched neck.** Up the main stem of the swollen specimen neither the radius nor the swelling rises from one segment to the next, and no fork bears wood thicker than 2 cm that is wider than its parent. A thinner twig lays its wood down over other years than its parent and may stand within half a percent wider (0.2 % measured at the bound). The first scaffolds are swollen too: where the deposit reaches the crown (`storageFocus >= 0.5`), a bough carrying a fifth of the leaf area keeps more than half of the swelling of the stem it leaves.
- **R8 — sound across species.** Birch, spruce, oak, palm and the synthetic baobab at a swollen point build sound wood, roots and wind through the one pipeline, and blends between a dormant and a swollen family validate at every step, with `storageFocus` following the end that is awake. A cambium-less palm (`secondaryGrowth == 0`) deposits nothing.
- **R9 — roots stay in proportion.** Roots are of the collar's tissue. Their reach follows the collar's structural wood, and their volume is what the grower's coarse-root carbon builds in the collar's mix of wood and parenchyma; a collar without parenchyma reads exactly as before. The swollen tree builds at every focus and its roots read as grounded in the stills.
- **R10 — surfaces.** The rows appear in the capability table (`cambial-parenchyma`), the sweep's held list, the blend, Studio's hydration of older library trees, `docs/parameters.md`, `src/browser/parameters.generated.ts`, `src/browser/presets.generated.ts`, `docs/generation-limits-inventory.json` and `tests/public-library.test.ts`.
- **R11 — stills.** After the reviewed production commit, 1024x1024 stills from the RTX 3080 show baseline against baobab (whole, bare, trunk close-up in bark and clay), ages 5, 15, 30 and 60, the focus walk `0, 0.5, 1`, the strength walk `0, 2.5, 6, 12`, and seeds 1, 7, 13 and 42; each is opened and judged, and contact sheets are kept under `.flow/evidence/cambial-storage-parenchyma/`.

## Boundaries

- No shipped preset becomes a baobab here; the specimen in tests and stills is built in memory from a shipped preset's rows.
- The reserve's capacity (`nscCapFrac` of sapwood carbon) and the break-even prices shoots are ranked by do not read the parenchyma. The year's real cost does, through the solver's budget.
- A first-year shoot holds none: its cambium has not yet formed. A palm's primary thickening (the bottle palm) is a different tissue and stays out.
- No renderer, shader or streaming code changes; bark and material rows are untouched.

## Decision Context

Read before writing: `grow/mechanics.rs` (`solve_sections_into_scratch`, `AnnualSnapshot`), `grow/solver.rs` (`solve_and_select_proposal`, `apply_commit`), `grow/deficit.rs`, `grow/pass2.rs`, `grow/damage.rs`, `grow/sag.rs`, `grow/arena.rs`, `grow/convert.rs`, `pipeline/roots.rs`.

- **Where the state lives.** `environment_tests` holds `size_of::<Segment>()` at 136 and the struct has no spare byte. The parenchyma area is a side table, `Arena::storage`, indexed like `segs` and empty until a deposit is made; a missing entry reads zero. `seg.section` stays the whole grown cross-section, so every reader of a physical radius (conversion, twigs, clearance, bark-diameter leaf capacity, picking, self-weight) is right unchanged, and the readers of carbon and strength subtract the side table.
- **Why proportional to the structural increment.** The deposit is the same cambium's work in the same year. Where the cambium is idle (a starved year, a monocot) there is no deposit, and `sec_g` scales it as it scales the wood.
- **Why flux share and path position.** Both are state the grower already carries (`a_above`, `path_len`). Flux share is one on the trunk below the crown, a fraction on a scaffold and near zero on a twig, so the trunk passes into its boughs by the same split the pipe model makes there. Path position is continuous across a fork (a bough starts where it leaves the trunk) and scales with the tree, so a caudex stays a caudex as the tree ages. Relative cambial age was rejected: height growth stops, every trunk ring grows old, and a caudex would creep up the bole with the years. Branch order was rejected as a third signal: flux share already falls with it, and an order test would step at a fork.
- **Exponents.** The flux exponent is fixed at a quarter: a bough that takes a quarter of the flux keeps seven tenths of its trunk's deposit. The first stills ran it from 1 to 0.25 with the focus, and at 0.5 the first whorl cut the deposit so hard that the bole ended in a neck; under a quarter power the fork is a taper. `storageFocus` moves the path exponent alone, geometrically from 12 (the collar's tenth of the column) through 0.7 (the bole) to a twenty-fourth (the whole column).
- **Tissue numbers.** Chapotin, Razanameharizaka and Holbrook 2006 (Am. J. Bot. 93:1251) measured six *Adansonia*: wood density 0.09 to 0.17 g/cm3, water up to 79 %, parenchyma 69 to 88 % of the wood, living cells more than 35 cm inside the cambium. Whole wood at 130 kg/m3 with a fifth of it fibre at 400 leaves the parenchyma some 60 kg/m3 dry; it weighs as green wood and respires through its whole depth.
- **What it costs (measured, beech wood on the oak's form, seed 42, age 60).** Carbon closes to 1e-15 with the deposit on. The tissue's own carbon is the whole cost: its respiration and its weight on the wood move the tree by little. At 130 kg/m3 the tree starved before it swelled, which is what sent the reading back to the source for the parenchyma's own density. At 8 the collar is 515 mm against the dormant tree's 274 mm (1.9 times) and 2.9 times its own structural wood, on 236 m2 of leaf against 576. Past 6 to 8 the absolute radius falls again as the crown shrinks, and 16 adds nothing over 12, so the range closes at 12, where the collar is 3.5 times its own wood.
- **The 2.5 to 3.5 reading.** The request's "2.5 to 3.5 times baseline trunk radius" is read as the trunk against its own structural wood, the girth the same tree would need without the deposit: that is `sqrt(1 + deposit)` at full weight, and it is what the suggested bounds of 12 or 16 imply. Against the dormant tree of the same seed no bound reaches 2.5, because carbon is paid honestly; a cheaper tissue than the measured one would reach it and was not used.
- **Strength.** The same paper finds the wide stem makes up for weak wood. Giving the parenchyma that composite stiffness needs a second unknown in the mechanical solve; here it bears nothing, which errs toward more structural wood.
- **Roots.** `roots.rs` sized the plate from the collar's radius cubed and capped it at `coarseRootRatio` of shoot volume. A swollen collar asked for 3 to 40 times the cap, so the first stills drew a flare disc on stubs, and a deep cap could refuse the tree. The grower charges coarse roots as carbon, parenchyma at its own; `Collar` hands the roots the two numbers that follow from it (structural share of the radius, and volume per unit of that carbon in the collar's tissue), both exactly 1 without parenchyma.
- **Wind.** The motion rig reads the drawn girth of each run, as it does for every tree, so a swollen bole sways less than its structural wood alone would. That is kept: the source measures the wide stem making up for its weak wood, so the living bole is stiff, and "bears no load" is the grower's cautious choice for how much wood to lay down, not a claim that the bole flexes like its core.
- **The column a trial shoot lengthens.** The water path a deposit is weighed along counts the year's trial shoots, as the leaf area does, so a year of extension is weighed on the tree it is building.
- **The step at a fork.** Conversion draws each segment at its own section, so a stem steps down where a whorl leaves it; the dormant tree shows the same crease at its first whorl. The deposit makes the step larger in millimetres and no larger in proportion. Easing runs across forks is conversion's work for every tree and is not done here.

## Open Questions

None.

## Base failures found by this run

The full local gate fails five GPU tests in `telperion-render` (felling's drawn log, close-view foliage sizing, batched forest draw calls, prefix LOD crown coverage, thinning coverage). All five fail on master `929bdacd7` with the same numbers, measured in a separate worktree and target, which also shows this branch draws the shipped trees as master does. They are renderer behaviour outside this spec and are left for their own fix; `.flow/evidence/cambial-storage-parenchyma/FRICTION.md` has the list.

## Digest

- `[inferred]` R6: "2.5 to 3.5 times baseline" is read against the tree's own structural wood, not the dormant tree of the same seed (1.9 times at 8); both numbers are reported.
- Thesis: a bottle trunk is the cambium's yearly parenchyma deposit, placed by water flux and path position, paid in carbon and weight, and grown in the one cycle.

| | Criterion | Proof |
|---|---|---|
| R1, R10 | two rows on wires 473 and 474, 475 rows, every surface | `catalogue::tests`, `catalogue_identity`, `capability`, `parameter_reference`, `public-library.test.ts` |
| R2 | dormant, bit-identical, `Segment` 136 bytes | `crown_tests` pins (eleven presets against master), `parenchyma_tests` (all twelve, focus dormant), `environment_tests` |
| R3, R4 | deposit in `solve_sections`, carbon and load paid | `parenchyma_tests` (carbon checks, stress, palm) |
| R5, R6, R7 | grows with age, walks without a pop, no neck | `parenchyma_tests` |
| R8, R9 | sound across five species, blend, roots of the collar's tissue | `parenchyma_tests`, `blend::tests` |
| R11 | RTX 3080 stills after the reviewed commit | `.flow/evidence/cambial-storage-parenchyma/RESULT.md` |

In: grower, wood rows, blend, capability, generated tables, tests, stills. Out: presets, renderer, reserve capacity, palm primary thickening.
