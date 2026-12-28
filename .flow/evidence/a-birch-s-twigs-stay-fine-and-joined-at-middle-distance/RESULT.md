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

Paired rounds, both engines on the card at once, in turn.

| | before | now | |
|---|---|---|---|
| From above, 256 trees, GPU | 7.75 ms | 8.07 ms | +4.3 % |
| Forest edge, 96 trees | 48.80 ms | 50.53 ms | +3.5 % |
| Near stand, 128 trees | 23.52 ms | 22.97 ms | -2.5 % |
| Packets of 1,024 trees | 1,278.6 MB | 1,418.6 MB | +10.95 % |
| A packet at 40 years: birch, oak, willow, spruce, kB | 2,601, 598, 2,331, 2,373 | 2,763, 672, 2,591, 2,670 | +6, +12, +11, +13 % |
| Gathering a 15-year birch's twigs, settled | 5 to 8 ms | 20 to 33 ms | |

The near stand's gain is in its shadows and is not explained; an earlier run, one engine after the other, gave +3.9 %. 1,024 trees did not fit on the card beside the other work, so no GPU time was taken there.

## Checks

- `twigs_join` (core): red before, green now.
- All 26 `far_cover` tests, those of blossom, of the glide and of the walks included; in the bare birch walk 11 of 24 trees keep the bar, 9 are asked.
- `test:landscape`, headless because the session browser has no WebGPU adapter: passes, 256 trees, growth p95 16.8 ms, moving p95 16.7 ms, no page error.
