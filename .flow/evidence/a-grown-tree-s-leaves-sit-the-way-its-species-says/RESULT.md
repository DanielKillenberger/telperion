# Result: a grown tree's leaves sit the way its species says

24 Dec 2026. Base of every comparison unless stated: the leaf-length branch at `8aba60904`. The desktop was shared, so load stands beside the numbers.

## Pictures

`sheets/`: one JPEG per species, before on the left and after on the right, whole above and close below, 1,200 px a picture. Twelve presets and twenty library species, all at their stored rows. Four species have a second sheet, `-fitted`, with rows fitted by eye.

- The willow's leaves hang. The other broad presets keep their crowns.
- Conifers and palms look as before. Many library conifers carry rows nobody ever read (`forwardLean` 0.05, `leanRise` 1.2); on their needle shoots these give the look they had.
- Frangipani (`cauline` 0.32) now bears its leaves towards the shoot ends, as the species does, and so has fewer.

`five-shipped-species.jpg` holds the five shipped species that change most, before beside after, whole and close: weeping willow, Telperion, Oregon white oak, Japanese maple, European beech.

## Values to choose (owner)

None of these is stored. Poses are from the photographs named in `pilot-ten/NOTES.md` (branch `species/pilot-ten`).

| Species | Stored `upward` / `outward` / `forwardLean` | Fitted | Why |
|---|---|---|---|
| 71 ghost gum | -1 / 0 / -0.2 | -3 / 0 / 0 | old leaves hang straight down; at -1 they only half hang |
| 196 rubber | 0.14 / 0.3 / 0.25 | -0.7 / 0.3 / 0 | three leaflets hang from a long stalk, pointing down and out |
| 111 lime | 0.14 / 0.3 / 0.25 | -0.3 / 0.3 / 0.2 | level to slightly hanging |
| 185 teak | 0.14 / 0.3 / 0.25 | -0.3 / 0.5 / 0.1 | large leaves, out and a little down |

One shipped preset changed its rows, the Norway spruce (`forwardLean` 0.67, `leanRise` 1, `upward` 0.05): they state the angle its needles already had.

## Cost

Leaf count at unchanged `cauline`: the same on every broad species measured (birch: 40,525 shoots of 5 before, 202,625 leaves after). Needle shoots change by less than 1.1 percent.

The build alone (`generation_stages`, 4 threads, 7 rounds, load 6 to 8):

| Tree | Build, ms | Peak, MiB |
|---|---|---|
| silver birch | 149 to 147 | 82.8 to 84.2 (+1.7 %) |
| weeping willow | 233 to 236 (+1.4 %) | 108.6 to 107.8 |
| European beech | 195 to 189 | 136.0 to 135.3 |
| Telperion | 1664 to 1608 | 307.6 to 288.4 |
| ghost gum | 212 to 216 (+2.1 %) | 61.2 to 66.0 (+7.7 %) |
| hawthorn | 479 to 481 | 124.2 to 127.3 (+2.5 %) |
| umbrella thorn | 444 to 340 | 235.5 to 239.3 (+1.6 %) |
| crape myrtle | 158 to 159 | 69.2 to 67.2 |
| pomegranate | 463 to 452 | 170.7 to 173.1 (+1.4 %) |

The host's line of 5 percent stands on birch, willow and beech, and all three keep it. The ghost gum, a small tree with 237,000 more leaf places to hold, is past it by 4.8 MiB. It was 6.4 MiB until its parts were joined in eight rounds.

Studio, medians of three rounds, on the earlier base `18eaa4b17`, load 7 to 22:

| Tree | Opened, ms | Whole, GPU ms | Close, GPU ms |
|---|---|---|---|
| silver birch | 4021 to 4386 (+9.1 %) | 5.3 to 5.5 | 7.2 to 5.7 |
| weeping willow | 4683 to 4482 | 6.1 to 6.1 | 8.7 to 8.0 |
| European beech | 4156 to 4481 (+7.8 %) | 10.2 to 6.7 | 10.5 to 10.4 |

three.js, WebGL, 61 frames, medians of three alternating rounds, load 17 to 20. The last column is a trial that is not in this branch: five leaves to an instance, with the same picture to the pixel.

| Tree, distance | Before, ms | After, ms | Five leaves to an instance |
|---|---|---|---|
| silver birch, 40 m | 3.4 | 6.0 (**+76 %**, past the line) | 3.0 |
| silver birch, close | 3.9 | 5.8 (**+49 %**, past the line) | 3.8 |
| weeping willow, 40 m | 5.2 | 4.7 | 4.3 |
| weeping willow, close | 6.2 | 6.0 | 6.1 |
| European beech, 40 m | 6.6 | 6.4 | 6.3 |
| European beech, close | 5.3 | 5.2 | 5.2 |

An earlier set at load 5 to 8 gave the birch 3.35 to 6.05 and 3.95 to 5.9. The cause is the size of an instance: a birch leaf is 45 vertices, and the card draws many very small instances slowly.

`species_measure` now reads a birch's leaf area six times larger. Five of that is the count; the rest is that it had measured only the first and smallest leaf of each shoot. What is drawn has not grown: the triangles are the same number.

