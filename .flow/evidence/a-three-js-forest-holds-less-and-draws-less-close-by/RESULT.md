# A three.js forest holds less and draws less close by: what was measured

25 Dec 2026. 4,450 spruces of 3 to 60 years from 11 models built with `finest: 0.07`, `WebGLRenderer`, 2560×1440, antialiasing, one 4096² shadow map, RTX 3080, headless Chromium, three.js 0.188. A time is the median of 40 pictures, each until the card is done, with the card alone. "Before" is commit 13684640c, "after" f3641ed66. M is a million triangles, MB a million bytes.

## Where the bytes were (R1), one tree

MB, every buffer counted once, with all its parts drawn. The card holds one buffer for each array of the page, so a part takes the same on both until the page lets it go. "Beside" is what only the page holds.

| | spruce 25 y | spruce 40 y | spruce 60 y | oak 40 y |
| --- | --- | --- | --- | --- |
| own wood, before | 25.4 | 89.4 | 218.3 | 24.9 |
| limbs and gathered twigs, after | 1.7 + 5.4 | 5.2 + 18.7 | 12.8 + 44.5 | 2.1 + 7.8 |
| own leaves, before / after | 2.0 / 2.1 | 6.0 / 6.3 | 12.5 / 13.2 | 2.0 / 2.1 |
| beside, before / after | 1.6 / 0.1 | 5.8 / 0.1 | 12.7 / 0.1 | 2.1 / 0.0 |
| **card**, before / after | 38.1 / 19.9 | 148.5 / 83.2 | 349.2 / 188.8 | 42.4 / 27.5 |
| **page** before anything is drawn, before / after | 39.8 / 20.0 | 154.3 / 83.3 | 361.9 / 188.9 | 44.4 / 27.5 |

The page kept all of it before; now it lets a part go once the card has it. Each step, the same before and after, leaves + wood:

| step | spruce 25 y | spruce 40 y | spruce 60 y | oak 40 y |
| --- | --- | --- | --- | --- |
| 2.26 m | | | 0.1 + 0.1 | |
| 1.60 | | 0.1 + 0.1 | 0.2 + 0.1 | |
| 1.13 | | 0.2 + 0.1 | 0.3 + 0.2 | 0.1 + 0.0 |
| 0.80 | 0.1 + 0.1 | 0.3 + 0.2 | 0.6 + 0.4 | 0.1 + 0.1 |
| 0.57 | 0.2 + 0.1 | 0.6 + 0.3 | 1.2 + 0.7 | 0.3 + 0.1 |
| 0.40 | 0.4 + 0.2 | 1.1 + 0.6 | 2.2 + 1.4 | 0.5 + 0.2 |
| 0.28 | 0.7 + 0.3 | 2.0 + 1.1 | 4.1 + 2.6 | 0.7 + 0.3 |
| 0.20 | 1.2 + 0.6 | 3.4 + 1.9 | 7.3 + 4.4 | 1.1 + 0.5 |
| 0.14 | 1.8 + 0.9 | 5.6 + 3.0 | 12.0 + 7.2 | 1.7 + 0.8 |
| 0.10 | 2.8 + 1.4 | 8.6 + 4.7 | 18.5 + 11.2 | 2.5 + 1.2 |
| 0.07 | | 12.4 + 6.9 | 27.0 + 16.7 | 3.7 + 1.8 |

Shadows are drawn from the steps and hold no mesh of their own. Not counted: a matrix a tree, the maps, and the cells a camera close by parts in two, which copy their leaves' placements. The own wood was 0.89, 3.10, 7.59 and 0.90 million triangles; limbs and twigs are 0.17, 0.55, 1.29 million for the spruces. With the Norway spruce of #380 the card holds 22.6, 92.9 and 190.3 MB for the three ages.

## Before and after

