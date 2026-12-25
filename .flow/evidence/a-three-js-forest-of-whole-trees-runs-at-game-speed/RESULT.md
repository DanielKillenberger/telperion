# Whole-tree steps: what was measured

24 Dec 2026, RTX 3080, headless Chromium, WebGL, three.js 0.187, trees 40 years old, on master 1e9df9fdc. Each step is seen from the nearest distance it is drawn at, a group 6 pixels wide. Run again with `trial/steps.mjs`.

## The steps in pictures

| Tree | Step, from | Triangles, crown + wood | Cover, mean and least side | Top off | Outline off | Light, with / against the sun |
|---|---|---|---|---|---|---|
| Norway spruce | 1.6 m, 400 m | 4,176 + 6,024 | 100.1 / 97.8 % | 1 px | 0.9 of 57 px | **110.0** / 90.1 % |
|  | 0.8 m, 200 m | 18,114 + 23,092 | 99.6 / 98.3 % | 1 px | 1.4 of 114 px | **110.9** / 92.2 % |
|  | 0.4 m, 100 m | 57,822 + 80,366 | 99.7 / 99.2 % | 1 px | 1.7 of 230 px | **112.3** / 92.6 % |
|  | 0.2 m, 50 m | 142,698 + 220,832 | 100.2 / 100.0 % | 1 px | 1.8 of 465 px | **113.6** / 92.2 % |
| Scots pine | 0.8 m, 200 m | 1,614 + 2,528 | 100.0 / 98.9 % | 1 px | 1.0 of 65 px | 105.2 / 96.8 % |
|  | 0.4 m, 100 m | 5,052 + 7,036 | 99.5 / 98.2 % | 1 px | 0.8 of 129 px | 107.0 / 95.1 % |
|  | 0.2 m, 50 m | 12,276 + 17,452 | 99.5 / 99.2 % | 1 px | 1.0 of 260 px | 108.5 / 91.8 % |
| Silver birch | 1.6 m, 400 m | 19,000 + 3,430 | 103.3 / 100.8 % | 1 px | 1.1 of 58 px | 102.0 / **111.6** % |
|  | 0.8 m, 200 m | 75,600 + 13,042 | 102.7 / 101.4 % | 2 px | 1.5 of 115 px | 100.2 / 105.7 % |
|  | 0.4 m, 100 m | 224,480 + 43,240 | 102.2 / 102.0 % | 1 px | 1.8 of 229 px | 101.8 / 106.0 % |
|  | 0.2 m, 50 m | 475,520 + 107,624 | 101.3 / 100.6 % | 1 px | 1.8 of 465 px | 101.2 / 105.1 % |
| Yoshino cherry | 0.8 m, 200 m | 24,988 + 7,266 | 98.4 / 94.8 % | 0 px | 1.4 of 52 px | 106.0 / 99.6 % |
|  | 0.4 m, 100 m | 89,046 + 26,974 | 99.2 / 98.0 % | 1 px | 1.3 of 105 px | 100.6 / 100.4 % |
|  | 0.2 m, 50 m | 243,964 + 74,012 | 99.5 / 99.2 % | 3 px | 1.4 of 213 px | 100.2 / 100.0 % |
| Oregon white oak | 0.8 m, 200 m | 6,664 + 6,254 | 103.5 / 102.2 % | 1 px | 1.0 of 70 px | 108.1 / **119.8** % |
|  | 0.4 m, 100 m | 20,952 + 20,656 | 103.4 / 102.8 % | 1 px | 1.3 of 140 px | 108.6 / **116.1** % |
|  | 0.2 m, 50 m | 48,840 + 49,566 | 103.4 / 103.1 % | 1 px | 1.7 of 286 px | 107.1 / **114.0** % |

The bar: top within 2 pixels or 1.5 %, outline within 2 pixels or 2.5 % on every side, cover 95 to 105 % on average and 90 % on each side, light within 10 %. Shape and cover are read from 8 sides, light from 2, with the sun behind the camera and before it. Every step holds height, outline and cover. **Eight light numbers on three trees are over 110 %:** the spruce's four steps with the sun (its coarsest by 0.03), and against it the birch's 1.6 m and all three of the oak. The host accepted on 24 Dec 2026, for the first pull request only, the oak up to 120 % and the birch's 1.6 m step up to 112 %. **The spruce misses the bar**: 110.0 to 113.6 % with the sun, where it read up to 111.9 % before master's bark, flowers and leaf maps. Repeated readings of its 1.6 m step spread from 109.1 to 112.8 %. The miss stays open and is no new limit. A likely cause, not tested here: a needle's normal is read outside the needle, so the sharp tree is itself lit wrongly. On a pine shoot another worker measured it 13 % too dark with the sun behind the eye and 21 % too bright with the sun ahead. The numbers are read again once that is repaired. The pine came under the bar in the same run. The bar stays: the second pull request has to bring oak, birch, spruce and pine under it.

