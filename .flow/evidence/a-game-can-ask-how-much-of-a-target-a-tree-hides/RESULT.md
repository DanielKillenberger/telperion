# Line of sight: what was measured

23 Dec 2026, Node 26.13.1, the owner's desktop, one thread. The machine was in use by other builds: the load average was 8 to 11, so the times are upper figures, not quiet ones. Reproduce with `npm run build`, then `node scripts/sight-truth.mjs`, with `--stand` or `--phase 0.97`. The generator is master at `8e1de3738`.

600 sight lines, a 0.4 m target, 192 true rays a line, 64 cells:

| Species | Agrees (bar) | Error (bar) | Time, median / least (bar) | A miss | Made in | Holds |
|---|---|---|---|---|---|---|
| Silver birch | 96.8 % (96) | 0.040 (0.05) | 0.25 / 0.22 us (1.5) | 0.04 us | 82 ms | 201 KB |
| Oregon white oak | 95.7 % (94) | 0.044 (0.08) | 0.28 / 0.26 us (1.5) | 0.04 us | 49 ms | 210 KB |
| Norway spruce | 93.0 % (92) | 0.086 (0.10) | 0.42 / 0.41 us (3.5) | 0.04 us | 146 ms | 158 KB |
| Scots pine | 95.3 % (93) | 0.048 (0.07) | 0.41 / 0.37 us | 0.04 us | 63 ms | 214 KB |
| Yoshino cherry in bloom | 94.2 % (92) | 0.044 (0.06) | 0.31 / 0.30 us | 0.04 us | 74 ms | 147 KB |
| European beech, untuned | 98.7 % | 0.026 | 0.42 / 0.40 us | 0.03 us | 94 ms | 286 KB |
| Weeping willow, untuned | 98.7 % | 0.028 | 0.27 / 0.26 us | 0.04 us | 56 ms | 209 KB |

Pine's and the cherry's bars were set from a first measurement before any tuning on them. A cherry in fruit (petals gone, 136,240 fruits on every flower) scored 93.3 % / 0.060.

Seasons, by display phase:

| Phase | Birch, leaves drawn | Birch | Oak |
|---|---|---|---|
| 0.3 | 13,423 | 90.8 % / 0.043 | 94.0 % / 0.043 |
| 0.8 | 6,990 | 94.7 % / 0.049 | 95.5 % / 0.046 |
| 0.97, bare | 0 | 93.8 % / 0.040 | 94.2 % / 0.041 |

Two trees with trunks 5 m apart, crowns overlapping, their answers multiplied: birch and oak 96.8 % / 0.039, two pines 97.2 % / 0.037, spruce and birch 95.7 % / 0.057. Multiplying costs no accuracy.

A stand of birch, oak, spruce and pine, one to 64 m2, scales 0.6 to 1.4:

| Trees | Line | Trees met | Finding them (bar 2.5 us) | The whole answer | Forest made in |
|---|---|---|---|---|---|
| 1,000 | 30 m | 6.4 | 0.35 us | 1.40 us | 2 ms |
| 1,000 | 100 m | 14.5 | 0.72 us | 2.86 us | 1 ms |
| 10,000 | 30 m | 6.8 | 0.40 us | 1.73 us | 9 ms |
| 10,000 | 100 m | 17.7 | 0.96 us | 3.41 us | 10 ms |

Entry: `sight.js` is 17,007 bytes (6.3 KB gzipped) and shares `leaf.js`, 1,494 bytes, which moved out of `telperion.js` (2,544 to 1,192). `three.js` and the Wasm are unchanged.

What made it fast, each measured interleaved against the version before it on the same cached lines:

- One layer of cells a step along the line's main axis instead of cell by cell, and limbs under a hierarchy of spheres: together 0.36 us on birch against the prototype's 1.1.
- Testing a sphere against the narrow cone, not a tube of the target's radius: 12 to 26 % less.
- Passing the query in one typed array: 131 to 17 bytes of garbage a query, the last being the returned number, and 15 to 37 % less time.

What did not pay: a surface-area split of the hierarchy (0 to 10 %, more code), skipping the limbs behind a dark crown (within noise), and nearest-first order in a forest (10.8 trees asked against 11.9, before the cost of sorting). 96 and 128 cells helped spruce by 1.5 to 2.5 points and cost birch about as much; 32 cells failed spruce's bar.
