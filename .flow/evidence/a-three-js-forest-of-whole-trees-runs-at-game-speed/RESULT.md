# Whole-tree steps: what was measured

24 Dec 2026, RTX 3080, headless Chromium, WebGL, three.js 0.187, trees 40 years old, on master bdf004276. Each step is seen from the nearest distance it is drawn at, a group 6 pixels wide. Run again with `trial/steps.mjs`.

## The steps in pictures

| Tree | Step, from | Triangles, crown + wood | Cover | Top off, pixels | Outline off | Light, with / against the sun |
|---|---|---|---|---|---|---|
| Norway spruce | 1.6 m, 400 m | 4,176 + 6,024 | 97.9 % | 1 | 0.9 of 57 px | **111.9** / 91.8 % |
| | 0.8 m, 200 m | 18,114 + 23,092 | 99.3 % | 1 | 1.4 of 114 px | **110.8** / 99.5 % |
| Scots pine | 0.8 m, 200 m | 1,614 + 2,528 | 100.3 % | 1 | 1.0 of 65 px | 106.9 / 107.8 % |
| | 0.4 m, 100 m | 5,052 + 7,036 | 99.5 % | 1 | 0.8 of 129 px | 108.4 / **110.8 %** |
| Silver birch | 1.6 m, 400 m | 19,000 + 3,430 | 102.2 % | 1 | 1.1 of 58 px | 98.5 / 107.1 % |
| | 0.8 m, 200 m | 75,600 + 13,042 | 100.9 % | 2 | 1.5 of 115 px | 97.2 / 101.6 % |
| | 0.4 m, 100 m | 224,480 + 43,240 | 101.1 % | 1 | 1.8 of 229 px | 98.4 / 102.0 % |
| Yoshino cherry | 0.8 m, 200 m | 24,988 + 7,266 | 101.3 % | 0 | 1.4 of 52 px | 103.5 / 97.5 % |
| | 0.4 m, 100 m | 89,046 + 26,974 | 100.4 % | 1 | 1.4 of 105 px | 97.1 / 97.6 % |
| Oregon white oak | 0.8 m, 200 m | 6,664 + 6,254 | 104.0 % | 1 | 1.0 of 70 px | 106.1 / **116.8 %** |
| | 0.4 m, 100 m | 20,952 + 20,656 | 103.7 % | 1 | 1.3 of 140 px | 106.0 / **113.1 %** |

The bar: top within 2 pixels or 1.5 %, outline within 2 pixels or 2.5 %, cover 95 to 105 %, light within 10 %. Every step holds height, outline and cover. **Five steps on three trees miss the light:** both of the spruce with the sun, the pine's 0.4 m and both of the oak against it. The host accepted them for the first pull request on 24 Dec 2026; the bar stays, and the second one brings all three trees under 110 %.

The birch's finest step, the spruce's two finest and the 0.2 m steps of the others were not measured in pictures; the core's test holds their shape.

## The reference for light

Light and cover are held to the tree drawn sharply, 32 to 64 times as fine each way, and not to the full tree at one pixel each. Drawn from afar in ordinary pixels the full tree is itself wrong: a needle is a tenth of a pixel wide, and the card reads its normal past its edge. Against the sun the pine comes out 208 to 224 % as bright as the sharp tree and the spruce 161 to 182 %; under Three.js's plain light both were near 300 %. The host settled this reference on 23 Dec 2026.

## Why some steps are too bright

1. **Mostly it was the plain material.** Without light passing through leaves, a crown against the sun is nearly black, and small errors are a large share of it. With #338's light, at 12 pixels, the birch fell from 27 to 3 % too bright and the pine from 25 to 6 %.
2. **What is left is probably shade inside a group.** Leaves of one group shade each other. The one piece in their place cannot shade itself, so it stands in the sun a little more. With shadows switched off, a young oak is within 2 % both ways, and a young pine's excess with the sun falls from 18 to 7 %. On the grown trees this is probable, not proven.
3. **It is not the hidden sky.** Each piece carries the mean of its leaves' shares, and with that share taken out altogether a young oak still reads 112 %.

## Bare trees

A bare twig drawn from afar has the same fault as a needle: against the sun a bare young oak in full detail reads 210 to 215 % of the sharp one, and its steps 224 to 252 %. So the test holds a bare tree's height, outline and cover, and not its light.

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
