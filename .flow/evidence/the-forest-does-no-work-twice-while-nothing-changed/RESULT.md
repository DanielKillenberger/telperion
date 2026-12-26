# The forest does no work twice while nothing changed: result

26 Dec 2026, RTX 3080, alone on the card. The prototype's wood: 1,000 unique trees at 2560x1440, wind 0.5. Before is master at `f98729c84`, after is this branch at `786320584`.

## Card time and triangles per pass

Native, the median of 240 pictures; triangles are the card's own count, the mean of 24 pictures on the same way. "Turning" is the prototype's slow turn, the one the spec measured with. "Above" is the high view.

| Pass | above, still | above, turning | ground, still | ground, turning |
|---|---|---|---|---|
| far shadow map | 0 → 0 | 4.16 → 0 ms, 8.2 → 0 M | 0 → 0 | 4.13 → 0 ms, 8.2 → 0 M |
| near shadow map | 2.47 → 2.31 ms, 4.9 → 4.5 M | 2.37 → 2.23 ms, 4.8 → 4.5 M | 6.68 → 3.26 ms, 12.7 → 6.7 M | 6.54 → 3.17 ms, 12.8 → 6.8 M |
| depth | 1.24 → 1.32 ms, 7.1 → 7.5 M | 1.21 → 1.28 ms, 7.1 → 7.4 M | 1.03 → 1.03 ms, 5.1 → 5.1 M | 0.99 → 1.07 ms, 5.2 → 5.9 M |
| lit | 22.20 → 22.52 ms, 21.3 → 21.5 M | 21.27 → 21.43 ms, 20.7 → 21.1 M | 54.08 → 54.88 ms, 83.2 → 83.2 M | 54.30 → 55.15 ms, 90.1 → 90.7 M |
| tessellation | 0 → 0 | 5.48 → 1.69 ms | 0 → 0 | 3.65 → 2.26 ms |
| select and pack | 0 → 0 | 0.84 → 0.84 ms | 0 → 0 | 0.88 → 0.92 ms |
| wind | 0.33 → 0.36 ms | 0.32 → 0.32 ms | 0.30 → 0.34 ms | 0.31 → 0.34 ms |
| **sum** | **27.08 → 27.35 ms** | **36.47 → 28.63 ms** | **62.92 → 60.33 ms** | **70.94 → 63.57 ms** |

From above, a still eye pays 0.3 ms more: the margin of wood past the picture's edge is still submitted.

The bar of 60 pictures a second (16.7 ms) is not reached in either view. What is left is the lit pass.

Other camera ways, the whole picture in ms:

| Camera | View | mean | 95th percentile | most |
|---|---|---|---|---|
| on the spot, 20 degrees a second | above | 24.6 → 18.7 | 35.7 → 28.2 | 36.9 → 32.5 |
| on the spot, 60 degrees a second | above | 9.9 → 7.5 | 33.7 → 27.2 | 35.9 → 32.4 |
| walk, 1.5 m a second | above | 36.5 → 29.0 | 37.4 → 29.8 | 39.4 → 32.0 |
| on the spot, 20 degrees a second | ground | 82.5 → 75.0 | 99.8 → 92.9 | 101.6 → 94.7 |
| on the spot, 60 degrees a second | ground | 111.4 → 104.5 | 136.8 → 130.6 | 150.0 → 144.1 |
| walk, 1.5 m a second | ground | 79.2 → 71.1 | 87.7 → 79.4 | 90.1 → 82.4 |

Turning from above at 60 degrees a second, most pictures hold no tree, so the means there are low.

## In the page

The prototype's Three.js page in Chrome, the same wood, slow turn, wind 0.5; both sides on the same page code brought to today's master.

| | above | ground |
|---|---|---|
| card, first pass to last | 50.8 → 43.7 ms | 68.0 → 61.3 ms |
| both shadow maps | 6.0 → 2.3 | 10.1 → 3.4 |
| tessellation | 5.9 → 2.0 | 3.9 → 2.3 |
| wind | 0.40 → 0.32 | 0.35 → 0.28 |
| lit | 28.0 → 28.4 | 44.4 → 45.5 |
| whole picture, page's clock | 52.6 → 45.5 | 69.7 → 63.2 |

## Each step

Measured one after the other on 25 Dec, before the review's fixes and before master's flowers (sum of the slow turn, above and ground): master 35.3 and 67.4 ms; with the far map standing and the near cull 32.2 and 61.7; with the wood's groups too 28.1 and 60.4.

- **R1, far shadow map: built.** Master drew it again whenever a near tree's crown grew finer, which under a moving camera is every picture.
- **R2, wood: built.** At 60 degrees a second from above, tessellation costs 1.29 → 0.64 ms in the mean and 5.17 → 2.19 at the 95th percentile. Its worst single picture is 5.53 → 5.78 ms. It costs memory: 97 MB from above, 412 MB after the ground turns (2.35 → 2.76 GB in all).
- **R3, wind: nothing built.** The wind pass costs 0.3 ms, below the floor of 0.5 ms the host set. The prototype's 3.1 ms were the leaves bending in the lit pass's vertex shader: 27.1 ms windy against 24.1 calm.
- **R4, near shadow leaves: only the cull.** Trees whose shadow cannot fall in view are left out; native stills with and without it are the same to the pixel in five views. A step of 1.5 texels in place of 1 saves 0.7 ms more from above and 0.9 on the ground, but reshapes the patches of light on the path by the viewer (`near-shadow-coarser-steps.jpg`: 1, 1.5 and 2 texels, then the difference of the first and last), so it is left out.

## Pictures

- `clips-before-after.jpg`: pictures from three runs on the landscape page (256 trees), before, after, and their difference four times enlarged in value: standing in wind, a turn of 60 degrees a second, the page's slow flight. The clips themselves are in the ignored `raw/demo-video/`.
- `shadows-before-after.jpg`: shadows enlarged, before and after.
- A pop would be a jump the motion around it does not explain. The share of pixels with such a jump is the same before and after in every run: the worst picture of the turn 10.1 and 10.2 %, of the flight 11.6 and 11.6 %, of the wind 0.007 and 0.009 %.
- Before and after are not the same to the pixel in the clips. Leaves of near trees and patches in some near shadows differ. Near trees now cast their distant crown into the far map, and two loads of the page refine near trees at different moments; how much comes from which was not measured apart.

## What costs most in the lit pass on the ground

Measured by leaving parts out, 25 Dec, of 52.9 ms: geometry alone, with one pixel drawn, 28.0; without leaves 4.5; without wood 50.2; leaves in one flat colour 23.9. So the leaves are nearly all of it, half as geometry and half as shading. Bending the near leaves in the wind is about 10 ms of the geometry.

## Open

Native pictures of a forest with a terrain show no tree shadows on the ground, on master as well; in Chrome they are there. In the terrain's shader the near map's flag reads 0 though the renderer writes 1. The cause is not found. To see it: a native forest with `set_terrain(landscape_terrain)` and any `render` near a tree.