`still-<tree>.jpg` has one row a step at 6 pixels a group: the full tree, the same drawn sharply, the step, then the three against the sun. `still-spruce-heights.jpg` and `still-oak-heights.jpg` show the trees 80, 160 and 320 pixels high.

The full tree is drawn as #343 draws it, with its bark's and leaves' maps; a step has none. Before #343 the oak read 116.8 % and the birch 107.1 % at their coarsest step, so the maps moved this by 3 to 4 points. A step whose leaves wore the mean of the same maps read 65 to 72 % against the sun on the oak and the birch, so it stays plain.

## The reference for light

Light and cover are held to the tree drawn sharply, light at 240 pixels a metre (480 for the spruce, 960 for the pine) and cover at half that, and not to the full tree at one pixel each. Drawn from afar in ordinary pixels the full tree is itself wrong: a needle is a tenth of a pixel wide, and the card reads its normal past its edge. Against the sun the pine comes out 179 to 227 % as bright as the sharp tree and the spruce 129 to 192 %; under Three.js's plain light both were near 300 %. The host settled this reference on 23 Dec 2026.

## Why some steps are too bright

1. **Mostly it was the plain material.** Without light passing through leaves, a crown against the sun is nearly black, and small errors are a large share of it. With #338's light, at 12 pixels, the birch fell from 27 to 3 % too bright and the pine from 25 to 6 %.
2. **What is left is probably shade inside a group.** Leaves of one group shade each other. The one piece in their place cannot shade itself, so it stands in the sun a little more. With shadows switched off, a young oak is within 2 % both ways, and a young pine's excess with the sun falls from 18 to 7 %. On the grown trees this is probable, not proven.
3. **It is not the hidden sky.** Each piece carries the mean of its leaves' shares, and with that share taken out altogether a young oak still reads 112 %.

## Bare trees

A bare twig drawn from afar has the same fault as a needle: against the sun a bare young oak in full detail reads 210 to 215 % of the sharp one, and its steps 224 to 252 %. So the test holds a bare tree's height, outline and cover, and not its light.

The grown trees without their leaves, 6 pixels a group:

| Tree, bare | Step | Cover, mean and least side | Top off | Outline off |
|---|---|---|---|---|
| Norway spruce | 1.6 m | 102.2 / 97.4 % | 1 px | 1.7 of 57 px |
|  | 0.8 m | 101.3 / 98.0 % | 1 px | 2.4 of 114 px |
|  | 0.4 m | 101.4 / 100.1 % | 1 px | 3.1 of 229 px |
|  | 0.2 m | 101.8 / 101.2 % | 1 px | 3.2 of 465 px |
| Scots pine | 0.8 m | 100.4 / 99.0 % | 2 px | 1.6 of 64 px |
|  | 0.4 m | 100.7 / 99.8 % | 2 px | 1.7 of 128 px |
|  | 0.2 m | 100.5 / 99.4 % | 3 px | 1.8 of 258 px |
| Silver birch | 1.6 m | 100.7 / 97.7 % | **3** px | 1.9 of 57 px |
|  | 0.8 m | 101.5 / 99.3 % | **5** px | 2.7 of 114 px |
|  | 0.4 m | 101.2 / 100.1 % | **4** px | 4.0 of 227 px |
|  | 0.2 m | 101.7 / 100.9 % | 5 px | 5.3 of 461 px |
| Yoshino cherry | 0.8 m | 99.9 / 97.2 % | 1 px | **2.1** of 52 px |
|  | 0.4 m | 100.8 / 99.3 % | 2 px | **3.1** of 105 px |
|  | 0.2 m | 101.2 / 100.1 % | **4** px | 3.6 of 213 px |
| Oregon white oak | 0.8 m | 99.6 / 98.1 % | 2 px | 1.9 of 68 px |
|  | 0.4 m | 100.0 / 99.5 % | **3** px | 2.5 of 138 px |
|  | 0.2 m | 100.5 / 99.7 % | 3 px | 4.2 of 284 px |

