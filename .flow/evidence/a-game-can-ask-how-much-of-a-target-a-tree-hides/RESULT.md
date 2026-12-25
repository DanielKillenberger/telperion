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

4,000 trees of six models (spruce and pine at 40, 25 and 9 years, scaled 0.6 to 1.4). 1,000 questions a round, none asked twice, the median of 30 rounds; load average 5.

| Ground a tree | Line | Trees met | Asked before it is hidden | Finding them | One question | 1,000 questions | Looking at all 4,000 |
|---|---|---|---|---|---|---|---|
| 27 m2 | 30 m | 7.9 | 6.6 | 0.77 us | 3.73 us | 3.7 ms | 80 us |
| 27 m2 | 100 m | 20.1 | 10.4 | 1.46 us | 5.11 us | 5.1 ms | 85 us |
| 27 m2 | 200 m | 31.3 | 10.3 | 2.08 us | 5.75 us | 5.7 ms | 82 us |
| 64 m2 | 30 m | 3.4 | 3.2 | 0.47 us | 2.30 us | 2.3 ms | 80 us |
| 64 m2 | 100 m | 9.1 | 7.0 | 0.84 us | 4.27 us | 4.3 ms | 86 us |
| 64 m2 | 200 m | 15.5 | 8.9 | 1.26 us | 5.51 us | 5.5 ms | 93 us |

| Trees met | Asked | One question |
|---|---|---|
| 0 | 0 | 0.34 us |
| 1 | 1 | 1.17 us |
| 2.5 | 2.4 | 1.60 us |
| 5.5 | 4.9 | 2.41 us |
| 10.9 | 8.1 | 3.50 us |
| 28.4 | 11.7 | 4.64 us |

A question never looks at all 4,000 trees: `SightForest` keeps them in a ground grid and visits those near the line. A model holds 263 to 305 KB, a placed tree with its place in the forest 428 bytes (1.7 MB for 4,000), and the forest of 4,000 is made in 2.5 ms.

A stand of birch, oak, spruce and pine, one to 64 m2, the same 500 lines asked again and again:

| Trees | Line | Trees met | Finding them (bar 2.5 us) | The whole answer | Forest made in |
|---|---|---|---|---|---|
| 1,000 | 30 m | 6.4 | 0.43 us | 1.55 us | 2 ms |
| 1,000 | 100 m | 14.6 | 0.86 us | 2.92 us | 1 ms |
| 10,000 | 30 m | 6.8 | 0.48 us | 1.91 us | 9 ms |
| 10,000 | 100 m | 17.7 | 1.03 us | 4.11 us | 9 ms |

## Size

`sight.js` is 18,360 bytes against its ceiling of 24,000; with a game's own leaves it was 20,076. It shares `leaf.js`, 1,494 bytes, which moved out of `telperion.js` (3,362 to 2,005). `three.js` is byte for byte master's, and the Wasm's source is not touched.

## What made it fast

Each measured on 23 Dec 2026, interleaved against the version before it on the same cached lines:

- One layer of cells a step along the line's main axis instead of cell by cell, and limbs under a hierarchy of spheres: together 0.36 us on birch against the prototype's 1.1.
- Testing a sphere against the narrow cone, not a tube of the target's radius: 12 to 26 % less.
- Passing the query in one typed array: 131 to 18 bytes of garbage a query, the last being the returned number, and 15 to 37 % less time.

What did not pay: a surface-area split of the hierarchy (0 to 10 %, more code), skipping the limbs behind a dark crown (within noise), and nearest-first order in a forest (11.1 trees asked against 12.1, before the cost of sorting). 32 cells failed spruce's bar.

The grid spends its 262,144 cells over the crown's own box and not a cube: over seven grid sizes near the default, spruce went from a mean of 92.0 % / 0.092 to 94.2 % / 0.087 and the others stayed within half a point.
