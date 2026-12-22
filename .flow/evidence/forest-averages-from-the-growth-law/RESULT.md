# Can the growth law grow trees at a coarser counting size? Result

22 Dec 2026, branch `prototype/growth-law-averages`, processor only (Ryzen 9 5950X, 16 cores, 32 threads). Species: oak, birch, beech, spruce.

## Verdict

**No, not while the tree grows.** With today's size nothing changes. At 1, 2 or 4 m the tree comes out wrong, or it comes out right and costs nearly as much as before.

- **What fails has a name: the yearly extension of a side bough, driven by the light at its own tip.** Boughs that share a cell while they are small do not stay there. Of the leaf such boughs bear at 50 years, 93 to 96 % hangs on boughs that have grown out of their 2 m cell since year 20 (table below). Each then needs its own place in the light. A count gives all of them one place.
- **What works: counting a tree after it has grown in full.** The picture then changes by at most 1.1 % in brightness at 1 m, 2.8 % at 2 m and 2.3 % at 4 m, over all 15 views. This saves no growth time.
- **The best counted growth found saves 1.5 times** (1 m, only in a tree's last 20 years) and is too dark from above by 6 to 8 %. To have a 10 km circle ready in ten minutes takes a factor of 500.
- **Growing every tree in full once, and keeping only its sums, needs no shortcut**: 51 minutes for a circle of 1 km radius, 3.5 days for 10 km, on all 32 threads.

## R1: nothing changes at today's size. Passes

- 16 trees of 12 presets: every artifact byte-equal to the untouched base (5cb422a82).
- The hectare's 400 trees, drawn through the new path with nothing counted: all 400 sums byte-equal to the earlier prototype's.
- The grower's own tests pass (224), with two new ones for the count. The full gate was not run, as asked.

## R2: one tree against its own full growth, 800 trees

200 seeds of each species at 25 and 50 years. Leaf error is the mean, with the mean size of the error in brackets. Time is this thread's own running time for the growth alone.

**At 50 years**

| way | cell | oak leaf % | birch leaf % | beech leaf % | spruce leaf % | height error m (mean size) | ms a tree: oak, birch, beech, spruce |
|---|---|---|---|---|---|---|---|
| in full | | 0 | 0 | 0 | 0 | 0 | 41, 89, 61, 440 |
| light cells only | 1 m | +37 (37) | +32 (32) | +33 (35) | +30 (30) | 0.7 to 3.1 | 45, 103, 60, 558 |
| | 2 m | +82 (82) | +74 (74) | +80 (80) | +79 (79) | 1.2 to 6.1 | 54, 133, 74, 773 |
| | 4 m | +162 (162) | +161 (161) | +172 (172) | +153 (153) | 1.7 to 8.8 | 68, 189, 113, 1070 |
| boughs counted every year | 1 m | -16 (17) | -28 (29) | -15 (24) | -37 (40) | 0.4 to 2.6 | 26, 33, 23, 36 |
| | 2 m | -23 (24) | -28 (32) | -23 (35) | +1 (68) | 0.7 to 2.4 | 20, 23, 18, 26 |
| | 4 m | -24 (28) | -29 (44) | -13 (52) | +88 (150) | 1.0 to 2.5 | 16, 17, 15, 21 |
| boughs counted in the last 20 years, every 5th | 1 m | -0.2 (0.9) | -1.5 (1.8) | +3.3 (13) | -0.7 (2.9) | 0.1 to 0.3 | 38, 74, 54, 251 |
| | 2 m | -1.8 (3.0) | -4.5 (5.5) | +0.1 (16) | +5.6 (12) | 0.3 to 0.6 | 33, 57, 46, 171 |
| | 4 m | -9.5 (11) | -14 (16) | -4.3 (23) | +23 (38) | 0.5 to 1.3 | 24, 41, 40, 92 |

**At 25 years** every way fails, the last one too, because its 20 years begin at year 5: leaf -5 to -32 % at 1 m, -11 to -32 % at 2 m, -14 to -27 % at 4 m. Light cells alone give +35 to +58 % at 1 m and up to +409 % at 4 m.

- **Crown width** at 50 years, last 20 years counted: mean size of the error 0.04 to 0.21 m at 1 m, 0.10 to 0.42 m at 2 m, 0.46 to 0.93 m at 4 m. Counted every year: 0.8 to 2.2 m, 1.3 to 2.8 m, 1.7 to 3.7 m.
- **Leaf area per cell** at 50 years, last 20 years counted: 17 to 32 % of the leaf hangs in another cell of the counting size.
- **Spread between seeds** (last 20 years, 1 m, 50 years): 0.95 to 1.01 of the full trees' for height and 0.98 to 1.00 for leaf. It is wrong elsewhere: at 4 m, counted every year, spruce leaf varies 40 times too much, because one bough with a high count can become a limb and take all its copies along.
- **How close any average could come.** Redraw only the boughs under 1, 2 or 4 m and leave the light alone: leaf moves by 0.5 to 3.9 % (beech 9 to 11 %), height by 0.05 to 0.4 m. Another seed moves leaf by 8 to 23 %. So small boughs matter little to the tree, once it is known which ones stay small.

### The light cell

The 0.5 m cell is part of the law, not a step size. A finer cell (0.25 m) gives 20 to 40 % less leaf, a coarser one always more, and no size gives a settled answer. A coarse cell mixes lit and shaded leaves, and mean light feeds a tree better than the uneven light it stands for. It also saves no time, because the tree grows larger. Light is only 25 % of the growth time for the broadleaves and 6 % for spruce.

### The rule that does not move to counts

I followed the boughs that one count would hold, from the year they share a 2 m cell on one axis to year 50 (20 seeds, spruce 6):

| from year 20 | oak | birch | beech | spruce |
|---|---|---|---|---|
| boughs in one count | 3.2 | 4.3 | 6.3 | 9.1 |
| still alive at 50 | 81 % | 45 % | 17 % | 81 % |
| leaf at 50 on boughs that outgrew the cell | 96 % | 95 % | 93 % | 96 % |
| largest one's share of the leaf, then and at 50 | 51, 55 % | 42, 46 % | 44, 64 % | 15, 15 % |
| the largest then is the largest at 50 | 67 % | 46 % | 38 % | 24 % |

- **It corrects what I reported on the way.** I had said that a few boughs win and take the space. That holds for beech. In oak and spruce most boughs of a count live on, and the main fault is that they all become limbs with places of their own.
- **Which boughs will die or lead cannot be read from their present size**, as the last row shows.
- **Ways tried against it** (6 to 20 seeds): count only boughs settled for 5, 10 or 20 years; only those the law's own next steps keep short; only with others that will grow about as long; start at year 20, 30 or 40. Each gives the right tree or a faster one. Settled for 20 years at 2 m, for example, leaf is right within 1 % (beech 8 %), and the time is the full tree's.
- **Counting once and growing on is nearly right.** Counted at year 40, then grown ten years by the counted law: leaf within 1 % at 1 and 2 m, 3 to 8 % off at 4 m. So the law does act correctly on a count while its boughs are still small.
- **Not built: a counted bough that splits into its copies when it leaves the cell.** It could repair the places, not the cost. At 50 years, merging every bough born on one axis, in one 4 m cell, within 5 years leaves only 1.4 to 4.3 times fewer segments.
- **Not built: a class grown from mean draws.** Boughs with internodes of different years have no common shape to average.

## R3: a hectare of counted trees against 400 trees grown in full

Ages 22 to 55, the same seeds and places. Each tree was grown alone, as in the earlier prototype. So the full hectare holds 17.5 m2 of leaf on a m2 of ground.

| | leaf, whole hectare | wood | leaf by height: 0-4, 4-8, 8-12, 12-16, 16-20 m | spread over 20 m plots, same layers | leaf in 8 m cells of ground, rms |
|---|---|---|---|---|---|
| last 20 years, 1 m | -2.2 % | -2.3 % | +4, -3, -7, -7, -8 % | +28, +22, +6, -9, -8 % | 9 % |
| last 20 years, 2 m | -5.7 % | -4.8 % | +8, -8, -16, -9, -4 % | +108, +33, -11, -9, -19 % | 17 % |
| last 20 years, 4 m | -7.6 % | -6.0 % | +20, -13, -27, -20, +35 % | +452, +89, -14, -13, +47 % | 52 % |
| every year, 1 m | -24 % | -27 % | +5, -28, -43, -57, -80 % | +267, -7, -42, -55, -74 % | 46 % |
| every year, 2 m | -8 % | -12 % | +31, -20, -27, -10, -50 % | +616, +128, +88, +72, -34 % | 71 % |
| every year, 4 m | +65 % | +59 % | +283, -16, -27, +102, +78 % | +7367, +88, +20, +861, +145 % | 485 % |
| grown in full, then counted, 1 m | +1.6 % | +0.3 % | not read | not read | 3 % |
| grown in full, then counted, 2 m | +3.3 % | +0.7 % | not read | not read | 5 % |
| grown in full, then counted, 4 m | +2.8 % | +0.8 % | not read | not read | 9 % |

- Wood by layer follows leaf: +1, -2, -7, -6, -7 % for the last 20 years at 1 m.
- Both the mean and the spread fail for everything counted during growth: leaf mostly moves down the crown, and the lowest layer becomes too uneven.
- One of the 400 trees, a spruce of 24 years, died in the 4 m, last 20 years way.

**Against the ray tracer**, 15 views, sums at the cell nearest a pixel, mean and worst size of the error:

| | cover | brightness |
|---|---|---|
| full trees | 0.016, 0.032 | 2.5 %, 4.2 % |
| last 20 years, 1 m | 0.007, 0.019 | 3.6 %, 11 % |
| last 20 years, 2 m | 0.024, 0.060 | 6.1 %, 17 % |
| last 20 years, 4 m | 0.045, 0.119 | 10 %, 23 % |
| every year, 1 / 2 / 4 m | 0.091 / 0.100 / 0.089 | 10 / 13 / 15 %, worst 25 / 28 / 32 % |

The smaller cover error at 1 m is luck: two errors of opposite sign.

## R4: cost

400 trees, growing, drawing the twigs and summing, on all 32 threads for a few seconds, beside other light work. The circle's radius is given; 400 trees a hectare.

| way | 400 trees | 1 km circle (125,664 trees) | 10 km circle (12.57 million) |
|---|---|---|---|
| **every tree in full, once** | 9.5 and 9.8 s | **51 min** | **3.5 days** |
| last 20 years, 1 m | 6.3 s | 33 min | 2.3 days |
| last 20 years, 2 m | 4.6 s | 24 min | 1.7 days |
| last 20 years, 4 m | 3.7 s | 19 min | 1.3 days |
| every year, 1 m | 3.4 s | 18 min | 1.2 days |
| every year, 4 m | 12 s: one runaway tree holds up the rest | | |

- **Your estimate was minutes and half a day to three days.** It is 51 minutes and 3.5 days with today's code.
- **Growth is only a quarter of it.** On 32 threads: growth 24 %, drawing twigs and leaves 42 %, summing 34 %. If the last two were free, 10 km would take about 20 hours. That is a bound, not a measurement.
- On 4 threads the same 400 trees take 33 s. From 16 to 32 threads the gain is only 11 to 9.6 s.

**Stored size of the sums**, 124 bytes a filled cell without its index. A hectare fills 608,121 cells at 0.5 m, 102,568 at 1 m, 16,696 at 2 m, 2,568 at 4 m, 396 at 8 m.

| | 1 km | 10 km |
|---|---|---|
| one fixed eye, cells no wider than a pixel, 0.5 m at least | 24 GB | 65 GB |
| the same, no wider than half a pixel | 24 GB | 235 GB |
| an eye that moves: every level from 0.5 m up, everywhere | 29 GB | 2,845 GB |
| every level from 1 m up | 5 GB | 476 GB |
| every level from 2 m up | 0.8 GB | 77 GB |

Nothing here is compressed.

## R5: which size serves which distance

The bar is a step under one pixel and 5 % in brightness. A pixel is 0.35 m at 400 m, 1.4 m at 1,600 m and 2.8 m at 3,200 m. Both stands are drawn from their sums at the cell nearest a pixel, and brightness is the mean over the stand.

| | brightness step: low (5 deg), 30 deg, from above | leaf moves by (rms) | serves |
|---|---|---|---|
| last 20 years, 1 m | -3 to +3 %, -1 to -7 %, -6 to -8 % | 0.35 m | **no distance from every angle**; from 5 deg at all distances, from 30 deg up to 1,600 m |
| last 20 years, 2 m | -7 to +1 %, -3 to -11 %, -11 to -13 % | 0.8 m | none |
| last 20 years, 4 m | -9 to +2 %, -7 to -14 %, -20 to -22 % | 1.5 m | none |
| every year, any size | up to -10 %, -20 %, -33 % | | none |
| grown in full, then counted, 1 m | within 1.1 % | 0.2 m | from about 250 m |
| grown in full, then counted, 2 m | within 2.8 % | 0.6 m | from about 700 m |
| grown in full, then counted, 4 m | within 2.3 % | 1.7 m | from about 2,000 m |

- The distances in the last three rows are where the leaf shift equals one pixel. The first lies between the 200 and 400 m views.
- **Single pixels still change more than the mean**: 11 to 13 % rms at 400 m and 4 to 5 % at 1,600 m for the 1 m row. Over patches of 8 by 8 pixels it is 3 % at 400 m.
- Motion was not looked at, so whether a step of this size is seen while moving is unknown.

## For the owner: one tree for a class

This is close to a stand-in, so it is kept apart. In every class of n trees of one species and like age, one is drawn, and its sum is put at each member's own place. It is read only over cells wider than a crown. The error is against the same 400 trees grown in full, over 20 draws.

| trees a class | grown of 400 | leaf of the hectare: rms, worst | leaf in 8 m cells, rms | in 48 m cells | leaf by height layer | growth, drawing and summing, 10 km |
|---|---|---|---|---|---|---|
| 2 | 200 | 1.0, 2.4 % | 13 % | 3 % | 1.8 % | 1.8 days |
| 5 | 80 | 2.1, 4.3 % | 15 % | 3 % | 3.3 % | 17 h |
| 10 | 40 | 2.6, 5.9 % | 16 % | 4 % | 4.7 % | 8 h |
| 25 | 16 | 4.2, 9.9 % | 18 % | 6 % | 7.4 % | 3.4 h |
| 50 | 8 | 12, 22 % | 24 % | 13 % | 14 % | 1.7 h |
| 100 | 4 | 29, 54 % | 43 % | 30 % | 30 % | 50 min |

- The last column divides the full cost by n. It is not measured, and it leaves out adding each tree's sum, which took 76 ms for 400 trees.
- The stand's brightness from 3,200 m moves by -12 to +7 % at 10 trees a class and by -4 to +40 % at 25 (three draws each). **It misses the 5 % bar.**
- At 10 km a pixel is 8.6 m wide and holds three trees. So a class gives each pixel the wrong trees whatever its size: 13 to 18 % off in leaf for 2 to 25 trees a class.
- The honest alternative, every tree by the law with counted boughs, takes 1.3 to 2.3 days for 10 km and misses the bar as well.

**The question for the owner:** may one grown tree stand for its class at all? My recommendation is no. The error is above the bar, and growing every tree once gives the true forest for days of one machine's time.

## Moorcroft, Hurtt and Pacala (2001)

I had the full paper, from the copy in the ICTP 2009 workshop notes. I read its scaling section, the evaluation, and the parts of the model section quoted here. I did not read the results for South America closely, nor the appendices, which are in a separate archive.

- **It averages plants, not shapes.** A plant is two numbers, its structural and its active biomass (p. 562). "Horizontal positions are not specified" inside a gap (p. 562). Height and diameter follow "data-defined allometries" (p. 564), which is what the owner rules out.
- **It is a first-order average.** Growth is taken at the mean light of gaps of one age, "neglecting second and higher order terms" (p. 570).
- **One mean light profile fails there too.** The paper shows that averaging the light between gaps gives too little regrowth and too little biomass (p. 568). It mends this by keeping the age of each gap apart.
- **How well it holds.** The average follows the centre of ten runs of 25 gaps, over 200 years, at six sites (p. 571-572). This is shown in figures; I found no error number.
- **For us:** it supports counting whole trees by class for forest totals. It says nothing about a bough's place in a crown, which is what fails here.

The method used here, one real member that carries a count, is known as super-individuals (Scheffer and others, 1995). I did not read that paper, nor Parry and Evans (2008), beyond what a web search gave of their abstracts. Parry and Evans report that it changed the dynamics of a model in which individuals compete in space, which fits what is measured here.

## Not measured

- Trees that shade each other. Every tree grew alone, so a closed forest costs more and looks different.
- Other species, and ages over 55 years.
- Motion, a live page, the graphics card.
- A 10 km run. It is worked out from 400 trees.
- Wind, seasons, and compressed sums.
- Flowers of a counted bough: they are drawn once, not for its copies.

## What is on the branch

- `crates/telperion-core/src/pipeline/grow/counted.rs` and `counted/`: the counting size, the count, and the race measurement. It is off unless asked for.
- `crates/telperion-core/src/mesh_counted.rs`: a counted tree drawn, with where each part hangs again.
- `crates/telperion-core/examples/forest_averages/`: R2.
- `crates/telperion-render/examples/forest_sums/`: `counted.rs`, `layers.rs`, `step.rs` for R3 to R5.

```
forest_averages seeds <species> 200 4 <csv>              R2, 800 trees
forest_averages race | once | cells | boughs             the rule, one count, the floor, the ways
forest_sums counted 20 20 <dir> <m> <years> <every> <threads>
forest_sums layers | step | look | classes               R3, R5, the ray tracer, classes
```
