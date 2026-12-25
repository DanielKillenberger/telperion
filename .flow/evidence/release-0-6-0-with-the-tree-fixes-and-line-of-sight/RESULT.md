# Release 0.6.0: what was tried and measured

25 Dec 2026, on master 90ef8660f with this branch's changes. RTX 3080, Chromium headless, three.js 0.188, Vite 8, TypeScript 7 strict. Raw output was not kept; the numbers here are all of it.

## A stranger's game

An empty project outside the repository, the packed file, the README alone: 4,450 spruces of 3 to 60 years from 11 models, trees planted, moved and felled while it runs, 32 lines of sight a tick and a 4 m grid of what one viewer sees. Written twice, on `ThreeForest` and on `buildThreeSteps` with its own snow and wind. Both type-check strictly, build for production and draw, under `WebGLRenderer` and `WebGPURenderer`; pictures were looked at. The README's two pages were taken out of it word for word and drawn. MergeFoundry's browser could not draw them (`TARGET_CHANGED`), so a headless Chromium on the card did.

**The forest was changed after this table.** What 0.6.0 ships, with its times and memory, is in [the next spec's figures](../a-three-js-forest-holds-less-and-draws-less-close-by/RESULT.md). The option `wood` below was removed before the release.

The time of a picture at 2560×1440 until the card is done (chosen, submitted, then waited for), median of 40, with antialiasing and one 4096² shadow map, nothing else on the card. Views: 90 m up looking down, 60 m up looking across (the view of `apps/three-forest`), and 1.7 m above the ground.

| | down | across | ground | triangles down, ground |
| --- | --- | --- | --- | --- |
| WebGL, 11 models, `finest: 0.07, wood: 0.025` | 17.1, 17.1 | 19.4, 19.3 | 44.1, 43.9 | 37, 142 M |
| WebGPU, the same | 17.0, 17.3 | 20.3, 20.3 | 51.5, 52.9 | the same meshes |
| WebGL, `finest: 0.07` | 17.2, 16.8 | 20.0, 19.4 | 54.1, 53.2 | 37, 205 M |
| WebGL, `finest: 0.2, wood: 0.025` | 17.2 | 23.1 | 60.4 | 38, 165 M |
| WebGL, `finest: 0.2` | 18.6 | 39.2 | 107.0 | 52, 501 M |
| WebGL, 11 forests of one model, `finest: 0.07` | 17.0 | 20.0 | 54.7 | 37, 205 M |
| WebGPU, the same | 17.5 | 20.6 | 61.8 | |
| WebGL, 31 forests of one model, `finest: 0.07` | 19.2 | 22.4 | 59.2 | 39, 188 M |
| WebGL, own instancing, 11 models, `finest: 0.2`, all shadows | 28.3 | 32.7 | 39.7 | 126, 224 M |
| WebGL, `apps/three-forest`, 4,000 spruces of 9, 25 and 40 years | 10.0 | 12.0 | 17.3 | 17, 57 M |

**Why WebGL first read twice as slow as WebGPU.** The first readings were the time between shown pictures: 26 to 30 ms and 13 ms. In this headless browser an empty scene already takes 11 to 12 ms in WebGL, probably because the canvas is copied out for each picture (the driver reports `ReadPixels`), and 0.3 ms in WebGPU, where the page is not held back until the card is done. Both draw the same meshes, from above in the same time and from the ground WebGPU is about 15 % slower. What a visible browser window adds was not measured.

**Why this game is slower than the example page.** Its trees are older (up to 60 years, not 40) and of more models: 37 against 17 million triangles in the same view.

**What the 17 ms are.** Without antialiasing 13.1. With a quarter of the pixels 15.1, with the shadow map kept 15.3, without the overlay 17.2. So it is triangles, not pixels.

**Why the ground view costs so much at `finest: 0.2`.** A tree closer than its finest step reaches is drawn with its own wood and leaves: 197 meshes of own wood placed 3,270 times are 387 of the 501 million triangles. At 0.2 that is every tree within 58 m, at 0.07 within 20 m.

- Loading with four workers and memory of the page once the outputs are let go: 11 models at `finest: 0.07` 13.1 s and 1.2 GB, 31 models 27.8 s and 3.4 GB, own instancing 6.4 s and 0.2 GB.
- 32 lines of sight take 0.3 ms, the grid 2.6 ms, one tree planted, moved and felled with a new `SightForest` 2.5 ms.
- 31 models at `finest: 0.07, wood: 0.025` passed 6 GB and were killed.
- The page's longest standstill while the forests are made, `finest: 0.07`: 1.9 s for one forest of 11 models, 0.76 s for 11 forests. A birch grown and added in the running game cost one frame of 186 to 254 ms.
- Arrays held for one spruce of 25, 40 and 60 years once the output is let go (Node): 33, 113, 270 MB at `finest: 0.2`; 40, 155, 363 MB at `finest: 0.07`; 58, 207, 486 MB at `finest: 0.07, wood: 0.025`.

## Making a forest

A profile showed no single hot spot. The largest, 29 % of the time, wrote each vertex's shade through an array of its own. That, the shares of a step and the index check now write and read number by number. Spruces of 25, 40 and 60 years: 171, 633, 1,464 ms before and 81, 272, 692 ms after. All arrays of `buildThreeTree` and `buildThreeSteps` hash the same for spruce, cherry, oak and Telperion.

## Snow on every detail

Mean brightness of a 25-year-old tree without and with the README's snow: birch 106 → 154 as the tree itself and 111 → 156, 116 → 161, 117 → 161 at three steps; spruce 65 → 108 as the tree itself and 70 → 159, 71 → 170 at its steps. The README names the spruce's difference.

## Against 0.5.0

Package 888 kB packed (460), 2.39 MB unpacked (1.32), 60 files (26). Growth 1.6 to 2.6 times as long for oak, spruce, beech, birch and palm. Wood triangles 1.7 to 2.7 times as many.

## Opening times in the Studio

`scripts/open-times.mjs`, five runs, load 5 to 6, settled in seconds:

| | fresh page | switch |
| --- | --- | --- |
| Norway spruce | 1.33 | 0.95 |
| Yoshino cherry | 1.31 | 0.41 |
| Scots pine | 1.29 | 0.91 |
| Oregon white oak | 1.14 | 0.24 |

The opening-times spec left off at 1.3 to 1.4 s for a fresh page and 1.05 s for the switch to the spruce (0.61 in 0.5.0). Nothing got slower. The switch to the spruce is still over the 0.7 s asked there.
