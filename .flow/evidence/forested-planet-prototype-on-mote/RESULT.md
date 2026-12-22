# Forest from sums, and a tree's size from its seed (R1, R2)

22 Dec 2026, branch `prototype/forest-sums`, code in `crates/telperion-render/examples/forest_sums/`. No library code changed.

**Recommendation: go on.** A hectare of 400 unique trees drawn only from added-up cells matches the real one in cover and brightness, in all fifteen views, with 0.5 m and 1 m cells. The seed alone, before any growth, predicts most of a tree's height. Use cells of 1 m or finer, or close to a pixel up to 2 m; do not use 4 m cells as they are.

## R1: can the distant forest be drawn from sums? Yes.

Scene: 400 grown trees (oak, birch, beech, spruce; 100 each; ages 22 to 55) on one hectare. Views: 200 to 3,200 m, at 5°, 30° and straight down. Range over the fifteen views, sums against truth:

| cell | cover error | brightness error | tolerance (0.03, 5 %) | cover / brightness with no clumping term |
|---|---|---|---|---|
| 0.5 m | +0.009 to +0.016 | −2.0 to +4.2 % | met in all 15 | +0.020 to +0.043 / +13 to +16 % |
| 1 m | +0.013 to +0.021 | −2.5 to +3.5 % | met in all 15 | +0.029 to +0.065 / +25 to +29 % |
| 2 m | +0.019 to +0.032 | −3.8 to +0.8 % | cover missed at 5° (0.032) | +0.047 to +0.096 / +35 to +46 % |
| 4 m | +0.031 to +0.065 | −6.5 to −12.7 % | missed | +0.082 to +0.139 / +45 to +69 % |

True cover is 0.50 to 0.66. All rows: `look-hectare.csv`. **By eye** at normal size, from 800 m on, shapes, gaps, species and shading match. Two differences show: the sums are smoother (at 200 and 400 m they lack the sparkle of single lit twigs), and they are weak in blue by 6 to 19 % (red by 0 to 10 %), seen as slightly yellower birch and spruce.

Pictures (truth left, sums right; where there are three: renderer, ray tracer, sums):
`hectare-800m-30deg.png`, `hectare-800m-5deg.png`, `hectare-800m-down.png`, `hectare-400-1600-3200m-30deg.png`, `hectare-200m-30deg.jpg`.

**What a cell holds** (31 numbers, 124 bytes): leaf and wood area per species, flower area, the normal matrices of leaves and wood, the mean leaf normal, a leaf-size sum, and the clumping sum at six scales from 6 cm to 2 m. Coarser cells are only sums of eight children. A test holds the totals equal at every level; on the hectare they agree within 4e-8. No constant was fitted. Colour is applied afterwards.

**What made it work.** Clumping, read as "parts are filled or empty", fixes cover. The same numbers then fix light: leaves in a clump shade each other, but a leaf that can be seen is likelier to be sunlit.

**The truth had to be repaired.** The renderer confirms cover (two hectare views, equal to the tracer within 0.003). It could not judge brightness: it never draws a twig thinner than about a sample, and it spreads one 2,048-texel shadow map over the stand, about 8 cm a texel here. Stretching the map to hectare size, with the same eight trees, brightened them by 10 to 11 %. Against the renderer the sums are 29 to 38 % too dark at 0.5 and 1 m. So brightness is judged by a small CPU ray tracer over the same leaves and wood, with exact shadows. This is a change from the brief, which named the renderer as truth.

**The light both sides share:** one sun, black sky and ground, matt opaque leaves and bark, and the renderer's fixed neighbour-leaf bounce. The tracer computes shadow per ray; the sums use average depth towards the sun. No light through leaves, gloss, sky light or haze.

