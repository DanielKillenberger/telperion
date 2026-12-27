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
| Silver birch × 0.5 | 89.0 / 0.101 → 92.8 / 0.064 | 87.3 / 0.113 → 90.7 / 0.063 | 83.2 / 0.134 → 89.5 / 0.067 | 80.0 / 0.167 → 92.3 / 0.074 |
| Oregon white oak × 0.5 | 90.7 / 0.074 → 94.2 / 0.050 | 88.0 / 0.085 → 94.3 / 0.047 | 89.8 / 0.109 → 94.8 / 0.059 | 88.5 / 0.143 → 94.5 / 0.069 |

Now, for a ball of 0.3 to 1 m: Norway spruce × 0.5 99.0 to 99.5 % / 0.037 to 0.049, hawthorn 99.8 to 100 % / 0.055 to 0.062, rosemary 100 % / 0.036 to 0.061.

**Not reached:** the halved birch stays under 93 %. 64 lines through the same grid give it 93 %, so that is about where a grid of this size ends; `docs/sight.md` says so. A target of 0 m is one line and is answered as before: 84 to 99 %.

Trees never tuned on, seeds 11 to 15, halved, the mean of five, before → now:

| | 0.3 m | 0.4 m | 0.6 m | 1 m |
|---|---|---|---|---|
| Birch | 91.0 / 0.082 → 93.3 / 0.052 | 89.4 / 0.090 → 93.5 / 0.052 | 88.8 / 0.106 → 94.7 / 0.056 | 87.8 / 0.128 → 94.6 / 0.059 |
| Oak | 91.8 / 0.086 → 93.4 / 0.058 | 88.5 / 0.099 → 91.7 / 0.060 | 91.0 / 0.117 → 95.0 / 0.064 | 91.4 / 0.144 → 95.6 / 0.070 |

The same seeds at full size are equal or better, but for 0.1 points on the oak at 0.3 m. Bare trees (display phase 0.97), halved, 0.6 m: birch 84.2 → 91.2 %, oak 88.8 → 93.2 %, willow 89.5 → 92.2 %, beech 74.2 → 83.5 %.

## R3: lines that were right

117 figures over ten trees, scored on the same kept lines and rays: every one within a point and 0.005 of before or better. Mean error 0.0681 → 0.0539.

## R4: cost

The two builds asked in turn, 40 rounds, load average about 5 from other work, so the ratios hold and the times are upper figures. The old build was timed first and last (it comes out 1 to 5 % apart from itself); the change is against the mean of both.

| One tree | 0 m | 0.4 m | 1 m |
|---|---|---|---|
| Birch | +3 % | −13 % | −24 % |
| Birch × 0.5 | +3 % | −8 % | −39 % |
| Oak | +3 % | +4 % | −13 % |
| Oak × 0.5 | +4 % | +9 % (0.46 → 0.50 us) | −16 % |
| Spruce | −12 % | −38 % | −41 % |
| Spruce × 0.5 | −8 % | −38 % | −66 % |

- 3,788 trees: spruces −1 % at 0 m and 0 % at 0.6 m, birches +2 % and +3 %. `npm run bench:sight`, twice: −2 to 0 % at 0 m and +3 to +4 % at 0.6 m in the forest, −14 to +2 % on one tree.
- Memory of a model: +1 % (spruce) to +13 % (rosemary), at most 35 KB; the date palm falls from 1,651 to 544 KB.
- `dist/sight.js`: 23,969 bytes.

## R5: true rays

`scripts/true-rays.mjs` finds the nearest wood and leaves through search trees. On five species and two settings it gave the old search's share on every one of 60 lines each. All 117 figures take 2.5 minutes; the old search needed about 25 minutes for one species at 1 m.

## What did worse

- Six rays: mean error 0.0527, but the halved oak at 0.4 m cost 15 to 20 % more.
- Every fourth or fifth layer in place of every third: 7 and 25 of the 117 figures broke R3.
- A first version, which took a target for wide by its size at the ball and called `Math.exp` for every ray: +50 to +96 % a query.
- Averaging the leaf densities of eight cells in place of what they let through: the hawthorn's error 0.065 to 0.076 in place of 0.054 to 0.062, too dark; the others the same.