Cover holds everywhere. The top misses its 2 pixels on the birch, the cherry and the oak, and the outline misses by up to half a pixel on the cherry's two coarser steps. The top is off one way or the other: a twig's tip is a fraction of a pixel wide there, so which pixel first shows it is chance. Read four times as finely, from the same distances and in the same pixels as above:

| Tree, bare | Step | Top off | Outline off |
|---|---|---|---|
| Yoshino cherry | 0.8 m | 0.8 px | 1.3 of 53 px |
|  | 0.4 m | 0.5 px | 1.8 of 109 px |
|  | 0.2 m | 0.3 px | 1.6 of 234 px |
| Silver birch | 1.6 m | 1.0 px | 1.5 of 57 px |
|  | 0.8 m | 1.3 px | 2.0 of 115 px |
|  | 0.4 m | 1.5 px | 2.5 of 237 px |
|  | 0.2 m | 0 px | 2.4 of 491 px |
| Oregon white oak | 0.8 m | 1.0 px | 1.4 of 71 px |
|  | 0.4 m | 0.5 px | 1.4 of 150 px |
|  | 0.2 m | 0.3 px | 1.1 of 333 px |

All three are inside the bar there, the cherry too, so the error is the sampling of thin twigs and not the shape. The host set the limits for a bare tree on that condition: top within 5 pixels, outline within 3.5 pixels or 2.5 %.

## WebGPU

Both steps of a 15-year spruce and a 12-year cherry, without shadows, with the sun and against it, on WebGPU's own backend and in WebGL: cover within 0.1 %, mean green within 2 %.

## Near trees: the leaf's own levels, 1 pixel off

With #339 a leaf or shoot has levels of its own. `buildThreeTree(output, family, { error })` draws the coarsest that strays at most `error` metres. Each is seen here where it strays exactly 1 pixel, from one side, held to the sharp tree. `near-<tree>.jpg` has one row a level: full tree, sharp, level, then the same against the sun.

| Tree, age | Level, triangles, from | Cover | Light, with / against the sun |
|---|---|---|---|
| Norway spruce, 15 | 12.3 mm, 6, 18 m | 98 % | **117** / 92 % |
|  | 7.3 mm, 64, 11 m | 103 % | 104 / **112** % |
|  | 2.5 mm, 480, 3.8 m | 100 % | 101 / 96 % |
|  | 1.8 mm, 580, 2.7 m | 100 % | 101 / 99 % |
| Scots pine, 15 | 28.9 mm, 6, 43 m | **91 %** | **116** / 96 % |
|  | 17.1 mm, 64, 26 m | **94 %** | 97 / **126** % |
|  | 6.3 mm, 256, 9.5 m | 101 % | 105 / 100 % |
|  | 2.1 mm, 512, 3.2 m | 100 % | 104 / 99 % |
|  | 1.3 mm, 828, 2 m | 99 % | 96 / 98 % |
| Silver birch, 15 | 10.7 mm, 40, 16 m | **88 %** | 100 / 101 % |
|  | 5.3 mm, 60, 8 m | 96 % | 101 / 103 % |
|  | 2.7 mm, 100, 4 m | 100 % | 101 / 102 % |
| Oregon white oak, 25 | 19.5 mm, 8, 29 m | **94 %** | 106 / 103 % |
|  | 9.7 mm, 16, 15 m | 100 % | 106 / 100 % |
|  | 2.4 mm, 32, 3.7 m | 100 % | 101 / 96 % |
| Yoshino cherry, 15 | 2.2 mm, 16, 3.3 m | 100 % | 99 / 99 % |
|  | 1.1 mm, 24, 1.7 m | 100 % | 100 / 100 % |

The largest leaf of a tree is the one held to 1 pixel, so the levels change a third farther off than when each was held to a leaf of ordinary size.

Half a pixel, measured before on the oak, pine and spruce, gave nearly the same numbers from twice as far: the level is off, not the limit. The pine's levels of 64 and 256 triangles also look coarser than the pine. A likely cause of the needles' light, not tested: the Studio shades #339's blades as round needles, and Three.js shades them flat.

## The walk-in

