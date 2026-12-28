---
id: a-frond-keeps-its-rows-until-they-are-a-pixel-wide
title: A frond keeps its rows until they are a pixel wide
---

## Goal

A frond seen from 10 to 30 m keeps its rows of leaflets. Today a male fern's turn into wedges between 12 and 16 m and a tree fern's between 50 and 70 m, seen by the host in the live forest on 28 Dec 2026. Ground ferns in a forest stand at just that distance.

## Acceptance Criteria

- **R1** [host] A frond keeps its rows until they are a pixel or two wide: the male fern at 12, 16, 20 and 28 m and the tree fern at 50, 70 and 97 m, at 1280 by 900 and a field of view of 38 degrees.
- **R2** [host] What it costs for 30 male ferns is stated beside the version before.
- **R3** [inferred] The 12 shipped trees and the sword fern are the same to the pixel.
- **R4** [inferred] No step pops on the live page's walk from 3 to 100 m.

## Boundaries

- No species or template branch, and no cap on leaflets.

## Decision Context

Measured on 28 Dec 2026 on an Apple M3 Max, on c31322fe0, whose fern code is that of #486.

- The browser is not the cause. The native renderer draws the same wedges at the same distances, and a tree added by streaming is the same to the pixel as one added whole (8 of 8 pictures).
- The landscape page's tiers set where it shows. A near tree's full mesh is drawn without wide groups and given back at 176 pixels of height. Reckoned from the tier change the live walk saw at 96.2 m, that is at 69.7 m for the tree fern: whole at 60 m, wedges at 70. With the page's tiers and no full mesh, the native renderer has wedges at 60 m already, at 16 m for the male fern.
- The packed tree is not grouped another way. It carries the same size of its groups (`wire/packed.rs`).
- The cause is the rule of #486 that a group is at least as long as a leaflet (`divided_length`, `arena/foliage.rs`). A group takes over at 4 to 5.5 pixels, and a tree far off has its groups widened besides, so it takes over where a leaflet is about 7 pixels long. The rows are 2 pixels apart there. A male fern falls from 1,060 pieces at 12 m to 314 at 16 m.
- Picture height is a small part: 900 lines at 38 degrees show a leaflet 12 % smaller than the 1,080 at 40 degrees of #486's pictures, which showed the first wedges at 20 m too.

Tried: a group at least three times as long as a leaflet. The male fern then keeps its rows up to 28 m and the tree fern up to 97 m, where a leaflet is 1.0 and 1.2 pixels broad. At 40 and 140 m, the next distances tried, the change to groups is under way. At 97 m the crown is lighter than today's and lets more sky through. The same holds with the page's tiers and no full mesh. Twice as long is too little: wedges at 28 and at 97 m.

Time at 1920 by 1080, the mean of two medians (300 tree ferns: one), load 6 to 7, now and with three times:

| Ferns | Eye height | From above |
|---|---|---|
| 30 male ferns | 6.1, 6.5 ms | 3.2, 4.0 ms |
| 100 | 8.0, 9.5 ms | 4.4, 6.4 ms |
| 300 | 8.8, 11.1 ms | 5.3, 8.3 ms |
| 30 tree ferns | 31.2, 31.1 ms | 20.9, 20.8 ms |
| 100 | 50.1, 50.1 ms | 40.9, 40.8 ms |
| 300 | 66.9, 66.8 ms | 61.1, 61.7 ms |

## Decisions

- 28 Dec 2026 [host]: a group counts as at least three times as wide as a leaflet is long, seen at every distance above. The lighter crown at 97 m is closer to the truth than the wedges.
- 28 Dec 2026 [host]: what 100 and 300 male ferns cost more is accepted.

## Status

R1 to R3 are met. R4 is the host's: the walk of #486 again, with the same script.
