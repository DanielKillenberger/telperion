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

- **Decided** (host, 29 Dec 2026): the last row. "The third way is clearly the best: the cause goes away instead of being covered." Until the buds open the tree is the one of last autumn, so R1 holds by itself. Growing again from seed is fine if the page keeps the tree it has until the new one is ready, with no halt over 100 ms, and no shipped preset takes over 3 seconds.
- **Decided** (host, 29 Dec 2026): the twigs that today's law drops may go at bud burst. That they go in one moment, and that a twig is laid out anew, is `a-twig-keeps-the-way-it-once-grew`.
- **At bud burst** today's law lays the twigs of last year's wood anew. Of those standing before it there stay, at 12 / 24 / 40 years: spruce 91 / 91 / 93 %, pine 76 / 86 / 88 %, cherry 74 / 83 / 87 %, birch 87 / 93 / 95 %.
- **The far cherry tip.** Its foot moves 3 cm. It stands on a side twig whose mother keeps its way within about 2 degrees, while the side twig itself turns by about 25 degrees and becomes 5 cm shorter. A twig is laid each year as if it had grown in that year's light and by that year's limb (here the light fell from 0.55 to 0.38), instead of keeping the way it once grew. Which of these turns it is not isolated. A limb that grows on also shortens its twigs, one of them from 0.69 to 0.49 m. Both are a fault of their own.
- The crab apple has no preset. R8 uses the series' `japanese-flowering-crabapple`, or a cherry with crab apple fruit if that tree is not there yet. Its numbers of today are unknown.
- The trial is a scratch patch outside the repository; nothing of it is kept as code.

## What was built

- **A year is grown when its buds open** (`pipeline/grow/budburst.rs`). It is the one calendar: how many years a tree of an age has grown, in which year it last flowered, and how old its wood is. The build, the sessions, a cut, the forest's trees, fruit that stays for years and a palm's fronds all ask it. The buds count as closed until a new shoot has 1 % of its length.
- **Fruit that outlasts bud burst** hangs on the wood it grew on until it falls or this year's flowers open (`pipeline/grow/autumn.rs`). Only a tree that fruits so late keeps that wood.
- **Bare boughs stand as the leaves bent them** until the next leaves come. They used to rise by up to 12 mm at New Year, and one birch tip in 434 went with it.
- **Playing the last year grows the tree again from seed**, since the tree on show is a spring ahead.
- Growing a tree in, and stepping years in C and Unreal, still shows a year's shoots all year long, as before.

### Measured

- **New Year** at 12 years: spruce 428, pine 93, cherry 220 and beech 1,212 flowering tips, all kept, none moved. Leaves and organs are equal.
- **31 December to bud burst**, tips kept and how far they move:

  | Tree | Kept | Median | Farthest |
  | --- | --- | --- | --- |
  | Norway spruce, 12 years | 422 of 428 | 1.4 cm | 7.3 cm |
  | Norway spruce, 24 | 2,653 of 2,710 | 2.7 cm | 17.8 cm |
  | Scots pine, 24 | 346 of 371 | 1.8 cm | 7.9 cm |
  | Yoshino cherry, 24 | 724 of 761 | 0.2 cm | 2.8 cm |
  | Silver birch, 24 | 434 of 434 | 0.1 cm | 1.0 cm |

- **R7**, the 100-year spruce with cones: the session holds 21.5 MB and 0.60 MB more (2.8 %), counted by the memory its lists take and not by what they hold. A whole build takes 3.45 s against 3.48 s and its peak is no higher, both within the spread of the runs. Two years, one of which it remembers, take 153 to 160 ms against 144 to 154.
- **Growing again in the browser**, in the Studio's worker up to the first new tree, on an Apple M3 Max: date palm 74 ms, oak 169, birch 188, cherry 212, beech 217, willow 301, maple 357, spruce 576, pine 705, Laurelin 811, Telperion 977. In the Studio itself the longest time between two frames is 93 ms (Telperion; spruce 80, Laurelin 85, all others under 70), 92 ms for a spruce with cones. The page is never empty.
- The eleven named trees at their whole ages are the same to the byte. At 24 years each is also the same at six times from bud burst to the end of December (0.3 to 0.98 of the year), and differs before bud burst, as it should.
- The Wasm grew by 15 KB, to 1,946,835 of 2,000,000 bytes.

- **Seen live** in the MergeFoundry browser, WebGPU: spruce with cones, cherry and a cherry with crab apple's fruit in three.js on 31 December, 1 January, in February and in March; the year of the spruce and of the crab apple cherry played in the Studio; the forest page growing to year 50.

### Known gaps

- At bud burst some twigs still go in one moment, with the fruit on them.
- A twig at an end is laid out anew once last year's fruit has fallen or this year's flowers open.
- A year seen at one whole age still runs from January before its growth to December after it (host).
- A cut made in autumn gives the limbs it met this year's twigs in spring.
- Bark brightness still steps at New Year on a leafless tree: last summer's leaves shade it until then. It did before.
- `telperion_session_build_mesh` refuses an autumn or winter day whose next spring the session has grown. `telperion_session_build_seasonal_mesh` takes it.
- A year's new prickles appear at bud burst, about 1 mm long, rather than growing from nothing: that law is left as it is (host).
- A tree whose birthday is in winter, grown in, ends with a year of wood more than the one built at that age. No preset has such a birthday.
- A species that flowered before its buds open would show the change at bud burst with its flowers on. No preset does.

