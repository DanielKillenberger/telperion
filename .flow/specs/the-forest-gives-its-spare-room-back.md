---
id: the-forest-gives-its-spare-room-back
title: The forest gives its spare room back
after: [a-tree-that-stands-costs-its-worker-no-growth-memory]
---

## Goal

While 1,024 different trees are planted in the browser, the graphics card holds no more than the trees need at that moment.

Who asked: the host, 30 Dec 2026, on the way to the owner's bar of 1.5 GB on the card and 1.5 GB in the page.

## Acceptance Criteria

- **R1** The far wood that saplings fill and outgrow is given back while the forest grows, not after the last tree.
- **R2** Giving spare room back does not raise the highest moment.
- **R3** No worker stays idle once planting is done.
- **R4** `tests/browser/landscape-memory.mjs` adds the card's memory up by what it is for, at rest and at its most, and grows a mix of up to four species, one per stand; more are refused by name.

## Boundaries

- No change to the vertices of the wood in view, to the curve points or to how leaves are chosen.
- It does not reach the bar.

## Decision Context

- **R1's cause.** A tree of up to 12 years keeps every twig in its far wood. The young forest fills 1,042 MiB in 30 seconds. As the trees grow they leave holes, which were closed only at the end. Now the far wood is packed again once more than half of what the card holds for it is spare: holes, and the room at the end of a page that its last trees left.
- **R2.** The packing at the end was itself the highest moment, for leaves and groups were held twice. It now goes page by page and lets each page go before it copies the next. Trees therefore lie page by page, no longer in the order of a fresh forest.
- **R3 needed no change.** A worker ends one second after its last work, one that grew a share of the forest at once. The two seen at rest were still growing nearby trees again, and four seconds later were gone.

Result, 1,024 trees on a MacBook, one run each, in MiB on the card:

| | before | R1 | R1 and R2 |
|---|---|---|---|
| far wood, at most, read every 15 s | 1,042 | 624 | 655 |
| the same from second 30 on | 1,042 | 272 | 248 |
| highest moment | 6,103 | 6,067 | 5,011 |
| at rest | 4,354 | 4,320 | 4,396 |

Again on master 5715d7ad7, which has #541 and #582, one run each: the highest moment went from 6,121 to 4,824 MiB. At rest it was 4,308 before and 4,124 after; most of that difference is how many trees are near at the moment it is read, so no gain at rest is claimed.

Once more on master 7000c2a55, with pages given back whose trees have all left: 4,982 at the highest moment, 4,223 at rest, one run. That is no gain over the 4,824: the far wood took 358 MiB at that moment, where it took 349, and most of the other 149 is points of trees near the tour's eye. One run differs from the next by about as much.

- **Frame time**, the same 1,024 trees over four laps of the tour in each order: 87.3 ms a picture page by page, 87.7 ms in the order of a fresh forest. Laps of one order differ by up to 5 ms.
- **Pause.** The longest gap between pictures at a repacking of the far wood was 50 ms, and at the packing at the end 149 ms. In the 3 seconds before, the longest was 52 and 157 ms.
- **Not in these numbers.** Each group of wood keeps its own notes of its segments, 164 MiB of the 4,396 at rest and 181 of the 5,011. One buffer for all of them comes with the branch `the-moving-forest-samples-each-pixel-once` (e9ab1cbb4), so it is not built here.
