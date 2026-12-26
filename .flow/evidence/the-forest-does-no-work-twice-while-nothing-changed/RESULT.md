# The forest does no work twice while nothing changed: result

26 Dec 2026, RTX 3080, alone on the card. The prototype's wood: 1,000 unique trees at 2560x1440, wind 0.5.

## Card time and triangles per pass

Before is master at `703292430`, with the coarser leaf detail of #391; after is this branch on top of it. Native, the median of 240 pictures; triangles are the card's own count, the mean of 24 pictures on the same way. "Turning" is the prototype's slow turn, the one the spec measured with. "Above" is the high view. **These are the figures to go on with.**

| Pass | above, still | above, turning | ground, still | ground, turning |
|---|---|---|---|---|
| far shadow map | 0 → 0 | 4.33 → 0 ms, 8.2 → 0 M | 0 → 0 | 4.24 → 0 ms, 8.2 → 0 M |
| near shadow map | 2.51 → 2.28 ms, 4.7 → 4.4 M | 2.44 → 2.23 ms, 4.8 → 4.5 M | 6.91 → 3.34 ms, 12.6 → 6.6 M | 6.71 → 3.24 ms, 12.8 → 6.8 M |
| depth | 1.23 → 1.24 ms, 7.1 → 7.2 M | 1.20 → 1.26 ms, 7.1 → 7.4 M | 1.02 → 1.01 ms, 5.0 → 5.2 M | 0.99 → 1.04 ms, 5.2 → 5.8 M |
| lit | 14.05 → 14.12 ms, 12.8 → 12.9 M | 13.70 → 13.81 ms, 12.9 → 13.2 M | 28.50 → 28.37 ms, 36.4 → 36.6 M | 27.15 → 27.15 ms, 39.2 → 39.8 M |
| tessellation | 0 → 0 | 5.40 → 1.63 ms | 0 → 0 | 3.55 → 2.06 ms |
| select and pack | 0 → 0 | 0.57 → 0.58 ms | 0 → 0 | 0.71 → 0.72 ms |
| wind | 0.35 → 0.35 ms | 0.32 → 0.32 ms | 0.30 → 0.30 ms | 0.30 → 0.30 ms |
| **sum** | **19.02 → 18.83 ms** | **28.81 → 20.64 ms** | **37.57 → 33.82 ms** | **44.44 → 35.34 ms** |

At 60 degrees a second the mean goes from 7.7 to 5.4 ms above and from 82.4 to 73.6 on the ground, the 95th percentile from 27.6 to 19.5 and from 109.2 to 100.5.

The bar of 60 pictures a second (16.7 ms) is not reached in either view. What is left is the lit pass.

## Card memory

All the renderer holds, in GB; each view in a run of its own.

| After | above | ground |
|---|---|---|
| the slow turn | 2.02 → 2.13 | 1.79 → 1.87 |
| a turn of 60 degrees a second too | 2.08 → 2.19 | 2.03 → 2.15 |
| both views in one run, above first | | 2.25 → 2.60 |

- The groups first took 0.37 GB more on the ground, because a tree's group was its number modulo 8. This wood is planted in rings, so each group stood on one side and kept room for the picture in which that side was in view. Mixing the numbers brings that to 0.12 GB. Tessellation did not get dearer: 2.26 ms on the ground before the mixing and #391, 2.06 after.
- Both views in one run still cost 0.35 GB more. Buffers keep the most they ever held, on master too. There one buffer serves both views. Here the groups are fullest from above and the 16 nearest trees' own output on the ground, and the two add up. Giving memory back would need a rule for when a group shrinks, and each time it grew again a picture would lack some wood, so it is left as it is.
- An output that turns out too small is made larger, and until then the pictures lack the wood that came last. In the ground run that happened 7 times on master and 29 here, 4 and 19 of them before the fast turn began; from above once and 8 times, all before it.

## Earlier figures

Measured before #391, on master at `f98729c84` and this branch at `786320584`.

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
- **R2, wood: built.** At 60 degrees a second from above, tessellation costs 1.29 → 0.64 ms in the mean and 5.17 → 2.19 at the 95th percentile. Its worst single picture is 5.53 → 5.78 ms. For its memory see above.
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

**A terrain drawn natively is lit as if all of it lay in shadow, so trees cast no shadow on it.** On master too (`703292430`); in Chrome the shadows are there.

- Repro: copy `terrain-shadow-repro.rs` into `crates/telperion-render/tests/` and run `cargo test --profile ci -p telperion-render --test terrain-shadow-repro -- --nocapture`. It plants one beech under a sun 25 degrees high and compares each picture with the same one without the tree.
- It fails on master: where the plain ground shows the shadow the tree darkens it by 486, and by 0 beside it; the terrain by 213 in both places. A second picture is the same as the first.
- Seen earlier, in the prototype's wood on the landscape's terrain: in the terrain's shader the near map's flag (`near_cascade.params.x`) read 0 though the renderer had written 1.
- The cause is not found.
