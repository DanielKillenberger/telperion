# A tree that stands costs its worker no growth memory: result

Measured 27 Dec 2026 on a MacBook that three other workers shared (load 15 to 27), headless Chromium on Metal, 1920x1080, base 087aa58b9. R1 to R6 hold here. **R7 is open:** the live check fails on this Mac, on master as well.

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

## R3: workers end

A worker that held growing trees ends with the last of them, and one starts when work comes. 12 planting runs at 1,024 trees, 20 trees each: the longest script of any picture was 9.6 ms, none over 33 (master, three runs: 7.7). Of the 16 near trees wanted after a jump of the camera, 4 to 14 had come within 12 s (mean 8.6), on master 6 to 14 (mean 8.7): this Mac is too uneven to show a small difference. `tests/browser/landscape-near.mjs`.

## R4 and R5: memory and time

`GROW=1 node tests/browser/landscape-memory.mjs`, three runs each, in turn. The same definition before and after: the sum of `footprint` over the browser's processes, without the graphics process, MiB.

| | master | now |
|---|---|---|
| 2 s after the last tree stands | 9,565 / 9,375 / 9,550 | 1,017 / 997 / 1,096 |
| highest while planting | 9,562 / 9,430 / 9,641 | 7,903 / 7,928 / 7,882 |
| later, tour stopped | 9,450 / 9,274 / 9,378 | 350 / 435 / 491 |
| empty page to last tree, s | 217.7 / 206.1 / 200.7 | 172.4 / 203.6 / 203.9 |

The graphics process is left out because a Mac's card has no memory of its own: the process holds about 4.5 GB, card memory and its own together, before and after alike. On the owner's desk it held 293 MiB of its own; with that added, the most is 1,389 MiB, under 1.5 GB. That sum is an estimate, not a run.

## R6: the same trees

No Rust changed, so the core's digests stand unrun. `apps/landscape/landscape-rest.test.ts` runs the page's own worker script on four species at 18 years and ten years on, under a neighbour that grows: packed tree, near mesh and refined mesh are equal byte for byte whether the session was kept or let go.

## R7: the live check, open

`tests/browser/landscape.mjs`, 256 trees, fails two limits of 55 ms on both sides. All else in it passes: no page error, 256 trees mature, pictures not blank, near trees come in motion and after the stop.

| | master | now, two runs |
|---|---|---|
| growth, p95 between pictures, ms | 300 | 317 / 233 |
| tour, p95 between pictures, ms | 333 | 217 / 300 |

This Mac draws the page at a few pictures a second. The check needs the owner's desk.