## R8

`species_measure` counts stems that began as side shoots at the ground and reports the thickest, and one leaf shrunk to nothing no longer stops it. Crape myrtle: 6 to 8 stems, 16 to 17 cm at 40 years, 25 cm at 60. Still open: a frangipani that forks just above the ground is refused, because no single stem crosses breast height.

## Live in the browser

The MergeFoundry browser has no WebGPU adapter, so the headless scripts ran instead.

- `npm run test:render`: passed at `4635cb7d4`, 11 presets, all views, two timing sessions. The three commits after it changed which leaves outlast the winter, in the core and in four shaders.
- `npm run test:landscape`: **fails on the base and on this branch alike**, on one missing file (404) that the page asks for. Each was run twice, by turns, under changing load:

| | Before | After |
|---|---|---|
| First tree, ms (limit 5,000) | 2,561 and 2,999 | 5,725 and 3,059 |
| Slowest twentieth of frames in growth, ms | 50 and 50 | 66.7 and 50 |
| All 256 trees grown, s | 51.7 and 64.4 | 53.1 and 66.5 |
| Graphics memory at the end, MB | 759 and 778 | 913 and 850 (about +15 %) |
| Graphics memory at its peak, MB | 861 and 870 | 1,036 and 974 (about +16 %) |

The first run after the change missed two limits that the second kept. The valley's oaks, birches, beeches and spruces need about 15 percent more graphics memory. The extra sits in the leaves' places: in a native forest of 32 such trees they grew from 6 to 11 MB, and nothing else grew. The host accepts it for now.

## Tests that draw

`thinning` and `prefix_lod` pass, with #357 below this branch. `element_steps` passes on all seven plants since `small-leaves-are-not-darkened-by-their-own-depth-steps` lies below. Without that it failed on one, a beech with leaves of 24 leaflets.

| Step of the beech with leaflets, triangles of 144 | Green, mean of three suns | Without the darkening between near surfaces |
|---|--:|--:|
| 4 | -11.9 % | -5.5 % |
| 8 | -8.4 % | +0.2 % |
| 32 | -5.8 % | +0.1 % |
| 48 | -7.1 % | -0.5 % |

The second column was read with the sun off, where the errors are largest: -24.6, -18.7, -17.6 and -17.0 % with that darkening.

**The cause is that darkening (`ssao.wgsl`), not the leaf's light.** Its search takes nearby leaves for walls, and a few broad blades for more of them than many small leaflets. Now a leaf takes less of it the smaller it is on the screen, and the four steps read -5.7, -1.9, -0.1 and -1.8 %. While the five leaves of a shoot turned every way the two came out alike; leaves that sit alike show the difference. Ruled out by a run each: the colour of the underside, the leaf's cup and curl, its variation in form, the crown's shade, the lobes' shade and the bent normals. An earlier version of this section guessed that a flat leaf takes the light a little less than a curled one. That was wrong.

The shipped trees, measured the same way before that change, green light over three suns (the beech's farthest step is +0.1 % now, its next -0.6 %):

| Tree, step | Before | After |
|---|--:|--:|
| silver birch, farthest | -6.0 % | -2.2 % |
| weeping willow, farthest | -5.5 % | -6.0 % |
| weeping willow, next | +0.1 % | -3.4 % |
| European beech, farthest | -11.5 % | -12.5 % |
| European beech, next | -1.1 % | -8.2 % |
| Oregon white oak, farthest | -4.6 % | -4.6 % |

## A share of a crown

A tree may be built with a share of its leaves (export, Unreal, and the streamed forest at 0.3). The overlap below this branch assumes that each leaf stays or goes by itself. A broad shoot's leaves stayed or went together, so a share looked more crowded than it was and drew too little leaf area. Each leaf now decides by its own key. Leaf area drawn against what the full crown calls for:

| Tree at 30 years | Share | Before | After |
|---|--:|--:|--:|
| silver birch | 0.3 / 0.1 / 0.03 | -4.9 / -22.2 / -52.2 % | 0.0 / -0.4 / -1.0 % |
| weeping willow | 0.3 / 0.1 / 0.03 | -4.8 / -21.3 / -50.4 % | -0.3 / -0.9 / -1.5 % |
| Yoshino cherry | 0.3 / 0.1 / 0.03 | -6.4 / -27.5 / -55.4 % | -0.3 / -3.1 / -9.8 % |
| European beech | 0.3 / 0.1 / 0.03 | -1.9 / -11.6 / -34.2 % | 0.0 / +0.5 / +4.0 % |
| Japanese maple | 0.3 / 0.1 / 0.03 | -1.3 / -8.7 / -28.9 % | -0.3 / -1.6 / -5.4 % |

Oak, spruce and pine stay within about 3 percent, as before. The cherry at 0.03 is about 116 leaves. A full crown is unchanged. Building the birch at 0.3 took 50 ms and takes 52 (median of nine, load 12).

The count sorts leaves on a grid of 1,024 to a side. The finest grid a shipped tree asks for is 380 (Yoshino cherry, 2 to the power 8.56), so the case of leaves finer than that grid does not arise.
