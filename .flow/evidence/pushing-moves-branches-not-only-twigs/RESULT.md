# Pushing moves branches, not only twigs: result

22 and 23 Dec 2026, on `pine-limbs-drawn-as-one-piece` (d233ef532). "Before" is that branch, "after" is this one on it. It has since been rebased onto master 7050f9883, where the wind tests pass and the live Studio was run again; the tables of strokes, solver cost and the forest were taken before that. The Norway spruce is the Studio's: seed 42, age 40.

## Cause

1. **Thick boughs followed the hand at the pace they sway in wind.** Each has a hinge, but a push only moved the hinge's target and the bough then swung there with its own period of several seconds. A stroke lasts a third of a second, in which a bough of 40 to 80 mm turned 1.1 degrees. Held for three seconds it turned 12. This is so since the first push (#212).
2. **Most side branches have no hinge.** The solver bends 384 limbs. Of the spruce's branches of 5 to 10 mm, 1 % have one; the rest ride their bough and only their twigs flex.
3. **A push bent wood by its lean to the wind, not by its stiffness,** so a 20 to 40 mm branch turned no further than one of 40 to 80 mm.

Why the owner sees it "now": #243 made fine twigs jump at once while the boughs kept their slow pace, and #299 cut limbs into pieces that used up hinges. The first two are measured; that they explain the word "now" is an inference.

## What a stroke moves on the spruce

`cargo run --profile ci -p telperion-core --example push_reach -- norway-spruce`: the Studio's brush dragged 80 px across one branch at a time, then held. Medians of up to 60 branches in each row, after 1/3 s, 1 s and 3 s.

| Branch radius | Turn about its own base, before | after | Tip past what bears it, before | after |
|---|---|---|---|---|
| 40 to 80 mm | 1.1, 4.1, 12.1° | 7.7, 8.3, 8.2° | 8, 28, 81 cm | 49, 54, 53 cm |
| 20 to 40 mm | 0.7, 4.6, 12.1° | 7.2, 8.3, 8.3° | 2, 16, 43 cm | 26, 30, 30 cm |
| 10 to 20 mm | 5.9, 8.9, 9.6° | 14.6, 16.8, 16.1° | 11, 18, 19 cm | 28, 32, 30 cm |
| 5 to 10 mm | 3.8, 3.9, 4.1° | 11.4, 13.4, 13.4° | 5, 5, 5 cm | 14, 17, 17 cm |
| 2.5 to 5 mm | 4.5, 4.9, 5.2° | 11.5, 13.5, 13.6° | 5, 6, 6 cm | 12, 14, 14 cm |
| under 2.5 mm | 2.0, 2.3, 3.0° | 6.3, 8.2, 7.8° | 2, 2, 2 cm | 4, 5, 4 cm |

A held bough now gives less than before (8 degrees, not 12), by its stiffness, but at once.

## The other species

`wind::push_tests`, a stroke through the middle of up to 24 branches of each girth. Turn in degrees after 1/3 s and held 3 s. All five tests fail on the base (the first commit of this branch, 0 of 5 pass).

| Species | 40 to 120 mm | 15 to 40 mm | 5 to 15 mm |
|---|---|---|---|
| Norway spruce | 6.5, 7.4 | 7.7, 9.1 | 12.0, 14.2 |
| Scots pine | 5.0, 5.7 | 9.4, 10.9 | 13.0, 15.1 |
| Oregon white oak | 4.4, 5.5 | 10.9, 12.8 | 11.7, 13.9 |
| European beech | 5.4, 6.2 | 10.9, 12.8 | 12.5, 15.0 |
| Silver birch | 5.6, 6.5 | 11.6, 13.9 | 12.8, 15.1 |

A branch that bears no shoot, such as a dead stub on the trunk, stayed still in the first version of this change: three on the spruce, 10 mm and thicker, turned 0.5 degrees. The review found it. Of the 24 thickest on each species, every one past the tree's own limbs now turns 4.3 degrees or more in a stroke, and the median is 11 to 13. Fine shoots with none on them, up to 4 mm through, still bend as twigs of their branch.

Joints: each of those strokes checks every joint two limbs share while it is pushed, and fails past 1 mm. In wind 0.8 with a hand on the birch, 2,573 joints, the widest 0.000 mm open.

At rest again: a birch pushed in wind and let go is back at exactly its rest poses with every branch asleep.

## Wind

Limb choice, the limb of every run and leaf, the rest poses and the poses after 4 s of wind 0.8 are byte-identical to the base on the spruce, pine, oak, beech, birch and date palm.

A branch woken in strong wind starts 17 mm at the mean from where it was drawn (the birch, wind 0.8), for its bough's frame draws it a little too long or short asleep. In calm it starts exactly there.

## Cost

Solver step on this desk, native `ci` build, a brush held on the crown:

