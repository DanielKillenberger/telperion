# Line of sight: what was measured

25 Dec 2026, Node 26.13.1, the owner's desktop, one thread, on the branch merged with master `4d6ed4ed3`. Other builds held the load average at 4 to 7, so the times are upper figures. Reproduce with `npm run build`, then `node scripts/sight-truth.mjs`, with `--stand`, `--phase 0.97`, or `--load` under `node --expose-gc`.

## Against true rays

600 sight lines, a 0.4 m target, 192 true rays a line, 64 cells:

| Species | Agrees (bar) | Error (bar) | Time, median / least (bar) | A miss | Made in | Holds |
|---|---|---|---|---|---|---|
| Silver birch | 96.5 % (96) | 0.044 (0.05) | 0.26 / 0.23 us (1.5) | 0.05 us | 82 ms | 287 KB |
| Oregon white oak | 95.2 % (94) | 0.044 (0.08) | 0.26 / 0.25 us (1.5) | 0.04 us | 82 ms | 284 KB |
| Norway spruce | 94.7 % (92) | 0.081 (0.10) | 0.46 / 0.41 us (3.5) | 0.03 us | 161 ms | 305 KB |
| Scots pine | 95.3 % (93) | 0.047 (0.07) | 0.42 / 0.39 us | 0.04 us | 82 ms | 300 KB |
| Yoshino cherry in bloom | 94.3 % (92) | 0.046 (0.06) | 0.35 / 0.29 us | 0.03 us | 130 ms | 283 KB |
| European beech, untuned | 99.2 % | 0.028 | 0.45 / 0.40 us | 0.03 us | 134 ms | 302 KB |
| Weeping willow, untuned | 98.7 % | 0.031 | 0.29 / 0.29 us | 0.03 us | 63 ms | 287 KB |
| Date palm, untuned | 98.3 % | 0.012 | 1.74 / 1.69 us | 0.04 us | 356 ms | 1,651 KB |

The bars of pine and cherry were set from a first measurement before any tuning on them.

By display phase:

| Phase | Birch | Oak |
|---|---|---|
| 0.3 | 92.7 % / 0.044 | 93.8 % / 0.043 |
| 0.8 | 95.2 % / 0.055 | 95.7 % / 0.048 |
| 0.97, bare | 93.8 % / 0.039 | 93.8 % / 0.043 |

Two trees with trunks 5 m apart, crowns overlapping, their answers multiplied: birch and oak 97.0 % / 0.043, two pines 96.8 % / 0.036, spruce and birch 95.5 % / 0.055.

## On the leaf stack

The same `sight.js`, byte for byte, beside the package CI built for `a-grown-tree-s-leaves-sit-the-way-its-species-says` at `02b7319c3`. Nothing had to change; every bar is met.

| Species | Agrees | Error | Time, median |
|---|---|---|---|
| Silver birch | 96.2 % | 0.043 | 0.25 us |
| Oregon white oak | 96.7 % | 0.039 | 0.29 us |
| Norway spruce | 95.0 % | 0.080 | 0.42 us |
| Scots pine | 95.2 % | 0.046 | 0.38 us |
| Yoshino cherry | 93.7 % | 0.052 | 0.33 us |
| European beech | 99.0 % | 0.025 | 0.45 us |
| Weeping willow | 98.8 % | 0.030 | 0.36 us |
| Date palm | 98.3 % | 0.012 | 1.77 us |

Birch stands 0.2 points over its bar there, one line in 600, so another change of its leaves may take it below.

## A strategy game's load

4,000 spruces, one in nine a seedling of 4 years, the rest 40, 25 and 9 years old, scaled 0.6 to 1.4. The first game's map has about 3,800 spruces and saplings and 450 seedlings. No line is asked twice. The load average was 11 to 12, so these are upper figures.

**The bar (parent chat, 25 Dec 2026): 32 lines a tick take under 1 ms at the 99th percentile. Met, at 0.30 to 0.51 ms.** 3,000 ticks; between two of them 64 MB of other memory is walked, so that no tree is still in the processor's cache. A fight of that game asks 6 lines a tick at the median, 14 at the 95th percentile and 19 at most.

| Ground a tree | A tick asks | Median | 95th percentile | 99th | Longest |
|---|---|---|---|---|---|
| 27 m2 | 32 lines of 100 m | 0.218 ms | 0.290 ms | 0.365 ms | 0.739 ms |
| 27 m2 | 32 lines of 200 m | 0.199 ms | 0.249 ms | 0.297 ms | 0.567 ms |
| 64 m2 | 32 lines of 100 m | 0.209 ms | 0.275 ms | 0.332 ms | 0.478 ms |
| 64 m2 | 32 lines of 200 m | 0.204 ms | 0.276 ms | 0.507 ms | 1.280 ms |

