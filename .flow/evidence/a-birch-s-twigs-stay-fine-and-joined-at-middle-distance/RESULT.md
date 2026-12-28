# Result, 28 Dec 2026

Base `39765fc80`. RTX card of the desk, shared with other work, 2560 x 1440. `SHEET.jpg`: the tree without full detail before, the same now, the full tree; birch, spruce, oak and willow, bare and in leaf, at 13.7 m.

## The twigs

| | before | now |
|---|---|---|
| Worst foot from its wood, five species | unbounded (some have none) | 1.25 px where a size is first drawn |
| Worst stray of a twig there | 166 px | 1.25 px, 1 px in the finest |
| Mean drawn width at 13.7 m, px (a twig is 1.1 to 1.3): birch, oak, willow, spruce | 2.4, 2.2, 1.9, 3.7 | 1.9, 1.7, 1.3, 3.5; with the finest 1.4, 1.4, 1.2, 2.4 |
| Bare birch at 14 m as full detail comes in: lowest cover, largest step in twenty | 0.89, 0.13 | 0.95, 0.14 |

## The cost

Master `057419081` against this branch joined with it (`e365f025f`). Paired rounds, both engines on the card at once, in turn. Before the join the same views gave +4.3, +3.5 and -2.5 %.

| | before | now | |
|---|---|---|---|
| From above, 256 trees, GPU, 6 rounds | 8.39 ms | 8.76 ms | +4.3 % |
| Forest edge, 96 trees, 3 rounds | 62.27 ms | 57.47 ms | -7.6 % |
| Near stand, 128 trees, 4 rounds | 27.69 ms | 27.62 ms | -0.2 % |
| Near stand, the same frame with the same near trees, 449 frames | | | -3.2 % |
| Packets of 1,024 trees | 1,465.8 MB | 1,605.9 MB | +9.6 % |
| A packet at 40 years: birch, oak, willow, spruce, kB | 2,890, 631, 3,363, 3,156 | 3,051, 705, 3,623, 3,454 | +6, +12, +8, +9 % |
| Gathering a 15-year birch's twigs, settled | 5 to 8 ms | 20 to 33 ms | |

The gains at the edge and in the near stand are not explained. 1,024 trees do not fit on this card with near trees, on master either.

**The near stand's slow frames.** In some rounds the slowest twentieth of the frames took 30 to 32 ms instead of 29, with 7 million more triangles. The cause is which 16 trees hold the near places: a tree gets one when its detail arrives from the thread that builds it, and keeps it. Tree 18 instead of tree 29 brings 100,000 more leaves. Master does the same when its details arrive at other times (32.3 and 33.7 ms with a slowed processor). With the camera held still, 280 settled frames in a row draw the same count, on master and here.

**Nothing is drawn twice.** Every list of twigs handed to the card was looked through, in the near stand (16,000 passes) and in the small wood of `cost_tests` (2,052): no size of twig is in it twice for one tree, and no tree is drawn from its far and its near packet at once. That small wood has 7 to 11 % more wood in its depth passes and 1 to 6 % more in the wide shadow; its leaf depth is the same to the vertex.

## Checks

- `twigs_join` (core): red before, green now.
- All 26 `far_cover` tests, those of blossom, of the glide and of the walks included; in the bare birch walk 11 of 24 trees keep the bar, 9 are asked.
- `test:landscape`, headless because the session browser has no WebGPU adapter: passes, 256 trees, growth p95 16.8 ms, moving p95 16.7 ms, no page error.
