---
id: fruit-stays-on-the-tree-through-the-winter
title: Fruit stays on the tree through the winter
after: [a-cone-s-scales-stand-along-its-axis-and-stay-for-years]
---

## Goal

A spruce keeps its cones over the winter, and a crab apple its fruit. Today about nine in ten disappear between 31 December and 1 January. In March, when the buds open, last year's ripe fruit appears again, on shoots that did not exist when it grew. The last fruit of the year should hang where it grew until it falls.

Host, 29 Dec 2026: "A spruce without its cones in January is plainly wrong. … what stands on the tree at New Year must still stand there the day after, for cones, cherries and crab apples".

## The cause

Checked in the code of `f92a45908` and by a trial change.

- Flowers and fruit stand only on twigs of a limb that **ends**: `bloom: if limb.ends …` (`pipeline/grow/twigs.rs`, `Crown::lay`). `bearing` in the same file sets `ends` to "no living child".
- The whole growth of a year is committed at its start. Until the buds open it is hidden (`flush_hidden`, `pipeline/grow/convert.rs`), but it already counts as a child. So on 1 January last year's shoots no longer end, and the new ones, which do, are not drawn.
- **Trial:** a child that is not drawn does not count. The flowering tips of 1 January come back, as the table shows.
- **The jump in March** has the same root: once the new shoots show, they are the ends, and they take the fruit's stage from the calendar although they never flowered.

Flowering tips, all tips flowering, one flower each, `lasts` 0.05, fruit ripening 0.6 and hanging 0.4. "Kept" are tips of 31 December found again by their key.

| Tree | 31 Dec | 1 Jan today | kept today | 1 Jan, trial | kept, trial |
| --- | --- | --- | --- | --- | --- |
| Norway spruce, 12 years | 428 | 22 | 22 | 426 | 399 |
| Norway spruce, 24 | 2,710 | 343 | 337 | 2,709 | 2,595 |
| Scots pine, 12 | 93 | 9 | 9 | 75 | 70 |
| Scots pine, 24 | 371 | 73 | 72 | 328 | 310 |
| Yoshino cherry, 12 | 220 | 30 | 30 | 200 | 198 |
| Yoshino cherry, 24 | 761 | 153 | 144 | 716 | 703 |
| Silver birch, 24 | 434 | 141 | 134 | 421 | 400 |

In March, at phase 0.24, the 12-year spruce bears fruit on 407 tips today, 22 of them old ones.

The earlier counts, 438 of 4,350 for the spruce with cones and 308 of 565 for the cherry, compare January with April of the same age. They show the same fault, but not the day after New Year.

**The trial does not keep them all: 4 to 25 % are still lost**, most on the young pine. Likely, not yet checked: with the year's commit old leafy shoots are dropped and light and length change, so a limb gets fewer or other twigs. The number of all twigs falls too, with or without fruit: 2,006 to 1,830 on the 12-year spruce, 1,897 in the trial.

## Acceptance Criteria

- **R1** From 31 December of one year to 1 January of the next every fruit that has not reached its time to fall is still there, on the same twig, at the same size. The red test follows the tips by key on the trees of the table and fails today with 22 of 428. It asks for all of them, not for a share.
- **R2** [inferred] From New Year until it falls, no fruit moves to another shoot. A shoot bears no fruit before it has flowered. The red test is the spruce at phase 0.22 and 0.24.
- **R3** [inferred] When the year's flowers open, they stand on the shoots they stand on today. From the end of flowering to 31 December the tree is the same to the byte. So is a tree that never fruits, unless the host decides that all twigs stay over New Year (Open Questions).
- **R4** [inferred] Fruit on old wood and along last year's shoots (`oldWoodFlowering`, `lateralFlowering`) also stays over New Year: the 12-year cherry goes from 2,260 organs to 1,580 today, 2,023 in the trial.
- **R5** [inferred] Cones with `persistence` keep their law: none is lost, doubled or moved at a New Year for a persistence between 0 and 3.
- **R6** [inferred] It holds when the tree is built at an age, when a session grows year by year, and for a tree cut in the autumn and seen in January.
- **R7** [inferred] Growth time and memory are measured on a spruce of 100 years, before and after.
- **R8** Seen live in the Studio and in three.js: a spruce with cones, a cherry and a crab apple in December, January and March, side by side.

## Boundaries

- No new row. How long fruit hangs is set by `fruitHang` and `persistence`.
- Which shoots flower, and how many, does not change.
- The growth law does not change: this is about what is drawn in the winter.
- No species branch.

## Decision Context

- Proposed: a shoot bears by the year its flower opened. Until this year's flowers open, the limbs that ended last year bear; from then on, this year's. The trial ran this rule too: in March the 12-year spruce keeps 306 of its 428 tips instead of 22. The rest is lost because the twigs themselves are laid anew when the buds open.
- To keep every fruit, the twigs of last year must therefore be laid in winter as they were laid in the autumn. Two ways, neither tried: keep what they were laid by, as `Unfolded` (`pipeline/grow/unfolded.rs`) already does for a tree cut in its year; or take the light, leaf and shoot count from before the commit.
- The crab apple has no preset. R8 uses the series' `japanese-flowering-crabapple`, or a cherry with crab apple fruit if that tree is not there yet. Its numbers of today are unknown.
- The trial is a scratch patch outside the repository; nothing of it is kept as code.

## Open Questions

- For the host: about a tenth of all twigs also go at New Year, with their needles, on every tree. Should this spec keep them too? It is the same cause and would make R1 follow by itself, but it changes the winter picture of every tree. I recommend yes.
- For the host: a year seen at one age runs from January, before the year's growth, to December, after it. Someone who turns the date in the Studio from December on to January goes back a year. With the trial the crown is as full of fruit as before, but it is last year's crown. I would leave this as it is.
- How far may a fruit move at New Year? Its limb thickens and sags anew: half of the 12-year spruce's tips move by less than 3 cm, the farthest by 9 cm. In the trial one cherry tip moves by 31 cm; not looked into.
