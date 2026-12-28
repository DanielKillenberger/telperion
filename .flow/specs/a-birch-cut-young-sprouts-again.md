---
id: a-birch-cut-young-sprouts-again
title: A birch cut young sprouts again
after: [a-clear-trunk-comes-from-the-tree-s-neighbours]
---

## Goal

The stump of a young tree sprouts, however short the pieces its trunk is grown in.

Host, 28 Dec 2026, after a measurement in #487: of 24 silver birches cut at 1 m when six years old, 8 never sprouted; of 24 Oregon oaks cut at 0.5 m, 18. On the law before #487 none failed.

**Cause.** A wound wakes the dormant buds beside it at a rate per metre, but only on a piece of wood that holds a whole bud. Trees now grow their young trunks in shorter pieces, so more of them hold less than one, and those never woke.

## Acceptance Criteria

- **R1 (sprouts):** All of 24 silver birches cut at 1 m and all of 24 Oregon oaks cut at 0.5 m, six years old, have sprouted eight years later.
- **R2 (any pieces):** The number of buds a wound is expected to wake on a length of wood is the same in one piece and in many, and never more than the wood has.
- **R3 (chance):** Which bud wakes is drawn from its wood's own key and the year, never from an order in a list.
- **R4 (uncut trees):** A tree nobody cut is byte for byte the tree it was.
- **R5 (leaf holds buds asleep):** A wound wakes the buds beside it by the share of leaf their wood has lost, so a bare stump wakes fully and a limb that kept its needles stays quiet. No new constant (host, 28 Dec 2026).

## Boundaries

- Only what a wound wakes. The buds an unhurt tree wakes still need a whole bud on their piece, because changing that changes every tree.
- No rule by height and none by species.

## Outcome

What a wound wakes, in `grow/damage.rs` and `grow/sinks.rs`:

- `released`: a rate a metre, and never more than the wood holds. A piece that holds less than one bud either has it or not, settled once by the wood's key, so it gets no new chance each year; one that has it answers for those that have none.
- `margin`: a shoot is as strong as on a piece one shoot long, so short pieces make no weaker ones.
- The rate counts by the share of leaf the wood has lost since its fullest year. `remember` notes the leaf it bore on the day of the cut, because the year's own growth has met no summer yet.
- The draw of the year is the one that was there, keyed by the wood and the year.

Eight years after the cut, 24 seeds each, before and after. All 48 young birches and oaks have a living sprout.

| tree, cut at | not 0.3 m above the cut | mean height, m |
|---|---|---|
| silver birch, 6 years, 1 m | 8, 0 | 3.72, 5.17 |
| Oregon oak, 6 years, 0.5 m | 18, 0 | 1.10, 4.26 |
| Scots pine, 6 years, 0.5 m | 0, 0 | 3.41, 3.25 |
| beech, 6 years, 0.5 m | 0, 0 | 3.34, 3.31 |
| maple, 6 years, 0.5 m | 0, 0 | 2.41, 2.42 |
| spruce, 6 years, 0.5 m | 0, 0 | 3.60, 3.60 |
| silver birch, 20 years, 1.5 m | 14, 11 | 1.93, 3.41 |
| Oregon oak, 20 years, 1.5 m | 12, 11 | 3.38, 3.26 |
| beech, 20 years, 1.5 m | 14, 14 | 2.58, 2.54 |
| Scots pine, 20 years, 1.5 m | 24, 24 | 1.52, 1.52 |
| maple, 20 years, 1.5 m | 0, 0 | 3.31, 3.34 |
| spruce, 20 years, 1.5 m | 1, 1 | 4.95, 4.94 |

Two uncut trees of each of the twelve presets, up to 30 years old, came out identical.

**Topped spruces.** Norway spruces topped at 25 years, 15 years later, seeds 1 to 36, by woken buds:

| tree | rule | 0 | 1 | 2 | 3 | 4 | 5 | 6 to 10 | 11 or more | all | most |
|---|---|---|---|---|---|---|---|---|---|---|---|
| shipped, 45 buds a metre | before | 0 | 2 | 5 | 5 | 2 | 0 | 12 | 9 | 278 | 27 |
| | built | 1 | 6 | 4 | 6 | 5 | 1 | 13 | 0 | 160 | 10 |
| the tests' own, 4 buds a metre | before | 31 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 1 |
| | built | 2 | 8 | 6 | 6 | 8 | 4 | 2 | 0 | 104 | 8 |