| | before | after |
| --- | --- | --- |
| 90 m up, looking down | 17 ms, 37 M | 16.5 ms, 37 M |
| 60 m up, looking across | 20 ms, 49 M | 19.4 ms, 49 M |
| from the ground | 53.8 ms, 205 M | 40.3 ms, 121 M: **above the bar of 35**, which the default quality meets |
| of which own wood | 102 M | 18 M |
| page memory, 11 models, ready | 1.2 GB | 589 MB |
| after all three views | 1.2 GB | 158 MB (WebGL), 624 MB (WebGPU) |
| ready after | 13.1 s | 13.0 s |

The page's memory for one spruce of 25, 40 and 60 years, forest made and outputs let go: 20, 83, 189 MB at `finest: 0.07`; 13, 42, 96 MB at 0.2; with the outputs kept 45, 174, 408 and 36, 121, 288 MB. Built at 0.2 the 11 models hold 321 MB. 31 models hold 1.25 GB and are ready after 29 s.

Pictures before and after at 2, 5, 10 and 20 m: `spruce-*-m.jpg`, `oak-*-m.jpg`. From 30 to 40 cm: `spruce-among-the-twigs.jpg`.

## What the nearest trees hide, from the ground, before

For the work on hiding trees behind others. Triangles in millions: drawn / of trees that show no pixel / of 4 m cells that show none.

| camera | own wood | own leaves | steps | trees drawn / hidden | ms |
| --- | --- | --- | --- | --- | --- |
| (0, 1.7, 0) | 102 / 54 / 82 | 51 / 1 / 12 | 38 / 22 / 31 | 1,045 / 920 | 53.8 |
| (40, 1.7, 30) | 154 / 82 / 142 | 134 / 2 / 61 | 35 / 29 / 35 | 1,204 / 1,166 | 75.9 |
| (0, 1.7, 172), the edge | 66 / 17 / 45 | 57 / 0 / 8 | 49 / 36 / 44 | 3,184 / 3,065 | 51.4 |

Drawing only the trees that are seen, without the shadow pass, took 36, 52 and 34 ms; only the cells that are seen 34, 39 and 31 ms. The shadow pass took 2.2 to 4.4 ms.

## Quality (R8)

Milliseconds and M in the three views, the same forest at each pair of limits:

| `group`, `leaf` | down | across | ground |
| --- | --- | --- | --- |
| 6, 1 `"ultra"` | 17.1, 37 | 20.2, 49 | 41.9, 121 |
| 9, 1 `"high"` | 12.9, 21 | 15.1, 28 | 33.3, 94 |
| 12, 1 | 10.9, 15 | 13.0, 20 | 31.3, 81 |
| 16, 1 | 9.5, 12 | 10.6, 16 | 21.7, 54 |
| 6, 2 | 18.1, 37 | 21.8, 49 | 34.2, 84 |
| 6, 3 | 18.7, 37 | 22.3, 49 | 31.0, 78 |
| 12, 2 `"medium"` | 11.2, 15 | 13.0, 20 | 21.5, 44 |
| 12, 3 | 11.9, 15 | 13.4, 20 | 20.0, 39 |
| 16, 2 | 9.4, 12 | 11.8, 16 | 17.3, 35 |
| 16, 3 `"low"` | 9.5, 12 | 10.0, 16 | 15.7, 29 |
| 24, 3 | 8.0, 9 | 9.5, 14 | 12.3, 22 |

The four settings again, on their own with the option built in; `"high"` three times:

| | down | across | ground |
| --- | --- | --- | --- |
| `"ultra"` | 17.2 | 20.3 | 40.2 |
| `"high"` | 12.1, 11.8, 13.0 | 14.1, 14.8, 14.0 | 32.1, 34.0, 32.4 |
| `"medium"` | 9.6 | 11.3 | 19.0 |
| `"low"` | 8.6 | 9.1 | 13.2 |
| `"ultra"`, models at `finest: 0.2` | 18.0 | 26.7 | 68.7 |
| `"high"`, 0.2 | 12.3 | 15.3 | 51.5 |
| `"medium"`, 0.2 | 9.9 | 12.1 | 24.5 |
| `"low"`, 0.2 | 9.3 | 9.9 | 20.4 |

One run of 9 and 1 from the ground read 54.6 ms while other jobs shared the card; it is not counted.

