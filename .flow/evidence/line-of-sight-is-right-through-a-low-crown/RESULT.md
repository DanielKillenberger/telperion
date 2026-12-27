# Line of sight through a low crown: what was measured

27 Dec 2026, Node 26.13.1, the owner's desktop, one thread, branch from master `11717ddb2`. "Before" is that master's build. Agreement is on "at least half in view", error is the mean miss of the share in view.

Reproduce with `npm run build`, then `node scripts/sight-truth.mjs --low silver-birch oregon-white-oak norway-spruce <this folder>/hawthorn.json crates/telperion-core/tests/rosemary.json`. `hawthorn.json` is the hawthorn family measured in an earlier study, laid over the beech.

## R1: the cause

A halved birch, ball of 0.6 m, 600 lines, 96 rays each, found before anything was built:

| What answers | Agrees | Error |
|---|---|---|
| Before | 80.5 % | 0.139 |
| True wood × true leaves, each ray-traced alone | 97.3 % | 0.025 |
| Limbs × true leaves | 90.2 % | 0.063 |
| Limbs × cells half as wide, middle line | 81.2 % | 0.159 |
| Limbs × the same cells, 64 lines over the ball | 93.2 % | 0.060 |
| Limbs × cells half as wide, 64 lines over the ball | 92.5 % | 0.051 |

So the cells were not too coarse. The crown was read along the middle line only, and a 0.6 m ball is 13 cells of 0.094 m wide. On the 60 worst lines the leaves truly let 70 % through; the middle line said 27 %, the same cells over the ball 50 %. Along those lines the cell on the middle line held under a quarter of what the cells within the ball hold on average at 59 % of the steps, and over twice as much at 23 %.

## R2: lines at eye height

600 lines, 192 rays a line. Before → now:

| Tree | 0.3 m | 0.4 m | 0.6 m | 1 m |
|---|---|---|---|---|
| Silver birch × 0.5 | 89.0 / 0.101 → 92.8 / 0.064 | 87.3 / 0.113 → 90.7 / 0.063 | 83.2 / 0.134 → 89.7 / 0.067 | 80.0 / 0.167 → 92.3 / 0.074 |
| Oregon white oak × 0.5 | 90.7 / 0.074 → 94.3 / 0.050 | 88.0 / 0.085 → 94.5 / 0.047 | 89.8 / 0.109 → 94.8 / 0.058 | 88.5 / 0.143 → 94.3 / 0.068 |

Now, for a ball of 0.3 to 1 m: Norway spruce × 0.5 99.0 to 99.5 % / 0.037 to 0.049, hawthorn 99.8 to 100 % / 0.055 to 0.062, rosemary 100 % / 0.036 to 0.061.

**Not reached:** the halved birch stays under 93 %. 64 lines through the same grid give it 93 %, so that is about where a grid of this size ends; `docs/sight.md` says so. A target of 0 m is one line and is answered as before to 0.4 points: 84 to 99 %.

How far the answer itself moved between the builds, on average, for balls of 0.3 to 1 m: halved birch 0.093 to 0.180, halved oak 0.085 to 0.163, halved spruce 0.052 to 0.093, hawthorn 0.059 to 0.078; on single lines up to 0.82. A 0.4 m ball at full size: birch and beech 0.002, spruce 0.000, date palm 0.003, oak 0.042.

Trees never tuned on, seeds 11 to 15, halved, the mean of five, before → now:

| | 0.3 m | 0.4 m | 0.6 m | 1 m |
|---|---|---|---|---|
| Birch | 91.0 / 0.082 → 93.3 / 0.052 | 89.4 / 0.090 → 93.6 / 0.052 | 88.8 / 0.106 → 94.8 / 0.056 | 87.8 / 0.128 → 94.8 / 0.059 |
| Oak | 91.8 / 0.086 → 93.4 / 0.058 | 88.5 / 0.099 → 91.7 / 0.060 | 91.0 / 0.117 → 95.0 / 0.064 | 91.4 / 0.144 → 95.6 / 0.070 |

The same seeds at full size are equal or better, but for 0.1 points on the oak at 0.3 m. Bare trees (display phase 0.97), halved, 0.6 m: birch 84.2 → 91.2 %, oak 88.8 → 93.3 %, willow 89.5 → 92.2 %, beech 74.2 → 83.3 %.

## R3: lines that were right

117 figures over ten trees, scored on the same trees, lines and rays: every one within a point and 0.005 of before or better. Mean error 0.0681 → 0.0539. The 84 of the guide's uneven table, before → now, by the height of a tree of width 1:

