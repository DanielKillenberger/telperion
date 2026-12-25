# Our renderer draws the trees inside a three.js scene: result of the prototype

Built and measured on 25 Dec 2026, RTX 3080, headless Chrome with WebGPU, three.js 0.187, base `b8d6a08e0`. Page: `apps/three-native/`. The library adds 707 lines and changes no published entry.

## Verdict

- **Joining: feasible.** Our renderer and three.js draw one picture on one device. Trees and game things hide each other correctly, near and far, and shade each other in both directions under one sun.
- **Speed: missed today.** 1,000 unique trees at 2560x1440 from the high camera take 66 ms (median) and 103 ms (99 %). The bar is 16.7 ms.
- **The joining is not what costs.** three.js and the shadow join take 0.8 ms of the card's time. Our own landscape page is as slow with as many trees.
- **Can the bar be reached?** From the high camera perhaps, and narrowly, by the six steps below; a trial of the first two brought the card from 50 to 29 ms. From the ground it is not shown: the best trial setting still takes 21 ms.

![Four views of 1,000 trees and 24 boxes](one-picture.jpg)
![Shadows both ways](shadows-both-ways.jpg)

A 10 s clip of 1,000 trees, wind and moving boxes is in `raw/clip.mp4` (22 MB, not committed; `scenarios/clip.mjs` makes it again). It was drawn picture by picture, so it says nothing about speed.

## What was checked

| | Result |
|---|---|
| R1 one device | Met. 60 s with two resizes: 3,735 pictures, no error |
| R2 hiding, 1,000 trees from 1,000 seeds | Met. Our sky, ground and post are off; leaf edges in front of a box are clean at 4 samples |
| R3 one camera, one sun, shadows both ways | Met |
| R4 our wind while boxes move | Met |
| R5 speed | Measured, bar missed |
| R6 planting while running | Regrowth met: the regrown tree's picture is byte-identical. The 33 ms bar is not met |
| R7 this file | |

## Speed (R5)

Whole pictures, from the first line of script to the card having finished: three.js, wind and shadows included, camera turning, 600 pictures each, no other job on the card. Milliseconds.

| Trees | Size | View | Median | 99 % | Worst | Script median / 99 % |
|--:|---|---|--:|--:|--:|--:|
| 1,000 | 1920x1080 | high | 53 | 93 | 117 | 10 / 48 |
| 1,000 | 1920x1080 | ground | 80 | 102 | 183 | 11 / 34 |
| 1,000 | 2560x1440 | high | 66 | 103 | 201 | 11 / 48 |
| 1,000 | 2560x1440 | ground | 114 | 148 | 221 | 12 / 43 |
| 4,000 | 1920x1080 | high | 76 | 134 | 137 | 18 / 70 |
| 4,000 | 1920x1080 | ground | 95 | 146 | 215 | 15 / 63 |
| 4,000 | 2560x1440 | high | 93 | 137 | 156 | 19 / 62 |
| 4,000 | 2560x1440 | ground | 133 | 189 | 277 | 16 / 65 |

| | 1,000 trees | 4,000 trees |
|---|--:|--:|
| Growing in the browser | 20 to 23 s | 71 s |
| Forest on the card | 2.2 GB | 4.6 GB |
| Whole card, 1.6 GB of it other programs | 3.7 to 4.3 GB | 5.9 to 6.5 GB |
| Browser's main memory | about 5 GB | 10 to 11 GB |

Other work ran on the processor (load 8 to 15 of 16 threads), so script times are somewhat high. Growing used that shared processor too.

## 1. Has our forest become slower? Yes, 3.4 times since 11 Dec

The native flight, 1,024 trees, 1920x1080, mean card time over the same eight poses, all measured in one night:

