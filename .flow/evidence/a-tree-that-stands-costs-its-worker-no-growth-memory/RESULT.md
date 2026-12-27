# A tree that stands costs its worker no growth memory: result

Measured 27 Dec 2026, first on a MacBook that three other workers shared (load 15 to 27; headless Chromium on Metal, 1920x1080, base 087aa58b9), then on the owner's desk (Linux, headless Chromium on Vulkan, 1920x1080, base 256db10a1), where other work ran beside it, so its times are rough. R1, R2, R3, R5, R6 and R7 hold. **R4 is missed:** 2,292 and 2,032 MiB against 1,536. `a-growing-tree-needs-a-fraction-of-today-s-memory` lands after this and has to prove R4 on the desk.

## R1: what a kept session is made of

All 1,024 trees of the landscape, grown natively under their neighbours, MiB:

| part | room taken | in use |
|---|---|---|
| segments | 2,503 | 1,744 (1,440 of living wood) |
| cohorts of shoots | 379 | 379 |
| creep strain | 154 | |
| light | 37 | |
| density | 37 | |
| the rest | 3 | |
| **all** | **3,112**, 3.0 a tree | |

A spruce takes 4.8, a birch 1.1, an oak 0.5, a beech 0.45. The 602 spruces hold 91 %.

Who reads it once the tree stands: its last pack, once; `refineHero`, whenever the camera comes near; growing on, which the page never asks; leaving the forest, which only frees it.

## R2: grown again from its seed

The pool keeps each tree's family and each year's neighbour crowns, 19 MiB of JavaScript for all, and no session. A tree asked for again takes the same years again. Every 26th tree of the valley (40, ages 13 to 65), Wasm in Node, one thread, under one made-up neighbour, ms:

| | median | longest |
|---|---|---|
| growing it again to its age | 73 | 807 |
| the ten years after that, as before | 61 | 444 |

In the page at 64 trees, a near tree's full mesh took its worker 228 to 261 ms at the median and 1.0 s at most; now 286 to 341 ms and 1.9 s.

## A near tree asked for again and again

A tree is grown again each time its full mesh is asked for, and it is asked for often: the renderer keeps 16 near trees, the page asks for any tree over 110 pixels, and one that lost its place is asked for anew. Simulated on the owner's desk, 27 Dec 2026, without the card: the 1,024 trees at their own sizes and places, the renderer's rules for near trees, 12 workers, and each tour tree's growing and refining time measured in Node (147 trees, four processes at once on a shared machine, so the times run high).

- Three rounds of the tour (78 s) ask about 650 times for 147 trees, one of them up to 12 times, most often one round (26 s) later. Turning round on the spot, once in 8 s, asks about 900 times a minute for 104. Standing still asks once for each. Master asks as often and refines each time; only the growing is new.
- Growing again adds 30 % to the workers' time on the tour (306 s of work for 232). A spruce of 67 years takes longest, 1.5 s to grow beside 2.0 s to refine.
- The trees do not come clearly later, because a tree grown again goes to the freest worker and no longer queues at its own. Of the 16 nearest trees, on average so many were still missing, with the times as measured and at 0.55 of them (nearer to what the page took):

| | master, 0.55 | now, 0.55 | master, as measured | now, as measured |
|---|---|---|---|---|
| tour | 1.11 | 1.27 | 3.26 | 2.67 |
| turning round | 3.28 | 2.98 | 6.68 | 4.89 |
| looking left and right | 0.96 | 0.93 | 1.48 | 1.55 |
| pacing 40 m | 0.25 | 0.21 | 0.39 | 0.29 |
| walking on, 10 m/s | 0.54 | 0.51 | 1.48 | 0.88 |

No repair was built. Keeping the last few sessions in each worker was simulated: 2 to 8 a worker save a sixth to a quarter of the added work on the tour, and only 16 a worker save most of it (19 s left of 67). That holds all 147 trees, about 270 MiB by R1's sizes. Keeping their full meshes takes 1.3 GB. This is a simulation: the page's frames and memory are not in it. The live check (R7) shows near trees coming in motion, not how late each comes.

## R3: workers end

A worker that held growing trees ends with the last of them, and one starts when work comes. 12 planting runs at 1,024 trees, 20 trees each: the longest script of any picture was 9.6 ms, none over 33 (master, three runs: 7.7). Of the 16 near trees wanted after a jump of the camera, 4 to 14 had come within 12 s (mean 8.6), on master 6 to 14 (mean 8.7): this Mac is too uneven to show a small difference. `tests/browser/landscape-near.mjs`.

