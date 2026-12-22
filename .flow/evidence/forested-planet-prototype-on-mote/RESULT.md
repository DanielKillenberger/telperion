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

22 Dec 2026. Telperion side: branch `prototype/mote-trees`, `crates/telperion-render/examples/forest_sums/` (`export`, `wood`, `flat`; since round 2 `levels`, `pack`, `shade`). mote side: a local clone, branch `telperion-trees`, not published; its `TREES.md` says how to repeat every number here. Headless Chrome 159, 1920x1080, RTX 3080. The MergeFoundry browser gave no WebGPU adapter in four of four tries.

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

# Round 2 of R3: sums as sharp as the trees (22 Dec 2026)

Same place, walk, card and window as above. mote side: the local clone, branch `telperion-trees`, at `5ebc4c8`, now also on the owner's Mac, where round 2 goes on (`MOVE.md` there).

**The sums are no longer out of focus, and the change from sums to real trees cannot be seen in still pictures. Two things are not good enough: real trees still sparkle nearer than about 120 m, and cells of one pixel cost too much memory for a square kilometre.** The walk-in clip was recorded again on the Mac; see "Round 2 finished on the Mac" below, which also answers the open points here.

## Sharpness

Cells of 0.125, 0.25, 0.5, 1, 2 and 4 m, each size a sum of the same 400 trees (the coarsest within 2.7e-9 of the trees' own total). A cell is at most one pixel wide wherever it is shown, down to 117 m from the eye; nearer, the finest is wider than a pixel. Nothing is painted on top. Pictures: `round2-change-far.jpg` (before and after at 298 and 238 m), `round2-change-138m.jpg` (both forms, the change and the reference).

The reference is 192 samples a pixel of the real trees. Strength: local contrast at 1, 2 and 4 pixels against the reference, 1 is equal. Error: root mean square, in steps of 255.

| to the first tree | sums before (1 m) | sums now | real before (1 sample) | real now (4 samples) |
|---|---|---|---|---|
| 238 m, strength | .17 .34 .65 | .83 .94 .99 | not noted | 1.01 .98 .98 |
| 238 m, error | 20.0 | 10.8 | 23.5 | 13.0 |
| 138 m, strength | not compared | .85 .95 1.00 | not compared | .99 1.00 .99 |
| 138 m, error | | **12.1** | | **12.0** |
| 98 m, strength | | .76 .89 .98 | | .98 1.00 .99 |
| 98 m, error | | 12.6 | | 10.9 |
| 43 m, error | | 16.2 | | 10.1 |

- **The change belongs near 138 m**, where both forms are equally far from the reference. It now runs from 180 to 120 m (before: 350 to 200 m).
- Light along the walk: sums within 3.6 % of the real trees in each colour from 434 to 98 m, as drawn within 3.6 % everywhere. Against the reference at 138 m the sums are 6 to 7 % darker and the real trees 2 to 4 %.
- Cells of half a pixel raise the strength at 1 pixel only from about .62 to .75 (measured on an earlier version), for 2.75 ms in place of 1.98.

## Sparkle

**Cause: too few samples.** A leaf at 100 to 200 m is smaller than a pixel, so each frame's single sample met another leaf. The figure of 14.3 was also inflated: the settled picture it was compared with has the same fault. The new measure compares moving frames with pictures of 192 samples (128 for some rows).

| flicker, steps of 255 | 100 m | 200 m |
|---|---|---|
| real trees before, 1 sample | 10.2 | 5.1 |
| real trees now, 4 samples | 9.1 | 3.9 |
| as drawn now | 9.1 | 2.5 |
| sums alone | 3.2 | 2.1 |
| mote's ground beside them | 1.5 to 1.8 | 0.7 |

By the old measure: 14.3 to 10.2 at 100 m, 12.6 to 9.0 at 200 m (3.1 as drawn), ground 2.4 and 1.6.

- Four samples on the trees help at 200 m and little at 100 m. mote's own filter over time with 32 or 64 frames instead of 16 does not help (3.6 to 3.7 against 3.5) and lags more.
- **Sums in place of real trees at 100 m would remove about two thirds** (9.1 to 3.2). They are softer there: .76 at 1 pixel. With the change from 80 to 40 m it was 6.5, measured before the last fix.
- Cost at 98 m, all trees real: 3.1 ms before, 6.0 to 6.4 ms now. Most of it is not the samples but leaves drawn down to one pixel in place of two.

## Cost on the RTX 3080, trees and sums together

| to the first tree | 434 m | 298 | 238 | 178 | 138 | 98 | 58 | 8 m |
|---|---|---|---|---|---|---|---|---|
| ms | 1.8 | 1.6 | 2.0 | 2.4 | 3.3 | 6.4 | 8.7 | 12.2 |

Before: 0.3 ms at 434 m, 9 ms at most. The whole frame along the walk took 13.5 ms in the median and 21.9 ms at most, over 16.7 ms in the last 33 m (before: 10.7 and 15.1); this was taken before the last two code changes. **The sums cost about 21 ns for each pixel of forest** (12 ms for 0.57 million pixels at 100 m). Worked out, not measured: a screen full of summed forest would take about 43 ms.

## Memory

Measured, one hectare of 400 trees, on the card:

| cell | 0.0625 m | 0.125 m | 0.25 m | 0.5 m | 1 m | 2 m | 4 m | real trees |
|---|---|---|---|---|---|---|---|---|
| MB | 1,233 in the file format, not loaded | 505 | 133 | 31 | 5.5 | 1.0 | 0.2 | 682 |

Beside them, once for the whole scene: 474 for the draw lists (room for 12 million), 128 the sun's picture, 127 the trees' pictures, 14 the light within. Cells smaller than a leaf save nothing: at 0.0625 m the sums are larger than the trees.

Worked out from these, one square kilometre as dense as our hectare, the eye in the middle, nothing left out for being out of sight:

| cells at most | real trees up to | real | 0.125 m | 0.25 m | 0.5 m and up | all |
|---|---|---|---|---|---|---|
| 1 pixel | 180 m | 6.9 GB | 6.4 | 6.9 | 1.0 | **21 GB** |
| 2 pixels | 180 m | 6.9 GB | 0 | 1.7 | 1.8 | **10 GB** |
| 2 pixels | 60 m | 0.8 GB | 1.6 | 1.7 | 1.8 | **6 GB** |

- A square kilometre does not fit at one pixel on a card of 10 GB, of which mote asks about 5 (its README). The two finest sizes and the real trees are nearly all of it.
- R4's 1,000 trees, 2.5 hectares, held whole: about 1.7 GB real, 1.7 GB sums, 0.7 GB shared. Worked out; it fits, barely.
- Not tried: leaving out what is behind the eye or hidden by the crowns above, and tighter packing (28 bytes a record at 0.125 m).

## Deep shade under spruce is not an error

Rays traced through 89 of the trees, with up to 8 bounces, at the leaves seen from the forest's edge (`forest_sums shade`). Spruce leaves the sun does not reach: 624 of them.

- True light, all bounces: 1.6 to 2.9 % of what a leaf facing the sun gives, for a sky of 0.1 to 0.3 of the sun. What mote draws: 1.7 to 3.7 %. So the picture is 2 to 26 % too bright there, not too dark. In the darkest third (225 leaves) it is 17 to 33 % too dark, of almost nothing.
- Light bounced between leaves adds a quarter to a third to that shade, and still leaves it nearly black: the preset's spruce leaf gives back 5.8 % of green light (birch 21 %).
- Not touched. Two real faults were found in other species: shaded beech is drawn 40 to 70 % too bright, shaded birch 18 to 28 % too dark, because sky light is known only for each cubic metre and the bounce is a fixed share.

## A fault found and fixed at the end

Where a real leaf filled a part of a pixel, the ground or sky behind was mixed in before the sums stood in front of it. Snow shone through the trees as grey specks while they changed. Each part of a pixel now goes its own way. The clip and the times of the whole frame are from before this.

## What still looks wrong

- Real trees sparkle nearer than 120 m.
- Sums lack the glitter of single bright leaves on birches. It shows from about 100 m on when both are side by side.
- Up to 13.6 % too dark at 8 m if drawn there, which they are not.

## Not measured yet

The clip with the final code; the whole frame's time with it; other hours of the day (before: up to 12 % darker with a low sun behind the forest); 200 m to 2 km with the new cells; sharpness in the middle of the change; more than one hectare.

# Round 2 finished on the Mac (22 Dec 2026)

MacBook, M3 Max, headless Chrome, 1920x1080, `?room=0.6`. mote side: the local clone on the Mac, branch `telperion-trees`. **Frame times here are Mac times, taken while a test suite ran beside them; never put them next to the RTX 3080's.**

**The walk-in works: no jump, no pop and no edge was found where sums become real trees, neither in the hurried clip nor at walking pace. Cells of two pixels hold up and should be used. The change from 80 to 40 m does not hold up: birches look like clouds until they are about 45 m away. Keep 180 to 120 m.**

Every tree is grown from its own seed and its sums come from the same 400 trees. Pictures: `round2-mac-walk.jpg`, `round2-mac-variants.jpg`, `round2-mac-suns.jpg`.

## A condition for R4: the ground differs from card to card

The first picture on the Mac was wrong: the forest hung in the air. mote's ground on the Mac is 9.6 m lower at the hectare's middle than on the RTX 3080, and its shape around it differs by up to 6 m. **A list of trees with fixed heights is therefore not portable. Each foot must be settled on the ground that the running card draws.** Likely cause, read and not proven: mote rounds each level of its ground to 16-bit halves, and its log says "the world is partly made by the rounding of halves", so a last-digit difference between cards grows to metres.

Here the ground was measured on the Mac and the 400 trees were grown again on it (100 s, one thread). They are the same trees, leaf for leaf (16,964,170); only their feet moved. Sums lie on a fixed grid, so a tree cannot be moved up or down without adding its sums up again. Clips from the Mac are not frame-for-frame comparable with the desk's.

## The walk-in, judged by eye

I looked at the frames through the change at full size and enlarged, at about 20 m/s (the 22 s clip) and at 1.4 m/s. Faults first:

- **Pale dots at birch tops** from about 120 m on, a pixel or two wide. They stay with the tree and are there with all trees real, fainter in the reference of 192 samples. Likely thinned twigs drawn too wide.
- **The picture is softer in motion** than at rest, ground and trees alike. That is mote's smoothing over time.
- **While changing, the forest is a little darker than either form:** 8 to 10 % under the reference at 138 m, where sums are 7 to 8 % and real trees 2 to 5 % under it. Spread over 60 m of walking it is not seen.
- Real trees still sparkle nearer than 120 m.
- Not found any more: the grey specks of snow shining through.

| to compare | seen |
|---|---|
| **2 pixels a cell** against 1 | In motion hardly to be told apart. At rest birch twigs run together a little, seen when enlarged. The change stays invisible. |
| **change at 80 to 40 m** against 180 to 120 m | Between about 100 and 45 m crowns are cloudy and birch leaves come out of a haze. Pale trunks show the grid of the cells. Seen without enlarging. |

## Numbers behind it

Sharpness against 192 samples, strength at 1, 2 and 4 pixels (1 is equal), error in steps of 255:

| | 138 m | error | 108 m | error | 58 m | error |
|---|---|---|---|---|---|---|
| all real | 1.01 1.01 1.00 | 11.9 | .97 .99 .98 | 11.1 | .96 1.00 1.00 | 9.9 |
| as drawn, 1 pixel | .91 .97 1.00 | 12.5 | .90 .96 .98 | 12.1 | .93 .97 .99 | 10.7 |
| as drawn, 2 pixels | .71 .84 .96 | 13.7 | .80 .88 .95 | 12.9 | .92 .97 .98 | 10.7 |
| change 80 to 40 m | .86 .95 1.01 | 12.7 | .78 .91 1.00 | 13.4 | .62 .76 .91 | 13.9 |

Sparkle, sideways at 1.4 m/s, 100 m from the middle, against 128 samples: as drawn 9.2 (2 pixels: 9.1), change 80 to 40 m **6.3**, sums alone 3.1 (2 pixels: 3.1), ground 1.4 to 1.7. The nearer change takes away a third of the sparkle and pays for it with cloudy birches.

**Memory with two pixels:** the 0.125 m cells are not needed. Left off the card, the picture at 138 m differs by 0.7 of 255 and is no less sharp. That is 504 of 675 MB of sums a hectare. The 10 GB for a square kilometre stays arithmetic.

**Mac times, whole frame:** the first 340 pictures of the walk 20.7 ms in the median and 39.5 at most, the last 320 (78 m to 8 m) 35.3 and 61.3.

## Other suns: still darker

At 220 m, sums against real trees, red/green/blue in %:

| | 7:30 | 10:00 | 13:00 | 17:00 |
|---|---|---|---|---|
| from one side (45) | **-7 / -11 / -4** | -7 / -9 / -6 | -6 / -7 / -7 | -4 / -4 / -3 |
| from the other (225) | -2 / -3 / -2 | -4 / -6 / -4 | -5 / -8 / -5 | **-7 / -11 / -4** |

Hardly better than before (+2 to -12 %). It is worst where the shaded side is seen, mostly in green. By eye the sums look flatter there and lack bright leaves. Only the two whole forms were compared; no walk was recorded under these suns.

## 200 m to 2 km

Seven distances, cells of one and of two pixels: no line or step where one size of cell gives way to the next, and shape, species and shadow hold to 2 km. Two pixels are slightly softer when enlarged. Stills only: no flight was recorded beyond 434 m.

## Not done

- The RTX 3080 has to time the whole frame along the walk and the pass `sum blend` with the final code, with cells of two pixels.
- The green that is missing on the shaded side, and the pale dots, are found and not mended.
- Two pixels and the nearer change together were measured in stills only (58 m: .60 .74 .90, no better than the nearer change alone).

Clips, not in Git, in `raw/` on the Mac: `walk-in-after.mp4` (22 s, reference), `walk-in-2px.mp4`, `walk-in-near.mp4`, each with a `-small.mp4` under 2 MB; `walking-pace-1px-left-2px-right.mp4` and `walking-pace-far-left-near-right.mp4` (5 s at 1.4 m/s).

# R4 on the Mac: trees where the climate rule puts them (22 and 23 Dec 2026)

**Stopped in good order before the goal, because release 0.6.0 comes first. 1,049 trees from the climate list stand on mote's ground, each at its own place with its own seed and age, and the sums cost 2.7 times less. The 500 m forest, the walk-in clip and the picture from above were not made.** How to go on: `MOVE.md` in the local mote clone.

MacBook, M3 Max, headless Chrome, 1920x1080. Times are Mac times, taken beside a running test suite; never put them next to the RTX 3080's. Pictures: `r4-mac-stand.jpg` (434, 180 and 58 m from the first tree, and inside), `r4-mac-birches.jpg`.

## Faults, first

- **The stand is a square patch on bare ground.** It needs its neighbours: "What widening takes" below.
- **Old birches do not look like birches:** tiers with gaps, like a thin spruce. This is the grower's tree, not the export: see "Two birches".
- **Birch roots are white under a dark stem.** Bark turns dark by thickness, and the roots are thinner than the limit (0.237 m radius). Telperion's own still shows pale roots too, less harshly, because its old stem is lighter there. To fix.
- **Old birch stems are darker and plainer than in Telperion**, which lays its marks over a grey.
- **Pine bark is a loud orange** above 5 m. The colour is the preset's; mote's harder contrast makes it louder. Pine needles look nearly black.
- The way in ends in front of a birch stem. `way.py` in the clone finds a gap; not used yet.
- One picture showed a light patch of ground without texture. It is mote's, and was gone in the next run.
- The picture at 138 m was taken only with the old bark.

## The sums, 2.7 times faster

Each cell's look was worked out again for every ray that met it. Now it is worked out once and kept, 16 bytes a cell, and renewed in layers: the eye never moves more than 0.6 m, and no cell waits longer than 16 frames.

| pass `sum blend`, old and new shader in turn | before | after | gain |
|---|---|---|---|
| forest filling 704x540, straight down | 10.95 ms | 4.03 ms | **2.7** |
| a full 1920x1080 of it (worked out) | 61 ms | 22 ms | |
| six other views | | | 2.4 to 2.7 |

- The picture stays: mean difference 0.04 to 0.14 of 255, at most 5, light within 0.13 %.
- Keeping the looks costs nothing at rest, 0.33 to 0.44 ms at 1.4 m/s and 2.5 ms at 40 to 100 m/s, for one hectare.
- It takes memory: 133 to 184 MB a hectare for the 0.25 m cells.
- The RTX 3080 has not timed it.

## The place

A square of 190 m, middle 260 m west and 100 m south of the list's: 351 beeches, 246 pines, 227 oaks, 225 birches, 1 to 400 years old. This card's ground is 0.12 m below the list's in the median, 2.0 m off at most. No foot stands on more than 32 degrees. So the place makes sense on this card. Every foot was settled on the ground as measured here.

## Bark

The export gave each species one bark colour. Birch twigs were white, and pines orange from the foot. Now bark follows Telperion's rule by thickness and height, in the real trees and in the sums. White twigs probably were the pale dots on birch tops in round 2; the hectare was written again but not looked at, so that is not proven.

## Two birches

The same tree in Telperion's own still and on mote has the same numbers of leaves and wood points, and the same shape:

| seed | age | leaves | wood points | looks like |
|---|---|---|---|---|
| 2505005926 | 111 | 76,143 | 136,464 | tiers with gaps, 28 m |
| 187662319 | 38 | 35,824 | 67,363 | a birch, 13.5 m |

The list lets birches live to 180 years. The species was not touched.

## What the near tree lacks against Telperion's own drawing

From the two stills and from what the export leaves out:

- **Bark:** the dark marks and pores of birch, peeling, blotches, deeper furrows with age, lichen and moss, the dark foot. There is one relief picture a species, shaded but not raised.
- **Leaves:** veins and small bumps, gloss, differences in colour from leaf to leaf, the soft light round a crown. Each face has one colour. They look greener and harder.
- **Shape:** where branches meet, tubes run into each other without a collar.
- Flowers, fruit, dead leaves, autumn and wind.

## What widening takes

Growing is cheap: all 1,049 trees took 36 s with three workers and 2.6 GB of memory. Disk and card decide.

| | 190 m, measured | 500 m, worked out | 1 km, worked out |
|---|---|---|---|
| trees | 1,049 | 5,329 | 27,282 |
| leaves, wood points, millions | 12, 24 | 85, 157 | 307, 614 |
| disk: sums | 153 MB | 1.1 GB | 3.7 GB |
| disk: real trees | 444 MB, all | 2.1 GB, near the way in | 2.1 GB, near the way in |
| card: real trees | 0.43 GB | 2.1 GB | 2.1 GB |
| card: sums | 0.20 GB | 1.4 GB | about 5 GB, and 1.2 GB of index |
| card: light among the trees | 0.09 GB | 0.7 GB | about 5 GB |
| card, together with the lists | 1.1 GB | about 4.7 GB | about 13 GB |

**500 m fits this Mac.** It is prepared and not begun.

**The square kilometre does not fit, because of empty air.** The grids are boxes, and this square climbs 264 m. The cure, not built:

1. Cells of 0.25 m only within about 240 m of where a visitor goes, and 0.5 m and coarser beyond. Nothing is lost: from there on cells of 0.5 m are two pixels wide. That leaves about a quarter of the sums.
2. The light grid and the cells' index follow the slope instead of filling a box.

## Repeat

`forest_sums sizes <list.json> <every> <threads> <out.csv>` measures trees of a list, `forest_sums listed <list.json> <dir> <threads>` writes them. The steps before and after are in `MOVE.md` in the mote clone.