A walk from 34 m to 6 m towards a 40-year spruce and oak, 6 and 1 beside 16 and 3: the picture in which a tree changes step differs 1.1 to 1.9 times as much as its neighbours, at both. The bark of the trunk, which steps do not have, appears 27.0, 20.2, 16.8 and 14.2 m from the trunk at the four qualities; at `"low"` the oak's picture darkens by 1 of 255 in that moment, at `"ultra"` by less than 0.1. The two between were not looked at for this.

## With the new Norway spruce

The spruce of #380 and the coarse steps' new wood and light changed the models, so everything the README names was measured again on b60b7a078, the card to itself. These are the figures the README, the changelog and the migration guide carry.

| `quality`, `finest` | down | across | ground | M |
| --- | --- | --- | --- | --- |
| `"ultra"`, 0.07 | 18.2 | 22.9 | 40.2 | 37, 48, 109 |
| `"high"`, 0.07 | 11.7, 12.5, 12.2 | 14.7, 15.7, 15.4 | 31.7, 30.9, 30.6 | 20, 26, 80 |
| `"medium"`, 0.07 | 9.6 | 11.7 | 19.7 | 13, 18, 42 |
| `"low"`, 0.07 | 8.4 | 10.1 | 14.5 | 9, 14, 26 |
| `"ultra"`, 0.2 | 17.9 | 30.2 | 65.3 | |
| `"low"`, 0.2 | 8.5 | 10.5 | 19.9 | |
| `"high"`, 0.07, `WebGPURenderer` | 15.1 | 18.2 | 36.7 | |
| the same on f11cf4d1e, twice | 12.1, 11.9 | 14.4, 14.1 | 34.9, 32.7 | |
| `"high"`, 0.07, WebGL on f11cf4d1e | 11.6 | 13.6 | 29.2 | 20, 27, 81 |
| `"high"`, 0.07, 11 forests of one model | 12.1 | 14.5 | 29.8 | |
| `"high"`, 0.07, 31 models | 12.4 | 16.2 | 31.2 | |

- f11cf4d1e reads one normal a leaf under `WebGPURenderer` and changes nothing else a forest draws. The README carries its WebGPU times and keeps the WebGL ones, which it repeats.
- Page memory after a collection, 11 models at 0.07: 549 MB when the forest is ready, 538 after the views from above, 208 after the ground; `WebGPURenderer` 552, 558 and 576. At 0.2: 297 MB. 31 models: 1,457, 1,420 and 901 MB.
- Loaded after 11.3 to 14.4 s at 0.07 over five runs and 11.1 s at 0.2; 31 models 22.8 s, beside 11.3 s for 11 in the same run.
- One spruce of 25, 40 and 60 years, outputs let go and kept: 23 and 51, 93 and 191, 190 and 400 MB at 0.07; 15 and 40, 45 and 128, 93 and 273 MB at 0.2.
- 0.5.0 beside this head, preset's own age and seed: the spruce 12.5 and 19.2 m high, 272 and 753 ms to grow; the oak 10.3 and 9.0 m, 78 and 148 ms; Laurelin 22.8 and 29.7 m.
- Stands of spruce, pine and oak from above at `"high"`, with and against the sun, show no gaps and no steps in brightness.

Walking from 40 m to 6 m towards a spruce of 25 and one of 40 years at `"high"`, `finest: 0.07`, on 5424090fd: the mean brightness of the tree in the picture where it changes step, in % of the moment before.

| | sun behind | sun ahead |
| --- | --- | --- |
| 25 years, at 31.7 and 23.7 m | 101.4, 105.7 | 101.2, 103.4 |
| 40 years, at 32.5, 24.5 and 18.9 m | 101.9, 101.2, 98.1 | 101.5, 100.8, 100.8 |

The two largest changes were looked at as picture pairs: no jump in brightness is plain to see, only the foliage gets finer.

## A lost WebGL context

A page of 12 trees, context lost and restored with `WEBGL_lose_context`. Without help the trees stay away and WebGL reports `INVALID_OPERATION`. With the README's lines the picture after is the picture before, byte for byte, and WebGL reports no error.
