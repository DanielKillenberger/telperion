---
id: bark-near-by-costs-less-with-the-same-picture
title: "Bark near by costs less with the same picture"
after: [unreal-draws-the-layered-bark]
---

# Bark near by costs less with the same picture

## Goal

A trunk near the camera costs less to draw in the Studio, Three.js and Unreal at once, and looks the same. Unreal took the Studio's bark shader in 0.7.0 and draws a birch and an oak dearer than its old material did, because it now draws what was missing: each plate's own tone, and the birch's marks and pale patches.

## What was measured

Unreal 5.9, RTX 3080, a bare tree at 0.9 m, 2560x1440, median of 150 frames, in ms. A repeat falls within 1 %. One part of the shader was taken out at a time.

| | Silver birch | Oak |
|---|---|---|
| the old material | 11.7 | 10.6 |
| the Studio's shader | 15.0 | 12.6 |
| without the layers | 14.8 | 12.5 |
| without the plates' tone (`bark_plate_identity`) | 13.7 | 11.3 |
| without the pores (`lenticel_dash`) | 13.2 | 12.6 |
| without the walk into the relief (`bark_parallax`) | 14.1 | 12.5 |

Every other part (ray, shade, grain, weather, flakes, light) is worth 0.4 ms or less. The savings overlap and do not add up exactly.

## Acceptance Criteria

- **R1** The plate search (`bark_network`, 27 cells) skips a cell that cannot hold a plate nearer than the two already found.
- **R2** The pores near a pixel are looked up once and used for every step of the walk into the relief.
- **R3** The picture stays the same in the Studio, Three.js and Unreal, near and far.
- **R4** The gain is measured in Unreal and in the Studio. The targets in Unreal: birch and oak within 10 % of the old material at 0.9 m, and within 5 % at 2.5 m (birch 10.6 ms, oak 9.6 ms).

## Boundaries

- One shared source. No second copy of a function, no species case.
- Nothing is left out in one engine to reach a target.

## Open

- Neither R1 nor R2 is built or timed. The two parts together cost about 3.1 ms on the birch and 1.3 ms on the oak, and the targets ask for 2.1 and 0.9 ms of it, so they may be out of reach with the same picture.
- Not proved: a bare London plane costs 36 ms a frame at 0.9 m, with the old material too, because of its 9.1 million triangles and their shadows.
- Not proved: a dawn redwood of 20 years and more passes 10 GB in Unreal's commandlet because of its leaves, 618,000 at 20 years against the plane's 79,000.