| Tree, ball | 0.8 | 1.25 | 1 | 0.7 | 0.5 | 1.4 | 2 |
|---|---|---|---|---|---|---|---|
| Birch, 0 m | 90.8 / 0.113 → 90.7 / 0.114 | 91.5 / 0.099 → 91.5 / 0.099 | 93.0 / 0.096 → 92.8 / 0.097 | 91.8 / 0.110 → 91.5 / 0.113 | 84.3 / 0.203 → 84.3 / 0.203 | 92.8 / 0.099 → 92.8 / 0.099 | 92.3 / 0.100 → 92.3 / 0.100 |
| Birch, 0.3 m | 96.3 / 0.044 → 96.3 / 0.045 | 96.2 / 0.037 → 96.2 / 0.037 | 96.2 / 0.038 → 96.2 / 0.038 | 96.0 / 0.051 → 96.0 / 0.051 | 90.0 / 0.090 → 91.3 / 0.066 | 98.5 / 0.036 → 98.3 / 0.037 | 97.8 / 0.032 → 98.0 / 0.033 |
| Birch, 0.6 m | 95.5 / 0.056 → 95.0 / 0.040 | 96.5 / 0.045 → 96.5 / 0.032 | 95.7 / 0.052 → 96.5 / 0.039 | 93.8 / 0.066 → 95.2 / 0.044 | 85.7 / 0.116 → 93.3 / 0.061 | 97.3 / 0.045 → 96.7 / 0.035 | 97.3 / 0.038 → 96.8 / 0.034 |
| Birch, 1 m | 93.7 / 0.073 → 95.8 / 0.043 | 96.3 / 0.055 → 97.2 / 0.036 | 94.5 / 0.064 → 96.7 / 0.039 | 91.3 / 0.089 → 94.2 / 0.052 | 81.8 / 0.146 → 92.3 / 0.070 | 95.7 / 0.054 → 96.7 / 0.036 | 96.7 / 0.052 → 97.3 / 0.037 |
| Oak, 0 m | 94.8 / 0.069 → 94.8 / 0.069 | 94.2 / 0.072 → 94.2 / 0.072 | 93.8 / 0.072 → 93.8 / 0.072 | 93.8 / 0.077 → 93.7 / 0.079 | 92.7 / 0.093 → 92.7 / 0.093 | 96.2 / 0.058 → 95.8 / 0.061 | 96.2 / 0.053 → 96.2 / 0.053 |
| Oak, 0.3 m | 95.5 / 0.042 → 97.5 / 0.036 | 97.0 / 0.037 → 96.5 / 0.037 | 96.3 / 0.037 → 96.3 / 0.037 | 97.3 / 0.044 → 98.0 / 0.032 | 92.8 / 0.067 → 95.8 / 0.045 | 97.7 / 0.033 → 97.0 / 0.034 | 97.0 / 0.032 → 96.8 / 0.033 |
| Oak, 0.6 m | 94.2 / 0.057 → 96.5 / 0.037 | 95.2 / 0.051 → 95.0 / 0.037 | 93.5 / 0.049 → 94.3 / 0.034 | 93.2 / 0.063 → 94.5 / 0.038 | 87.0 / 0.098 → 93.7 / 0.054 | 94.8 / 0.047 → 95.7 / 0.036 | 95.2 / 0.043 → 96.5 / 0.032 |
| Oak, 1 m | 94.5 / 0.074 → 96.7 / 0.038 | 95.3 / 0.066 → 96.8 / 0.037 | 94.3 / 0.062 → 97.3 / 0.036 | 93.2 / 0.082 → 96.7 / 0.043 | 86.8 / 0.130 → 92.5 / 0.062 | 95.3 / 0.062 → 96.8 / 0.038 | 95.3 / 0.055 → 96.5 / 0.037 |
| Spruce, 0 m | 94.7 / 0.070 → 94.7 / 0.070 | 94.5 / 0.075 → 94.5 / 0.075 | 95.5 / 0.064 → 95.5 / 0.064 | 95.5 / 0.065 → 95.5 / 0.065 | 94.0 / 0.090 → 94.0 / 0.090 | 92.7 / 0.094 → 92.7 / 0.095 | 91.3 / 0.137 → 91.3 / 0.137 |
| Spruce, 0.3 m | 99.0 / 0.028 → 99.0 / 0.028 | 99.3 / 0.031 → 99.3 / 0.031 | 99.3 / 0.025 → 99.3 / 0.025 | 99.0 / 0.031 → 98.8 / 0.031 | 98.5 / 0.037 → 99.2 / 0.037 | 98.8 / 0.035 → 98.7 / 0.035 | 96.8 / 0.045 → 96.8 / 0.045 |
| Spruce, 0.6 m | 99.3 / 0.036 → 99.5 / 0.035 | 99.3 / 0.042 → 99.5 / 0.033 | 99.5 / 0.033 → 99.5 / 0.031 | 98.8 / 0.041 → 99.8 / 0.035 | 98.5 / 0.052 → 99.2 / 0.041 | 98.8 / 0.047 → 99.2 / 0.041 | 95.5 / 0.058 → 95.3 / 0.052 |
| Spruce, 1 m | 99.2 / 0.048 → 99.2 / 0.033 | 99.2 / 0.056 → 99.5 / 0.040 | 99.2 / 0.046 → 99.3 / 0.035 | 99.0 / 0.053 → 99.2 / 0.037 | 98.0 / 0.065 → 99.8 / 0.041 | 98.5 / 0.066 → 99.3 / 0.043 | 93.3 / 0.076 → 97.2 / 0.055 |