Those runs timed the page's tick and the placing of a tree, not the starting and ending of workers, which happens on the same thread between ticks. Measured apart on the owner's desk, in a page without the forest: 24 workers that had grown trees of 40 years each took at most 0.2 ms to start and 0.1 ms to end, and the thread was never held longer than 12 ms. `landscape-near.mjs` now reports both while planting.

On the desk, with both timed: 12 rounds of 20 trees in one opened page of 1,024 (`VIEWS=plant,plant,…`), after one run in a page of its own. The longest script of any picture was 8.9 to 16.0 ms a round, none over 33. A round started and ended 20 to 25 workers, at most 0.2 ms each. The pictures themselves came ever slower, from 17 ms apart before the first round to 150 ms in the last, also while nothing was planted, while script hardly grew (median 3.6 to 5.2 ms). The rounds put 240 trees 10 to 30 m in front of a camera that stands still; drawing them is the likely cause. It was not looked into, and master was not measured the same way.

## R4: memory on the owner's desk, missed

`GROW=1 node tests/browser/landscape-memory.mjs`, 1,024 trees, all of the browser's processes, MiB:

| | master | now, two runs |
|---|---|---|
| 2 s after the last tree stands | 9,843 | 2,292 / 2,032 |
| highest while planting | 9,883 | 8,095 / 8,145 |
| 15 s after the tour is stopped | 9,783 | 683 / 618 |
| empty page to last tree, s | 304 | 257 / 299 |

What remains: the tour runs on, and workers grow and refine its near trees. In the second run ten were at it when weighed, their Wasm 82 to 259 MiB each, 1,493 together, of the renderer process's 1,657. Trees that stand hold nothing: once the tour stops and those workers end, 618 to 683 are left.

What it would take: about 500 to 760 MiB less in the workers that make near trees. `a-growing-tree-needs-a-fraction-of-today-s-memory` limits by size how much of that runs at once; it read at most 1,331 on the MacBook and has to prove it here.

## R4 and R5 on the MacBook

`GROW=1 node tests/browser/landscape-memory.mjs`, three runs each, in turn. The same definition before and after: the sum of `footprint` over the browser's processes, without the graphics process, MiB.

| | master | now |
|---|---|---|
| 2 s after the last tree stands | 9,565 / 9,375 / 9,550 | 1,017 / 997 / 1,096 |
| highest while planting | 9,562 / 9,430 / 9,641 | 7,903 / 7,928 / 7,882 |
| later, tour stopped | 9,450 / 9,274 / 9,378 | 350 / 435 / 491 |
| empty page to last tree, s | 217.7 / 206.1 / 200.7 | 172.4 / 203.6 / 203.9 |

The graphics process is left out because a Mac's card has no memory of its own: the process holds about 4.5 GB, card memory and its own together, before and after alike. The 1,389 MiB estimated from this for the desk was too low: see above.

## R6: the same trees

No Rust changed; the core's digest checks (`npm run check:pins`) pass on this branch. Compared with master's own pool and worker script, all 1,024 trees of the valley, each at its own seed and age and ten years on, under one made-up neighbour, let go and grown again here and kept there: the packed tree (SHA-256), its age and its crown are equal for every one. For every 26th tree (40) the near and the refined full mesh are equal too (27 Dec 2026, a script not kept). `apps/landscape/landscape-rest.test.ts` runs the page's own worker script on four species at 18 years and ten years on, under a neighbour that grows: packed tree, near mesh and refined mesh are equal byte for byte whether the session was kept or let go.

## R7: the live check

On the owner's desk `tests/browser/landscape.mjs`, 256 trees, passes: 95 of 100 pictures come within 16.8 ms of the last while the forest grows and within 16.7 ms on the tour, against a limit of 55. No page error, 256 trees mature, near trees come in motion and after the stop.

On the MacBook it fails those two limits on both sides. All else in it passes: no page error, 256 trees mature, pictures not blank, near trees come in motion and after the stop.

| | master | now, two runs |
|---|---|---|
| growth, p95 between pictures, ms | 300 | 317 / 233 |
| tour, p95 between pictures, ms | 333 | 217 / 300 |

This Mac draws the page at a few pictures a second.