**Cost** (two threads; one tree's sum is on one thread, not optimised):

| | oak | birch | beech | spruce |
|---|---|---|---|---|
| sum one tree | 31 ms | 65 ms | 72 ms | 198 ms |
| grow and mesh it | 69 ms | 113 ms | 119 ms | 428 ms |
| its summary | 150 KB | 249 KB | 222 KB | 428 KB |

Adding 400 summaries into four levels takes 82 ms. Cells per hectare: 0.5 m 74 MB, 1 m 12.7 MB, 2 m 2.1 MB, 4 m 0.3 MB, as raw float32; packing was not tried.

## R2: can a tree's size be known before it is grown? Height mostly; crown and leaf area partly.

200 seeds per species at ages 5, 10, 25 and 50, all grown (800 trees at each age), open-grown, one thread.

**The seed does matter.** Standard deviation of height between seeds, and in pixels at 400 / 800 / 1,600 m:

| | age 10 | age 25 | age 50 |
|---|---|---|---|
| oak | 0.31 m, 0.9/0.4/0.2 px | 0.62 m, 1.8/0.9/0.4 | 0.84 m, 2.4/1.2/0.6 |
| birch | 0.38 m, 1.1/0.6/0.3 | 1.18 m, 3.4/1.7/0.9 | 1.86 m, 5.4/2.7/1.3 |
| beech | 0.21 m, 0.6/0.3/0.2 | 0.48 m, 1.4/0.7/0.3 | 1.57 m, 4.6/2.3/1.1 |
| spruce | 0.20 m, 0.6/0.3/0.1 | 1.10 m, 3.2/1.6/0.8 | 2.98 m, 8.6/4.3/2.2 |

**Error at age 50 on seeds not used in the fit, mean / worst.** (a) species and age; (b) six numbers the grower draws from the seed before it grows, in a linear fit; (c) those plus the real tree at age 10.

| | height m: a | b | c | width m: a | b | c | leaf area, mean error: a | b | c |
|---|---|---|---|---|---|---|---|---|---|
| oak | 0.66 / 3.10 | 0.46 / 1.90 | 0.42 / 1.56 | 1.02 / 4.08 | 0.65 / 2.23 | 0.45 / 1.94 | 14 % | 13 % | 7 % |
| birch | 1.54 / 4.47 | 0.53 / 1.62 | 0.52 / 1.54 | 1.26 / 4.14 | 0.74 / 2.81 | 0.68 / 2.53 | 14 % | 7 % | 7 % |
| beech | 1.21 / 5.50 | 0.89 / 4.28 | 0.91 / 4.21 | 0.73 / 2.50 | 0.63 / 2.48 | 0.64 / 2.47 | 16 % | 13 % | 13 % |
| spruce | 2.62 / 5.85 | 0.28 / 1.10 | 0.35 / 1.43 | 0.60 / 1.66 | 0.12 / 0.54 | 0.12 / 0.50 | 8 % | 3 % | 5 % |

A pixel is 0.35 m at 400 m, 0.69 m at 800 m and 1.38 m at 1,600 m. **Serve the planet with (b).** It costs next to nothing. At age 50 its mean height error is under a pixel from 800 m for oak, birch and spruce, and from about 1,030 m for beech. Its worst trees are still 1.6 to 6.2 pixels out at 800 m, so (b) does not meet "within a pixel" for every tree where the form changes. Growing to age 5 or 10 first helps only the oak's crown and leaf area.

**Growth time**, one thread, median in ms (skeleton only / everything that is drawn):

| | age 10 | age 25 | age 50 |
|---|---|---|---|
| oak | 1.1 / 5.5 | 11 / 31 | 70 / 151 |
| birch | 2.3 / 4.5 | 25 / 51 | 141 / 239 |
| beech | 7.3 / 18 | 44 / 95 | 99 / 188 |
| spruce | 2.5 / 8.1 | 54 / 116 | 546 / 901 |

Next attempt for the outliers: grow the real tree well before the form changes and ease the predicted size to the true one while it is under a pixel. After that, add the grower's yearly weather draws, which also come from the seed, as inputs.

## Not measured

- Speed of drawing the sums on a graphics card, shimmer in motion, and the switch between cell sizes or from sums to a real tree. R3 has to test these.
- Other sun directions: one sun only (40° high). Light through leaves, sky light, haze, autumn colour, and flowers (none of the 400 trees had any).
- Trees that grew up as neighbours. These are open-grown trees set 5 m apart, so the stand is far denser than a real one (18 m² of leaf per m² of ground), and forest-grown trees will differ from the R2 numbers.
- Thinner stands. On eight loosely placed trees the fit was weaker: cover +0.014 to +0.030 and brightness 0 to +11 % with 0.5 m cells at 800 m.
- The renderer drew two of the fifteen hectare views (800 m at 30° and straight down). At 800 m, 5° it stopped with a GPU validation error (`forest curve emit` bind group invalid); the cause was not looked for.
- The draws from the seed are restated in the prototype, because they are private in the grower.

## Repeat

`forest_sums stand 20 20 <dir> 0.3`, `trace 20 20 <dir>`, `look <dir>`; `seeds <species> 1 201 <dir>`, `predict <dir>`. `FS_VIEWS` picks views. Raw output is in the ignored `raw/`.

# One tree and one hectare on mote's ground (R3)

22 Dec 2026. Telperion side: branch `prototype/mote-trees`, `crates/telperion-render/examples/forest_sums/` (`export`, `parts`, `wood`, `flat`). mote side: a local clone, branch `telperion-trees`, not published; its `TREES.md` says how to repeat every number here. Headless Chrome 159, 1920x1080, RTX 3080. The MergeFoundry browser gave no WebGPU adapter in four of four tries.

**R3 is met, with three weak points: the real trees sparkle when the eye moves, the sums are soft nearer than about 300 m, and with a low sun behind the forest the sums are up to 12 % darker.** All 400 trees are grown from their own seeds; no tree is repeated and nothing stands in for one.

## What passes

- **One real tree, 2 m to 200 m** (`r3-one-tree.jpg`): right in front of and behind the ground, with mote's sun, shadow, sky and air. 0.13 to 0.54 ms.
- **The summed hectare, 200 m to 2 km** (`r3-sums-200m-2km.jpg`): shapes, species, shadow and haze hold at every distance.
- **One light.** Sums, real trees and the ground under them take the sun, the sky and the ground's glow from the same code. Against a picture with every leaf and twig drawn (60 to 400 m, sun as in the walk), the sums are within 5 % in each colour and 0.01 in cover. The renderer's gap was 29 to 38 %.
- **The change** (`r3-change.jpg`, `r3-walk-in.jpg`): each tree goes from summed to real between 350 and 200 m from the eye. Its sheets appear a few at a time while exactly that share leaves the sums. Light of the forest and 2 m around it, against all trees real:

| to the first tree | all summed (red/green/blue) | as drawn |
|---|---|---|
| 434 m | +3.4 / 0.0 / +4.3 % | +3.4 / 0.0 / +4.3 % |
| 298 m | +2.3 / +0.1 / +3.1 % | +2.4 / +0.6 / +3.1 % |
| 238 m | +1.6 / -0.1 / +2.5 % | +1.1 / +1.2 / +0.9 % |
| 178 m | +0.6 / -0.5 / +1.1 % | -0.7 / -0.3 / -0.9 % |
| 118 m | +0.4 / -0.6 / -0.1 % | 0 |

There is no step anywhere in it: the difference of at most 4 % is spread over 150 m of walking.

- **Cost** on the card, trees and sums together: 0.3 ms at 434 m, 0.4 to 1.4 ms during the change, 3 ms at 88 m, 7.5 to 9 ms at 8 m. The sums alone take 0.23 ms from afar. Shading the ground costs the same with and without the forest, within 0.2 ms. Over the whole walk a frame took 10.7 ms in the median and 15.1 ms at most, mote's own work included.
- **Memory:** the sums 50 MB for the hectare (24 the sums kept apart by tree, 26 their look and light). The real trees 1,170 MB: 682 leaves, wood and bark, 328 lists of what is drawn, 128 the sun's picture, 32 the pictures they are drawn into. The lists have room for 4 million and could be smaller.

## Shimmer in motion

Walking sideways at 1.4 m/s. How much a pixel changes from one frame to the next beyond what the step itself explains, root mean square, in steps of 255:

| distance | real trees | sums scattered | sums blended | mote's ground beside them |
|---|---|---|---|---|
| 100 m | 14.3 | 5.6 | 0.5 | 2.5 |
| 200 m | 12.6 | 4.2 | 0.4 | 1.6 |
| 275 m | 11.9 (8.5 during the change) | 3.4 | 0.4 | 1.3 |
| 400 m | 11.3 | 4.1 | 0.4 | 1.0 |
| 800 m | 10.1 | 3.4 | 0.4 | 0.8 |
| 1,600 m | 8.8 | 3.2 | 0.6 | 0.6 |
| 200 m at 14 m/s | 20.1 | 10.6 | 1.4 | 4.7 |
| 800 m at 14 m/s | 16.1 | 4.5 | 2.5 | 1.7 |

- **Scattered cover shimmers**, as feared: two to five times the ground's own at walking pace, and a weave shows when enlarged. **Blended sums do not.** The sums cost 0.23 ms blended against 0.17 ms scattered at 434 m, and 1.8 against 1.4 ms at 8 m. Blended is now what is drawn. The brief asked for scattered cover; both are in the code.
- **The real trees are the worse case.** A leaf at 200 m is about half a pixel; mote gathers eight different samples a pixel, and a step of 2 cm changes which leaf each one meets.

## What fails or is weak

- Real trees sparkle, see above. Changing to sums farther out does not help near; finer sums (0.5 m, later 0.25 m) under the leaves, or more samples a pixel, would. Not tried.
- A 1 m cell is wider than three pixels nearer than about 300 m, so the sums look soft in the first part of the change.
- At other hours and from the other side (`r3-suns.jpg`; 7:30, 10:00, 13:00, 17:00, at 220 m, two sides) the sums are 2 % brighter to 12 % darker. The worst is a low sun behind the forest.
- Deep shade is nearly black, mostly under spruce (`r3-at-the-edge.jpg`): light that has bounced between leaves is a fixed share of the sun, and is shaded with it.
- Some thinner branches show no bark relief at 2 m.

## What made it work

- **Leaves and wood are clumped each by its own measure.** That closed most of what was left of the gap in brightness.
- **A leaf drawn larger than it is takes the sun where it grows.** Below two pixels fewer leaves are drawn, each larger. Their rims stood out of the crown in the sun, which made the thinned trees 5 to 10 % brighter than the sums. Now they are within 6 % of the picture with every leaf.
- **The sums tell what is hidden.** Groups of leaves behind enough forest are not drawn. That halved the drawing at 100 m (13.4 to 6.7 ms at 960x540), with the same light and cover.

## Not measured

- A walk by hand in real time: the video is stepped frame by frame at 60 steps a second. The times above are the card's own.
- Walking inside the forest, wind, more than one hectare, cells coarser than 1 m, mote's pop meter, and its standard ground store (the runs used 0.6 of it, because other programs held 2.3 GB of the card).
- Trees that grew up as neighbours: these are open-grown trees set 5 m apart, as in R1.
- Whether mote's own picture is unchanged to the bit when no tree is planted.
- Making the hectare took 154 s and 966 MB on disk. Neither was optimised.

Videos, not in Git: `raw/walk-in.mp4` (22 s) and `raw/shimmer.mp4` (3 s; real, scattered, blended), also under `scratch/out/` in the clone.