So the shipped spruce makes fewer than it did, and the tests' spruce more: its pieces were too short to hold a whole bud, as the birch's were. Before, seed 18 of the shipped spruce is not counted: the test's check of who takes the lead stopped on it. Built, it has five. Of the tests' 36, 34 get a new leader, as before.

The shipped spruce "before" is the old rule switched on inside the new code, not a run of master. The sprouts carry 2.7 % of a shipped tree's needles, counted as living leafy shoots, in the median and 11.5 % at most; 1.7 and 9.7 % on the tests' trees. The limb wood they stand on had lost 84 % of the leaf beyond it in the median.

`a_topped_spruce_is_led_by_a_side_branch` allowed one woken bud. It now asks the tests' spruce for two things instead: where a side branch takes the lead, that branch, followed from the tip that was promoted, stands above every woken shoot (1.16 times as high at the least on the 36, 1.13 on the named seed 1001), and woken shoots carry at most a tenth of the needles (9.7 % at the most). "Yes, check the growth instead of the number" (owner, 28 Dec 2026, with pictures and counts of the shipped spruce from the build before the last mend, which made 12 at most). The shipped spruce keeps neither on every tree: on 6 of 36 a woken shoot is the tallest, and one tree reaches 11.5 %.

`a_stump_grows_on_from_below_its_face` asks its oak of seed 1. The oak of seed 7, 20 years old and cut at 3 m, now loses the face of its thicker stem, and `a_stem_that_does_not_pay_falls_back_to_a_closed_end` holds what becomes of it. Its growth was followed year by year on both builds (28 Dec 2026):

| | master (39765fc80) | built |
|---|---|---|
| the piece under the saw on the thinner stem | 0.21 m long with 0.81 of a bud, so it never wakes | the same piece wakes a shoot in the first year (R2) |
| the tree's highest shoot after a year | 3.33 m, on the thicker stem | 3.54 m, on the thinner stem |
| the thicker stem's top, from its joint at 2.48 m to the saw at 3.0 m | one shoot at 2.74 m, 1.09 m² of leaf, in debt for a year | the same shoot, 0.88 m² of leaf, in debt for a year |
| the year after | part of the main stem, which is spared; out of debt | no longer the main stem, so after its second year in debt it falls with its shoot |

So the top was not dead: it bore one living shoot, 0.26 m under the saw. It went by the rule that sheds any limb which does not pay for its wood for two years, and that rule is unchanged. What this spec changed is that the short piece on the other stem wakes, which R2 asks for, and that shoot took the lead. The stem now ends at 2.48 m in a closed blunt stub, over a living shoot at 2.25 m. Seen from 0.6 m the stub's cap shows fine rings; every end that is not sawn is closed so, on master too.

Losing a face is no commoner than it was; only seed 7's cause was followed. Stumps of seeds 1 to 16 that still have their sawn face three years after the cut:

| | master (39765fc80) | built |
|---|---|---|
| birch of 6 years, cut at 1 m | 14 | 15 |
| oak of 20 years, cut at 3 m | 9 | 11 |
| oak of 20 years, cut at 1 m | 15 | 16 |
| maple of 20 years, cut at 1 m | 10 | 10 |
| birch of 20 years, cut at 1 m | 15 | 15 |

**A slow test beside it (host, 28 Dec 2026).** `a_chain_of_short_pieces_bends_as_one_run_does` reached the 120 s limit on GitHub. The sprouts add nothing to it: same trees, same turns, 70 s here and 74 s on master. It searched seeds for eight spruces whose cut top leaves a stub in short pieces, and since #487 one spruce in ten has one, so it grew 80. It now cuts each crown back to a pole, which leaves such stubs on every spruce: 24 stubs on nine trees where there were 10, the same stroke and the same bar, 10 s. With the beam taken from chains it is red on all 24.

**Left open.** Many stumps of 20-year-old trees do not stand 0.3 m above the cut eight years later: `a-stump-of-twenty-years-stays-low`.

A piece of wood still wakes at most one bud a year, so a long piece with a high rate wakes fewer than R2 expects of it. That is older than this change.