The table that `docs/sight.md` held was measured on 26 Dec before #392 changed how every tree grows, so its cells are other trees. The 0 m rows show it: this change moves them by at most 0.4 points, by the joined limbs, yet they differ from the old page by up to 2 points.

## R4: cost

Each build alone in a process of its own, 13 processes a build in turn, after the desk's other builds had ended (the machine was 99 % idle when the first run began and 90 % after the last). Three such runs agree to 2 points on one tree and to 6 in a forest; the last:

| One tree | 0 m | 0.4 m | 1 m |
|---|---|---|---|
| Birch | 0 % | −17 % | −24 % |
| Birch × 0.5 | +2 % | −8 % | −40 % |
| Oak | −1 % | +2 % | −14 % |
| Oak × 0.5 | +4 % | +9 % (0.48 → 0.53 us) | −17 % |
| Spruce | −13 % | −39 % | −42 % |
| Spruce × 0.5 | −12 % | −40 % | −67 % |

- 3,788 trees: spruces −7 % at 0 m and −4 % at 0.6 m, birches +5 % and +4 %.
- `npm run bench:sight` three times: in the forest −4 to +5 % at 0 m and −4 to +8 % at 0.6 m, on one tree −13 to 0 %.
- Memory of a model: 0 % (spruce) to +13 % (rosemary), at most 33 KB; the date palm falls from 1,651 to 542 KB. The coarser grid is an eighth of the cells and has no table of its own, so a very small crown grows no more than that: 260 bytes on 3,245 for a pole of 3 × 129 × 3 cells.
- `dist/sight.js`: 23,872 bytes, 13 % over master's 21,108.

One query with a 0.4 m ball, median, and what a model holds:

| Birch | Oak | Spruce | Scots pine | Cherry | Beech | Willow | Date palm |
|---|---|---|---|---|---|---|---|
| 0.20 us | 0.25 us | 0.25 us | 0.30 us | 0.31 us | 0.25 us | 0.25 us | 0.57 us |
| 302 KB | 303 KB | 301 KB | 315 KB | 304 KB | 307 KB | 305 KB | 542 KB |

Agreement and error of those eight: 96.7 % / 0.043, 95.7 / 0.036, 99.5 / 0.027, 96.2 / 0.041, 95.3 / 0.031, 98.2 / 0.029, 98.3 / 0.026, 98.2 / 0.013.

The guide's other times, `node --expose-gc scripts/sight-truth.mjs --load`, 4,000 spruces, two runs at a load of 6 to 12:

| | 27 m² a tree | 64 m² a tree |
|---|---|---|
| One question, lines of 30, 100 and 200 m | 2.17, 2.55, 2.06 and 2.52, 2.43, 2.82 us | 1.91, 1.55, 2.19 and 1.86, 2.13, 2.39 us |
| 32 lines of 100 m, median / 99th percentile | 0.17 / 0.37 and 0.16 / 0.26 ms | 0.13 / 0.23 ms |
| 32 lines of 200 m | 0.14 / 0.26 and 0.18 / 0.36 ms | 0.16 / 0.30 ms |
| 709 cells of 4 m about a viewer | 1.04 / 1.79 and 1.07 / 1.72 ms | 0.80 / 1.20 ms |

One question by trees met: 0.85 us with one, 1.30 with 2 to 3, 1.72 with 4 to 7, 1.74 with 8 to 15, 1.78 with 16 or more. A forest of 4,000 is made in 2.6 and 3.9 ms, one of 10,000 (`--stand`) in 7 ms; a placed tree takes 445 bytes. An unevenly scaled tree costs 0 to 7 % more with a ball of 0.6 m than an even one, in the three `bench:sight` runs.

## R5: true rays

`scripts/true-rays.mjs` finds the nearest wood and leaves through search trees. On five species and two settings it gave the old search's share on every one of 60 lines each. All 117 figures take 2.5 minutes; the old search needed about 25 minutes for one species at 1 m.

## What did worse

- Six rays: mean error 0.0527, but the halved oak at 0.4 m cost 15 to 20 % more.
- Every fourth or fifth layer in place of every third: 7 and 25 of the 117 figures broke R3.
- A first version, which took a target for wide by its size at the ball and called `Math.exp` for every ray: +50 to +96 % a query.
- Averaging the leaf densities of eight cells in place of what they let through: the hawthorn's error 0.065 to 0.076 in place of 0.054 to 0.062, too dark; the others the same.
