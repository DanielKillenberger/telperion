# The accepted Norway spruce as the shipped preset

The host decided on 25 Dec 2026 that the preset ships as accepted despite the missed frame time, and that the brightness of the three.js steps is mended first, in `a-distant-spruce-in-three-js-is-as-bright-as-the-tree-itself`. Until that is merged, `npm run test:three` is red.

## Rows

The 21 rows under `norway-spruce` in `changes.json` on `species/pilot-ten-approved`. `limbLift` and `leafSheen` go back to the default 0, so the preset does not write them. `retire_bit_identity` moves for the Norway spruce alone, so no other preset changed.

## Pictures

Three seeds at 4, 9, 25, 40 and 60 years, old preset above, new below: `old-above-new-<age>.jpg`. RTX 3080, native renderer, all looked at.

- 60 years seed 1 and 30 years seed 3 match the accepted pictures branch for branch (`accepted-left-preset-right-<age>.jpg`).
- 4 years: old and new are both an umbrella on a bare pole. The new one hangs a little, and on seed 3 its top leans. Not worse.
- 9 years: a fuller crown. 25, 40 and 60 years: hanging shoots and uneven tiers. Seed 2 is slimmer than the old one.

## Cost of one tree

Wasm, medians of 5 alternating runs on a shared desk, steps down to 0.07 m, old -> new. Ages and seeds of the three.js forest page, and 60 years.

| Age | Growing | Steps | Wasm memory | Step data |
| --- | --- | --- | --- | --- |
| 4 | 31 -> 35 ms | 33 -> 54 ms | 4 -> 4 MB | 0.23 -> 0.21 MB |
| 9 | 35 -> 37 ms | 100 -> 154 ms | 8 -> 7 MB | 1.39 -> 1.36 MB |
| 25 | 210 -> 244 ms | 774 -> 914 ms | 93 -> 99 MB | 25.6 -> 28.3 MB |
| 40 | 844 -> 871 ms | 2706 -> 2987 ms | 300 -> 341 MB | 93.9 -> 104.9 MB |
| 60 | 2166 -> 2097 ms | 6206 -> 5856 ms | 752 -> 708 MB | 214 -> 216 MB |

Triangles per step, leaves + wood, old -> new:

| Step | 9 years | 25 years | 40 years | 60 years |
| --- | --- | --- | --- | --- |
| 1.6 m | | | 3,322 -> 3,278 | 4,188 -> 3,954 |
| 0.8 m | | 3,566 -> 3,232 | 7,508 -> 7,484 | 16,056 -> 15,186 |
| 0.4 m | | 7,162 -> 7,186 | 26,582 -> 27,192 | 59,238 -> 56,218 |
| 0.2 m | 3,174 -> 3,056 | 23,514 -> 24,678 | 86,882 -> 95,350 | 193,824 -> 192,662 |
| 0.1 m | wood only | 58,946 -> 67,206 | 219,716 -> 257,560 | 493,440 -> 527,862 |
| 0.07 m | wood only | 85,638 -> 97,954 | 321,308 -> 377,358 | 731,178 -> 782,246 |

At 4 years the one step with leaves, 0.14 m, goes from 684 to 584. A 40-year tree in full is 187 million triangles in three.js, was 171.

## Cost of the forest

`apps/three-forest`, 4,000 trees, 2560x1440, shadows, RTX 3080 held alone, old and new pages alternating. Medians in ms.

| Forest | View | Old | New | |
| --- | --- | --- | --- | --- |
| all spruce, WebGL | above | 12.4 | 12.8 | +3 % |
| | ground, first run, a gate on the CPU beside it | 16.8 | 19.5 | **+16 %** |
| | ground, second run | 16.8 | 17.8 | +6 % |
| | seven ground spots, mean | 32.9 | 35.6 | +8 % (single spots +2 to +12 %) |
| | walk | 19.0 | 20.7 | +9 % |
| all spruce, WebGPU | above | 12.6 | 13.1 | +5 % |
| | ground | 17.6 | 19.9 | **+12 %** |
| | walk, wide scatter | 20.9 | 24.6 | **+18 %** |
| mixed, WebGL | above | 9.8 | 9.8 | 0 |
| | ground | 11.9 | 13.2 | +10 % |
| | walk | 14.6 | 14.7 | 0 |

At 1280 wide the ground views are no slower. The bar is 10 %, so it is missed in some views. The ground view draws 7 % more triangles and 24 % more draw calls: the tree is taller and its limbs hang to eye height, where the old one showed a bare trunk. Putting single form rows back, the largest cuts in triangles come from `budStockPerM`, `shootOrthotropy` and `whorlStrength`, all rows of the accepted look.

## Light of the three.js steps: red

`npm run test:three`, 9 years, seed 2, brightness against the sun, bar 80 to 120 %:

| | 0.28 m step | 0.2 m step |
| --- | --- | --- |
| old rows | 88.4 % | 86.6 % |
| accepted rows | 72.1 % | 75.3 % |
| accepted rows with `fa880c4f3` (normal read inside the needle) | 77.3 % | 80.6 % |

At 25 years, on the card, the accepted tree's steps are 74 to 80 % against the sun and 111 to 117 % with it. Of the form rows put back one at a time at 9 years, only `twigDroopLo` (the hanging side shoots) cures it, to 91 % and 86 %; the others, and the two old material rows together, stay at 71 to 77 %. The steps do not carry the light of hanging shoots; why is not looked into. `a-distant-spruce-in-three-js-is-as-bright-as-the-tree-itself` asks for within 10 %.

## Tests changed, and why

- Pins that name the spruce: `catalogue_identity`, `retire_bit_identity`, `umbellate_tests`, `spray_sparse_tests`, `fluting_dormancy_tests`, `crown_tests`, `old_tree_tests` (80-year heights 35.1 and 40.9 m, were 28.5 and 31.9).
- `suite/species.rs`: whorl strength at least 0.5, the accepted value. `suite/sweep.rs`: `leafReflectance` is no longer held.
- `steps/tests.rs`: the sapling is seed 3. Whether a 4-year top is bare is chance: the old rows miss the bar on 3 of 32 seeds, the new on 2.
- `mesh_detail_tests.rs`: the coarse wood may be a third of the full, was a quarter; `organic_twigs.rs`: coarse cap 65,900 points, was 47,100 (62,699 measured, plus 5 %). Short twigs leave fewer points to drop.
- `cut_years_tests.rs`, `wind/push_tests.rs`: a spruce with the old limb directions, because no shipped limb rises any more and a level cut meets no standing twig.
- `grow/tests.rs`, `tiling_tests.rs`: compared with the same tree's own traits.
- `tree-space.test.ts`: its 500 stress species are blends of the presets and moved. One drag now passes close to a point equally far from four species, where shares are steep but continuous. The test halves such a step. With the taper removed from `nearest` it still fails, at 0.32 to 0.33 against 0.05.

## Follow-ups

- While growing, 3 to 11 of about 13,000 twigs swing by more than 60 degrees between two years, at most 137; with the old rows the most was 32.
- After a hedge cut on the side, 2 of 760 stubs stay leafless; none with the old rows.
- With `?shadows=0` the forest page draws 203 million triangles from the ground instead of 57, old preset too. Not looked into.
- Volume and size stay below the reference (the spec's boundary).

`docs/evidence-retention.md` asks for `space_hash` lines; that example is no longer in the repository.