A walk from 160 m to 6 m past each tree of 15 years (the oak 25), each change made at exactly the limits: groups 6 pixels wide, leaves 1 pixel off. `walk-changes.jpg` shows, at twice its size, the picture before and after the last group step gives way to the tree's own leaves at 33 m: spruce, pine, birch, cherry, oak. The change is hard to see on the spruce, the birch and the cherry, and small on the oak and the pine, whose groups are a little larger than their leaves. At 12 pixels the oak's change showed plainly.

| Tree | Brightness after the change at 33 m | Largest change of brightness closer up |
|---|---|---|
| Norway spruce | 107 % | 89 %, at 12 m |
| Scots pine | 111 % | 87 %, at 28 m |
| Silver birch | 104 % | 93 %, at 10 m |
| Yoshino cherry | 100 % | none |
| Oregon white oak | 117 % | 79 %, at 19 m |

The changes closer up are the levels of #339 in this package's flat shading, which the second pull request takes up with the round needles.

So the limit is 6 pixels for all trees (host, 24 Dec 2026).

# The forest object

The second pull request. Everything above describes the steps as the first one left them. The forest needed them cheaper, so the rule changed: steps lie a factor of √2 apart and not 2, a group deep in the crown may be up to twice as wide, a piece for many shoots has fewer blades, far twigs are flat strips, and a piece carries the shade its leaves throw on each other.

## About 4,000 trees at 2560 x 1440, with shadows

24 Dec 2026, RTX 3080, three readings of each view on a desk with other work running (load 18 to 24). Milliseconds a picture, lowest to highest reading. "Spruces" is 4,000 Norway spruces of 40, 25 and 9 years; "mixed" is the example page's 4,000 spruces and pines with 450 seedlings.

| Trees, view | WebGL, median | 99 % under | WebGPU, median | 99 % under | Choosing detail | Draws, triangles |
|---|---|---|---|---|---|---|
| Spruces, high camera | 13.2–13.7 | 14.8–21.4 | 14.0–14.7 | 18.3–21.2 | 1.6–2.4 | 43, 23.6 M |
| Spruces, from the ground | 20.4–20.6 | 22.6–25.3 | 21.2–23.5 | 27.8–55.3 | 1.4–1.9 | 430, 59.9 M |
| Mixed, high camera | 12.0–12.5 | 14.7–17.8 | 11.3–11.8 | 22.3–24.4 | 1.7–1.8 | 75, 17.2 M |
| Mixed, from the ground | 14.7–15.1 | 16.1–17.7 | 18.6–20.0 | 26.4–29.4 | 1.7–2.1 | 384, 36.5 M |

From the high camera the median picture is inside the 16.7 ms of 60 a second with both renderers. The slowest one in a hundred is not always; on a quieter desk that morning the spruces in WebGL read 13.4 ms and 14.4 ms. From the ground the spruces miss it. The pictures ([forest.jpg](forest.jpg), WebGPU, spruces above and mixed below) show whole crowns and tops. Trees beyond the 70 m the example's shadow map reaches are paler, since nothing shades them.

Growing a 40-year spruce took 4.4 to 7.0 s, 3.3 to 4.8 s of it its steps; a 25-year one 1.0 to 1.4 s, a 9-year one 0.2 s. Preparing the forest took 0.1 to 1.6 s.

## The steps under the new rule

40-year trees on the RTX 3080, 6 pixels a group, read as above. The spruce's two finest steps, 0.28 and 0.2 m, were not reached before the run's time limit.

