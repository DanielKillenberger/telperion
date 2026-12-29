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

- **R1** All twigs, needles and fruit that stand on 31 December of one year stand on 1 January of the next: every fruit that has not reached its time to fall, on the same twig, at the same size (host, 29 Dec 2026: "an evergreen losing a tenth of its foliage overnight is wrong"). The red test follows the tips by key on the trees of the table and fails today with 22 of 428. It asks for all of them, not for a share. A twig the winter really sheds may still go, if a rule of the species sheds it, over the winter and not at one moment (host).
- **R2** From New Year until it falls, no fruit and no twig changes its place of attachment (host). A shoot bears no fruit before it has flowered [inferred]. How far they move is measured and reported, without a limit for now (host). The red test is the spruce at phase 0.22 and 0.24.
- **R3** A tree that never fruits may change between New Year and bud burst, and only then. From the end of flowering to 31 December it stays equal to the byte (host). When the year's flowers open, they stand on the shoots they stand on today [inferred].
- **R4** [inferred] Fruit on old wood and along last year's shoots (`oldWoodFlowering`, `lateralFlowering`) also stays over New Year: the 12-year cherry goes from 2,260 organs to 1,580 today, 2,023 in the trial.
- **R5** [inferred] Cones with `persistence` keep their law: none is lost, doubled or moved at a New Year for a persistence between 0 and 3.
- **R6** [inferred] It holds when the tree is built at an age, when a session grows year by year, and for a tree cut in the autumn and seen in January.
- **R7** On a spruce of 100 years growth takes at most 5 % more time and at most 5 % more memory (host). If it needs more, ask.
- **R8** Seen live in the Studio and in three.js: a spruce with cones, a cherry and a crab apple in December, January and March, side by side.

## Boundaries

- No new row. How long fruit hangs is set by `fruitHang` and `persistence`.
- Which shoots flower, and how many, does not change.
- The growth law does not change: this is about what is drawn in the winter.
- No species branch.

## Decision Context

- Proposed: a shoot bears by the year its flower opened. Until this year's flowers open, the limbs that ended last year bear; from then on, this year's. The trial ran this rule too: in March the 12-year spruce keeps 306 of its 428 tips instead of 22. The rest is lost because the twigs themselves are laid anew when the buds open.
- **What the ways cost**, measured 29 Dec 2026 on the Norway spruce at year 99 (96,362 limb pieces, 86,406 with leaf, 4,128 of them ends; the session holds 21.2 MB; growing and laying the twigs peaks at 438 MB; year 100 takes 68 ms, the 99 before it 2.6 s):

  | Way | Memory | Of the session | Of the peak | Time |
  | --- | --- | --- | --- | --- |
  | Keep what all twigs were laid by | 6.9 MB | 33 % | 1.6 % | 2 ms |
  | Keep the tree from before the commit | 16.7 MB | 79 % | 3.8 % | 1 ms |
  | Commit the year when its buds open | none | 0 % | 0 % | none |
  | The same, and keep the ends' rows until their fruit falls | 0.33 MB | 1.6 % | 0.1 % | 2 ms |

- **Proposed, for the host to decide:** the last row. Until the buds open the tree is the one of last autumn, so R1 holds by itself.
- **At bud burst** today's law lays the twigs of last year's wood anew. Of those standing before it there stay, at 12 / 24 / 40 years: spruce 91 / 91 / 93 %, pine 76 / 86 / 88 %, cherry 74 / 83 / 87 %, birch 87 / 93 / 95 %.
- **The far cherry tip.** Its foot moves 3 cm. It stands on a side twig whose mother keeps its way within about 2 degrees, while the side twig itself turns by about 25 degrees and becomes 5 cm shorter. A twig is laid each year as if it had grown in that year's light and by that year's limb (here the light fell from 0.55 to 0.38), instead of keeping the way it once grew. Which of these turns it is not isolated. A limb that grows on also shortens its twigs, one of them from 0.69 to 0.49 m. Both are a fault of their own.
- The crab apple has no preset. R8 uses the series' `japanese-flowering-crabapple`, or a cherry with crab apple fruit if that tree is not there yet. Its numbers of today are unknown.
- The trial is a scratch patch outside the repository; nothing of it is kept as code.

## Open Questions

- For the host: which way (Decision Context), and what a session within a year shows in autumn. Today it already draws the coming year's shoots from the day after midsummer and hides them at New Year.
- For the host: may the twigs that today's law drops go at bud burst?
- Decided, 29 Dec 2026 (host): a year seen at one age stays as it is, from January before the growth to December after it.
