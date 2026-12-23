# Line of sight: what was measured

## Where it stands: on hold

The owner put this on hold on 23 Dec 2026 ("let's hold los until we have that clean"), until the Three.js package has detail steps and leaf swapping. The sight function should then read the tree's own leaves, `tree.visible(eye, target)`, instead of being handed foliage. No pull request is open.

**Works, with every figure below measured on this code:** the query, placed trees, the forest grid, our own leaves, flowers and fruit, own foliage through `leafPieces`, and wood only. The 23 narrow tests pass.

**Half done or not done:**

- Own foliage takes a helper and hand-picked arrays, which the owner called "overly complicated". What was asked for before the hold: one call that takes a mesh shaped like an `InstancedMesh`, with optional alpha pixels and cutoff, and works out the rest itself; about three lines in the example; the plain arrays stay as the low-level input. Not started.
- Review round 1 (gpt-6.3-astra, on `89c977041`) asked for three fixes: a NaN target answered silently, the forest visitor met trees the line passes over, and a short line with a wide radius asked every limb. All three are fixed here and have not been reviewed again. Own foliage has had no review.
- `scripts/gate.py`, `npm run typecheck`, `npm run test:dist` and CI have not run on this code.
- The branch is behind master, whose cut change (#326) it has not been tested with.
- `sight.js` grew past its first ceiling of 20,000 bytes; 24,000 is the builder's proposal, for the owner to confirm.

## Test load for later

From the first user's running game:

- 3,786 spruces and saplings and 447 seedlings on the largest map.
- Folded, double-sided, alpha-masked needle sprays: median 1.15 x 0.78 m, side shoots about 0.54 x 0.30 m, a mature tree's main spray about 1.8 x 1.2 m. Pieces of 2 to 3 m are to be tested too.
- Combat sight checks a simulation tick (30 ticks a second, 128 vehicles): 6 at the median, 14 at p95, 19 at the peak.
- Fog of war as a cached 4 m grid, refreshed 6 times a second.
- Suggested first test: 4,000 trees and 20 to 32 line segments a tick, with spatial culling.

Not measured yet: folded sprays, and this load. The cards below are flat, single or crossed, on an oak.

## Measured

23 Dec 2026, Node 26.13.1, the owner's desktop, one thread. **The machine was loaded**: other builds held the load average at 8 to 28 (at 24 and 28 for the beech and the willow), so the times are upper figures, not quiet ones. Reproduce with `npm run build`, then `node scripts/sight-truth.mjs`, with `--stand`, `--cards` or `--phase 0.97`. The generator is master at `8e1de3738`.

600 sight lines, a 0.4 m target, 192 true rays a line, 64 cells:

| Species | Agrees (bar) | Error (bar) | Time, median / least (bar) | A miss | Made in | Holds |
|---|---|---|---|---|---|---|
| Silver birch | 96.5 % (96) | 0.044 (0.05) | 0.26 / 0.25 us (1.5) | 0.04 us | 107 ms | 287 KB |
| Oregon white oak | 95.2 % (94) | 0.043 (0.08) | 0.29 / 0.28 us (1.5) | 0.04 us | 84 ms | 284 KB |
| Norway spruce | 94.7 % (92) | 0.081 (0.10) | 0.47 / 0.44 us (3.5) | 0.04 us | 163 ms | 305 KB |
| Scots pine | 96.0 % (93) | 0.047 (0.07) | 0.43 / 0.40 us | 0.03 us | 109 ms | 300 KB |
| Yoshino cherry in bloom | 94.3 % (92) | 0.046 (0.06) | 0.36 / 0.32 us | 0.03 us | 130 ms | 283 KB |
| European beech, untuned | 99.2 % | 0.028 | 0.55 / 0.46 us | 0.04 us | 175 ms | 302 KB |
| Weeping willow, untuned | 98.7 % | 0.031 | 0.38 / 0.32 us | 0.04 us | 145 ms | 287 KB |

Pine's and the cherry's bars were set from a first measurement before any tuning on them. A cherry in fruit (petals gone, 136,240 fruits on every flower) scored 93.2 % / 0.066.

An oak's wood with a game's own alpha-masked cards, together hiding the 59 m2 its own leaves do (bar: 94 % and 0.05), 0.25 to 0.36 us a query:

| Card | Crossed pairs | Single |
|---|---|---|
| 0.1 m | 97.0 % / 0.044 | 97.0 % / 0.043 |
| 0.3 m | 97.7 % / 0.031 | 97.7 % / 0.027 |
| 0.5 m | 98.2 % / 0.026 | 98.0 % / 0.023 |
| 0.75 m | 97.2 % / 0.027 | 97.0 % / 0.029 |
| 1 m | 97.8 % / 0.030 | 97.3 % / 0.033 |
| 1.5 m | 97.3 % / 0.031 | 97.7 % / 0.033 |
| 2 m | 96.7 % / 0.037 | 97.5 % / 0.038 |
| 3 m | 96.0 % / 0.050 | 95.7 % / **0.071** |

Good to 2 m; at 3 m single cards miss the bar on error.

Seasons, by display phase:

| Phase | Birch, leaves drawn | Birch | Oak |
|---|---|---|---|
| 0.3 | 13,423 | 92.7 % / 0.044 | 93.8 % / 0.044 |
| 0.8 | 6,990 | 95.2 % / 0.055 | 95.8 % / 0.048 |
| 0.97, bare | 0 | 93.8 % / 0.039 | 93.8 % / 0.043 |

Two trees with trunks 5 m apart, crowns overlapping, their answers multiplied: birch and oak 96.0 % / 0.044, two pines 96.3 % / 0.037, spruce and birch 95.5 % / 0.055. Multiplying costs no accuracy.

A stand of birch, oak, spruce and pine, one to 64 m2, scales 0.6 to 1.4:

| Trees | Line | Trees met | Finding them (bar 2.5 us) | The whole answer | Forest made in |
|---|---|---|---|---|---|
| 1,000 | 30 m | 6.4 | 0.47 us | 1.72 us | 2 ms |
| 1,000 | 100 m | 14.6 | 0.89 us | 3.31 us | 1 ms |
| 10,000 | 30 m | 6.8 | 0.52 us | 2.00 us | 10 ms |
| 10,000 | 100 m | 17.7 | 1.07 us | 5.44 us | 12 ms |

Entry: `sight.js` is 20,076 bytes (7.4 KB gzipped) and shares `leaf.js`, 1,494 bytes, which moved out of `telperion.js` (2,544 to 1,192). `three.js` and the Wasm are unchanged.

What made it fast, each measured interleaved against the version before it on the same cached lines:

- One layer of cells a step along the line's main axis instead of cell by cell, and limbs under a hierarchy of spheres: together 0.36 us on birch against the prototype's 1.1.
- Testing a sphere against the narrow cone, not a tube of the target's radius: 12 to 26 % less.
- Passing the query in one typed array: 131 to 18 bytes of garbage a query, the last being the returned number, and 15 to 37 % less time.

What did not pay: a surface-area split of the hierarchy (0 to 10 %, more code), skipping the limbs behind a dark crown (within noise), and nearest-first order in a forest (11.1 trees asked against 12.1, before the cost of sorting). 32 cells failed spruce's bar.

The grid spends its 262,144 cells over the crown's own box and not a cube: over seven grid sizes near the default, spruce went from a mean of 92.0 % / 0.092 to 94.2 % / 0.087 and the others stayed within half a point.