### Review, round 1

Four blockers and four weaker points, all of them real. The four blockers were each seen to fail in a test first.

- A birthday in winter was refused at the end of its own year, new shoots jumped to their full length the day after a birthday in spring, a cone was a year younger in a session than in a build, and fruit that fell in the first days after bud burst was forgotten. All four had one cause: four places worked out the year each in its own way. The calendar above replaces them.
- Swept: 1,200 settings of `displayPhase`, `seasonAdvance`, `budburst` and `opens` over three years in steps of three days: springs come one at a time, wood and flowers age as time goes, no shoot jumps. And a young spruce played through two years at 24 of them is, at each of 11 dates, the tree built for that date.
- Seen live in the MergeFoundry browser: the Studio plays the last year of a 12-year spruce with `displayPhase` 0.5 and `seasonAdvance` 0.5 to its end, refuses no month, and no frame takes longer than 36 ms.
- The lists of last autumn's wood took up to twice the memory they filled. They take what they need.
- The two tests that promised less than before promise it again: a winter crown stands on a limb that grows on in summer, and the first basal sprout does not move the trunk or a fork of the winter's tree, at 1 and 20 times the size.
- The Unreal check asks for the autumn after the summer its session has grown. It was not run here.

### Joined with the twigs that differ in strength

`twigs-differ-in-strength-and-show-their-joints` draws how long a shoot comes out from the light half its length ahead, its rise and how far it stands out of the crown. All three change when the buds open, and a twig with last year's cone on it would have changed its length by up to a third in one day.

- **Last autumn's wood keeps the length each shoot off a limb came out with**, in metres, one 32-bit number a shoot. Its width follows from it. So what a shoot drew in summer holds until its fruit falls.
- **Keeping last summer's light instead** takes 219 KB on the 100-year spruce and leaves lengths up to 5 % off, for the limb has also moved. The lengths take 37 KB and are at most 0.11 % off.
- **R7 now**: the session holds 0.64 MB more (2.9 %), and the two years of which it remembers one take 165 to 167 ms against 147 to 149 without; a whole build takes over 3 seconds.
- **From 31 December to bud burst**, on the twigs that bear fruit or may (spruce of 12 and 24 years, birch 12, cherry 24, beech 12): a shoot off a limb changes its length by at most 0.11 %, a fork off it by at most 6.5 %, and no width by more than 1.9 %.
- Still open: a fork leads by how upright it stands, and leans a little when its limb does; that is the 6.5 %. A limb that bore no fruit has its shoots drawn anew at bud burst, up to 40 % longer or shorter on the beech. So have the limbs a cut meets in spring while last year's fruit still hangs.

- **Found while joining: a young tree lost height on the day its buds opened**, 194 of 576 by more than 0.3 %, the worst by 40 %. Its topmost twigs were laid anew then.

### A tree keeps its height when its buds open

- **Every limb keeps what its twigs were laid by last summer** until its new shoots have their length, or its fruit has fallen where that is later: how long each shoot came out, how many there are, whether the limb ended, its wood, its light and that light's direction. `Bore` holds it in 20 bytes a limb, found by the limb's place in the arena, which a year and a cut only close up (`Autumn::follow`).
- **The bar (host, 30 Dec 2026): 2 of 100 trees may stand lower by more than 0.3 %, none by 2 %**, for a limb may bend a little under what grows on it. It is 7 of 576, the worst by 1.2 % (`a_young_tree_keeps_its_height_when_its_buds_open`).
- **A cut in spring** meets the twigs as they hang then (`Setting::keeps`). It had met them as they would hang in summer, and a cherry, whose birthday is in spring, lost a fifth of the leaves near the saw. What the saw took stays away: a cut settles which twigs the tree has until the next buds open (`Autumn::cut`).
- **A mesh for the whole year** (`telperion_session_build_seasonal_mesh`) has its twigs as they stand on the day it is asked for, so a cherry asked for on its birthday has last summer's.
- **It ends for all twigs of a tree in one moment**, about nine weeks after the buds open: every new shoot has its length on the same day. Spreading it would need a rule of its own, so it was left.
- **Cost, 100-year spruce:** 1.6 MB more than the fruit's memory alone (7.4 %; host's limit 8 %), and about 65 ms on a build of 2.7 s.
- **A forest that steps its trees year by year** would have worked out each summer for nothing, 4.8 s in place of 2.7. `GrowthSession::step_to` keeps a summer only where the day asked for is in spring, and refuses to draw a spring day it kept nothing for.
- **Two older tests ask differently** (host, 30 Dec 2026), for each expected what this rule changes. A spruce's drawn runs in late spring are held against summer's once its new shoots have their length; until then its old wood bears 897 twigs, all of them of the 915 it had in winter. And the leaves of the whole year's mesh are counted from a mesh of midsummer; the cherry's of its birthday has 1,310 against 1,308.
- **How many shoots a limb counts.** A limb is one year's wood and carries at most some 2,500 shoots at the ends of the rows, so the packed count of 32,767 limits no tree. This is worked out from the code, not counted on grown trees; a wider row range has to check it again (host, 30 Dec 2026).
- What this only puts off, and the two other rules that were tried, are in `a-twig-keeps-the-way-it-once-grew`.

## Open Questions

None.
