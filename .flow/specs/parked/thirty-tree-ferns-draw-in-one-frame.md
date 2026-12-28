---
id: thirty-tree-ferns-draw-in-one-frame
title: Thirty tree ferns draw in one frame
---

## Goal

Thirty tree ferns draw in 16.7 ms at eye height and from above. They take 30.8 and 20.4 ms on an Apple M3 Max at 1920 by 1080. Parked by the host on 28 Dec 2026: no fern ships yet, and tree ferns by the hundred are no condition for 1.0.

## Acceptance Criteria

- **R1** [host] Thirty tree ferns with the usual thinning draw in 16.7 ms or less at both camera heights of `fern_cost.rs`, on a quiet machine beside the version before.
- **R2** [host] No leaflet is left out, and no lobe vanishes where it can be seen.
- **R3** [host] The 12 shipped trees are the same to the pixel.

## Decision Context

Measured on 28 Dec 2026 under a load of 3 to 5, at eye height. Each row leaves one thing out.

| | 30 ferns | 100 ferns |
|---|---|---|
| Placing the leaves' corners | 10.8 ms | 19.7 ms |
| Shading leaves that are seen | 8.1 ms | 11.7 ms |
| Shading leaves another one hides | 5.4 ms | 9.0 ms |
| Trunks and stalks | 4.6 ms | 7.7 ms |
| Ground, sky, picture | 2.0 ms | 2.0 ms |
| All | 30.8 ms | 50.0 ms |

What each idea would save:

| Idea | 30 ferns | 100 ferns | How we know |
|---|---|---|---|
| A first pass for depth alone, for leaves of 300 triangles too | 1.6 ms | 5.0 ms | tried |
| No hidden leaf shaded, at no cost | 5.4 ms at most | 9.0 ms at most | the table |
| Plants added back to front | none | none | tried |
| The leaflet as one ribbon from nearer on | not measured | about 6 ms, and 13 from above | tried, and seen: the ribbon is paler than the leaflet |
| Trunks and stalks for nothing (`a-tree-fern-s-trunk-takes-a-quarter-of-its-memory`) | 4.6 ms at most | 7.7 ms at most | the table |

No one of them reaches the goal: thirty ferns need 14.1 ms less. Placing corners is the largest part, and only fewer corners shorten it.

## Open Questions

- Can the ribbon be given the colour of the leaflet it stands for? It then could take over nearer. Not tried.