A visibility grid of 4 m cells, all 709 within 60 m of a viewer whose eye is at 2 m, 600 viewers:

| Ground a tree | Median | 95th percentile | 99th | Longest | A cell |
|---|---|---|---|---|---|
| 27 m2 | 1.453 ms | 1.763 ms | 2.321 ms | 3.434 ms | 2.0 us |
| 64 m2 | 1.033 ms | 1.696 ms | 2.107 ms | 2.639 ms | 1.5 us |

Six refreshes a second cost 6 to 9 ms of each second a viewer. Ten viewers refreshed in one tick would take 10 to 15 ms, so a game spreads them over ticks.

1,000 questions a round, the median of 30 rounds:

| Ground a tree | Line | Trees met | Asked before it is hidden | Finding them | One question | 1,000 questions | Looking at all 4,000 |
|---|---|---|---|---|---|---|---|
| 27 m2 | 30 m | 9.8 | 6.8 | 0.80 us | 3.28 us | 3.3 ms | 76 us |
| 27 m2 | 100 m | 24.4 | 8.3 | 1.54 us | 3.78 us | 3.8 ms | 84 us |
| 27 m2 | 200 m | 37.8 | 7.8 | 2.15 us | 3.51 us | 3.5 ms | 80 us |
| 64 m2 | 30 m | 4.2 | 3.6 | 0.54 us | 2.25 us | 2.2 ms | 87 us |
| 64 m2 | 100 m | 11.1 | 6.6 | 0.90 us | 3.31 us | 3.3 ms | 82 us |
| 64 m2 | 200 m | 18.7 | 7.2 | 1.36 us | 3.12 us | 3.1 ms | 84 us |

| Trees met | Asked | One question |
|---|---|---|
| 0 | 0 | 0.37 us |
| 1 | 1 | 0.76 us |
| 2.6 | 2.4 | 1.48 us |
| 5.4 | 4.5 | 1.89 us |
| 11.2 | 7.0 | 2.56 us |
| 31.6 | 8.8 | 2.98 us |

A question never looks at all 4,000 trees: `SightForest` keeps them in a ground grid and visits those near the line, so no helper was added. A model holds 262 to 305 KB, a placed tree with its place in the forest 418 bytes (1.7 MB for 4,000). Planting, moving or felling a tree takes a new forest, 2.2 ms for 4,000, which alone is over the bar of a tick; `docs/sight.md` shows how to leave a felled tree out until then.

A stand of birch, oak, spruce and pine, one to 64 m2, the same 500 lines asked again and again:

| Trees | Line | Trees met | Finding them (bar 2.5 us) | The whole answer | Forest made in |
|---|---|---|---|---|---|
| 1,000 | 30 m | 6.4 | 0.43 us | 1.55 us | 2 ms |
| 1,000 | 100 m | 14.6 | 0.86 us | 2.92 us | 1 ms |
| 10,000 | 30 m | 6.8 | 0.48 us | 1.91 us | 9 ms |
| 10,000 | 100 m | 17.7 | 1.03 us | 4.11 us | 9 ms |

## Size

`sight.js` is 18,484 bytes against its ceiling of 24,000; with a game's own leaves it was 20,076. It shares `leaf.js`, 1,494 bytes, which moved out of `telperion.js` (3,362 to 2,005). `three.js` is byte for byte master's, and the Wasm's source is not touched.

## What made it fast

Each measured on 23 Dec 2026, interleaved against the version before it on the same cached lines:

- One layer of cells a step along the line's main axis instead of cell by cell, and limbs under a hierarchy of spheres: together 0.36 us on birch against the prototype's 1.1.
- Testing a sphere against the narrow cone, not a tube of the target's radius: 12 to 26 % less.
- Passing the query in one typed array: 131 to 18 bytes of garbage a query, the last being the returned number, and 15 to 37 % less time.

What did not pay: a surface-area split of the hierarchy (0 to 10 %, more code), skipping the limbs behind a dark crown (within noise), and nearest-first order in a forest (11.1 trees asked against 12.1, before the cost of sorting). 32 cells failed spruce's bar.

The grid spends its 262,144 cells over the crown's own box and not a cube: over seven grid sizes near the default, spruce went from a mean of 92.0 % / 0.092 to 94.2 % / 0.087 and the others stayed within half a point.