| Tree | Step, from | Triangles, crown + wood | Cover, mean and least side | Top off | Outline off | Light, with / against the sun |
|---|---|---|---|---|---|---|
| Norway spruce | 1.60 m, 400 m | 1,150 + 2,102 | 100.4 / 98.9 % | 1 px | 1.1 of 57 px | 92.4 / **89.0** % |
|  | 1.13 m, 283 m | 2,422 + 1,356 | 100.0 / 98.3 % | 1 px | 1.3 of 80 px | 93.2 / **85.9** % |
|  | 0.80 m, 200 m | 4,686 + 2,702 | 99.7 / 98.8 % | 1 px | 1.5 of 114 px | **88.3** / **85.8** % |
|  | 0.57 m, 141 m | 8,644 + 5,072 | 99.6 / 99.0 % | 1 px | 1.6 of 161 px | **89.6** / **89.9** % |
|  | 0.40 m, 100 m | 16,194 + 9,912 | 99.6 / 99.1 % | 0 px | 1.8 of 230 px | 92.5 / 91.4 % |
| Oregon white oak | 1.13 m, 283 m | 1,572 + 1,068 | 104.3 / 104.0 % | 1 px | 0.8 of 49 px | **111.8** / **112.1** % |
|  | 0.80 m, 200 m | 2,900 + 2,232 | 104.3 / 104.3 % | 0 px | 1.0 of 69 px | 107.9 / 110.0 % |
|  | 0.57 m, 141 m | 5,360 + 1,438 | 104.0 / 103.9 % | 1 px | 1.0 of 98 px | 109.2 / 108.3 % |
|  | 0.40 m, 100 m | 8,868 + 2,816 | 102.6 / 102.6 % | 1 px | 1.1 of 138 px | 108.1 / 108.2 % |
|  | 0.28 m, 71 m | 14,312 + 5,274 | 103.5 / 103.4 % | 1 px | 1.5 of 197 px | 106.1 / 106.1 % |
|  | 0.20 m, 50 m | 21,832 + 9,266 | 103.7 / 103.5 % | 1 px | 1.9 of 279 px | 106.6 / 108.3 % |
| Scots pine | 0.80 m, 200 m | 516 + 1,196 | 100.1 / 99.9 % | 1 px | 0.9 of 64 px | 102.1 / 94.9 % |
|  | 0.57 m, 141 m | 888 + 1,810 | 98.8 / 98.5 % | 0 px | 0.7 of 90 px | 103.3 / 90.8 % |
|  | 0.40 m, 100 m | 1,530 + 2,898 | 98.9 / 98.7 % | 0 px | 0.9 of 129 px | 99.7 / **89.5** % |
|  | 0.28 m, 71 m | 2,724 + 1,830 | 100.0 / 100.0 % | 0 px | 1.2 of 182 px | 100.7 / **84.4** % |
|  | 0.20 m, 50 m | 4,612 + 3,156 | 100.7 / 100.5 % | 1 px | 1.7 of 258 px | 100.0 / **86.2** % |
| Silver birch | 1.60 m, 400 m | 2,120 + 1,110 | 101.9 / 100.8 % | 2 px | 1.1 of 58 px | 95.6 / 98.4 % |
|  | 1.13 m, 283 m | 4,692 + 2,410 | 103.1 / 102.8 % | 1 px | 1.4 of 81 px | 99.2 / 98.9 % |
|  | 0.80 m, 200 m | 10,152 + 1,560 | 101.7 / 101.7 % | 0 px | 1.5 of 114 px | 96.8 / 98.5 % |
|  | 0.57 m, 141 m | 22,272 + 2,966 | 101.2 / 101.0 % | 1 px | 1.7 of 162 px | 99.1 / 98.5 % |
|  | 0.40 m, 100 m | 49,064 + 5,648 | 100.1 / 100.1 % | 1 px | 1.8 of 229 px | 101.3 / 98.4 % |
|  | 0.28 m, 71 m | 99,312 + 10,150 | 100.2 / 100.0 % | 1 px | 2.2 of 327 px | 102.7 / 100.0 % |
|  | 0.20 m, 50 m | 181,120 + 17,568 | 100.6 / 100.5 % | 1 px | 2.3 of 465 px | 101.6 / 97.8 % |
| Yoshino cherry | 0.80 m, 200 m | 4,552 + 1,220 | 99.2 / 98.8 % | 0 px | 1.0 of 52 px | 101.6 / 97.9 % |
|  | 0.57 m, 141 m | 9,322 + 2,486 | 99.1 / 98.9 % | 1 px | 1.4 of 73 px | 104.9 / 102.0 % |
|  | 0.40 m, 100 m | 18,052 + 4,980 | 99.8 / 99.8 % | 0 px | 1.3 of 104 px | 98.9 / 97.2 % |
|  | 0.28 m, 71 m | 33,006 + 9,540 | 99.7 / 99.7 % | 1 px | 1.7 of 148 px | 101.7 / 99.4 % |
|  | 0.20 m, 50 m | 59,512 + 16,464 | 99.9 / 99.8 % | 1 px | 1.8 of 211 px | 100.3 / 98.2 % |

Every step read holds height and cover, and the outline is within 2 pixels or 2.5 %. Light is the open part. The oak, the birch and the spruce no longer stand too bright, but for the oak's coarsest step at 112 %. The shade inside a group now takes too much from conifers: the spruce is up to 12 % too dark with the sun and 14 % against it, the pine up to 16 % against it. The reference may itself be wrong, as said under the first table, so these are to be read again once the needles' light is repaired.
