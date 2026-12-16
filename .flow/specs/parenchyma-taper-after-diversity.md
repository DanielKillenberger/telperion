---
id: parenchyma-taper-after-diversity
title: No twig stands wider than the segment that bears it
after: cambial-storage-parenchyma
---

## Goal

Master `be789d4d5` fails `parenchyma_tests::the_stem_tapers_into_its_boughs_without_a_neck` in CI's `core 2/4` and `core without geometry`: `focus 0.5: 137 at 0.006809805496487452`. PR #249 (`across-seed-botanical-diversity`) and PR #250 (`cambial-storage-parenchyma`) each passed alone and merged without a conflict; together a 6.8 mm twig of the swollen specimen stands 0.51 % wider than its parent, past the half percent R7 allowed.

The cause is in the deposit, not in #249. `solve_sections` lays parenchyma in proportion to the structural wood a segment adds that year, at a weight that grows as the water column lengthens past the segment. A twig is a year younger than the segment that bears it, so it lays the same pipe wood in later, richer years and ends with more parenchyma on less wood. `cambial-storage-parenchyma` measured this at 0.2 % and wrote R7 around it. #249 changed which years a shoot extends in, and the same lag reached 0.51 %. The fix removes the lag's effect instead of widening the allowance.

## Acceptance Criteria

- **R1 — one sheath over a fork.** Where the deposit is awake, a living segment that already has a cambium lays down at least the parenchyma that brings its section to the widest living section it bears. The extra is parenchyma: it is charged at parenchyma's carbon in the same solve, weighs on every segment below, and bears no load. `seg.sapwood` and the structural section are unchanged by it.
- **R2 — no twig wider than its parent, at any width.** On the pachycaul at age 50, for seeds 1, 7, 13 and 42 and the points `(8, 0)`, `(8, 0.5)`, `(8, 1)`, `(12, 0.5)`, no living segment is wider than its parent beyond rounding (`1e-9`), the tree is alive and `max_eps_flow` and `max_eps_stock` stay under `1e-9`. The 2 cm threshold and the half percent in `cambial-storage-parenchyma` R7 are withdrawn; the R7 test asserts the same bound for every fork.
- **R3 — dormant at zero.** With `storageParenchyma == 0` nothing is allocated and nothing changes: `a_dormant_deposit_leaves_every_shipped_tree_bit_for_bit` and the `crown_tests` pins pass unedited.
- **R4 — nothing else moves.** Every other `parenchyma_tests` assertion passes unedited, and `telperion-core`'s lib tests pass with and without `geometry`.

## Boundaries

- The deposit law (`storage.rs`: rate, flux share, path position, exponents) is not changed. Making the weight independent of the year would re-fit R5 to R7 of the parent spec and its stills.
- No assertion is loosened; the one edited assertion becomes stricter.
- No shipped preset stores parenchyma, so no shipped tree, pin or still changes.

## Decision Context

- **Traced (seed 42, deposit 12, focus 0.5).** Segment 119 is born in year 24 and its child 137 in year 25; each lays three pipe units of wood (1.36e-5 m2 each), the first without a cambium. 119 lays its second in year 25 at 0.67 m2 of parenchyma per m2 of wood and its third in year 28 at 1.0; 137 lays its second in year 28 at 0.94 and its third in year 29 at 1.09. The same twig's weight rises because `1 - p` rises as the column grows away from it. At 50: 137 holds 7.28e-5 m2 of parenchyma on 7.29e-5 of wood, 119 holds 7.00e-5 on 7.42e-5.
- **Measured before the fix, worst child over parent at age 50.** Seed 1: 0.03 % at `(8, 0.5)`, 0.09 % at `(12, 0.5)`. Seed 13: 0.36 % at `(8, 0.5)`. Seed 42: 0.51 % at `(12, 0.5)`. Every other point of the sixteen: none. All on twigs under 12 mm; forks over 2 cm were already narrower than their parents by 0.03 to 0.4 %.
- **Measured after.** No child wider than its parent on any of the sixteen. Collar radius is unchanged to six digits on all of them and the tree's parenchyma volume moves by at most 1e-6 of itself.
- **Why the parent fills and the child is not cut.** The solve runs tips first, so a parent knows its children's sections when it is solved and the carbon lands in the same `d_b_wood` sum. Cutting the child needs the parent's final section, which the child's solve does not have, and a second pass would leave the weights already handed down stale.
- **What the floor does not weigh.** The extra parenchyma is not in its own segment's mechanical solve (it is known only after it); it is in the weight handed to every segment below. At 1e-6 of the tree's parenchyma this is below the solver's own 1e-4 bracket.
- **Review round 1 (`codex:codex_main`, NEEDS_WORK, one major).** The four-seed test read radii and the carbon residual, which a floor laid as structural wood would also pass. Fixed with a one-solve test that reads `t_final`, `s_final`, `st_final` and `d_b_wood` on a fork given more parenchyma than its parent.
- **Review queue.** `telperion-heavy` is not installed on the macbook this ran on; the review ran as a read-only MergeFoundry child session on `codex:codex_main`.

## Base failures found by this run

Two core lib tests fail on `be789d4d5` under the plain debug profile and pass under CI's `ci` profile, with and without this change: `suite::rosette::the_rosette_absent_leaves_the_wood_clothed_as_it_was` (a `debug_assert` in `foliage/packed.rs`: a leaf station at y 36.06 outside the reference box; `ci` inherits release and compiles it out) and `wind::tests::laurelin_wind_step_and_lazy_map_budget` (a wall-time budget, 144 ms against 80 unoptimised). Neither reads the parenchyma; they are reported, not touched.

## Open Questions

None.

## Digest

| | Criterion | Proof |
|---|---|---|
| R1 | on one solve the parent meets a wider fork in parenchyma alone: wood and sapwood grow by one increment, the law's deposit falls short of what is laid, and the bill is wood and parenchyma each at its own carbon | `parenchyma_tests::a_wider_fork_is_met_in_parenchyma_at_parenchyma_s_carbon`, red on `be789d4d5` |
| R1 | the extra weighs on the segments below | not tested by itself: the lines that hand weight down read the whole section, as they did, and this change does not touch them |
| R2 | no twig wider on four seeds; alive; carbon closes | `parenchyma_tests::no_twig_of_any_seed_stands_wider_than_the_segment_that_bears_it`, red on `be789d4d5` |
| R2 | R7's assertion without the hair | `parenchyma_tests::the_stem_tapers_into_its_boughs_without_a_neck` |
| R3, R4 | dormant bit for bit; nothing else moves | `parenchyma_tests`, `crown_tests`, core lib with and without `geometry` |

In: `grow/mechanics.rs`, `grow/parenchyma_tests.rs`. Out: the deposit law, presets, renderer.
