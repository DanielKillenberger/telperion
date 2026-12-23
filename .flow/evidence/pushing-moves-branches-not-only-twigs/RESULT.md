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

In the Studio a brushed tree costs the page 1.3 to 4 ms a frame where master takes 0.6. Measured in the browser with the brush dragged to and fro for 4 s, then held, at 1280 x 900:

| Species | Limbs and woken branches, at most (384 before) | Script work a frame, dragging and held, median |
|---|---|---|
| Norway spruce | 3,382 | 3.4, 4.0 ms |
| Scots pine | 2,556 | 2.5, 3.0 ms |
| Oregon white oak | 1,169 | 1.3, 1.4 ms |
| European beech | 1,421 | 1.2, 1.3 ms |
| Silver birch | 1,177 | 1.3, 1.5 ms |

A frame takes one step of the solver, or two when it lasts a little over a sixtieth of a second. Master does the same. How often is not measured.

One step alone, native `ci` build, takes 0.10 ms before on each species. After, with the bench's own brush, the mean and worst are 3.17 and 6.10 ms on the spruce (4,520 rows), 0.34 and 0.48 on the pine (416), 0.18 and 0.28 on the oak (512), 1.27 and 2.11 on the beech (1,859), 0.96 and 1.58 on the birch (1,528). That brush stands elsewhere in the crown, so its rows differ from the browser's: on the pine it touched almost nothing, and its 0.34 ms says little about the Studio.

A tree at rest or in wind steps as before (0.08 ms). The forest, the package's `TreeMotion`, Three.js and Unreal keep 384 limbs and their step.

### Pictures a second

The renderer skips a frame while the last one is still on the card, so the page's frame callback, every 16.7 ms in every run, is not the rate of pictures. Pictures counted while the brush is dragged, and while it is held, master 7050f9883 and this branch in alternating pairs with the graphics lock held for the pair (RTX 3080, headless Chromium):

| | Master, dragging | Branch, dragging | Master, held | Branch, held |
|---|---|---|---|---|
| Norway spruce | 57.0, 57.8, 57.0 | 57.1, 57.0, 59.3 | 60.2, 60.2, 60.2 | 60.3, 59.6, 57.6 |
| Scots pine | 48.3, 30.7, 39.8 | 50.5, 49.1, 45.9 | 58.9, 38.3, 45.7 | 58.7, 59.2, 46.2 |

The first version of this change failed here: on the pine 28.3, 28.3 and 28.2 against master's 55.8, 50.3 and 54.3. A pine keeps the card busy for about 15 ms on both builds, and the solver ran before the card got its picture, so its 3 ms made every second frame late. Now a tree in motion is drawn first and stepped while the card works. The poses are one picture older, 17 ms, against the 100 ms in which a bough follows the hand.

A pine leaves this card about 2 ms of slack. A weaker card will still drop pictures on it, on master too, as master's own runs show when the desk was busy.

Unchanged, checked by logging every pose sent to the card and every picture: the first touch steps before its picture; let go, and with the wind stopped, the last picture shows the exact rest pose; a gap of 3 s, as in a hidden tab, goes on without a jump; a tree changed under the hand starts from its own rest pose.

### Tip against hand

One spruce bough close up, the hand moving 160 px down in 1.5 s, then held (`raw/push.mp4`, tip followed in the recording):

| Pixels moved | 0.5 s | 1.0 s | 1.5 s, hand stops | 3.0 s, held |
|---|---|---|---|---|
| Hand | 43 | 119 | 160 | 160 |
| Tip, before | 16 | 65 | 118 | 186 |
| Tip, after | 74 | 107 | 131 | 130 |

The bough no longer trails the hand. It stops at 82 % of this drag because the brush pushes with a fixed force that fades with distance, and does not grip.

### Layouts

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
