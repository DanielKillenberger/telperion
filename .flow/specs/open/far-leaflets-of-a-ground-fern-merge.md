---
id: far-leaflets-of-a-ground-fern-merge
title: Far leaflets of a ground fern merge
---

## Goal

A leaflet's cheapest step is still one leaflet, so a full ground fern costs about 5,000 triangles however far away it stands. Beyond a few metres one piece should stand for several leaflets, and the fern should still read as a fern. Found while building the ground ferns, 28 Dec 2026.

A ground fern's leaflet is a leaf of its own, 4 triangles at its cheapest. From about 3 to 5 m that step is drawn, and nothing cheaper follows.

| Fern | Leaflets | Drawn at 5 m | Drawn at 10 m |
|---|---|---|---|
| Male fern | 1,104 to 1,150 | 5,200 to 5,600 | 5,200 to 5,500 |
| Old male fern | 1,232 to 1,276 | 5,800 to 6,200 | 5,800 to 6,200 |
| Lady fern | 1,000 to 1,050 | 4,600 to 4,900 | 4,500 to 4,800 |
| Small male fern | 468 to 540 | 2,100 to 2,200 | 1,600 to 2,100 |

Three seeds each, stalks included, ground not. At 4 triangles a leaflet, 2,500 at 10 m allows about 460 leaflets once the stalks are paid. So a full fern gets there only when one piece stands for two or more leaflets.

Read in the code, not tried:

- `foliage/steps.rs` already draws half as many, wider parts at each step, but only inside one element made of many parts, such as a needle shoot.
- `pipeline/steps/crown.rs` already lets one larger leaf stand for a group, but for the coarse steps of a whole tree.

Until then the small and the young fern stand far away (host, 28 Dec 2026).

### Not known

- How near a merged step could take over. A leaflet of the male fern is about a tenth of a metre long, and its gap to the next is what the eye reads as a fern.
- Whether either of the two existing ways can be used for a frond, or whether the frond has to become the element.
- Why the young fern falls to 800 triangles at 10 m on one seed and stays at 1,700 on another.
- What it saves in a frame. No forest with hundreds of ferns has been timed.

## Acceptance Criteria

- **R1** A full ground fern draws at most 2,500 triangles at 10 m and still reads as a fern beside its full version.
- **R2** The change of step is not seen while walking on the live page.
- **R3** The frame time of a wood with hundreds of ferns is given before and after.

## Boundaries

- No species branch, and no cap on leaflets.

## Decision Context

- 2,500 triangles at 10 m is the host's figure, 28 Dec 2026. The measurements are the fern builder's.