| Species | Before | After, mean and worst | Rows after (384 before) |
|---|---|---|---|
| Norway spruce | 0.10 ms | 3.17, 6.10 ms | 4,520 |
| Scots pine | 0.10 ms | 0.34, 0.48 ms | 416 |
| Oregon white oak | 0.10 ms | 0.18, 0.28 ms | 512 |
| European beech | 0.10 ms | 1.27, 2.11 ms | 1,859 |
| Silver birch | 0.10 ms | 0.96, 1.58 ms | 1,528 |

A tree at rest or in wind steps as before (0.08 ms). The forest, the package's `TreeMotion`, Three.js and Unreal keep 384 limbs and their step.

Live Studio on the final code (5bb000ce8, on master 7050f9883), headless Chromium on the RTX 3080, 1280 x 900, `Push branches` dragged and held. Main-thread work in a frame callback, the solver and the draw calls together:

| Species | 95th percentile, worst while dragging | Held, median |
|---|---|---|
| Norway spruce, before (d233ef532) | 1.3, 1.9 ms | 0.6 ms |
| Norway spruce, after | 8.1, 8.3 ms | 3.2 ms |
| Scots pine, after | 7.0, 8.0 ms | 2.4 ms |
| Oregon white oak, after | 2.7, 4.1 ms | 1.2 ms |
| European beech, after | 3.6, 3.8 ms | 1.2 ms |
| Silver birch, after | 3.1, 4.0 ms | 1.3 ms |

The page's frame callback came every 16.7 ms, 16.8 at worst, in every run. That is not the rate of pictures: the renderer skips a callback while the last frame is still on the card. Pictures counted on the spruce, a brush dragged to and fro for 4 s and then held, master 7050f9883 and this branch one after the other:

Being measured: matched pairs of both builds with nothing else on the card. First runs: on the spruce 57.8 and 56.9 a second before, 55.6 and 57.1 after, but 29 and 32 after when the card was slower. On the pine 46 before and 30 after. The card needs about 15 ms for a pine; the solver's extra 3 ms then takes the frame past 16.7 ms.

The phone layout (390 x 844, touch): `Push branches` chosen in the Motion sheet, then a finger dragged across a bough of the European beech it opens with. The bough bends and comes back. The other species were not pushed in that layout.

No page or console error in either layout. MergeFoundry's browser has no WebGPU adapter, so the proof ran in Playwright's headless Chromium. `live-studio.jpg` shows each species at rest and held, and the phone's beech. The pushed pine shows no stepped sleeves. Nine seconds after the release the thickest boughs still sway by a pixel or two.

The forest, 256 trees in a landscape with the wind blowing (`landscape-bench`, the same page and camera path on both builds, one run each, RTX 3080):

| | Before | After |
|---|---|---|
| Frames a second | 48.9 | 49.4 |
| Frame shown, median, 95th percentile | 16.7, 33.4 ms | 16.7, 33.4 ms |
| Wind on the processor, median, 95th percentile | 3.0, 4.1 ms | 2.9, 4.0 ms |
| All script work, median, 95th percentile | 4.4, 7.0 ms | 4.2, 7.1 ms |
| Frames over 50 ms | 27 | 29 |

The forest costs the same. Both runs log one console error, the same missing file (404).

## Unreal and the forest

They share the solver and keep its 384 limbs, so branches past those still ride their bough there. Their boughs get the two other changes: the hand's pace and the stiffness. A walking body (radius 0.45 m) on one limb, median turn after 1/3 s and after 3 s:

| Tree, limb radius | Push 1.5, before | after | Push 8, before | after |
|---|---|---|---|---|
| Spruce, 40 to 120 mm | 0.7, 10.8° | 4.2, 4.3° | 1.0, 16.3° | 9.2, 9.1° |
| Spruce, 15 to 40 mm | 0.9, 13.2° | 9.7, 10.5° | 1.3, 20.6° | 14.5, 16.0° |
| Oak, 40 to 120 mm | 0.9, 9.6° | 2.8, 3.0° | 1.3, 13.5° | 7.5, 7.6° |
| Oak, 15 to 40 mm | 2.0, 9.5° | 4.7, 5.1° | 3.0, 15.2° | 10.8, 11.4° |

"Before" in this table is master d0ce73dae. The plugin itself was not built or run.

## Tried and dropped

- Joining the pieces of a branch under one hinge. It repaired what #299 had cut, but stiffened the twigs inside a bent branch and changed the wind. The pine branch now draws a limb whole, so it was deleted.
- A least size of branch a brush may wake. It is a cap, and thin birch branches then stayed still.
- A hinge for every shoot, the finest too. Shoots of 2 to 5 mm through already turn 4 to 7 degrees at the median as twigs, and it took the spruce to 13,900 rows and 8.2 ms a step.
