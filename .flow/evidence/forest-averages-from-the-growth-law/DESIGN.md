# Growth on counts: the design, one page

22 Dec 2026. Read from the grower at 5cb422a82, with a first census (seeds 1 and 2, age 50).

## What the census says before anything is built

| age 50 | segments | axes | full growth | segments left if every bough born on one axis, in one 4 m cell, within 5 years, were one count |
|---|---|---|---|---|
| oak | 2,763 | 327 | 38 ms | 1,986 (1.4x fewer) |
| birch | 6,007 | 603 | 88 ms | 3,033 (2.0x) |
| beech | 1,847 | 349 | 62 ms | 665 (2.8x) |
| spruce | 27,174 | 3,341 | 415 ms | 6,340 (4.3x) |

- **A tree is already lean.** The 0.5 m counting took the numerous part (shoots). What is left is few: 1.0 to 1.4 living side axes per yearly flush. There is little inside one tree to average.
- **Size is not known at birth.** 72 to 93 % of the segments sit in boughs that end up under 4 m, but the law bounds only 2 to 67 % of them under 4 m when they are born. A bough stays small because it is shaded, not because it had to. So a counted bough must be able to leave its cell.
- So counting boughs can save a few times, not hundreds. A 10 km circle needs whole trees counted as well.

## What is kept

The grower's own segment gets a **count** `N`: how many like axes it carries. Totals over all copies: leaf area, shoots, fine wood, section, sapwood, buds. Per copy: length, path, physiological age, vigour, pose. No count list means every count is one, and today's bytes.

- **0.5 m**: as now. Light cell 0.5 m, shoots counted.
- **1, 2, 4 m**: light cells of that size. Side axes born on one axis inside one cell are counted together, by order, birth year and vigour. The trunk and the axis that carries them stay resolved.
- **Above a crown**: the root itself has a count: trees by species, age and the seed's own draws.

## How each rule acts on a count

| rule | on a count |
|---|---|
| light cast, carbon gained, upkeep, leaf fall, reserve | linear; unchanged on totals |
| pipe section, wood carbon | linear; unchanged on totals |
| sharing carbon between buds | linear; weight and cost both times `N` |
| light received, `L / (L + half)` | **not linear**: a cell's mean light gives too much carbon |
| tip death (`gain <= cost`), least flush of 1 cm | **threshold**: a class dies whole, its members would not |
| bud release | a chance per axis becomes a fraction of `N`; exact on the mean |
| extension: vigour draws kept for life | **not linear**: strong axes escape shade, weak ones die; needs vigour classes |
| thickening under load, `T ~ M^(2/3)`; creep, stiffness `~ T^2` | **not linear**, but exact for equal copies: stress limit over `sqrt(N)`, stiffness per copy. Loads of opposite boughs cancel |
| which stem leads (highest tip) | **a maximum, not a sum**: cannot be counted; the trunk stays resolved |

## Order of measurement

1. Light cell alone at 1, 2, 4 m: error and time.
2. The floor: the same tree with only its small boughs redrawn. No average can come closer to a single tree than this.
3. Counted boughs, two ways: a class grown from mean draws, and one real member carrying the count. The first shows what the non-linear rules cost.
4. Whole trees counted, for R3 and R4.
