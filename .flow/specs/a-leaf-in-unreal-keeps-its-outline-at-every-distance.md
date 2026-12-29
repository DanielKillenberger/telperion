---
id: a-leaf-in-unreal-keeps-its-outline-at-every-distance
title: A leaf in Unreal keeps its outline at every distance
---

## Goal

In Unreal a beech's leaves are angular from about 1.6 m away: diamonds in place of round leaves. A leaf shall keep its own outline for as long as the outline can be seen.

## Acceptance Criteria

- **R1:** The cause is shown before the remedy: the same beech at 1.6, 5 and 15 m, before and after.
- **R2:** Wherever a coarser leaf is drawn, its outline is off by a pixel at most at 1080p. A test of the running plugin fails without the change.
- **R3:** Leaf triangles and frame time are measured on one tree and on a stand. If the frame time grows by more than 5 %, the numbers and what lies between go to the host before the remedy is fixed.

## Boundaries

- The Unreal plugin only. No change to the grown tree, to the core's leaf levels or to another renderer.
- Conifer shoots and flowers, which keep to a pixel or two already.

## Decision Context

- **The cause.** The plugin lets a broad leaf's coarser level be 6.4 pixels off (`FoliageLodPixelError`), on the belief that a mask keeps the outline in every level. A mask can only take away. The core's coarser levels join fewer points of the outline and so cut it, and what they cut no mask puts back. A 10 cm beech leaf of 36 triangles goes to 16 that are 6.5 mm off and to 8 that are 13 mm off. With the setting at 1 and nothing else changed, the leaves are round at 1.6 and 5 m.
- **The remedy is 1 pixel** (host, 30 Dec 2026, from the numbers and pictures below): one default changes. The host's own limit of 5 % is broken by a single tree seen near and kept by a stand. A game that needs the time raises `FoliageLodPixelError`.
- **The steps stood too near as well.** A coarser leaf has wider vertices of its own. The plugin measured the leaf by all of them and the mesh by its finest level alone, so a step set to 1 pixel came at 1.11 (oak), 1.13 (beech) and 1.28 (maple). It now measures the finest level in both places.
- **A flat card was tried and dropped.** The leaf's surface is laid again as eight triangles that reach past the outline, and the mask cuts the true one. On beech, oak and maple that surface is the finest level's to 0.01 mm, so one card serves at every distance. It would be about 100 lines more, and it is dearer than 1 pixel in a stand.
- **What it costs**, the median frame in ms at 1920 x 1080 on an RTX 3080, a lens of 38 degrees upright, trees in wind, the ways alternated in one run (8 rounds of 22 frames each). The machine was not quiet.

  | View | 6.4 pixels | 1 pixel | Card at every distance |
  | --- | --- | --- | --- |
  | Beech of 40 years, 1.6 m | 13.09 | 14.97 (+14 %) | 14.60 (+12 %) |
  | 5 m | 13.35 | 15.55 (+16 %) | 15.57 (+17 %) |
  | 15 m | 7.97 | 8.15 (+2 %) | 8.60 (+8 %) |
  | Oak of 40 years, 1.6 m | 7.85 | 8.71 (+11 %) | 8.29 (+6 %) |
  | 5 m | 6.98 | 8.29 (+19 %) | 7.33 (+5 %) |
  | 15 m | 6.86 | 7.10 (+4 %) | 7.19 (+5 %) |
  | Maple of 20 years, 1.6 m | 11.09 | 10.91 (-2 %) | 10.61 (-4 %) |
  | 5 m | 8.38 | 8.86 (+6 %) | 8.56 (+2 %) |
  | 15 m | 7.23 | 7.83 (+8 %) | 8.14 (+13 %) |
  | 16 beeches of 25 years, from the stand's edge | 20.90 | 21.83 (+4 %) | 23.54 (+13 %) |

  Leaf triangles at 5 m, in the same order: beech 537,000, 1,425,000 and 805,000; oak 73,000, 500,000 and 110,000; maple 246,000, 465,000 and 279,000. In the stand 3.7, 4.2 and 5.6 million.
- **Triangles are not all of it.** On the beech the card has 44 % fewer than the full leaf and takes as long. Without the leaves' shadows the difference stays (+10 % at 5 m). What else costs is not known.
- **3 pixels** cost the beech 4 % at 1.6 m, nothing at 5 m and 3 % at 15 m, and 2 % in the stand, but from 5 m its leaves are still angular.
