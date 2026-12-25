# Release 0.6.0: what was tried and measured

25 Dec 2026, on master 90ef8660f with this branch's changes. RTX 3080, Chromium headless, three.js 0.188, Vite 8, TypeScript 7 strict. Raw output was not kept; the numbers here are all of it.

## A stranger's game

An empty project outside the repository, the packed file, the README alone: 4,450 spruces of 3 to 60 years from 11 models, trees planted, moved and felled while it runs, 32 lines of sight a tick and a 4 m grid of what one viewer sees. Written twice, on `ThreeForest` and on `buildThreeSteps` with its own snow and wind. Both type-check strictly, build for production and draw, under `WebGLRenderer` and `WebGPURenderer`; pictures were looked at. The README's two pages were taken out of it word for word and drawn. MergeFoundry's browser could not draw them (`TARGET_CHANGED`), so a headless Chromium on the card did.

Medians a frame at 2560×1440 with one 4096² shadow map, two rounds with the card alone:

| | from above | from the ground | loading | JS heap |
| --- | --- | --- | --- | --- |
| `ThreeForest`, 11 models, `finest: 0.07, wood: 0.025` | 29.6, 27.6 ms | 58.9, 56.9 ms | 15.0, 15.8 s | 1.8 GB |
| `ThreeForest`, 11 models, `finest: 0.2` | 31.5, 29.6 ms | 119.5, 118.0 ms | 10.4, 10.5 s | 1.1 GB |
| the same, 31 models | 34.7, 34.2 ms | | 24.0, 21.6 s | 3.0 GB |
| 11 forests of one model, `finest: 0.2` | 30.3, 30.4 ms | | 9.1, 9.1 s | 1.1 GB |
| own instancing, 11 models | 39.6, 39.9 ms | | 8.3, 6.3 s | 0.2 GB |
| `ThreeForest` under WebGPU, `finest: 0.07, wood: 0.025` | 13.4, 13.7 ms | | 14.9, 15.0 s | 1.8 GB |

- 32 lines of sight take 0.3 ms, the grid 2.6 ms, one tree planted, moved and felled with a new `SightForest` 2.5 ms.
- 31 models at `finest: 0.07` passed 6 GB and were killed.
- The page's longest standstill while the forests are made: 1.5 s for one forest of 11 models, 0.55 s for 11 forests. A birch grown and added in the running game cost one frame of 186 to 254 ms.
- Arrays held for one spruce of 25, 40 and 60 years once the output is let go (Node): 33, 113, 270 MB at `finest: 0.2`; 58, 207, 486 MB at `finest: 0.07, wood: 0.025`. With the output still held: 40, 139, 332 and 69, 249, 586 MB.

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
