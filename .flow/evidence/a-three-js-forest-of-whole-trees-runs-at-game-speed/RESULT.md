# Whole-tree steps: what was measured

24 Dec 2026, RTX 3080, headless Chromium, WebGL, three.js 0.187, trees 40 years old, on master 8e3f7ce22. Each step is seen from the nearest distance it is drawn at, a group 6 pixels wide. Run again with `trial/steps.mjs`.

## The steps in pictures

| Tree | Step, from | Triangles, crown + wood | Cover, mean and least side | Top off | Outline off | Light, with / against the sun |
|---|---|---|---|---|---|---|
| Norway spruce | 1.6 m, 400 m | 4,176 + 6,024 | 100.1 / 97.8 % | 1 px | 0.9 of 57 px | 108.3 / 95.7 % |
|  | 0.8 m, 200 m | 18,114 + 23,092 | 99.6 / 98.3 % | 1 px | 1.4 of 114 px | 109.2 / 98.0 % |
|  | 0.4 m, 100 m | 57,822 + 80,366 | 99.7 / 99.2 % | 1 px | 1.7 of 230 px | **110.6** / 98.4 % |
|  | 0.2 m, 50 m | 142,698 + 220,832 | 100.2 / 100.0 % | 1 px | 1.8 of 465 px | **111.9** / 98.0 % |
| Scots pine | 0.8 m, 200 m | 1,614 + 2,528 | 100.0 / 98.9 % | 1 px | 1.0 of 65 px | 104.8 / **110.6** % |
|  | 0.4 m, 100 m | 5,052 + 7,036 | 99.5 / 98.2 % | 1 px | 0.8 of 129 px | 106.8 / 108.8 % |
|  | 0.2 m, 50 m | 12,276 + 17,452 | 99.5 / 99.2 % | 1 px | 1.0 of 260 px | 108.4 / 105.5 % |
| Silver birch | 1.6 m, 400 m | 19,000 + 3,430 | 103.3 / 100.8 % | 1 px | 1.1 of 58 px | 99.8 / **111.2** % |
|  | 0.8 m, 200 m | 75,600 + 13,042 | 102.7 / 101.4 % | 2 px | 1.5 of 115 px | 98.1 / 105.3 % |
|  | 0.4 m, 100 m | 224,480 + 43,240 | 102.2 / 102.0 % | 1 px | 1.8 of 229 px | 99.6 / 105.6 % |
|  | 0.2 m, 50 m | 475,520 + 107,624 | 101.3 / 100.6 % | 1 px | 1.8 of 465 px | 98.9 / 104.7 % |
| Yoshino cherry | 0.8 m, 200 m | 24,988 + 7,266 | 98.9 / 95.2 % | 0 px | 1.4 of 52 px | 103.4 / 97.5 % |
|  | 0.4 m, 100 m | 89,046 + 26,974 | 99.7 / 98.5 % | 1 px | 1.4 of 105 px | 98.3 / 98.3 % |
|  | 0.2 m, 50 m | 243,964 + 74,012 | 100.0 / 99.6 % | 3 px | 1.4 of 213 px | 97.9 / 97.9 % |
| Oregon white oak | 0.8 m, 200 m | 6,664 + 6,254 | 103.5 / 102.2 % | 1 px | 1.0 of 70 px | 108.1 / **119.8** % |
|  | 0.4 m, 100 m | 20,952 + 20,656 | 103.4 / 102.8 % | 1 px | 1.3 of 140 px | 108.6 / **116.1** % |
|  | 0.2 m, 50 m | 48,840 + 49,566 | 103.4 / 103.1 % | 1 px | 1.7 of 286 px | 107.1 / **114.0** % |

The bar: top within 2 pixels or 1.5 %, outline within 2 pixels or 2.5 % on every side, cover 95 to 105 % on average and 90 % on each side, light within 10 %. Shape and cover are read from 8 sides, light from 2, with the sun behind the camera and before it. Every step holds height, outline and cover. **Seven light numbers on four trees are over 110 %:** the spruce's two finest steps with the sun, and against it the pine's 0.8 m, the birch's 1.6 m and all three of the oak. The host accepted the spruce, the pine and the oak as measured on 24 Dec 2026, the oak then at 117 %, and the bar stays: the second pull request brings the trees under it.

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

Cover holds everywhere. The top misses its 2 pixels on the birch, the cherry and the oak, and the outline misses by up to half a pixel on the cherry's two coarser steps. The top is off one way or the other: a twig's tip is a fraction of a pixel wide there, so which pixel first shows it is chance. Read four times as finely, the birch and the oak hold, the birch's top at most 1.5 of these pixels off and the oak's 1.

## WebGPU

Both steps of a 15-year spruce and a 12-year cherry, without shadows, with the sun and against it, on WebGPU's own backend and in WebGL: cover within 0.1 %, mean green within 2 %.

## Near trees: the leaf's own levels, 1 pixel off

With #339 a leaf or shoot has levels of its own. `buildThreeTree(output, family, { error })` draws the coarsest that strays at most `error` metres. Each is seen here where it strays exactly 1 pixel, from one side, held to the sharp tree. `near-<tree>.jpg` has one row a level: full tree, sharp, level, then the same against the sun.

| Tree, age | Level, triangles, from | Cover | Light, with / against the sun |
|---|---|---|---|
| Norway spruce, 15 | 9.2 mm, 6, 14 m | 98 % | **120** / 94 % |
| | 5.4 mm, 64, 8 m | 102 % | 107 / **112 %** |
| | 1.9 mm, 480, 3 m | 100 % | **111** / 101 % |
| Scots pine, 15 | 22 mm, 6, 33 m | **91 %** | **116** / 96 % |
| | 13 mm, 64, 20 m | **94 %** | 97 / **126 %** |
| | 4.9 mm, 256, 7 m | 101 % | 106 / 100 % |
| Silver birch, 15 | 7.3 mm, 40, 11 m | **90 %** | 98 / 100 % |
| | 3.6 mm, 60, 5 m | 97 % | 100 / 101 % |
| Oregon white oak, 25 | 14 mm, 8, 21 m | **94 %** | 100 / 102 % |
| | 7.1 mm, 16, 11 m | 99 % | 100 / 100 % |
| Yoshino cherry, 15 | 8.4 mm, 16, 13 m | 100 % | 97 / 99 % |

Half a pixel, measured on the oak, pine and spruce, gives nearly the same numbers from twice as far: the level is off, not the limit. The pine's levels of 64 and 256 triangles also look coarser than the pine. A likely cause of the needles' light, not tested: the Studio shades #339's blades as round needles, and Three.js shades them flat.

## The walk-in

A walk from 160 m to 6 m, each change made at exactly the limits. `walk-changes.jpg` shows the pictures before and after the last group step gives way to the tree's own leaves, in this order:

1. Oak, groups up to 12 pixels, at 16 m: **the change shows.** The leaves of the group step are plainly larger than the oak's own.
2. Oak, groups up to 6 pixels, at 33 m: small, hard to see.
3. Birch, 12 pixels, at 16 m: slight.
4. Spruce, 6 pixels, at 33 m: not seen. At 12 pixels it is slight.

So the limit is 6 pixels for all trees (host, 24 Dec 2026).