| Commit | Mean ms | |
|---|--:|---|
| 11 Dec, `16303e797` (#178's branch) | 13.6 | agrees with the 13.9 to 15 in the goal log |
| 13 Dec, #224 | 15.2 | |
| 14 Dec, #234 | 21.8 | +6.6 over #225 to #234, the last with new light, sky and leaf shading |
| 15 Dec, #237 | 21.2 | |
| 18 Dec, #285 | 33.1 | +12 over the merges #238 to #285 |
| 20 Dec, #306 | 23.9 | that spec won back 9 |
| 20 Dec, #307 | 25.6 | |
| **21 Dec, #308** | **33.9** | **+8.3 in one merge: orientation, shape and colour of each blade** |
| 21 Dec to 23 Dec, #311, #314, #323 | 35.6, 35.4, 35.3 | none of these is a cause |
| 23 Dec, #341, #342, #343 | 38.4, 39.1, 38.9 | |
| 24 Dec, #355 | 39.5 | |
| **24 Dec, #353** | **43.0** | **+3.5: leaves lay their depth first, so each leaf corner is worked out twice** |
| 24 Dec, #368 | 43.7 | |
| 24 Dec, #357 | 46.5 | +2.8 |
| 25 Dec, master `d6991c087` | 46.2 | |

The poses, tree count and leaf count (within 2 %, except 14 to 16 million instead of 18 million on 13 and 18 Dec) stayed the same. The cost sits in the vegetation pass. No gate looks at this number, so nobody saw it.

## 2. What is drawn, and where the factor to `telperion/forest` is

The prototype's wood, built natively, with the card's own counters around each part. 1,000 trees, 2560x1440, 4 samples, camera still.

| High camera | ms | Million vertices | Million triangles | Million shaded pixels |
|---|--:|--:|--:|--:|
| Leaves, depth first | 10.3 | 35.0 | 17.9 | 16.9 |
| Leaves, shaded | 22.9 | 35.0 | 17.9 | 5.0 |
| Wood, depth first | 1.1 | 11.0 | 7.1 | 0 |
| Wood, shaded | 2.5 | 11.0 | 7.1 | 0.4 |
| Shadows, leaves | 3.8 | 12.6 | 6.6 | 9.4 |
| Shadows, wood | 0.1 | 1.4 | 1.6 | 0 |
| **Sum** | **41** | **106** | **58** | |

| Ground camera | ms | Million vertices | Million triangles | Million shaded pixels |
|---|--:|--:|--:|--:|
| Leaves, depth first | 29.4 | 121.5 | 84.4 | 32.1 |
| Leaves, shaded | 69.7 | 121.5 | 84.4 | 2.9 |
| Wood, both times | 3.9 | 15.3 | 10.6 | 1.0 |
| Shadows | 11.1 | 41.2 | 22.5 | 12.1 |
| **Sum** | **114** | **299** | **202** | |

`telperion/forest` on the same places, kinds, views and size (20 models of the same four species, WebGPU, no wind):

| | Ours | `telperion/forest` | Factor |
|---|--:|--:|--:|
| High, triangles a picture with shadows | 58 million | 14.4 million | 4.0 |
| High, card time | 41 ms | 5.9 ms | 7.0 |
| Ground, triangles | 202 million | 28.2 million | 7.2 |
| Ground, card time | 114 ms | 7.3 ms | 16 |

So the factor is:

- **Too many leaf pieces, 4 to 7 times.** From above we draw 18 million leaf triangles into 3.7 million pixels, twice.
- **Each leaf corner is dear, about 2 times.** The shaded leaf pass costs 0.6 ns a vertex, the same corners depth-only 0.2. The pass hands 14 values from corner to pixel; on 11 Dec it was 7. Keeping only the 6 that vary over a leaf, or name its material, halves the pass: 22.7 to 11.7 ms from above, 69.8 to 35.5 on the ground. In that trial the other values were constants, so its colours are wrong; it measures the cost only.
- **Leaves are drawn twice.** Leaving their depth pass out (#353) is 3.7 ms faster from above and 16 ms on the ground, although more pixels are then shaded. It may still pay on other cards; it came with work on a Mac.
- **Not the samples:** one sample instead of four saves 3 to 4 ms of 41.
- **Not overdraw or pixel shading:** 5 million shaded pixels for a 3.7 million pixel picture.
- **Not wood triangles** (3.6 ms). The wood's tessellation and the wind are separate costs, and count when the camera moves (below).

## 3. The shortest way to the bar

Trials on the same wood, still camera, 2560x1440, card time in ms:

| | High | Ground |
|---|--:|--:|
| As is | 39.8 | 113 |
| A: few values from corner to pixel | 28.4 | 76.5 |
| B: leaf detail limits doubled (groups 2.8 to 5.6 px, leaf shape 0.35 to 0.7 px) | 20.9 | 39.5 |
| A and B | 16.0 | 31.0 |
| A and B with the limits four times as high | 11.6 | 21.4 |
| No leaves at all | 8.7 | 16.6 |

![Limits as they are, doubled, and four times](detail-limits.jpg)

Doubled limits are hard to tell apart in these stills. At four times, spruces lose fill and show strokes. Motion was not looked at.

A and B in the page itself, camera turning, high view: the card's sum falls from 49.8 to 29.4 ms, the whole picture from 66 / 103 to 48 / 81 ms (median / 99 %). With no tree in full near detail, whole pictures take 27 / 62 ms.

| Step | Card time left, high view, turning | How it was measured |
|---|--:|---|
| Today | 49.8 | page |
| 1. The shaded leaf pass hands over few values; the rest is worked out once a leaf | | |
| 2. Leaf limits doubled | 29.4 | both together, in the page |
| 3. The far shadow map is kept while only near trees sway | about 24 | shadow 8.3 to 2.9 ms with no near trees |
| 4. Wood is tessellated again only where its detail changes, not at every camera move | about 19 | 5.3 ms turning, 0 standing |
| 5. Wind is worked out only for trees whose sway shows | 16 to 19 | 3.1 ms in all; 0 when calm. The share that can go is not known |
| 6. Limits four times as high for far trees, once groups keep a crown's cover | about 12 to 15 | 4.3 ms between the two limits, still camera |

Steps 3 to 6 are upper bounds from leaving work out, not from a cure. They bring the card under 16.7 ms with little to spare. Script and hand-over add about 5 ms to a whole picture as measured here (27 ms against 22 ms on the card, without near trees), so a picture from start to end would take 17 to 20 ms. Sixty pictures a second could still hold, because script and card work side by side; the bar as R5 measures it would need about 3 ms more.

**The 99 % needs the page's thread as well.** Its slowest pictures come from taking in a near tree's finer mesh: decoding takes 40 to 60 ms in one piece. That belongs in a worker or in slices. The wind of 16 near trees costs about 4 ms in every picture. Without near trees the script takes 2.3 ms.

**Ground view:** shadows alone are 10 to 11 ms, nearly all leaves in the near map, drawn every picture. Without a coarser rule there the ground view stays above 16.7 ms.

**What the spruce work would change.** Its trial had groups of 0.4 m at 100 m. At 2560x1440 that is 6 px, the size at which our groups change today, so at the same piece count it brings no speed by itself. What it brings is cover: groups that keep a crown full are what lets step 6 raise the limits without thin spruces. Its R4 (no more than 5 % slower) holds the cost level; I suggest measuring its rule at doubled limits too, before it is merged.

## Planting while running (R6)

- Handing over a grown tree takes 0.7 to 3.8 ms on the page's thread; it grows for 8 to 350 ms in a worker. Removing takes under 1 ms, and the place is used again.
- Pictures over 33 ms: 1 while planting at the high camera with 100 trees; on the ground with near detail on, 123, against 4 with nothing planted. The cause is again the refining of near trees on the page's thread.

## Download

The renderer module is 4.67 MB, 1.56 MB with gzip, 1.13 MB with brotli, plus 132 KB of glue script. The generator (1.63 MB) comes on top.

## What broke, and what works only here

- three.js takes an outside colour texture as single-sampled. The page overrides one private method of three.js (`countSamples`). It needs a small fix in three.js, or our picture at one sample.
- The game's shadow maps are read from a private place of the renderer (`renderer.backend.get`).
- three.js replaces `device.onuncapturederror`; errors must be listened for with `addEventListener`.
- Reversed or logarithmic depth: the picture stays right, the shadows break. The join must convert the depth.
- Our renderer skips a picture when two are under way. The page then skips its own too, or old trees would lie over new boxes.
- One sun only. The game's sky light is an approximation from a hemisphere light; the game's fog does not reach the trees; the camera may not roll or be offset.
- The game must say in which box its shadow casters stand.
- Workers keep each tree's grown state, 3 to 4 MB a tree, also after it is removed.
- Trees here grow without their neighbours' shade.
- Not tried: post-processing targets with other sample counts, other cards, other browsers, colours side by side with our own page, more than four species.

The landscape page's and the Studio's headless checks pass with the changed renderer. The full gate did not run; this is a prototype.

## Proposed design

One entry, `telperion/native`, for `WebGPURenderer` only:

```ts
const trees = await NativeForest.create({ samples: 4 });      // refuses by name without WebGPU, and points to telperion/forest
const renderer = new WebGPURenderer({ device: trees.device });
scene.add(trees.object);
trees.sun(light, { casters: box });
const id = await trees.plant({ family, seed, age, position, yaw });   // grows in a worker
trees.move(id, position, yaw); trees.fell(id, cut); trees.remove(id);
trees.wind = { strength, direction, gust };
trees.update(camera, seconds);                                // before renderer.render
trees.dispose();
```

- **Reused:** the forest renderer whole, its streaming, wind, shadows and felling; the landscape page's worker pool; presets.
- **New, from here after a rewrite with tests:** the hosted picture, the shadow join, planting into a used place, the page's picture and shared sun (about 300 lines of TypeScript).
- **Still to build:** moving a tree, depth conversion in the join, freeing a tree in its worker, see-through things (they were right in a still, see `see-through.jpg`), `telperion/sight` for these trees.

Order of pull requests:

1. **The flight's card time becomes a checked number**, so that it cannot grow unseen again.
2. **The shaded leaf pass, few values** (step 1). No change to the picture intended.
3. **Leaf limits and groups** (steps 2 and 6), with the spruce work.
4. **Work that repeats while nothing changed:** far shadow map, tessellation, wind (steps 3 to 5).
5. **Near trees off the page's thread:** decoding and wind.
6. **Decision point:** measure this page again. Build on only if the high camera holds the bar.
7. **The hosted renderer and the entry**, then **moving, felling and sight**, then the README example and size ceilings.

1 to 5 help the landscape page and the native flight whether or not 7 follows.

Risks: the steps' savings may overlap and add up to less; raised limits may show in motion; two of three.js's private parts are used; the ground view has no shown way under 16.7 ms; 5 GB of browser memory for 1,000 trees is much for a game.

## Run it again

- Page and scenarios: `tests/browser/three-native.mjs <query> scenarios/<name>.mjs`, with `npm run dev` or the site's vite on port 5391 (`BROWSER_URL`).
- Counters: `counts/counts.patch` on `c43bde69a`, then example `grove_counts`; `counts/few-values.patch` for trial A. Throwaway code, never to be merged.
- `telperion/forest` on the same wood: `counts/three-forest-same-wood.py`, then `scenarios/three-forest.mjs` with `PAGE=three-forest.html`.
- Flight at a commit: `counts/flight-at.sh`.
