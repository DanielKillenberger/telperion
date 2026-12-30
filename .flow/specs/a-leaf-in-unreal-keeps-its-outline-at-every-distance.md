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
- **The remedy is 1 pixel** (host, 30 Dec 2026, from the numbers and pictures below): one default changes. The host first accepted up to 5 %, then 8 % and at last 10 % for a stand: until now a beech's leaves turn coarse at 7 to 8 pixels, which is a visible fault. A game that needs the time raises `FoliageLodPixelError`.
- **The steps stood too near as well.** A coarser leaf has wider vertices of its own. The plugin measured the leaf by all of them and the mesh by its finest level alone, so a step set to 1 pixel came at 1.11 (oak), 1.13 (beech) and 1.28 (maple). It now measures the finest level in both places.
- **A flat card was tried and dropped.** The leaf's surface is laid again as eight triangles that reach past the outline, and the mask cuts the true one. On beech, oak and maple that surface is the finest level's to 0.01 mm, so one card serves at every distance. It would be about 100 lines more, and it is dearer than 1 pixel in a stand.
- **What it costs a stand**, on a quiet machine (load 5 to 8): 16 beeches of 25 years from the stand's edge, the median frame at 1920 x 1080 on an RTX 3080, a lens of 38 degrees upright, trees in wind. The ways alternate forward and back (8 rounds of 22 frames each). Four passes in two runs:

  | Pass | Until now | 2 pixels | 1 pixel |
  | --- | --- | --- | --- |
  | 1 | 19.56 | | 21.77 (+11.3 %) |
  | 2 | 19.35 | | 21.06 (+8.9 %) |
  | 3 | 19.63 | 19.71 (+0.4 %) | 21.33 (+8.7 %) |
  | 4 | 18.97 | 19.34 (+2.0 %) | 20.82 (+9.8 %) |

  Together 1 pixel costs 9.6 %. Leaf triangles: 3.73, 3.76 and 4.32 million.
- **What it costs beside one tree**, measured the same way on a busy machine (load about 20), so less sure:

  | View | Until now | 3 pixels | 1 pixel |
  | --- | --- | --- | --- |
  | Beech of 40 years, 1.6 m | 14.77 | 15.27 | 16.91 (+14 %) |
  | 5 m | 15.25 | 15.13 | 17.25 (+13 %) |
  | Oak of 40 years, 1.6 m | 11.14 | 11.44 | 11.89 (+7 %) |
  | 5 m | 10.35 | 10.11 | 11.30 (+9 %) |
  | 15 m | 10.41 | 11.09 | 11.30 (+9 %) |
  | Maple of 20 years, 1.6 m | 14.99 | 15.65 | 15.26 (+2 %) |
  | 5 m | 11.61 | 12.34 | 13.12 (+13 %) |
  | 15 m | 9.45 | 9.65 | 10.26 (+9 %) |

  The beech at 15 m scattered too much to read. "Until now" is the step the old setting really gave: 7.2 pixels on the beech, 7.1 on the oak, 8.2 on the maple.
- **The card's numbers**, from an earlier run with the steps still 11 to 28 % too near, against the old setting: beech +12, +17 and +8 % at 1.6, 5 and 15 m; oak +6, +5 and +5 %; maple -4, +2 and +13 %; the stand +13 % where 1 pixel was +4 %.
- **Triangles are not all of it.** On the beech the card has 44 % fewer than the full leaf and takes as long. Without the leaves' shadows the difference stays (+10 % at 5 m). What else costs is not known.
- **At 3 pixels** a beech's leaves are still angular from 5 m. How 2 pixels look was not judged.
